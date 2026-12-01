#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod published_layout;

use cudarc::driver::{CudaContext, LaunchConfig, Ptx, PushKernelArg};
use published_layout::FlatV4AdamWBuffers;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs,
    io::{self, Write},
};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Model, SHIFT_MIX_TAPS_V4,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CHECKPOINT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const TAPE: &str = "6ffd2228957ca42705c17fa995071a8360c5f265b719674f8d0c1990e984e4ee";
const MESSAGES: &str = "4f073db55a86ecf713a5156d3f8cb76b45f90fb10f92e31a243a07f6000333d7";
const ENGINEERING: &str = "657ff50a3bd1a63e52070e3acbed7d6ef38bb4ed6c2d83fa3846f1e6390269cd";
const BOS: u16 = 0;
const EOS: u16 = 1;
const VOCAB: usize = 4096;
const CAP: usize = 32;
const ROWS: u64 = 222;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Prefix {
    id: u64,
    prefix: Vec<u16>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Projection {
    tape_sha256: String,
    tokenizer_sha256: String,
    messages_sha256: String,
    rows: Vec<Prefix>,
}

#[derive(Deserialize)]
struct TapeRow {
    id: u64,
    prefix: Vec<u16>,
    question_sha256: String,
}

#[derive(Deserialize)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct History {
    id: u64,
    messages: Vec<Turn>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Capture {
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}

#[derive(Deserialize)]
struct PhysicalFixture {
    prefix: Vec<u16>,
    #[serde(flatten)]
    capture: Capture,
}

#[derive(Deserialize)]
struct Fixture {
    case: String,
    physical: PhysicalFixture,
    stdout: String,
}

#[derive(Serialize)]
struct DeviceRow<'a> {
    id: u64,
    prefix: &'a [u16],
    prefix_u16le_sha256: String,
    max_tokens: usize,
    checkpoint_sha256: &'static str,
    tokenizer_sha256: &'static str,
    cubin_sha256: &'static str,
    tape_sha256: &'static str,
    projection_sha256: &'a str,
    response_bytes: Vec<u8>,
    emitted: &'a [u16],
    stop: Stop,
}

fn require(condition: bool, error: &str) -> Result<()> {
    if !condition {
        return Err(error.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn hash_words<const N: usize>(words: impl IntoIterator<Item = [u8; N]>) -> String {
    let mut hash = Sha256::new();
    for word in words {
        hash.update(word);
    }
    format!("{:x}", hash.finalize())
}

fn pinned_bytes(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(digest(&bytes) == expected, "input SHA-256 mismatch")?;
    Ok(bytes)
}

fn tokenizer(path: &str) -> Result<ByteBpeTokenizer> {
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned_bytes(path, TOKENIZER)?)
        .ok_or("tokenizer parse failed")?;
    require(
        tokenizer.vocab_size() == VOCAB,
        "unexpected vocabulary size",
    )?;
    Ok(tokenizer)
}

fn json_lines<T: DeserializeOwned>(
    bytes: &[u8],
    id: impl Fn(&T) -> u64,
) -> Result<BTreeMap<u64, T>> {
    let mut rows = BTreeMap::new();
    for line in std::str::from_utf8(bytes)?.lines() {
        let row = serde_json::from_str(line)?;
        require(
            rows.insert(id(&row), row).is_none(),
            "duplicate historical ID",
        )?;
    }
    Ok(rows)
}

fn project(tokenizer_path: &str, tape_path: &str, messages_path: &str) -> Result<()> {
    let tokenizer = tokenizer(tokenizer_path)?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    require(
        protocol.bos_id == u32::from(BOS) && protocol.eos_id == u32::from(EOS),
        "wrong historical special IDs",
    )?;
    let encoder = protocol.bind(&tokenizer)?;
    let tape = json_lines(&pinned_bytes(tape_path, TAPE)?, |row: &TapeRow| row.id)?;
    let histories = json_lines(&pinned_bytes(messages_path, MESSAGES)?, |row: &History| {
        row.id
    })?;
    require(
        tape.keys().copied().eq(1..=ROWS) && histories.keys().eq(tape.keys()),
        "historical IDs mismatch",
    )?;

    let mut rows = Vec::with_capacity(ROWS as usize);
    for (id, row) in tape {
        let turns = &histories[&id].messages;
        require(
            turns.len() == 5
                && turns
                    .iter()
                    .zip(["user", "assistant", "user", "assistant", "user"])
                    .all(|(turn, role)| turn.role == role && !turn.content.trim().is_empty()),
            "invalid historical role history",
        )?;
        require(
            digest(turns[4].content.as_bytes()) == row.question_sha256,
            "question SHA-256 mismatch",
        )?;
        let messages: Vec<_> = turns
            .iter()
            .map(|turn| Message {
                role: &turn.role,
                content: &turn.content,
            })
            .collect();
        let encoded = encoder.encode_assistant_prefix(&messages);
        require(
            encoded.emitted_turns == turns.len()
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .iter()
                    .copied()
                    .eq(row.prefix.iter().copied().map(u32::from))
                && row.prefix.iter().filter(|&&token| token == EOS).count() == 2,
            "reframed historical prefix mismatch",
        )?;
        validate_prefix(&row.prefix)?;
        rows.push(Prefix {
            id,
            prefix: row.prefix,
        });
    }
    let projection = Projection {
        tape_sha256: TAPE.into(),
        tokenizer_sha256: TOKENIZER.into(),
        messages_sha256: MESSAGES.into(),
        rows,
    };
    write_json_line(io::stdout().lock(), &projection)
}

fn write_json_line(mut out: impl Write, row: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut out, row)?;
    out.write_all(b"\n")?;
    Ok(())
}

fn validate_prefix(prefix: &[u16]) -> Result<()> {
    require(
        prefix.first() == Some(&BOS)
            && prefix.len() <= 4096
            && prefix.iter().all(|&token| usize::from(token) < VOCAB)
            && prefix[1..].iter().all(|&token| token != BOS),
        "invalid prefill prefix",
    )
}

fn response_bytes(tokenizer: &ByteBpeTokenizer, emitted: &[u16]) -> Vec<u8> {
    let content: Vec<_> = emitted
        .iter()
        .copied()
        .take_while(|&id| id > EOS)
        .map(u32::from)
        .collect();
    tokenizer.decode_bytes(&content)
}

struct RowState {
    len: u32,
    cap: usize,
    emitted: Vec<u16>,
    boundaries: Vec<Boundary>,
    stop: Option<Stop>,
}

fn launch_environment() -> Result<()> {
    let visible = std::env::var("CUDA_VISIBLE_DEVICES")?;
    let uuid = visible
        .strip_prefix("GPU-")
        .ok_or("expected one physical GPU UUID")?;
    require(
        uuid.split('-').map(str::len).eq([8, 4, 4, 4, 12])
            && uuid.bytes().all(|c| c == b'-' || c.is_ascii_hexdigit()),
        "expected one physical GPU UUID",
    )?;
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && std::env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
            && std::env::var_os("CUDA_FORCE_PTX_JIT").is_none()
            && std::env::var_os("CUDA_FORCE_JIT").is_none(),
        "CUDA JIT must be disabled",
    )
}

fn evaluate(
    artifact: &[u8],
    cubin: &[u8],
    records: &[(&[u16], usize)],
    trace_states: bool,
) -> Result<Vec<Capture>> {
    for &(prefix, cap) in records {
        validate_prefix(prefix)?;
        require((1..=CAP).contains(&cap), "invalid generation cap")?;
    }
    let stride = records
        .iter()
        .map(|(prefix, cap)| prefix.len() + cap + 1)
        .max()
        .ok_or("no GPU records")?;
    let count = records.len();
    let mut tokens = vec![EOS; stride * count];
    let mut mask = vec![0u8; tokens.len()];
    let mut rows = Vec::with_capacity(count);
    let mut lengths = Vec::with_capacity(count);
    let mut offsets = Vec::with_capacity(count);
    for (idx, &(prefix, cap)) in records.iter().enumerate() {
        let offset = idx * stride;
        let target = offset + prefix.len();
        tokens[offset..target].copy_from_slice(prefix);
        mask[target] = 1;
        let len = (prefix.len() + 1) as u32;
        rows.push(RowState {
            len,
            cap,
            emitted: Vec::with_capacity(cap),
            boundaries: Vec::new(),
            stop: None,
        });
        lengths.push(len);
        offsets.push(offset as u64);
    }

    let model = ButterflyV4Model::from_bytes(artifact)?;
    let cfg = model.cfg;
    require(
        (cfg.dim, cfg.layers, cfg.vocab) == (512, 10, VOCAB),
        "wrong frozen model dimensions",
    )?;

    launch_environment()?;
    let ctx = CudaContext::new(0)?;
    let stream = ctx.default_stream();
    let module = ctx.load_module(Ptx::from_binary(cubin.to_vec()))?;
    let kernel = module.load_function("bfy_v4_eval_records_kernel")?;
    let packed = FlatV4AdamWBuffers::pack(&model, &ButterflyV4AdamState::zeros(cfg));
    let weights = stream.clone_htod(&packed.weights)?;
    drop(packed);
    let perm = stream.clone_htod(&model.vocab_perm)?;
    let inverse = stream.clone_htod(&model.vocab_inv)?;
    let offsets = stream.clone_htod(&offsets)?;
    let mut d_tokens = stream.alloc_zeros::<u16>(tokens.len())?;
    let mut d_mask = stream.alloc_zeros::<u8>(tokens.len())?;
    let mut d_lengths = stream.alloc_zeros::<u32>(count)?;
    let mut mass = stream.alloc_zeros::<u64>(tokens.len())?;
    let mut greedy = stream.alloc_zeros::<u16>(tokens.len())?;
    let mut ids = vec![0u16; tokens.len()];
    let word_count = cfg.layers * cfg.dim;
    let shift_count = word_count * (SHIFT_MIX_TAPS_V4 - 1);
    let mut carry = stream.alloc_zeros::<i32>(count * word_count)?;
    let mut history = stream.alloc_zeros::<i32>(count * shift_count)?;

    let (loss_code, loss_param) = cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let vocab = cfg.vocab as u32;
    let dim = cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = cfg.layers as u32;
    let branches = cfg.reglu_branches as u32;
    let heads = cfg.pkm_heads as u32;
    let sub_keys = cfg.pkm_sub_keys as u32;
    let head_dim = cfg.pkm_head_dim() as u32;
    let key_dim = cfg.pkm_key_dim() as u32;
    let reset_on_bos = 0u32;
    let launch = LaunchConfig {
        grid_dim: (count as u32, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };

    while lengths.iter().any(|&len| len != 0) {
        stream.memcpy_htod(&tokens, &mut d_tokens)?;
        stream.memcpy_htod(&mask, &mut d_mask)?;
        stream.memcpy_htod(&lengths, &mut d_lengths)?;
        let mut args = stream.launch_builder(&kernel);
        args.arg(&weights).arg(&perm).arg(&inverse);
        args.arg(&d_tokens)
            .arg(&d_mask)
            .arg(&offsets)
            .arg(&d_lengths);
        args.arg(&vocab).arg(&dim).arg(&stages).arg(&layers);
        args.arg(&branches)
            .arg(&heads)
            .arg(&sub_keys)
            .arg(&head_dim)
            .arg(&key_dim);
        args.arg(&loss_code).arg(&loss_param).arg(&reset_on_bos);
        args.arg(&mut carry)
            .arg(&mut history)
            .arg(&mut mass)
            .arg(&mut greedy);
        // The published kernel reads one record per block. All offsets use
        // disjoint slots, lengths fit those slots, and both state buffers
        // contain one full native workspace per block.
        unsafe { args.launch(launch)? };
        stream.memcpy_dtoh(&greedy, &mut ids)?;
        let states = if trace_states {
            Some((stream.clone_dtoh(&carry)?, stream.clone_dtoh(&history)?))
        } else {
            None
        };
        stream.synchronize()?;

        for (idx, row) in rows.iter_mut().enumerate() {
            if lengths[idx] == 0 {
                continue;
            }
            let consumed = row.len as usize - 1;
            if let Some((carry, history)) = &states {
                let c = &carry[idx * word_count..(idx + 1) * word_count];
                let h = &history[idx * shift_count..(idx + 1) * shift_count];
                row.boundaries.push(Boundary {
                    tokens_seen: consumed,
                    carry_i32le_sha256: hash_words(c.iter().map(|word| word.to_le_bytes())),
                    shift_hist_i32le_sha256: hash_words(h.iter().map(|word| word.to_le_bytes())),
                });
            }
            if row.emitted.len() == row.cap {
                row.stop = Some(Stop::Cap);
                lengths[idx] = 0;
                continue;
            }
            let target = idx * stride + consumed;
            let next = ids[target];
            require(
                usize::from(next) < VOCAB,
                "device emitted an ID outside the vocabulary",
            )?;
            row.emitted.push(next);
            let stop = match next {
                BOS => Some(Stop::InvalidBos),
                EOS => Some(Stop::Eos),
                _ => None,
            };
            if stop.is_some() {
                row.stop = stop;
                lengths[idx] = 0;
                continue;
            }
            // The next launch performs the commit. The EOS at the next
            // target position is masked in solely to ask for greedy readout.
            tokens[target] = next;
            mask[target] = 0;
            mask[target + 1] = 1;
            row.len += 1;
            lengths[idx] = row.len;
        }
    }

    rows.into_iter()
        .map(|row| {
            Ok(Capture {
                emitted: row.emitted,
                state_boundaries: row.boundaries,
                stop: row.stop.ok_or("unfinished device row")?,
            })
        })
        .collect()
}

fn fixtures(
    artifact: &[u8],
    cubin: &[u8],
    tokenizer: &ByteBpeTokenizer,
    traces: &str,
) -> Result<()> {
    let fixtures: Vec<Fixture> = serde_json::from_slice(&pinned_bytes(traces, ENGINEERING)?)?;
    require(
        fixtures.len() == 4,
        "expected four published fixture executions",
    )?;
    let records = fixtures
        .iter()
        .map(|fixture| {
            let (_, cap) = fixture
                .case
                .split_once(".cap")
                .ok_or("missing fixture cap")?;
            Ok((fixture.physical.prefix.as_slice(), cap.parse::<usize>()?))
        })
        .collect::<Result<Vec<_>>>()?;

    let orders = [
        vec![0, 1, 2, 3],
        vec![3, 2, 1, 0],
        vec![0],
        vec![1],
        vec![2],
        vec![3],
    ];
    let mut state_boundaries_compared = 0usize;
    let mut device_executions = 0usize;
    for order in &orders {
        let selected: Vec<_> = order.iter().map(|&index| records[index]).collect();
        let output = evaluate(artifact, cubin, &selected, true)?;
        for (&index, capture) in order.iter().zip(output) {
            let fixture = &fixtures[index];
            require(
                capture == fixture.physical.capture
                    && response_bytes(tokenizer, &capture.emitted) == fixture.stdout.as_bytes(),
                &format!(
                    "fixture physical parity failed for {} in order {order:?}",
                    fixture.case
                ),
            )?;
            state_boundaries_compared += capture.state_boundaries.len();
            device_executions += 1;
        }
    }
    let receipt = serde_json::json!({
        "checkpoint_sha256": CHECKPOINT, "cubin_sha256": CUBIN,
        "tokenizer_sha256": TOKENIZER, "engineering_traces_sha256": ENGINEERING,
        "state_boundaries_compared": state_boundaries_compared,
        "device_executions": device_executions,
        "batch_orders": orders,
    });
    write_json_line(io::stdout().lock(), &receipt)
}

fn historical(
    artifact: &[u8],
    cubin: &[u8],
    tokenizer: &ByteBpeTokenizer,
    projection_path: &str,
    projection_sha256: &str,
) -> Result<()> {
    let projection: Projection =
        serde_json::from_slice(&pinned_bytes(projection_path, projection_sha256)?)?;
    require(
        projection.tape_sha256 == TAPE
            && projection.tokenizer_sha256 == TOKENIZER
            && projection.messages_sha256 == MESSAGES
            && projection.rows.iter().map(|row| row.id).eq(1..=ROWS)
            && projection
                .rows
                .iter()
                .all(|row| row.prefix.iter().filter(|&&token| token == EOS).count() == 2),
        "wrong historical projection provenance or IDs",
    )?;
    let records: Vec<_> = projection
        .rows
        .iter()
        .map(|row| (row.prefix.as_slice(), CAP))
        .collect();
    let evaluated = evaluate(artifact, cubin, &records, false)?;
    let output = io::stdout();
    let mut output = io::BufWriter::new(output.lock());
    for (row, capture) in projection.rows.iter().zip(evaluated) {
        let reply = DeviceRow {
            id: row.id,
            prefix: &row.prefix,
            prefix_u16le_sha256: hash_words(row.prefix.iter().map(|id| id.to_le_bytes())),
            max_tokens: CAP,
            checkpoint_sha256: CHECKPOINT,
            tokenizer_sha256: TOKENIZER,
            cubin_sha256: CUBIN,
            tape_sha256: TAPE,
            projection_sha256,
            response_bytes: response_bytes(tokenizer, &capture.emitted),
            emitted: &capture.emitted,
            stop: capture.stop,
        };
        write_json_line(&mut output, &reply)?;
    }
    output.flush()?;
    Ok(())
}

fn run(args: &[String]) -> Result<()> {
    let (artifact_path, cubin_path, tokenizer_path) = match args {
        [command, tokenizer_path, tape, messages] if command == "project" => {
            return project(tokenizer_path, tape, messages);
        }
        [command, a, c, t, _] if command == "fixtures" => (a, c, t),
        [command, a, c, t, _, _] if command == "historical" => (a, c, t),
        _ => return Err(concat!(
            "usage:\n",
            "v4-historical-device project TOKENIZER TAPE MESSAGES\n",
            "v4-historical-device fixtures CHECKPOINT CUBIN TOKENIZER ENGINEERING_TRACES_JSON\n",
            "v4-historical-device historical CHECKPOINT CUBIN TOKENIZER PROJECTION PROJECTION_SHA256",
        ).into()),
    };
    let artifact = pinned_bytes(artifact_path, CHECKPOINT)?;
    let cubin = pinned_bytes(cubin_path, CUBIN)?;
    let tokenizer = tokenizer(tokenizer_path)?;
    match args {
        [_, _, _, _, traces] => fixtures(&artifact, &cubin, &tokenizer, traces),
        [_, _, _, _, path, sha] => historical(&artifact, &cubin, &tokenizer, path, sha),
        _ => unreachable!(),
    }
}

fn main() -> Result<()> {
    run(&std::env::args().skip(1).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn public_fixture_oracle_is_pinned_and_has_different_lengths_and_caps() {
        let bytes = include_bytes!("../../evidence/engineering-traces.json");
        assert_eq!(digest(bytes), ENGINEERING);
        let fixtures: Vec<Fixture> = serde_json::from_slice(bytes).unwrap();
        let expected = [
            ("single.cap1", 16, 1),
            ("single.cap8", 16, 8),
            ("history.cap1", 39, 1),
            ("history.cap8", 39, 8),
        ];
        assert_eq!(fixtures.len(), expected.len());
        for (fixture, (name, prefix_len, cap)) in fixtures.iter().zip(expected) {
            assert_eq!(fixture.case, name);
            assert_eq!(fixture.physical.prefix.len(), prefix_len);
            assert_eq!(fixture.physical.capture.emitted.len(), cap);
            assert_eq!(fixture.physical.capture.stop, Stop::Cap);
            assert_eq!(fixture.physical.capture.state_boundaries.len(), cap + 1);
        }
    }

    #[test]
    fn projected_rows_reject_unreleased_fields() {
        assert!(
            serde_json::from_str::<Prefix>(r#"{"id":1,"prefix":[0,1],"expected":[42]}"#).is_err()
        );
        assert!(validate_prefix(&[]).is_err());
        assert!(validate_prefix(&[BOS, EOS, BOS]).is_err());
        assert!(validate_prefix(&[BOS, VOCAB as u16]).is_err());
        assert!(validate_prefix(&[BOS, EOS, 42, EOS]).is_ok());
    }
}
