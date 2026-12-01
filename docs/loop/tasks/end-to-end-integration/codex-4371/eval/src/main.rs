use sha2::{Digest, Sha256};
use std::{error::Error, fs, io::Write, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 128;
const EOS: u16 = 1;
const CONTEXT: usize = 2048;
const TRAIN_TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const TRAIN_ROLES: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";
const TRAIN_ROSTER: &str = "a268cd3fed9f327b3f7c1a105a3341b0a08513d1328ab72d5e3ec44d0896bbd7";
const HELD_ROSTER: &str = "200eca22293a617a16d95873ee9cd60bc21614b267089c2fbc471c614de6c929";
const CUBIN: &str = "8f5ab22af0074c38c582b17b1f92b5e5dff906b2bb366dccdadb99df7e23c713";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CLI: &str = "15d5856ebf19200021700f77166a4caa641896c5f54ef0dbec279e0cc70a77e2";
fn require(condition: bool, why: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(why.into().into())
    }
}
fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn pinned(path: impl AsRef<Path>, pin: &str) -> Result<Vec<u8>> {
    let data = fs::read(path.as_ref())?;
    require(
        sha(&data) == pin,
        format!("SHA-256 mismatch for {}", path.as_ref().display()),
    )?;
    Ok(data)
}
fn json_lines<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}
fn private_dir(path: &Path) -> Result<()> {
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(path)?;
    Ok(())
}
#[path = "../../../codex-4363/pairs/src/dialogue.rs"]
#[allow(dead_code)]
mod dialogue;
mod intake;
mod verify;
mod device {
    #![allow(dead_code)]
    include!("../../../codex-4360/runner/src/bin/device.rs");
    include!("physical.rs");
}
fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [mode, tape, roles] if mode == "check-train" => {
            let input = intake::train(tape, roles)?;
            println!(
                "{}",
                serde_json::json!({"split":input.split,"examples":input.examples.len()})
            );
            Ok(())
        }

        [mode, tape, roles, cubin, checkpoint, pin, arm, out] if mode == "gpu" => device::physical(
            intake::train(tape, roles)?,
            cubin,
            checkpoint,
            pin,
            arm,
            out,
        ),
        [mode, tape, roles, cli, tok, checkpoint, pin, gpu, rows_pin, out] if mode == "cold" => {
            verify::cold(
                intake::train(tape, roles)?,
                [cli, tok, checkpoint, pin, gpu, rows_pin, out],
            )
        }
        [mode, split, train, tok, release, release_pin, cubin, checkpoint, pin, arm, out]
            if mode == "held-gpu" =>
        {
            device::physical(
                intake::held(split, train, tok, release, release_pin)?,
                cubin,
                checkpoint,
                pin,
                arm,
                out,
            )
        }
        [mode, split, train, tok, release, release_pin, cli, checkpoint, pin, gpu, rows_pin, out]
            if mode == "held-cold" =>
        {
            verify::cold(
                intake::held(split, train, tok, release, release_pin)?,
                [cli, tok, checkpoint, pin, gpu, rows_pin, out],
            )
        }
        [mode, control, control_pin, treatment, treatment_pin] if mode == "compare" => {
            verify::compare(control, control_pin, treatment, treatment_pin)
        }
        _ => Err("commands: gpu|cold|held-gpu|held-cold|compare (see README.md)".into()),
    }
}

#[cfg(test)]
mod source_coverage;
