//! Source-only TRAIN fixture for the unchanged scope-margin device packet.
#![forbid(unsafe_code)]

mod stage;
mod wording;

use sha2::{Digest, Sha256};
use std::{env, fs, io::Write, path::Path};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel, role_action::instruction::learned::Point,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const ARTIFACT_SHA256: &str = "06a7d1f197870a193699b75dd58ce6269455da3047da87f032de1d45600ccfa2";
const CODEC_SHA256: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const BASELINE_SHA256: &str = "af4dca2e0a5b75dd3401264165df13fdb4d9b82ddc18fc625b68804e997a4934";

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn check(condition: bool, message: &str) -> Result<()> {
    if condition {
        return Ok(());
    }
    Err(message.to_owned().into())
}

fn checked_read(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != expected {
        return Err(format!("unexpected SHA-256 for {}", path.display()).into());
    }
    Ok(bytes)
}

fn write_word(out: &mut Vec<u8>, word: usize) -> Result<()> {
    out.extend_from_slice(&u32::try_from(word)?.to_le_bytes());
    Ok(())
}

fn write_point(out: &mut Vec<u8>, point: &Point) {
    for coordinate in point.iter().flatten() {
        out.extend_from_slice(&coordinate.to_le_bytes());
    }
}

fn write_jsonl(out: &mut Vec<u8>, row: &impl serde::Serialize) -> Result<()> {
    serde_json::to_writer(&mut *out, row)?;
    out.push(b'\n');
    Ok(())
}

fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

fn stage_inputs(artifact: &Path, codec: &Path, baseline: &Path, output: &Path) -> Result<()> {
    if output.symlink_metadata().is_ok() {
        return Err(format!("output already exists: {}", output.display()).into());
    }
    let name = output
        .file_name()
        .ok_or("output directory must have a file name")?;
    let mut pending = name.to_os_string();
    pending.push(format!(".partial.{}", std::process::id()));
    let pending = output.with_file_name(pending);
    fs::create_dir(&pending)?;

    let pairs = wording::generate()?;
    let mut teacher = Vec::new();
    for pair in &pairs {
        for row in &pair.sides {
            write_jsonl(&mut teacher, row)?;
        }
    }
    write_new(&pending.join("teacher.jsonl"), &teacher)?;

    let artifact_bytes = checked_read(artifact, ARTIFACT_SHA256)?;
    let model = IntegerDiscreteModel::from_bytes(&artifact_bytes)?;
    check(
        model.tokenizer_sha256() == Some(CODEC_SHA256),
        "artifact does not bind the TRAIN tokenizer",
    )?;
    let codec_bytes = checked_read(codec, CODEC_SHA256)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes).ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let baseline_words = checked_read(baseline, BASELINE_SHA256)?;
    let source = stage::Source::new(&model, &tokenizer, protocol)?;

    let output_data = stage::derive(&source, &pairs)?;
    write_new(&pending.join("annotations.jsonl"), &output_data.annotations)?;
    let mut receipt = output_data.census;
    receipt["artifact_sha256"] = ARTIFACT_SHA256.into();
    receipt["codec_sha256"] = CODEC_SHA256.into();
    receipt["baseline_sha256"] = BASELINE_SHA256.into();
    receipt["teacher_sha256"] = sha(&teacher).into();
    receipt["annotations_sha256"] = sha(&output_data.annotations).into();
    let mut receipt = serde_json::to_vec_pretty(&receipt)?;
    receipt.push(b'\n');
    write_new(&pending.join("stage.json"), &receipt)?;
    if !output_data.complete {
        return Err(format!(
            "TRAIN source or packet checks failed, full row inventory retained at {}",
            pending.display()
        )
        .into());
    }

    write_new(&pending.join("scope-pairs.bin"), &output_data.packet)?;
    write_new(&pending.join("baseline.words"), &baseline_words)?;
    let manifest = [
        ("annotations.jsonl", &output_data.annotations),
        ("baseline.words", &baseline_words),
        ("scope-pairs.bin", &output_data.packet),
        ("stage.json", &receipt),
        ("teacher.jsonl", &teacher),
    ]
    .map(|(name, contents)| format!("{}  {name}\n", sha(contents)))
    .concat();
    write_new(&pending.join("SHA256SUMS"), manifest.as_bytes())?;
    // The destination can only be replaced by this rename if it is empty.
    // Every successful publisher creates files before renaming into place.
    if output.symlink_metadata().is_ok() {
        return Err(format!("concurrent output exists: {}", output.display()).into());
    }
    fs::rename(&pending, output)?;
    Ok(())
}

fn run() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [mode, artifact, codec, baseline, output] = args.as_slice() else {
        return Err(
            "usage: governing-source-train stage POOLED_D11 TOKENIZER BASELINE_WORDS NEW_DIR"
                .into(),
        );
    };
    check(mode == "stage", "unknown TRAIN command")?;
    stage_inputs(
        Path::new(artifact),
        Path::new(codec),
        Path::new(baseline),
        Path::new(output),
    )
}

fn main() {
    if let Err(error) = run() {
        eprintln!("governing-source-train: {error}");
        std::process::exit(1);
    }
}
