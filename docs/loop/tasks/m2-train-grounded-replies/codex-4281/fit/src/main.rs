//! TRAIN packet staging, native D11 packaging, and scope-only reader replay.
#![forbid(unsafe_code)]

mod pack;
mod registration;
mod replay;
mod stage;

use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{BufWriter, Read, Write},
    path::{Path, PathBuf},
};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{instruction::learned::Point, Turn},
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const FULL: usize = 8;
const SEED: u64 = 4281;
const TEACHER_SHA256: &str = "92d9fda9fed2c4ffefd707b84afa471c13426f96f42ae46a6b42fcfa7f46525d";
const CODEC_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PARENT_SHA256: &str = "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302";
const BASELINE_SHA256: &str = "af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934";

struct Source {
    model: IntegerDiscreteModel,
    codec: ByteBpeTokenizer,
    roots: Vec<u32>,
    eos: u32,
    period: u32,
    other_sentence_ends: [u32; 2],
}

impl Source {
    fn read(bytes: &[u8], codec: &Path) -> Result<Self> {
        let model = IntegerDiscreteModel::from_bytes(bytes)?;
        let codec_bytes = checked_read(codec, CODEC_SHA256)?;
        if model.tokenizer_sha256() != Some(CODEC_SHA256) {
            return Err("D11 does not bind the signed tokenizer".into());
        }
        let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes)
            .ok_or("invalid signed BPE codec")?;
        let punctuation = |text| match codec.encode(text).as_slice() {
            [id] => Ok(*id),
            _ => Err("punctuation does not have an exact single token"),
        };
        let period = punctuation(".")?;
        let other_sentence_ends = [punctuation("?")?, punctuation("!")?];
        let roots = model.packed_codebook_roots();
        let eos = DialogueProtocol::literal_roles_v2(&codec)?.eos_id;
        Ok(Self {
            model,
            codec,
            roots,
            eos,
            period,
            other_sentence_ends,
        })
    }

    fn turn<'a>(&self, prompt: &'a [u32], start: usize, end: usize) -> Turn<'a> {
        Turn {
            prompt,
            user_content: start..end,
            period: self.period,
            other_sentence_ends: self.other_sentence_ends,
            eos: self.eos,
        }
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn checked_read(path: &Path, digest: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != digest {
        return Err(format!("unexpected SHA-256 for {}", path.display()).into());
    }
    Ok(bytes)
}

fn write_word(out: &mut impl Write, value: u32) -> Result<()> {
    out.write_all(&value.to_le_bytes())?;
    Ok(())
}

fn read_word(input: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn write_point(output: &mut impl Write, point: &Point) -> Result<()> {
    for coordinate in point.iter().flatten() {
        output.write_all(&coordinate.to_le_bytes())?;
    }
    Ok(())
}

fn new_output(path: &Path) -> Result<BufWriter<fs::File>> {
    Ok(BufWriter::new(fs::File::create_new(path)?))
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = fs::File::create_new(path)?;
    file.write_all(bytes)?;
    Ok(())
}

// Retain incomplete work at its own path and expose the requested path only on success.
fn publish(output: &Path, work: impl FnOnce(&Path) -> Result<()>) -> Result<()> {
    if output.symlink_metadata().is_ok() {
        return Err(format!("output already exists: {}", output.display()).into());
    }
    let name = output.file_name().ok_or("output has no file name")?;
    let mut partial = name.to_os_string();
    partial.push(format!(".partial.{}", std::process::id()));
    let partial: PathBuf = output.with_file_name(partial);
    fs::create_dir(&partial)?;
    work(&partial)?;
    if output.symlink_metadata().is_ok() {
        return Err(format!("concurrent output exists: {}", output.display()).into());
    }
    fs::rename(partial, output)?;
    Ok(())
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args.next().ok_or("stage, pack or replay required")?;
    let all = args.collect::<Vec<_>>();
    match command.as_str() {
        "stage" => stage::run(&all),
        "pack" => pack::run(&all),
        "replay" => replay::run(&all),
        _ => Err("stage, pack or replay required".into()),
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("scope-margin-fixture: {error}");
        std::process::exit(1);
    }
}
