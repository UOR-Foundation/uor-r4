mod packet;
mod readout;

use packet::{prepare_held, prepare_train};
use readout::{check_fixture, report, write_fixture};
use std::{env, error::Error, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const POOL: u32 = 8;
const DIMENSIONS: usize = 96;
const MAX_POINTS: u32 = 128;
const MAX_TRIPLES: u32 = 1 << 22;

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.to_owned().into())
    }
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["prepare-train", packet, annotations, out] => {
            prepare_train(packet, annotations, Path::new(out))
        }
        ["prepare-held", packet, reference, codec, out] => {
            prepare_held(packet, reference, codec, Path::new(out))
        }
        ["report", prepared, baseline, candidate, report_root] => report(
            Path::new(prepared), baseline, candidate, Path::new(report_root),
        ),
        ["fixture", out] => write_fixture(Path::new(out)),
        ["check-fixture", out] => check_fixture(Path::new(out)),
        _ => Err("usage: prepare-train PACKET ANNOTATIONS OUT | prepare-held QUERIES REFERENCE TOKENIZER OUT | report PREPARED BASELINE COSTS_CANDIDATE OUT | fixture OUT | check-fixture OUT".into()),
    }
}

fn read_json<T: serde::de::DeserializeOwned>(path: impl AsRef<Path>) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn write_json(path: impl AsRef<Path>, value: &impl serde::Serialize) -> Result<()> {
    serde_json::to_writer_pretty(fs::File::create_new(path)?, value)?;
    Ok(())
}
