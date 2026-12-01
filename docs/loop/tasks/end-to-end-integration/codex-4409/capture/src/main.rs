//! Read-only observations of the frozen V4 branch at original-ID boundaries.

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, error::Error, fs, io::Write};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model;

mod controls;
mod generate;
#[cfg(feature = "cuda")]
mod gpu;
#[cfg(feature = "portable")]
mod portable;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const DIM: usize = 1024;
const LAYERS: usize = 6;
const HEADS: usize = 8;
const SUB_KEYS: usize = 16;
const VOCAB: usize = 4096;
const TAIL_VECTORS: usize = 7;
const STOCK_CUBIN: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const SOURCE: &str = "814b5012eee76def3496ff8a497fef5aa4d53c0e";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    source: String,
    driver_sha256: String,
    gpu_uuid: String,
    requests_sha256: String,
    checkpoint_sha256: String,
    stock_sha256: String,
    observer_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Route {
    slots: [i32; 4],
    raw_q15: [i32; 4],
    weights_q15: [i32; 4],
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Tail {
    query: Vec<i32>,
    rotor: Vec<i32>,
    ffn: Vec<i32>,
    read: Vec<i32>,
    before_norm: Vec<i32>,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
}

#[derive(Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: usize,
    prefix_u16le_sha256: String,
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    routes: Vec<Vec<Route>>,
    tail: Tail,
}

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn pinned_bytes(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        format!("{:x}", Sha256::digest(&bytes)) == expected,
        &format!("input SHA-256 mismatch for {path}"),
    )?;
    Ok(bytes)
}

fn hash_words<const N: usize>(words: impl IntoIterator<Item = [u8; N]>) -> String {
    let mut hash = Sha256::new();
    for word in words {
        hash.update(word);
    }
    format!("{:x}", hash.finalize())
}

fn new_file(path: &str) -> Result<fs::File> {
    Ok(fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(path)?)
}

fn read_jsonl<T: serde::de::DeserializeOwned>(input: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(input)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn requests(path: &str, pin: &str) -> Result<Vec<Request>> {
    let rows: Vec<Request> = read_jsonl(&pinned_bytes(path, pin)?)?;
    let mut seen = BTreeSet::new();
    require(!rows.is_empty(), "empty requests")?;
    for row in &rows {
        require(seen.insert(row.id), "duplicate request ID")?;
        require(
            row.prefix.first() == Some(&0)
                && row.prefix.len() <= VOCAB
                && row.prefix[1..]
                    .iter()
                    .all(|&id| (1..VOCAB).contains(&usize::from(id))),
            "invalid original-ID prefix",
        )?;
    }
    Ok(rows)
}

fn model(path: &str, pin: &str) -> Result<(ButterflyV4Model, Vec<u8>)> {
    let bytes = pinned_bytes(path, pin)?;
    let model = ButterflyV4Model::from_bytes(&bytes)?;
    let cfg = model.cfg;
    require(
        (
            cfg.dim,
            cfg.layers,
            cfg.vocab,
            cfg.reglu_branches,
            cfg.pkm_heads,
            cfg.pkm_sub_keys,
        ) == (DIM, LAYERS, VOCAB, 4, HEADS, SUB_KEYS)
            && bytes[37] == 1
            && model.to_bytes() == bytes,
        "expected losslessly reloadable band-1 V4 geometry",
    )?;
    Ok((model, bytes))
}

fn row(
    request: &Request,
    winner: u16,
    carry: &[i32],
    shift: &[i32],
    routes: &[i32],
    tail: &[i32],
) -> Result<Row> {
    require(
        (1..VOCAB).contains(&usize::from(winner))
            && routes.len() == LAYERS * HEADS * 12
            && tail.len() == DIM * TAIL_VECTORS
            && tail.iter().all(|&word| word != i32::MIN),
        "missing or invalid observation",
    )?;
    let mut layers = Vec::new();
    for layer in routes.chunks_exact(HEADS * 12) {
        let mut heads = Vec::new();
        for head in layer.chunks_exact(12) {
            let [ab, ad, cb, cd]: [i32; 4] = head[..4].try_into()?;
            let n = SUB_KEYS as i32;
            let slots = [ab, ad, cb, cd];
            require(
                slots.iter().all(|slot| (0..n * n).contains(slot))
                    && ab / n == ad / n
                    && cb / n == cd / n
                    && ab % n == cb % n
                    && ad % n == cd % n
                    && ab / n != cb / n
                    && ab % n != ad % n,
                "missing or invalid ordered product-key rectangle",
            )?;
            let raw_q15: [i32; 4] = head[4..8].try_into()?;
            require(
                raw_q15.iter().all(|&word| word != i32::MIN),
                "missing raw product-key scores",
            )?;
            let weights_q15: [i32; 4] = head[8..12].try_into()?;
            let positive = raw_q15.map(|word| i64::from(word.max(0)) + 1);
            let denom: i64 = positive.iter().sum();
            require(
                weights_q15 == positive.map(|word| (word * 32768 / denom) as i32),
                "recorded Q15 read weights disagree with recorded route scores",
            )?;
            heads.push(Route {
                slots,
                raw_q15,
                weights_q15,
            });
        }
        layers.push(heads);
    }
    let get = |index| tail[index * DIM..(index + 1) * DIM].to_vec();
    Ok(Row {
        id: request.id,
        prefix_u16le_sha256: hash_words(request.prefix.iter().map(|id| id.to_le_bytes())),
        winner,
        carry_i32le_sha256: hash_words(carry.iter().map(|word| word.to_le_bytes())),
        shift_hist_i32le_sha256: hash_words(shift.iter().map(|word| word.to_le_bytes())),
        routes: layers,
        tail: Tail {
            query: get(0),
            rotor: get(1),
            ffn: get(2),
            read: get(3),
            before_norm: get(4),
            h_coarse: get(5),
            h_fine: get(6),
        },
    })
}

fn write_rows(output: &str, rows: &[Row]) -> Result<()> {
    let mut file = std::io::BufWriter::new(new_file(output)?);
    for row in rows {
        serde_json::to_writer(&mut file, row)?;
        writeln!(file)?;
    }
    file.flush()?;
    file.get_ref().sync_all()?;
    Ok(())
}

fn release(
    args: &[String],
) -> Result<(
    Release,
    ButterflyV4Model,
    Vec<u8>,
    Vec<Request>,
    Vec<u8>,
    Vec<u8>,
)> {
    let [go, go_pin, request_path, checkpoint, stock, observer] = args else {
        return Err("expected GO GO_SHA REQUESTS CHECKPOINT STOCK_CUBIN OBSERVER_CUBIN".into());
    };
    let go: Release = serde_json::from_slice(&pinned_bytes(go, go_pin)?)?;
    require(
        go.schema == "uor-r4.4409-tail-pkm-capture/1"
            && go.source == SOURCE
            && go.stock_sha256 == STOCK_CUBIN,
        "unexpected capture release",
    )?;
    let executable = std::env::current_exe()?;
    pinned_bytes(
        executable.to_str().ok_or("non-UTF8 executable path")?,
        &go.driver_sha256,
    )?;
    let (model, packed) = model(checkpoint, &go.checkpoint_sha256)?;
    let rows = requests(request_path, &go.requests_sha256)?;
    let stock = pinned_bytes(stock, &go.stock_sha256)?;
    let observer = pinned_bytes(observer, &go.observer_sha256)?;
    require(stock != observer, "observer cubin aliases stock")?;
    Ok((go, model, packed, rows, stock, observer))
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, stock, output] if cmd == "generate" => generate::generate(stock, output),
        [cmd, checkpoint, pin, output] if cmd == "reencode" => {
            let (model, _) = model(checkpoint, pin)?;
            let mut file = new_file(output)?;
            file.write_all(&model.to_bytes())?;
            file.sync_all()?;
            Ok(())
        }
        [cmd, frozen, frozen_pin, active, active_pin, reopened, reopened_pin, inactive, inactive_pin]
            if cmd == "controls" =>
        {
            controls::check(
                (frozen, frozen_pin),
                (active, active_pin),
                (reopened, reopened_pin),
                (inactive, inactive_pin),
            )
        }
        [cmd, inputs @ ..] if cmd == "preflight" => {
            let (go, _, _, rows, _, _) = release(inputs)?;
            println!("preflight PASS rows={} checkpoint={} device={}", rows.len(), go.checkpoint_sha256, go.gpu_uuid);
            Ok(())
        }
        #[cfg(feature = "cuda")]
        [cmd, inputs @ .., output] if cmd == "capture" => {
            require(!std::path::Path::new(output).exists(), "output already exists")?;
            let (go, model, packed, rows, stock, observer) = release(inputs)?;
            write_rows(output, &gpu::capture(&model, &packed, &rows, &stock, &observer, &go.gpu_uuid)?)
        }
        #[cfg(feature = "portable")]
        [cmd, checkpoint, pin, input, input_pin, device, device_pin] if cmd == "parity" => {
            portable::parity(checkpoint, pin, input, input_pin, device, device_pin)
        }
        _ => Err("usage: v4-tail-pkm-capture generate STOCK_CU NEW_CU | preflight GO GO_SHA REQUESTS CHECKPOINT STOCK_CUBIN OBSERVER_CUBIN | capture GO GO_SHA REQUESTS CHECKPOINT STOCK_CUBIN OBSERVER_CUBIN NEW_JSONL [cuda] | parity CHECKPOINT CHECKPOINT_SHA REQUESTS REQUESTS_SHA DEVICE DEVICE_SHA [portable] | reencode CHECKPOINT CHECKPOINT_SHA NEW_CHECKPOINT | controls FROZEN FROZEN_SHA ACTIVE ACTIVE_SHA REOPENED REOPENED_SHA INACTIVE INACTIVE_SHA".into()),
    }
}
