#![cfg_attr(not(feature = "cuda"), allow(dead_code, unused_imports))]

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::path::Path;
use uor_r4_native_vector::butterfly_rotor::{ACT_CLAMP, HIER_COARSE, HIER_FINE, HIER_VOCAB};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model;

#[cfg(feature = "cuda")]
mod device;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const DIM: usize = 1024;
const WIDTH: usize = HIER_FINE;
const SWEEPS: usize = 256;
const MARGIN: i32 = 8;
const STEP_WORDS: usize = 14;
// UORBFY04 v1: magic, version plus six config u32s, loss/band header,
// loss parameter, step and seed.
const HEADER: usize = 8 + 7 * 4 + 4 + 4 + 8 + 8;
const FITTER_REVISION: &str = "single-election-v3";

#[derive(Deserialize)]
struct Feature {
    id: usize,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
    winner: u16,
}

#[derive(Deserialize)]
struct Label {
    id: usize,
    target: u16,
}

struct Head {
    hidden: Vec<i32>,
    bases: Vec<i32>,
    targets: Vec<i32>,
    eligibility: Vec<i32>,
    peaks: Vec<i32>,
}

#[derive(Serialize, Eq, PartialEq, Debug)]
struct Rank {
    target_row: usize,
    rival_row: usize,
    target_score: i32,
    rival_score: i32,
    rank: usize,
    ties: usize,
}

fn ensure(condition: bool, message: &str) -> Result<()> {
    if !condition {
        return Err(message.into());
    }
    Ok(())
}

fn read_jsonl<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Vec<T>> {
    BufReader::new(File::open(path)?)
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn jsonl(writer: &mut impl Write, record: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut *writer, record)?;
    writeln!(writer)?;
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn dot(hidden: &[i32], row: &[i16]) -> i64 {
    hidden
        .iter()
        .zip(row)
        .map(|(&h, &w)| i64::from(h) * i64::from(w))
        .sum()
}

fn q15(raw: i64) -> i32 {
    let shift = ButterflyV4Model::head_dot_shift(DIM);
    (((raw + (1 << (shift - 1))) >> shift) as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
}

fn rank(scores: &[i64], allowed: &[i32], base: usize, target: usize) -> Rank {
    let target_score = q15(scores[target]);
    let mut result = Rank {
        target_row: base + target,
        rival_row: usize::MAX,
        target_score,
        rival_score: i32::MIN,
        rank: 1,
        ties: 0,
    };
    for (j, (&raw, &eligible)) in scores.iter().zip(allowed).enumerate() {
        if j == target || eligible == 0 {
            continue;
        }
        let score = q15(raw);
        result.rank += usize::from(score > target_score);
        result.ties += usize::from(score == target_score);
        if score > result.rival_score {
            result.rival_score = score;
            result.rival_row = base + j;
        }
    }
    result
}

fn eligible(model: &ButterflyV4Model, slot: usize) -> bool {
    let token = usize::from(model.vocab_inv[slot]);
    token != 0 && token < model.cfg.vocab
}

fn head_input(
    model: &ButterflyV4Model,
    features: &BTreeMap<usize, Feature>,
    labels: &[Label],
    fine: bool,
) -> Result<Head> {
    let mut head = Head {
        hidden: Vec::new(),
        bases: Vec::new(),
        targets: Vec::new(),
        eligibility: Vec::new(),
        peaks: Vec::new(),
    };
    for label in labels {
        let feature = features.get(&label.id).ok_or("missing capture ID")?;
        let token = usize::from(label.target);
        ensure(token > 0 && token < model.cfg.vocab, "ineligible label")?;
        let slot = usize::from(model.vocab_perm[token]);
        let (base, target, hidden) = if fine {
            (slot / WIDTH * WIDTH, slot % WIDTH, &feature.h_fine)
        } else {
            (0, slot / WIDTH, &feature.h_coarse)
        };
        let mask: Vec<i32> = (0..WIDTH)
            .map(|j| {
                i32::from(if fine {
                    eligible(model, base + j)
                } else {
                    (j * WIDTH..(j + 1) * WIDTH).any(|s| eligible(model, s))
                })
            })
            .collect();
        ensure(
            mask[target] == 1 && mask.iter().sum::<i32>() >= 2,
            "head lacks target or rival",
        )?;
        head.bases.push(base as i32);
        head.targets.push(target as i32);
        head.eligibility.extend(mask);
        head.peaks
            .push(hidden.iter().copied().map(i32::abs).max().unwrap_or(0));
        head.hidden.extend(hidden);
    }
    Ok(head)
}

fn stock_winner(model: &ButterflyV4Model, feature: &Feature) -> u16 {
    let cell = (0..WIDTH)
        .filter(|&c| (c * WIDTH..(c + 1) * WIDTH).any(|s| eligible(model, s)))
        .max_by_key(|&c| {
            (
                q15(dot(
                    &feature.h_coarse,
                    &model.coarse_centroids[c * DIM..(c + 1) * DIM],
                )),
                std::cmp::Reverse(c),
            )
        })
        .expect("admissible cell");
    let index = (cell * WIDTH..(cell + 1) * WIDTH)
        .filter(|&s| eligible(model, s))
        .max_by_key(|&s| {
            (
                q15(dot(
                    &feature.h_fine,
                    &model.readout_emb[s * DIM..(s + 1) * DIM],
                )),
                std::cmp::Reverse(s),
            )
        })
        .expect("admissible slot");
    model.vocab_inv[index]
}

fn collision_summary(head: &Head, labels: &[Label]) -> Value {
    let mut conflicts = 0;
    let mut unequal_label_pairs = 0;
    let mut minimum_l1 = None;
    let mut minimum_linf = None;
    for i in 0..labels.len() {
        for j in 0..i {
            if head.bases[i] != head.bases[j] || head.targets[i] == head.targets[j] {
                continue;
            }
            unequal_label_pairs += 1;
            let (mut l1, mut linf) = (0i64, 0i32);
            for (&a, &b) in head.hidden[i * DIM..(i + 1) * DIM]
                .iter()
                .zip(&head.hidden[j * DIM..(j + 1) * DIM])
            {
                let distance = (a - b).abs();
                l1 += i64::from(distance);
                linf = linf.max(distance);
            }
            conflicts += usize::from(l1 == 0);
            minimum_l1 = Some(minimum_l1.map_or(l1, |v: i64| v.min(l1)));
            minimum_linf = Some(minimum_linf.map_or(linf, |v: i32| v.min(linf)));
        }
    }
    json!({"competing_label_pairs": unequal_label_pairs, "exact_conflicts": conflicts,
        "minimum_l1_words": minimum_l1, "minimum_linf_words": minimum_linf})
}

fn validate_saved(before: &[u8], after: &[u8], coarse: &[i16], fine: &[i16]) -> Result<()> {
    ensure(before.len() == after.len(), "serialized length changed")?;
    // Independent V4 wire offsets. Header is followed by a u16 vocabulary
    // permutation, i16 input embeddings, i16 fine rows and i16 coarse rows.
    let fine_start = HEADER + 2 * HIER_VOCAB + 2 * HIER_VOCAB * DIM;
    let coarse_start = fine_start + 2 * HIER_VOCAB * DIM;
    let coarse_end = coarse_start + 2 * HIER_COARSE * DIM;
    ensure(
        before.len() >= coarse_end + 8
            && coarse.len() == HIER_COARSE * DIM
            && fine.len() == HIER_VOCAB * DIM,
        "checkpoint length or output field shape is invalid",
    )?;
    ensure(
        before[..fine_start] == after[..fine_start]
            && before[coarse_end..before.len() - 8] == after[coarse_end..after.len() - 8],
        "serialized words outside allowed fields changed",
    )?;
    for (start, words) in [(fine_start, fine), (coarse_start, coarse)] {
        ensure(
            after[start..start + 2 * words.len()]
                .chunks_exact(2)
                .zip(words)
                .all(|(saved, weight)| saved == weight.to_le_bytes()),
            "saved head rows differ from GPU output",
        )?;
    }
    let reread = ButterflyV4Model::from_bytes(after)?;
    ensure(
        reread.coarse_centroids == coarse && reread.readout_emb == fine,
        "native reparse mismatch",
    )
}

fn write_deltas(
    writer: &mut impl Write,
    field: &str,
    before: &[i16],
    after: &[i16],
    touched: &BTreeSet<usize>,
) -> Result<usize> {
    let mut total = 0;
    for (row, (old, new)) in before
        .chunks_exact(DIM)
        .zip(after.chunks_exact(DIM))
        .enumerate()
    {
        if old == new {
            continue;
        }
        ensure(touched.contains(&row), "GPU changed unreported row")?;
        let deltas: Vec<_> = old
            .iter()
            .zip(new)
            .map(|(&a, &b)| i32::from(b) - i32::from(a))
            .collect();
        total += deltas.iter().filter(|&&delta| delta != 0).count();
        jsonl(
            writer,
            &json!({"field":field,"row":row,"i16_word_deltas":deltas}),
        )?;
    }
    Ok(total)
}

#[cfg(feature = "cuda")]
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    if args.len() == 1 && args[0] == "--version" {
        println!("v4-native-answer-fit {FITTER_REVISION}");
        return Ok(());
    }
    if args.len() == 1 && args[0] == "--planted" {
        return device::planted();
    }

    ensure(
        args.len() == 4,
        "usage: v4-native-answer-fit BAND1 FEATURES.jsonl LABELS.jsonl OUTPUT_DIRECTORY",
    )?;
    let input = Path::new(&args[0]);
    let capture = Path::new(&args[1]);
    let label_path = Path::new(&args[2]);
    let output = Path::new(&args[3]);
    let before = fs::read(input)?;
    let mut model = ButterflyV4Model::from_bytes(&before)?;
    ensure(
        model.cfg.dim == DIM
            && model.cfg.vocab == HIER_VOCAB
            && before.get(37) == Some(&1)
            && model.to_bytes() == before,
        "requires the canonical 1024-dimensional band1 checkpoint",
    )?;
    let mut features = BTreeMap::new();
    for feature in read_jsonl::<Feature>(capture)? {
        for head in [&feature.h_coarse, &feature.h_fine] {
            ensure(
                head.len() == DIM && head.iter().all(|&x| (-ACT_CLAMP..=ACT_CLAMP).contains(&x)),
                "invalid Q15 capture",
            )?;
        }
        let id = feature.id;
        ensure(
            features.insert(id, feature).is_none(),
            "duplicate capture ID",
        )?;
    }
    let labels: Vec<Label> = read_jsonl(label_path)?;
    ensure(
        !labels.is_empty() && labels.len() <= 256,
        "requires 1..=256 fit positions",
    )?;
    let coarse = head_input(&model, &features, &labels, false)?;
    let fine = head_input(&model, &features, &labels, true)?;
    for label in &labels {
        let feature = &features[&label.id];
        ensure(
            stock_winner(&model, feature) == feature.winner,
            "captured stock winner mismatch",
        )?;
    }
    fs::create_dir(output)?;
    let mut sweeps = BufWriter::new(File::create(output.join("sweeps.jsonl"))?);
    let mut steps = BufWriter::new(File::create(output.join("steps.jsonl"))?);
    let mut deltas = BufWriter::new(File::create(output.join("row-deltas.jsonl"))?);
    let result = device::train(&model, [&coarse, &fine], &labels, &mut sweeps, &mut steps)?;
    let coarse_changes = write_deltas(
        &mut deltas,
        "coarse_centroids",
        &model.coarse_centroids,
        &result.rows[0],
        &result.touched[0],
    )?;
    let fine_changes = write_deltas(
        &mut deltas,
        "readout_emb",
        &model.readout_emb,
        &result.rows[1],
        &result.touched[1],
    )?;
    [model.coarse_centroids, model.readout_emb] = result.rows;
    let after = model.to_bytes();
    validate_saved(&before, &after, &model.coarse_centroids, &model.readout_emb)?;
    sweeps.flush()?;
    steps.flush()?;
    deltas.flush()?;
    let temporary = output.join("checkpoint.partial");
    fs::write(&temporary, &after)?;
    validate_saved(
        &before,
        &fs::read(&temporary)?,
        &model.coarse_centroids,
        &model.readout_emb,
    )?;
    fs::rename(temporary, output.join("checkpoint.bin"))?;
    let summary = json!({
        "fitter_revision": FITTER_REVISION, "input_sha256": sha(&before), "output_sha256": sha(&after),
        "capture_sha256": sha(&fs::read(capture)?), "labels_sha256": sha(&fs::read(label_path)?),
        "backend": result.backend, "cubin_sha256": result.cubin_sha256,
        "dimension": DIM, "sweeps": SWEEPS, "positions": labels.len(), "margin_q15": MARGIN,
        "coarse_collisions": collision_summary(&coarse, &labels),
        "fine_collisions": collision_summary(&fine, &labels),
        "coarse_changed_words": coarse_changes, "fine_changed_words": fine_changes,
        "initial_and_final_gpu_raw_dots_match_pinned_host_arithmetic": true,
        "all_online_rivals_ranks_and_ties_match_score_oracle": true,
        "initial_stock_winners_match_capture": true, "frozen_bytes_verified": true
    });
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    Ok(())
}

#[cfg(not(feature = "cuda"))]
fn main() -> Result<()> {
    Err("the fitter requires --features cuda and an SM89 device".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn native_rounding_and_tied_eligible_rank() {
        let scale = 1i64 << ButterflyV4Model::head_dot_shift(DIM);
        assert_eq!(q15(-scale / 2), 0);
        assert_eq!(q15(-scale / 2 - 1), -1);
        assert_eq!(q15(scale / 2), 1);
        assert_eq!(q15((i64::from(ACT_CLAMP) + 1) * scale), ACT_CLAMP);
        let result = rank(
            &[12 * scale, 2 * scale, 2 * scale, 2 * scale],
            &[0, 1, 1, 1],
            64,
            3,
        );
        assert_eq!((result.rival_row, result.rank, result.ties), (65, 1, 2));
    }

    #[test]
    fn native_wire_audit_accepts_distinct_head_edits_and_rejects_adjacent_fields() {
        use uor_r4_native_vector::butterfly_rotor::LossKind;
        use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Config, CARRY_BAND_OCTAVE};

        let mut model = ButterflyV4Model::new(ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: DIM,
            layers: 1,
            reglu_branches: 1,
            pkm_heads: 1,
            pkm_sub_keys: 2,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 1 },
            seed: 4406,
        })
        .unwrap();
        model.carry_band_code = CARRY_BAND_OCTAVE;
        let before = model.to_bytes();
        let fine_end = model.readout_emb.len() - 1;
        let coarse_end = model.coarse_centroids.len() - 1;
        model.readout_emb[0] = -17019;
        model.readout_emb[fine_end] = 21941;
        model.coarse_centroids[0] = 739;
        model.coarse_centroids[coarse_end] = -30157;
        let after = model.to_bytes();
        validate_saved(&before, &after, &model.coarse_centroids, &model.readout_emb).unwrap();

        let fine_start = 60 + 2 * HIER_VOCAB + 2 * HIER_VOCAB * DIM;
        let coarse_start = fine_start + 2 * HIER_VOCAB * DIM;
        assert_eq!(
            &after[fine_start..fine_start + 2],
            &(-17019i16).to_le_bytes()
        );
        assert_eq!(
            &after[coarse_start..coarse_start + 2],
            &739i16.to_le_bytes()
        );

        let last_embedding = model.embeddings.len() - 1;
        let old_embedding = model.embeddings[last_embedding];
        model.embeddings[last_embedding] = if old_embedding == 1 { 0 } else { 1 };
        let leaked = model.to_bytes();
        assert_eq!(
            validate_saved(
                &before,
                &leaked,
                &model.coarse_centroids,
                &model.readout_emb
            )
            .unwrap_err()
            .to_string(),
            "serialized words outside allowed fields changed"
        );
        model.embeddings[last_embedding] = old_embedding;

        model.final_norm_q12[0] = if model.final_norm_q12[0] == 1 { 0 } else { 1 };
        let leaked = model.to_bytes();
        assert_eq!(
            validate_saved(
                &before,
                &leaked,
                &model.coarse_centroids,
                &model.readout_emb
            )
            .unwrap_err()
            .to_string(),
            "serialized words outside allowed fields changed"
        );
    }
}
