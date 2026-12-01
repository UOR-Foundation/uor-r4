mod verify;

use serde::Serialize;
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env,
    error::Error,
    fs::File,
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
};

const DIGEST_FIELDS: [&str; 4] = [
    "prefix_tokens_sha256",
    "prefix_mask_sha256",
    "packed_window_tokens_sha256",
    "packed_window_mask_sha256",
];

const HEADER: usize = 64;
const TOK_SHA: &str = "ca3d57b6c5b8cc6292acef0fcc3348f28ebbd0b888229a6e7328926839aa9670";
const MASK_SHA: &str = "c90aaea431910dd82ccb277678b99fad3ef7ae78e1c8d6826aeabbc4c0f88292";
const SEED: u64 = 20_261_128;
const BATCH: usize = 192;
const SEQ: usize = 512;
const DEPTHS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const PREFIX: usize = 252_000_000;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize)]
struct Input {
    sha256: String,
    bytes: usize,
    retained_payload_bytes: usize,
}

fn read_pinned(path: &Path, expected: &str, keep: usize) -> Result<(Input, Vec<u8>)> {
    let mut file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let mut hash = Sha256::new();
    let mut prefix = Vec::with_capacity(keep);
    let mut bytes = 0;
    let mut block = vec![0; 4 * 1024 * 1024];
    loop {
        let n = file.read(&mut block)?;
        if n == 0 {
            break;
        }
        hash.update(&block[..n]);
        bytes += n;
        let retained = n.min(keep - prefix.len());
        prefix.extend_from_slice(&block[..retained]);
    }
    let sha256 = format!("{:x}", hash.finalize());
    if sha256 != expected {
        return Err(format!(
            "{} SHA-256 mismatch: got {sha256}, expected {expected}",
            path.display()
        )
        .into());
    }
    Ok((
        Input {
            sha256,
            bytes,
            retained_payload_bytes: prefix.len(),
        },
        prefix,
    ))
}

fn token_at(bytes: &[u8], source: usize) -> u16 {
    let i = HEADER + 2 * source;
    u16::from_le_bytes([bytes[i], bytes[i + 1]])
}

#[derive(Clone, Copy)]
struct Recipe {
    phase: &'static str,
    source_start: usize,
    source_end: usize,
    seed: u64,
    all_non_bos: bool,
    eos_shift: u32,
    // Frozen report: scheduled dialogues, stage steps, cumulative steps, inputs, supervised targets.
    expected: [usize; 5],
}

const RECIPES: [Recipe; 3] = [
    Recipe {
        phase: "pretrain_stage_1_all_non_bos",
        source_start: 0,
        source_end: 100_000_000,
        seed: SEED ^ 0xA5A5_0001,
        all_non_bos: true,
        eos_shift: 0,
        expected: [70_333, 1013, 1013, 99_581_952, 99_511_869],
    },
    Recipe {
        phase: "pretrain_stage_2_all_non_bos",
        source_start: 100_000_000,
        source_end: 200_000_000,
        seed: SEED ^ (2 * 0xA5A5_0001),
        all_non_bos: true,
        eos_shift: 0,
        expected: [71_328, 1013, 2026, 99_581_952, 99_510_877],
    },
    Recipe {
        phase: "sft_answer_only_eos4x",
        source_start: 200_000_000,
        source_end: 250_000_000,
        seed: SEED ^ 0x5F70_0001,
        all_non_bos: false,
        eos_shift: 2,
        expected: [35_008, 505, 2531, 49_643_520, 32_214_358],
    },
];

fn splitmix64(x: u64) -> u64 {
    let x = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let x = (x ^ (x >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    let x = (x ^ (x >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    x ^ (x >> 31)
}

#[derive(Serialize)]
struct Lane {
    lane: usize,
    planned_positions: usize,
    planned_dialogues: usize,
    first_input_source: usize,
    last_input_source: usize,
    terminal_lookahead_source: usize,
    spans: Vec<[usize; 3]>,
    #[serde(flatten)]
    digests: Digests,
    census: Census,
}

#[derive(Serialize)]
struct Digests {
    prefix_tokens_sha256: String,
    prefix_mask_sha256: String,
    packed_window_tokens_sha256: String,
    packed_window_mask_sha256: String,
}

/// Hash the lane prefix and the trainer's submitted windows. Each interior
/// boundary slot is the old window's lookahead and the new window's first input.
fn lane_digests(
    spans: &[[usize; 3]],
    inputs: usize,
    seq: usize,
    all_non_bos: bool,
    tokens: &[u8],
    mask: &[u8],
) -> Digests {
    let mut prefix_tokens = Sha256::new();
    let mut prefix_mask = Sha256::new();
    let mut packed_tokens = Sha256::new();
    let mut packed_mask = Sha256::new();
    let mut synthesized = Vec::new();
    for &[logical, source, len] in spans {
        let token_bytes = &tokens[HEADER + 2 * source..HEADER + 2 * (source + len)];
        let effective = if all_non_bos {
            // Each span is one scheduled dialogue (possibly clipped at its tail).
            synthesized.resize(len, 1);
            synthesized[0] = 0;
            &synthesized[..]
        } else {
            &mask[source..source + len]
        };
        prefix_tokens.update(token_bytes);
        prefix_mask.update(effective);

        let mut written = 0;
        let mut boundary = logical.div_ceil(seq).max(1) * seq;
        while boundary < inputs && boundary < logical + len {
            let at = boundary - logical;
            packed_tokens.update(&token_bytes[2 * written..2 * (at + 1)]);
            packed_mask.update(&effective[written..=at]);
            written = at;
            boundary += seq;
        }
        packed_tokens.update(&token_bytes[2 * written..]);
        packed_mask.update(&effective[written..]);
    }
    Digests {
        prefix_tokens_sha256: format!("{:x}", prefix_tokens.finalize()),
        prefix_mask_sha256: format!("{:x}", prefix_mask.finalize()),
        packed_window_tokens_sha256: format!("{:x}", packed_tokens.finalize()),
        packed_window_mask_sha256: format!("{:x}", packed_mask.finalize()),
    }
}

#[derive(Default, Serialize)]
struct Census {
    input_positions: usize,
    input_bos_resets: usize,
    input_dialogues_complete: usize,
    input_dialogues_partial: usize,
    dialogues_with_supervised_target: usize,
    supervised_targets: usize,
    supervised_bos_targets: usize,
    supervised_eos_targets: usize,
    cross_window_supervised_targets: usize,
    cross_dialogue_supervised_targets: usize,
    weighted_target_units: usize,
    eligible_by_context_len: BTreeMap<usize, usize>,
}

impl Census {
    fn add(&mut self, other: &Self) {
        self.input_positions += other.input_positions;
        self.input_bos_resets += other.input_bos_resets;
        self.input_dialogues_complete += other.input_dialogues_complete;
        self.input_dialogues_partial += other.input_dialogues_partial;
        self.dialogues_with_supervised_target += other.dialogues_with_supervised_target;
        self.supervised_targets += other.supervised_targets;
        self.supervised_bos_targets += other.supervised_bos_targets;
        self.supervised_eos_targets += other.supervised_eos_targets;
        self.cross_window_supervised_targets += other.cross_window_supervised_targets;
        self.cross_dialogue_supervised_targets += other.cross_dialogue_supervised_targets;
        self.weighted_target_units += other.weighted_target_units;
        for (&depth, &count) in &other.eligible_by_context_len {
            *self.eligible_by_context_len.entry(depth).or_default() += count;
        }
    }
}

#[derive(Serialize)]
struct Stage {
    stage: usize,
    phase: &'static str,
    all_non_bos: bool,
    eos_shift: u32,
    source_start: usize,
    source_end_exclusive: usize,
    first_bos_source: usize,
    source_through_last_planned_dialogue_exclusive: usize,
    shuffle_seed: u64,
    steps: usize,
    steps_total: usize,
    planned_dialogues: usize,
    logical_input_end_exclusive: usize,
    logical_target_start: usize,
    logical_target_end_exclusive: usize,
    census: Census,
    lanes: Vec<Lane>,
}

fn source_dialogues(
    tokens: &[u8],
    recipe: Recipe,
    retained_tokens: usize,
) -> (usize, Vec<[usize; 2]>) {
    let mut start = recipe.source_start;
    while start < recipe.source_end && token_at(tokens, start) != 0 {
        start += 1;
    }
    let first_bos = start;
    let mut dialogues = Vec::new();
    while start < recipe.source_end {
        let mut next = start + 1;
        while next < retained_tokens && token_at(tokens, next) != 0 {
            next += 1;
        }
        if next > recipe.source_end {
            break;
        }
        if next - start >= 2 {
            dialogues.push([start, next]);
        }
        start = next;
    }
    (first_bos, dialogues)
}

fn pack(
    mut dialogues: Vec<[usize; 2]>,
    seed: u64,
    batch: usize,
) -> (Vec<Vec<[usize; 3]>>, Vec<usize>) {
    let mut random = splitmix64(seed ^ 0x517C_C1B7_2722_0A95);
    for i in (1..dialogues.len()).rev() {
        random = splitmix64(random);
        dialogues.swap(i, (random % (i as u64 + 1)) as usize);
    }
    let mut lanes = vec![Vec::new(); batch];
    let mut lengths = vec![0; batch];
    for [start, end] in dialogues {
        let lane = (0..batch).min_by_key(|&lane| lengths[lane]).unwrap();
        lanes[lane].push([lengths[lane], start, end - start]);
        lengths[lane] += end - start;
    }
    (lanes, lengths)
}

fn eligible(token: u16, source_mask: u8, all_non_bos: bool) -> bool {
    if all_non_bos {
        token != 0
    } else {
        source_mask != 0
    }
}

fn read_lane(
    lane: usize,
    planned: Vec<[usize; 3]>,
    planned_positions: usize,
    inputs: usize,
    seq: usize,
    recipe: Recipe,
    tokens: &[u8],
    mask: &[u8],
) -> Lane {
    let mut active_depth = 0;
    let mut exact_depth = [0; 65];
    let mut census = Census::default();
    let mut spans = Vec::new();
    let mut dialogue_has_target = false;
    let mut last_input_source = 0;
    let mut terminal_lookahead_source = 0;
    let mut prev = None;
    for &[logical_start, source_start, len] in &planned {
        if logical_start > inputs {
            break;
        }
        let kept = len.min(inputs + 1 - logical_start);
        spans.push([logical_start, source_start, kept]);
        if logical_start < inputs {
            if logical_start + len <= inputs {
                census.input_dialogues_complete += 1;
            } else {
                census.input_dialogues_partial += 1;
            }
        }
        for offset in 0..kept {
            let logical = logical_start + offset;
            let source = source_start + offset;
            let token = token_at(tokens, source);
            let is_bos = token == 0;
            // First process the previous input's label. BOS resets only when it becomes an input.
            if let Some(previous_source) = prev {
                if eligible(token, mask[source], recipe.all_non_bos) {
                    census.supervised_targets += 1;
                    census.supervised_bos_targets += usize::from(is_bos);
                    census.supervised_eos_targets += usize::from(token == 1);
                    census.cross_window_supervised_targets += usize::from(logical % seq == 0);
                    census.cross_dialogue_supervised_targets += usize::from(is_bos);
                    exact_depth[active_depth] += 1;
                    if !dialogue_has_target {
                        census.dialogues_with_supervised_target += 1;
                        dialogue_has_target = true;
                    }
                }
                last_input_source = previous_source;
            }
            if logical == inputs {
                terminal_lookahead_source = source;
                break;
            }
            if is_bos {
                active_depth = 0;
                dialogue_has_target = false;
                census.input_bos_resets += 1;
            }
            active_depth = (active_depth + 1).min(64);
            prev = Some(source);
            census.input_positions += 1;
        }
    }

    census.weighted_target_units =
        census.supervised_targets + census.supervised_eos_targets * ((1 << recipe.eos_shift) - 1);
    let mut eligible = census.supervised_targets;
    for (depth, exact) in exact_depth.into_iter().enumerate() {
        if DEPTHS.contains(&depth) {
            census.eligible_by_context_len.insert(depth, eligible);
        }
        eligible -= exact;
    }
    let digests = lane_digests(&spans, inputs, seq, recipe.all_non_bos, tokens, mask);
    Lane {
        lane,
        planned_positions,
        planned_dialogues: planned.len(),
        first_input_source: spans[0][1],
        last_input_source,
        terminal_lookahead_source,
        spans,
        digests,
        census,
    }
}

fn reconstruct(
    stage: usize,
    recipe: Recipe,
    previous_steps: usize,
    tokens: &[u8],
    mask: &[u8],
    batch: usize,
    seq: usize,
) -> Result<Stage> {
    let (first_bos, dialogues) = source_dialogues(tokens, recipe, mask.len());
    let last_end = dialogues.last().ok_or("no complete dialogues")?[1];
    let planned_dialogues = dialogues.len();
    let (planned, lengths) = pack(dialogues, recipe.seed, batch);
    let min_len = lengths.iter().copied().min().unwrap_or(0);
    if min_len <= seq {
        return Err(format!(
            "{} shortest lane has {min_len} tokens, requires {}",
            recipe.phase,
            seq + 1
        )
        .into());
    }
    let steps = (min_len - 1) / seq;
    let inputs = steps * seq;
    let steps_total = previous_steps + steps;
    let lanes: Vec<_> = planned
        .into_iter()
        .zip(lengths)
        .enumerate()
        .map(|(lane, (plan, len))| read_lane(lane, plan, len, inputs, seq, recipe, tokens, mask))
        .collect();
    let mut census = Census::default();
    for lane in &lanes {
        census.add(&lane.census);
    }
    Ok(Stage {
        stage,
        phase: recipe.phase,
        all_non_bos: recipe.all_non_bos,
        eos_shift: recipe.eos_shift,
        source_start: recipe.source_start,
        source_end_exclusive: recipe.source_end,
        first_bos_source: first_bos,
        source_through_last_planned_dialogue_exclusive: last_end,
        shuffle_seed: recipe.seed,
        steps,
        steps_total,
        planned_dialogues,
        logical_input_end_exclusive: inputs,
        logical_target_start: 1,
        logical_target_end_exclusive: inputs + 1,
        census,
        lanes,
    })
}

fn compare_report(stage: &Stage, recipe: Recipe) -> Result<()> {
    let observed = [
        stage.planned_dialogues,
        stage.steps,
        stage.steps_total,
        stage.census.input_positions,
        stage.census.supervised_targets,
    ];
    for ((metric, actual), expected) in [
        "dialogues_in_stage",
        "steps_in_stage",
        "steps_total",
        "tokens_seen",
        "supervised_targets",
    ]
    .into_iter()
    .zip(observed)
    .zip(recipe.expected)
    {
        if actual != expected {
            return Err(format!(
                "{} {metric}: got {actual}, expected {expected}",
                recipe.phase
            )
            .into());
        }
    }
    Ok(())
}

fn run(corpus: &Path, out: &Path) -> Result<()> {
    let (mut tok_receipt, tokens) = read_pinned(
        &corpus.join("train.tokens.u16"),
        TOK_SHA,
        HEADER + 2 * PREFIX,
    )?;
    if tokens.len() < HEADER || &tokens[..4] != b"UORT" || (tok_receipt.bytes - HEADER) % 2 != 0 {
        return Err("invalid TRAIN UORT magic or payload size".into());
    }
    tok_receipt.retained_payload_bytes -= HEADER;
    let token_count = (tokens.len() - HEADER) / 2;
    let (mask_receipt, mask) = read_pinned(&corpus.join("train.mask.u8"), MASK_SHA, token_count)?;
    if token_count != PREFIX
        || mask.len() != token_count
        || mask_receipt.bytes != (tok_receipt.bytes - HEADER) / 2
    {
        return Err(
            "TRAIN token/mask counts differ or frozen scheduler prefix is incomplete".into(),
        );
    }
    let mut stages = Vec::new();
    let mut previous_steps = 0;
    for (index, recipe) in RECIPES.into_iter().enumerate() {
        let stage = reconstruct(
            index + 1,
            recipe,
            previous_steps,
            &tokens,
            &mask,
            BATCH,
            SEQ,
        )?;
        compare_report(&stage, recipe)?;
        previous_steps = stage.steps_total;
        stages.push(stage);
    }

    #[derive(Serialize)]
    struct Tape {
        schema: &'static str,
        seed: u64,
        batch_size: usize,
        seq_len: usize,
        uort_header_bytes: usize,
        train_tokens: Input,
        train_mask: Input,
        stages: Vec<Stage>,
    }
    let tape = Tape {
        schema: "uor-r4.v4-train-exposure/1",
        seed: SEED,
        batch_size: BATCH,
        seq_len: SEQ,
        uort_header_bytes: HEADER,
        train_tokens: tok_receipt,
        train_mask: mask_receipt,
        stages,
    };
    let parent = out
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let mut tmp = tempfile::NamedTempFile::new_in(parent)?;
    let mut writer = BufWriter::new(tmp.as_file_mut());
    serde_json::to_writer(&mut writer, &tape)?;
    writer.write_all(b"\n")?;
    writer.flush()?;
    drop(writer);
    tmp.as_file().sync_all()?;
    tmp.persist_noclobber(out)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    match args.as_slice() {
        [corpus, output] => run(corpus, output),
        [command, tape, oracle, coordinates] if command == Path::new("verify") => verify::verify(tape, oracle, coordinates),
        _ => Err("usage: v4-train-exposure <train-corpus-dir> <new-tape.json> | verify <tape.json> <lane-oracle.json> <coordinates-oracle.json>".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn uort(tokens: &[u16]) -> Vec<u8> {
        let mut bytes = vec![0; HEADER];
        bytes[..4].copy_from_slice(b"UORT");
        bytes.extend(tokens.iter().flat_map(|t| t.to_le_bytes()));
        bytes
    }

    #[test]
    fn clipped_dialogue_and_target_shift_cross_window_without_reset() {
        // Stage starts inside a dialogue and ends inside another. The two
        // complete dialogues are shuffled and packed into the same lane.
        let tokens = uort(&[0, 91, 0, 10, 1, 0, 20, 21, 22, 1, 0, 30, 31]);
        let mask = [0, 1, 0, 0, 7, 0, 0, 1, 2, 1, 0, 0, 1];
        let recipe = Recipe {
            phase: "fixture",
            source_start: 1,
            source_end: 12,
            seed: 0,
            all_non_bos: false,
            eos_shift: 2,
            expected: [0; 5],
        };
        let stage = reconstruct(1, recipe, 0, &tokens, &mask, 1, 3).unwrap();
        assert_eq!(stage.first_bos_source, 2);
        assert_eq!(stage.source_through_last_planned_dialogue_exclusive, 10);
        assert_eq!(stage.steps, 2);
        let lane = &stage.lanes[0];
        assert_eq!(lane.planned_positions, 8);
        assert_eq!(lane.spans, [[0, 5, 5], [5, 2, 2]]);
        assert_eq!(lane.last_input_source, 2);
        assert_eq!(lane.terminal_lookahead_source, 3);
        assert_eq!(lane.census.input_positions, 6);
        assert_eq!(lane.census.input_bos_resets, 2);
        assert_eq!(lane.census.input_dialogues_complete, 1);
        assert_eq!(lane.census.input_dialogues_partial, 1);
        assert_eq!(lane.census.supervised_targets, 3);
        assert_eq!(lane.census.cross_window_supervised_targets, 1);
        assert_eq!(lane.census.supervised_eos_targets, 1);
        assert_eq!(lane.census.weighted_target_units, 6);
        assert_eq!(lane.census.eligible_by_context_len[&2], 3);
        assert_eq!(lane.census.eligible_by_context_len[&4], 1);
        assert_eq!(
            lane.digests.prefix_tokens_sha256,
            format!(
                "{:x}",
                Sha256::digest(&uort(&[0, 20, 21, 22, 1, 0, 10])[HEADER..])
            )
        );
        assert_eq!(
            lane.digests.packed_window_tokens_sha256,
            format!(
                "{:x}",
                Sha256::digest(&uort(&[0, 20, 21, 22, 22, 1, 0, 10])[HEADER..])
            )
        );
        assert_eq!(
            lane.digests.packed_window_mask_sha256,
            format!("{:x}", Sha256::digest([0, 0, 1, 2, 2, 1, 0, 0]))
        );
    }

    #[test]
    fn full_hash_includes_header_and_bytes_after_the_prefix() {
        let mut file = tempfile::NamedTempFile::new().unwrap();
        let mut bytes = uort(&[2, 3, 4]);
        let expected = format!("{:x}", Sha256::digest(&bytes));
        file.write_all(&bytes).unwrap();
        assert_eq!(
            read_pinned(file.path(), &expected, HEADER + 2).unwrap().1,
            bytes[..HEADER + 2]
        );
        for offset in [10, HEADER + 4] {
            bytes[offset] ^= 1;
            std::fs::write(file.path(), &bytes).unwrap();
            let err = read_pinned(file.path(), &expected, HEADER + 2)
                .err()
                .unwrap();
            assert!(err.to_string().contains("SHA-256 mismatch"));
            bytes[offset] ^= 1;
        }
    }
}
