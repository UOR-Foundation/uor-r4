mod device;
mod pack;
mod tape;

use sha2::{Digest, Sha256};
use std::{
    env,
    error::Error,
    fs::File,
    io::{self, BufReader, BufWriter, Read, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn require(condition: bool, why: &str) -> Result<()> {
    if !condition {
        return Err(io::Error::new(io::ErrorKind::InvalidData, why).into());
    }
    Ok(())
}

fn sha(path: &Path) -> Result<String> {
    let mut reader = BufReader::with_capacity(1024 * 1024, File::open(path)?);
    let mut hash = Sha256::new();
    io::copy(&mut reader, &mut hash)?;
    Ok(format!("{:x}", hash.finalize()))
}

fn authentic(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?.read_to_end(&mut bytes)?;
    require(
        format!("{:x}", Sha256::digest(&bytes)) == expected,
        &format!("SHA-256 mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn new_writer(path: &Path) -> Result<BufWriter<File>> {
    Ok(BufWriter::with_capacity(
        1024 * 1024,
        File::create_new(path)?,
    ))
}

fn write_json(path: &Path, record: &impl serde::Serialize) -> Result<()> {
    let mut output = new_writer(path)?;
    serde_json::to_writer_pretty(&mut output, record)?;
    output.flush()?;
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["prepare", previous, present, out] => {
            tape::prepare(Path::new(previous), Path::new(present), Path::new(out))
        }
        ["scale", arm, receipt, cells, out] => {
            pack::scale(arm, Path::new(receipt), Path::new(cells), Path::new(out))
        }
        ["check-merge", base, shards, combined, out] => {
            pack::check_merge(Path::new(base), Path::new(shards), Path::new(combined), Path::new(out))
        }
        ["pack", merge_receipt, merged, stock_table, tokenizer, release_manifest, out] => pack::deploy(
            Path::new(merge_receipt),
            Path::new(merged),
            Path::new(stock_table),
            Path::new(tokenizer),
            Path::new(release_manifest),
            Path::new(out),
        ),
        ["verify", merge_receipt, merged, release_manifest, deployed] => pack::verify(
            Path::new(merge_receipt),
            Path::new(merged),
            Path::new(release_manifest),
            Path::new(deployed),
        ),
        ["finite", out] => pack::finite(Path::new(out)),
        ["finite-update", out] => pack::finite_update(Path::new(out)),
        ["verify-finite-pack", merged, table] => {
            pack::verify_finite_pack(Path::new(merged), Path::new(table))
        }
        ["verify-finite-double", single, combined] => {
            pack::verify_finite_double(Path::new(single), Path::new(combined))
        }
        ["verify-finite-update", base, delta, combined] => {
            pack::verify_finite_update(Path::new(base), Path::new(delta), Path::new(combined))
        }
        ["capture-device", replay, replay_pin, projection, arm, table, table_pin, out] => {
            device::capture(Path::new(replay), replay_pin, Path::new(projection), arm, Path::new(table), table_pin, Path::new(out))
        }
        ["compare-device", projection, devices, fit, ordinary, out] => {
            device::compare(Path::new(projection), Path::new(devices), Path::new(fit), Path::new(ordinary), Path::new(out))
        }
        ["check-projection", projection] => device::check_projection(Path::new(projection)),
        _ => Err("expected prepare 4408_TRAIN 4411_TRAIN OUT | scale crossed|aligned|exchanged TAPE_RECEIPT STOCK_CELLS OUT | check-merge BASE DELTA_LIST MERGED NEW_RECEIPT | pack MERGE_RECEIPT MERGED STOCK_TABLE TOKENIZER RELEASE_MANIFEST NEW_DEPLOY | verify MERGE_RECEIPT MERGED RELEASE_MANIFEST DEPLOY | finite NEW_FIXTURES | verify-finite-pack GLOBAL_CELLS PACKED_TABLE | verify-finite-double SINGLE_CELLS DOUBLE_CELLS".into()),
    }
}
