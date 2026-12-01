#![forbid(unsafe_code)]

use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io::Write, path::PathBuf};
use uor_r4_integer::{
    p4_source_entry::Head,
    p4_source_writer::{Bundle, Mode, BOUND_BYTES, WRITER_WORDS},
};

const STATE: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const READERS: [(u32, &str, usize); 2] = [
    (
        441600,
        "cc880f5b1a871cb53641621c8c41f4b60c1816f6ae8b744a64901039bd41c32f",
        1906,
    ),
    (
        441601,
        "ea2f3b7cceb81e03b0b36da27f7b4e2f40bf7169049c0c718485335a08a89ac7",
        1896,
    ),
];

fn main() -> Result<(), Box<dyn Error>> {
    let paths: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [reader_root, output] = paths.as_slice() else {
        return Err("expected FROZEN_READER_DIR FRESH_BUNDLE_DIR".into());
    };
    let mut state = [0; 32];
    let mut tokenizer = [0; 32];
    hex::decode_to_slice(STATE, &mut state)?;
    hex::decode_to_slice(TOKENIZER, &mut tokenizer)?;
    let mut bundles = Vec::new();
    for (seed, reader_sha, nonzero) in READERS {
        let raw = fs::read(reader_root.join(format!("aligned-{seed}.uorps")))?;
        if hex::encode(Sha256::digest(&raw)) != reader_sha {
            return Err("frozen aligned reader digest differs".into());
        }
        let reader = Head::decode_bound(&raw, &state, &tokenizer)
            .map_err(|error| format!("invalid aligned reader: {error:?}"))?;
        if reader.words().iter().filter(|&&word| word != 0).count() != nonzero {
            return Err("frozen aligned reader nonzero count differs".into());
        }
        for mode in [Mode::Masked, Mode::Exposed] {
            let bundle = Bundle::new(
                Head::from_words(Box::new(*reader.words())),
                [0; WRITER_WORDS],
                mode,
            );
            let bytes = bundle.encode_bound(&state, &tokenizer);
            let reopened = Bundle::decode_bound(&bytes, &state, &tokenizer)?;
            if bytes.len() != BOUND_BYTES || reopened != bundle {
                return Err("zero-writer bundle did not round-trip".into());
            }
            let name = format!("aligned-{seed}-{}.uorpw", mode.label());
            let row = json!({
                "seed":seed,
                "mode":mode.label(),
                "file":name,
                "bytes":bytes.len(),
                "bundle_sha256":hex::encode(Sha256::digest(&bytes)),
                "reader_sha256":reader_sha,
                "reader_nonzero_words":nonzero,
                "writer_nonzero_words":0,
            });
            bundles.push((name, bytes, row));
        }
    }
    fs::create_dir(output)?;
    for (name, bytes, _) in &bundles {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output.join(name))?;
        file.write_all(bytes)?;
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema":"uor-r4.p4-zero-writer-bundle-receipt/1",
            "source_state_sha256":STATE,
            "tokenizer_sha256":TOKENIZER,
            "model_calls":0,
            "gpu_calls":0,
            "bundles":bundles.into_iter().map(|(_, _, row)| row).collect::<Vec<_>>(),
        }))?
    );
    Ok(())
}
