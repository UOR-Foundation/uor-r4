#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    error::Error,
    fs::{self, File},
    io::{Read, Write},
    path::{Path, PathBuf},
    time::Instant,
};
use uor_r4_native_vector::butterfly_rotor_v3::ButterflyV3Model;

#[path = "../../../../../../../crates/uor-r4-discrete/src/exact_suffix_table.rs"]
mod packed;
use packed::{History, Table};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 128;
const EOS: u16 = 1;
const N: usize = 178;
const TRAIN_SHA: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const TABLE_SHA: &str = "2ac9f2d3edae516fcb6d1b9ba75afb1fa54fe78d45dcbfbd02dfcb1e0d758627";
const ZERO_SHA: &str = "16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add";
const PAIRED_SHA: &str = "1aaffb4589501cc1b8a58d6a04a6c7eb40a264d73508240d73d9d1ac7c46cc2e";
const SCORE_ROWS: [&str; 3] = [
    "score/v3-zero/rows.jsonl",
    "score/v3-paired/rows.jsonl",
    "score/suffix/rows.jsonl",
];

fn require(test: bool, message: &str) -> Result<()> {
    if !test {
        return Err(message.into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pinned(path: &Path, pin: &str, limit: usize) -> Result<Vec<u8>> {
    require(
        fs::symlink_metadata(path)?.is_file(),
        "expected regular pinned input",
    )?;
    let mut bytes = Vec::new();
    File::open(path)?
        .take(limit as u64 + 1)
        .read_to_end(&mut bytes)?;
    require(bytes.len() <= limit, "pinned input exceeds extent bound")?;
    if sha(&bytes) != pin {
        return Err(format!("SHA-256 mismatch at {}", path.display()).into());
    }
    Ok(bytes)
}

fn json_rows<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Go {
    schema: String,
    decision: String,
    comparison_members_sha256: String,
    timer_sha256: String,
    runner_sha256: String,
    source_manifest_sha256: String,
}

#[derive(Deserialize)]
struct Prompt {
    id: usize,
    pair: usize,
    side: String,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
struct Prior {
    id: usize,
    pair: usize,
    side: String,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: String,
    effective_orders: Option<Vec<usize>>,
    winner_counts: Option<Vec<u64>>,
}

fn prefix_sha(ids: &[u16]) -> String {
    let mut digest = Sha256::new();
    for &id in ids {
        digest.update(id.to_le_bytes());
    }
    hex::encode(digest.finalize())
}

fn selection(rows: &[Prompt], total: usize, pairs: usize) -> Result<&[Prompt]> {
    require(
        rows.len() == total && rows.len() % 2 == 0 && rows.len() >= 2 * pairs,
        "unexpected roster size",
    )?;
    let mut ids = BTreeSet::new();
    let mut seen_pairs = BTreeSet::new();
    for pair in rows.chunks_exact(2) {
        let [a, b] = pair else {
            return Err("incomplete pair".into());
        };
        require(
            a.side == "A"
                && b.side == "B"
                && a.pair == b.pair
                && seen_pairs.insert(a.pair)
                && ids.insert(a.id)
                && ids.insert(b.id)
                && [a, b].into_iter().all(|row| {
                    row.prefix.first() == Some(&0)
                        && row.prefix.len() < 2048
                        && row.prefix[1..].iter().all(|&id| id != 0)
                }),
            "invalid ordered roster pair",
        )?;
    }
    Ok(&rows[..2 * pairs])
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    Miss,
}

#[derive(Default, Debug)]
struct Trace {
    ids: Vec<u16>,
    orders: Vec<usize>,
    counts: Vec<u64>,
}

fn self_fed_v3(
    mut next: u16,
    mut step: impl FnMut(u16) -> Result<u16>,
    trace: &mut Trace,
) -> Result<(Stop, usize)> {
    for index in 0..CAP {
        require(next != 0, "V3 emitted invalid BOS")?;
        trace.ids.push(next);
        if next == EOS {
            return Ok((Stop::Eos, index));
        }
        if index + 1 < CAP {
            next = step(next)?;
        }
    }
    Ok((Stop::Cap, CAP - 1))
}

fn self_fed_suffix(table: &Table<'_>, history: &mut History, trace: &mut Trace) -> (Stop, usize) {
    for index in 0..CAP {
        let Some((order, (id, count))) = table.lookup(history) else {
            return (Stop::Miss, index + 1);
        };
        trace.ids.push(id);
        trace.orders.push(order);
        trace.counts.push(count);
        history.push(id);
        if id == EOS {
            return (Stop::Eos, index + 1);
        }
    }
    (Stop::Cap, CAP)
}

#[derive(Serialize)]
struct Measurement<'a> {
    arm: &'a str,
    id: usize,
    pair: usize,
    side: &'a str,
    prefix_u16le_sha256: String,
    setup_elapsed_ns: u128,
    prefill_elapsed_ns: u128,
    decode_elapsed_ns: u128,
    prefix_ids: usize,
    prefill_step_calls: usize,
    prefill_history_pushes: usize,
    decode_step_calls: usize,
    decode_lookup_calls: usize,
    output_ids: usize,
    first_output_from_prefill: bool,
    stop: Stop,
}

enum Endpoint<'a> {
    V3(&'a ButterflyV3Model),
    Suffix(&'a Table<'a>),
}

fn measure<'a>(
    endpoint: &Endpoint<'_>,
    arm: &'a str,
    prompt: &'a Prompt,
    prior: &Prior,
) -> Result<Measurement<'a>> {
    let prefix = prefix_sha(&prompt.prefix);
    require(
        prior.id == prompt.id
            && prior.pair == prompt.pair
            && prior.side == prompt.side
            && prior.prefix_u16le_sha256 == prefix,
        "sealed prompt identity disagreement",
    )?;
    let setup = Instant::now();
    let mut trace = Trace {
        ids: Vec::with_capacity(CAP),
        orders: Vec::with_capacity(CAP),
        counts: Vec::with_capacity(CAP),
    };
    let (stop, prefill_ns, decode_ns, setup_ns, calls) = match endpoint {
        Endpoint::V3(model) => {
            let mut state = model.new_session();
            let setup_ns = setup.elapsed().as_nanos();
            let prefill = Instant::now();
            let mut next = 0;
            for &id in &prompt.prefix {
                next = model.step(id, &mut state)?.greedy_token;
            }
            let prefill_ns = prefill.elapsed().as_nanos();
            let decode = Instant::now();
            let (stop, calls) = self_fed_v3(
                next,
                |id| Ok(model.step(id, &mut state)?.greedy_token),
                &mut trace,
            )?;
            (
                stop,
                prefill_ns,
                decode.elapsed().as_nanos(),
                setup_ns,
                calls,
            )
        }
        Endpoint::Suffix(table) => {
            let mut history = History::new();
            let setup_ns = setup.elapsed().as_nanos();
            let prefill = Instant::now();
            for &id in &prompt.prefix {
                history.push(id);
            }
            let prefill_ns = prefill.elapsed().as_nanos();
            let decode = Instant::now();
            let (stop, calls) = self_fed_suffix(table, &mut history, &mut trace);
            (
                stop,
                prefill_ns,
                decode.elapsed().as_nanos(),
                setup_ns,
                calls,
            )
        }
    };
    let is_v3 = matches!(endpoint, Endpoint::V3(_));
    require(
        trace.ids == prior.emitted && serde_json::to_value(&stop)? == prior.stop,
        "emitted IDs or stop differ from sealed comparison",
    )?;
    if !is_v3 {
        require(
            prior.effective_orders.as_ref() == Some(&trace.orders)
                && prior.winner_counts.as_ref() == Some(&trace.counts),
            "retained orders or counts differ from sealed comparison",
        )?;
    }
    Ok(Measurement {
        arm,
        id: prompt.id,
        pair: prompt.pair,
        side: &prompt.side,
        prefix_u16le_sha256: prefix,
        setup_elapsed_ns: setup_ns,
        prefill_elapsed_ns: prefill_ns,
        decode_elapsed_ns: decode_ns,
        prefix_ids: prompt.prefix.len(),
        prefill_step_calls: if is_v3 { prompt.prefix.len() } else { 0 },
        prefill_history_pushes: if is_v3 { 0 } else { prompt.prefix.len() },
        decode_step_calls: if is_v3 { calls } else { 0 },
        decode_lookup_calls: if is_v3 { 0 } else { calls },
        output_ids: trace.ids.len(),
        first_output_from_prefill: is_v3,
        stop,
    })
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [go, go_pin, tape, comparison, zero, paired, table, output] = args.as_slice() else {
        return Err("usage: fullfit-serving-timing GO GO_SHA TRAIN_TAPE COMPARISON_DIR ZERO PAIRED TABLE NEW_OUTPUT.json".into());
    };
    let go_pin = go_pin.to_str().ok_or("invalid GO pin")?;
    let go: Go = serde_json::from_slice(&pinned(Path::new(go), go_pin, 4096)?)?;
    require(
        go.schema == "uor-r4.4381-timing-release/1" && go.decision == "time-first-six-train-pairs",
        "invalid timing GO",
    )?;
    let exe = std::env::current_exe()?;
    pinned(&exe, &go.timer_sha256, 32 << 20)?;
    let comparison = Path::new(comparison);
    require(
        comparison.join("COMPLETE").is_file(),
        "comparison is not complete",
    )?;
    let members = pinned(
        &comparison.join("members.sha256"),
        &go.comparison_members_sha256,
        16 << 20,
    )?;
    let members = std::str::from_utf8(&members)?;
    let refs: Vec<Vec<Prior>> = SCORE_ROWS
        .iter()
        .map(|relative| -> Result<Vec<Prior>> {
            let expected_name = format!("./{relative}");
            let pins: Vec<_> = members
                .lines()
                .filter_map(|line| line.split_once("  "))
                .filter(|(_, path)| *path == expected_name)
                .map(|(pin, _)| pin)
                .collect();
            let [pin] = pins.as_slice() else {
                return Err("comparison member not uniquely sealed".into());
            };
            let rows = json_rows(&pinned(&comparison.join(relative), pin, 16 << 20)?)?;
            require(rows.len() == N, "incomplete comparison arm")?;
            Ok(rows)
        })
        .collect::<Result<_>>()?;
    let roster = json_rows(&pinned(Path::new(tape), TRAIN_SHA, 16 << 20)?)?;
    let prompts = selection(&roster, N, 6)?;

    let bind = Instant::now();
    let zero = ButterflyV3Model::from_bytes(&pinned(Path::new(zero), ZERO_SHA, 128 << 20)?)?;
    let zero_binding_ns = bind.elapsed().as_nanos();
    let bind = Instant::now();
    let paired = ButterflyV3Model::from_bytes(&pinned(Path::new(paired), PAIRED_SHA, 128 << 20)?)?;
    let paired_binding_ns = bind.elapsed().as_nanos();
    require(
        zero.cfg.vocab == paired.cfg.vocab,
        "endpoint vocabulary differs",
    )?;
    let bind = Instant::now();
    let table_bytes = pinned(Path::new(table), TABLE_SHA, 30_535_687)?;
    let table = Table::open(&table_bytes, Some(zero.cfg.vocab))?;
    let suffix_binding_ns = bind.elapsed().as_nanos();

    let mut rows = Vec::new();
    for (index, prompt) in prompts.iter().enumerate() {
        for (arm, (name, endpoint)) in [
            ("v3-zero", Endpoint::V3(&zero)),
            ("v3-paired", Endpoint::V3(&paired)),
            ("suffix", Endpoint::Suffix(&table)),
        ]
        .into_iter()
        .enumerate()
        {
            rows.push(measure(&endpoint, name, prompt, &refs[arm][index])?);
        }
    }
    let record = serde_json::json!({
        "schema": "uor-r4.4381-warm-serving-timing/1",
        "timer_sha256": go.timer_sha256, "go_sha256": go_pin,
        "runner_sha256": go.runner_sha256, "source_manifest_sha256": go.source_manifest_sha256,

        "comparison_members_sha256": go.comparison_members_sha256,
        "train_tape_sha256": TRAIN_SHA,
        "bindings_ns": {"v3-zero": zero_binding_ns, "v3-paired": paired_binding_ns, "suffix": suffix_binding_ns},
        "models_sha256": {"v3-zero": ZERO_SHA, "v3-paired": PAIRED_SHA, "suffix": TABLE_SHA},
        "cap": CAP, "rows": rows
    });
    let output = PathBuf::from(output);
    let mut file = File::create_new(output)?;
    serde_json::to_writer_pretty(&mut file, &record)?;
    writeln!(file)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v3_prefill_eos_and_capped_costs() -> Result<()> {
        let mut trace = Trace::default();
        assert_eq!(
            self_fed_v3(EOS, |_| Err("unexpected recurrence".into()), &mut trace)?,
            (Stop::Eos, 0)
        );
        assert_eq!(trace.ids, [EOS]);
        let mut trace = Trace::default();
        assert_eq!(
            self_fed_v3(
                4,
                |id| {
                    assert_eq!(id, 4);
                    Ok(EOS)
                },
                &mut trace
            )?,
            (Stop::Eos, 1)
        );
        assert_eq!(trace.ids, [4, EOS]);
        let mut trace = Trace::default();
        assert_eq!(self_fed_v3(4, Ok, &mut trace)?, (Stop::Cap, CAP - 1));
        assert_eq!(trace.ids, [4; CAP]);
        assert!(self_fed_v3(0, Ok, &mut Trace::default()).is_err());
        Ok(())
    }

    #[test]
    fn suffix_lookup_counts_eos_cap_and_miss() -> Result<()> {
        for (token, stop, calls) in [(EOS, Stop::Eos, 1), (4, Stop::Cap, CAP)] {
            let mut bytes = vec![0; packed::HEADER_BYTES];
            bytes[..8].copy_from_slice(packed::MAGIC);
            bytes[8] = 1;
            bytes.extend(token.to_le_bytes());
            bytes.extend(11_u64.to_le_bytes());
            let table = Table::open(&bytes, Some(5))?;
            let mut trace = Trace::default();
            assert_eq!(
                self_fed_suffix(&table, &mut History::new(), &mut trace),
                (stop, calls)
            );
            assert_eq!(trace.ids, vec![token; calls]);
            assert_eq!(trace.counts, vec![11; calls]);
        }
        let mut bytes = vec![0; packed::HEADER_BYTES];
        bytes[..8].copy_from_slice(packed::MAGIC);
        let table = Table::open(&bytes, Some(5))?;
        let mut trace = Trace::default();
        assert_eq!(
            self_fed_suffix(&table, &mut History::new(), &mut trace),
            (Stop::Miss, 1)
        );
        assert!(trace.ids.is_empty());
        Ok(())
    }

    #[test]
    fn selects_only_ordered_complete_pairs() -> Result<()> {
        let mut rows: Vec<_> = (0..4)
            .map(|id| Prompt {
                id,
                pair: 2 - id / 2,
                side: if id % 2 == 0 { "A" } else { "B" }.into(),
                prefix: vec![0, 300],
            })
            .collect();
        assert_eq!(selection(&rows, 4, 1)?[1].id, 1);
        rows.swap(2, 3);
        assert!(selection(&rows, 4, 1).is_err());
        Ok(())
    }
}
