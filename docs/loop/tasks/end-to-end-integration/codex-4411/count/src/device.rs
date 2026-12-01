use crate::{authentic, require, sha, write_json, Result, ORDERS};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path, process::Command, time::Instant};

const CAP: usize = 32;
const ROWS: usize = 96;
const PROJECTION_PIN: &str = "3755e47496c5eb59d092c19b4e2cba9950772adef53626673ccdc36a2f74e6d5";
const TOKENIZER_PIN: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ARMS: [&str; 3] = ["frozen", "aligned", "exchanged"];
const SCHEMA: &str = "uor-r4.4411-count-cuda-capture/1";

#[derive(Deserialize)]
struct Projection {
    schema: String,
    tokenizer_sha256: String,
    rows: Vec<Prompt>,
}

#[derive(Deserialize)]
struct Prompt {
    id: usize,
    prefix: Vec<u16>,
}

impl Prompt {
    fn digest(&self) -> String {
        let mut hash = Sha256::new();
        for id in &self.prefix {
            hash.update(id.to_le_bytes());
        }
        format!("{:x}", hash.finalize())
    }
}

fn projection(path: &Path) -> Result<Projection> {
    let value: Projection = serde_json::from_slice(&authentic(path, PROJECTION_PIN)?)?;
    require(
        value.schema == "uor-r4.4402-natural-prefixes/1"
            && value.tokenizer_sha256 == TOKENIZER_PIN
            && value.rows.len() == ROWS
            && value.rows.iter().enumerate().all(|(i, row)| {
                row.id == i
                    && !row.prefix.is_empty()
                    && row.prefix.len() + CAP <= 2048
                    && row.prefix[0] == 0
                    && row.prefix[1..].iter().all(|id| (2..4096).contains(id))
            }),
        "CUDA projection schema, prefix or roster changed",
    )?;
    Ok(value)
}

pub fn check_projection(path: &Path) -> Result<()> {
    projection(path)?;
    Ok(())
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    Miss,
}

#[derive(Debug, Deserialize, PartialEq, Eq)]
struct Trace {
    emitted_ids: Vec<u16>,
    effective_orders: Vec<usize>,
    winner_counts: Vec<u64>,
    stop: Stop,
}

impl Trace {
    fn valid(&self, prefix: usize) -> bool {
        let n = self.emitted_ids.len();
        let eos = self.emitted_ids.iter().position(|id| *id == 1);
        n <= CAP
            && n == self.effective_orders.len()
            && n == self.winner_counts.len()
            && self.emitted_ids.iter().all(|id| (1..4096).contains(id))
            && self
                .effective_orders
                .iter()
                .enumerate()
                .all(|(i, order)| ORDERS.contains(order) && *order <= prefix + i)
            && self.winner_counts.iter().all(|&count| count > 0)
            && match self.stop {
                Stop::Eos => eos.is_some_and(|i| i + 1 == n),
                Stop::Cap => eos.is_none() && n == CAP,
                Stop::Miss => eos.is_none() && n < CAP,
            }
    }

    fn parse(bytes: &[u8], prefix: usize) -> Result<Self> {
        let mut lines = std::str::from_utf8(bytes)?.lines().peekable();
        let mut trace = Trace {
            emitted_ids: Vec::new(),
            effective_orders: Vec::new(),
            winner_counts: Vec::new(),
            stop: Stop::Miss,
        };
        while let Some(line) = lines.next() {
            match line.split('\t').collect::<Vec<_>>().as_slice() {
                ["stop", terminal] if lines.peek().is_none() => {
                    trace.stop = match *terminal {
                        "eos" => Stop::Eos,
                        "cap" => Stop::Cap,
                        "miss" => Stop::Miss,
                        _ => return Err("unexpected CUDA terminal kind".into()),
                    };
                    require(trace.valid(prefix), "invalid CUDA suffix trace")?;
                    return Ok(trace);
                }
                [step, order, id, count] => {
                    require(
                        step.parse::<usize>()? == trace.emitted_ids.len()
                            && trace.emitted_ids.len() < CAP,
                        "invalid CUDA step index",
                    )?;
                    trace.emitted_ids.push(id.parse()?);
                    trace.effective_orders.push(order.parse()?);
                    trace.winner_counts.push(count.parse()?);
                }
                _ => return Err("bad CUDA suffix trace record".into()),
            }
        }
        Err("missing CUDA terminal record".into())
    }
}

#[derive(Deserialize)]
struct Ordinary {
    prefix_sha256: String,
    prefix_tokens: usize,
    #[serde(flatten)]
    trace: Trace,
}

fn agrees(raw: &[u8], ordinary: &Ordinary, prompt: &Prompt) -> Result<bool> {
    Ok(ordinary.prefix_tokens == prompt.prefix.len()
        && ordinary.prefix_sha256 == prompt.digest()
        && Trace::parse(raw, prompt.prefix.len())? == ordinary.trace)
}

#[derive(Serialize, Deserialize)]
struct Row {
    id: usize,
    prefix_sha256: String,
    request_sha256: String,
    trace_sha256: String,
    wall_ns: u128,
}

#[derive(Serialize, Deserialize)]
struct Receipt {
    schema: String,
    arm: String,
    projection_sha256: String,
    table_sha256: String,
    replay_sha256: String,
    device_uuid: String,
    rows: Vec<Row>,
}

pub fn capture(
    replay: &Path,
    replay_pin: &str,
    projection_path: &Path,
    arm: &str,
    table: &Path,
    table_pin: &str,
    out: &Path,
) -> Result<()> {
    let uuid = env::var("CUDA_VISIBLE_DEVICES")?;
    require(
        ARMS.contains(&arm)
            && uuid == "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"
            && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1"),
        "expected one pinned Wick device and both JIT exclusions",
    )?;
    require(
        sha(replay)? == replay_pin
            && sha(table)? == table_pin
            && table.metadata()?.len() == 21_734_384,
        "CUDA replay or count table pin differs",
    )?;
    let projection = projection(projection_path)?;
    fs::create_dir(out)?;
    let mut rows = Vec::new();
    for row in projection.rows {
        let csv = row
            .prefix
            .iter()
            .map(u16::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let stem = format!("{:04}", row.id);
        let request_path = out.join(format!("{stem}.request.json"));
        write_json(
            &request_path,
            &serde_json::json!({
                "id":row.id,"prefix":row.prefix,"prefix_sha256":row.digest(),"cap":CAP,"eos":1
            }),
        )?;
        let start = Instant::now();
        let result = Command::new(replay)
            .args(["read"])
            .arg(table)
            .args(["32", "1", &csv])
            .output()?;
        let wall_ns = start.elapsed().as_nanos();
        let path = out.join(format!("{stem}.tsv"));
        fs::write(&path, result.stdout)?;
        fs::write(out.join(format!("{stem}.stderr")), &result.stderr)?;
        require(
            result.status.success() && result.stderr.is_empty(),
            "stock CUDA reader failed",
        )?;
        Trace::parse(&fs::read(&path)?, row.prefix.len())?;
        rows.push(Row {
            id: row.id,
            prefix_sha256: row.digest(),
            request_sha256: sha(&request_path)?,
            trace_sha256: sha(&path)?,
            wall_ns,
        });
    }
    write_json(
        &out.join("receipt.json"),
        &Receipt {
            schema: SCHEMA.into(),
            arm: arm.into(),
            projection_sha256: PROJECTION_PIN.into(),
            table_sha256: table_pin.into(),
            replay_sha256: replay_pin.into(),
            device_uuid: uuid,
            rows,
        },
    )
}

pub fn compare(
    projection_path: &Path,
    devices: &Path,
    fit: &Path,
    ordinary: &Path,
    out: &Path,
) -> Result<()> {
    let projection = projection(projection_path)?;
    let mut arms = Vec::new();
    for arm in ARMS {
        let device = devices.join(arm);
        let receipt_path = device.join("receipt.json");
        let receipt: Receipt = serde_json::from_slice(&fs::read(&receipt_path)?)?;
        require(
            receipt.schema == SCHEMA
                && receipt.arm == arm
                && receipt.projection_sha256 == PROJECTION_PIN
                && receipt.rows.len() == ROWS
                && receipt.table_sha256 == sha(&fit.join(arm).join("deployed/table.bin"))?,
            "device receipt does not cover the frozen cohort and fit",
        )?;
        for (record, prompt) in receipt.rows.iter().zip(&projection.rows) {
            let stem = format!("{:04}", prompt.id);
            let request: serde_json::Value = serde_json::from_slice(&authentic(
                &device.join(format!("{stem}.request.json")),
                &record.request_sha256,
            )?)?;
            let cuda = authentic(&device.join(format!("{stem}.tsv")), &record.trace_sha256)?;
            let trace = ordinary.join(arm).join(format!("{stem}.trace.json"));
            let client: Ordinary = serde_json::from_slice(&fs::read(&trace)?)?;
            require(
                record.id == prompt.id
                    && record.prefix_sha256 == prompt.digest()
                    && request
                        == serde_json::json!({
                            "id":prompt.id,"prefix":prompt.prefix,"prefix_sha256":prompt.digest(),
                            "cap":CAP,"eos":1
                        })
                    && agrees(&cuda, &client, prompt)?,
                &format!(
                    "{arm} row {} differed in original prefix, IDs, orders, counts or stop",
                    prompt.id
                ),
            )?;
        }
        arms.push(serde_json::json!({"arm":arm,"rows":ROWS,"all_equal":true,
            "device_receipt_sha256":sha(&receipt_path)?}));
    }
    write_json(
        out,
        &serde_json::json!({"schema":"uor-r4.4411-count-cuda-parity/1",
        "projection_sha256":PROJECTION_PIN,"ordinary_receipt_sha256":sha(&ordinary.join("receipt.json"))?,
        "compared":ROWS*ARMS.len(),"arms":arms}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cuda_and_ordinary_require_equal_prefix_ids_orders_counts_and_stop() {
        let prompt = Prompt {
            id: 0,
            prefix: vec![0, 48],
        };
        let raw = b"0\t2\t19\t7\n1\t1\t1\t5\nstop\teos\n";
        let mut ordinary = Ordinary {
            prefix_sha256: prompt.digest(),
            prefix_tokens: 2,
            trace: Trace::parse(raw, 2).unwrap(),
        };
        assert!(agrees(raw, &ordinary, &prompt).unwrap());
        ordinary.trace.winner_counts[1] = 6;
        assert!(!agrees(raw, &ordinary, &prompt).unwrap());
        ordinary.trace.winner_counts[1] = 5;
        ordinary.prefix_sha256.clear();
        assert!(!agrees(raw, &ordinary, &prompt).unwrap());
        assert!(Trace::parse(b"0\t4\t19\t7\nstop\tmiss\n", 2).is_err());
        assert!(Trace::parse(b"0\t2\t1\t7\nstop\tcap\n", 2).is_err());
    }
}
