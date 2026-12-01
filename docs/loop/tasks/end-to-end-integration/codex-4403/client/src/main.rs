#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    error::Error,
    ffi::OsString,
    fs::{self, OpenOptions},
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    process::{self, Command},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Prompt {
    id: usize,
    messages: Vec<Turn>,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Serialize)]
struct Capture<'a> {
    id: usize,
    arm: &'a str,
    response_bytes: Vec<u8>,
    trace: serde_json::Value,
}

fn collect(args: &[OsString]) -> Result<()> {
    let [chat, manifest, manifest_sha, checkpoint, tokenizer, input, cap, arm, output, reader_args @ ..] =
        args
    else {
        return Err("usage: collect-v4-source CHAT MANIFEST MANIFEST_SHA256 CHECKPOINT TOKENIZER PROMPTS_JSONL MAX_TOKENS ARM OUTPUT_JSONL [READER READER_SHA256]".into());
    };
    let arm = arm.to_str().ok_or("invalid capture arm")?;
    let eos = matches!(arm, "matched_eos" | "exchanged_eos");
    let reader = match (arm, reader_args) {
        ("stock", []) => None,
        ("matched" | "matched_eos" | "exchanged" | "exchanged_eos", [path, pin]) => {
            Some((path, pin))
        }
        _ => return Err("capture arm and reader arguments disagree".into()),
    };
    if Path::new(output).exists() {
        return Err("capture output already exists".into());
    }
    let mut ids = HashSet::new();
    let mut prompts = Vec::new();
    for line in BufReader::new(fs::File::open(input)?).lines() {
        let prompt: Prompt = serde_json::from_str(&line?)?;
        if !ids.insert(prompt.id) {
            return Err(format!("duplicate prompt ID {}", prompt.id).into());
        }
        prompts.push(prompt);
    }
    if prompts.is_empty() {
        return Err("empty prompt packet".into());
    }
    let base = Path::new(output).parent().unwrap_or_else(|| Path::new("."));
    let directory = base.join(format!(".v4-source-capture-{}", process::id()));
    fs::create_dir(&directory)?;
    let scratch = Scratch(directory);
    let messages_path = scratch.0.join("messages.json");
    let trace_path = scratch.0.join("trace.json");
    let mut captures = Vec::with_capacity(prompts.len());
    for prompt in prompts {
        fs::write(&messages_path, serde_json::to_vec(&prompt.messages)?)?;
        let mut command = Command::new(chat);
        command
            .arg("--butterfly-v4")
            .args([manifest, manifest_sha, checkpoint, tokenizer])
            .arg(&messages_path)
            .arg(cap)
            .arg("--trace")
            .arg(&trace_path);
        if let Some((path, pin)) = reader {
            command.arg("--learned-source").args([path, pin]);
        }
        if eos {
            command.arg("--learned-source-eos");
        }
        let result = command.output()?;
        let stderr = std::str::from_utf8(&result.stderr)?;
        let stop = match (result.status.code(), stderr) {
            (Some(0), "stop=eos\n") => "eos",
            (Some(0), "stop=cap\n") => "cap",
            (Some(1), "stop=invalid_bos\n") => "invalid_bos",
            _ => {
                return Err(
                    format!("ordinary client failed at prompt {}: {stderr}", prompt.id).into(),
                )
            }
        };
        let trace: serde_json::Value = serde_json::from_slice(&fs::read(&trace_path)?)?;
        if trace["stop"] != stop || trace["learned_source"].is_object() != reader.is_some() {
            return Err(format!(
                "ordinary trace disagrees with arm or stop for ID {}",
                prompt.id
            )
            .into());
        }
        if let Some((_, pin)) = reader {
            if trace["learned_source"]["artifact_sha256"].as_str() != pin.to_str() {
                return Err(
                    format!("ordinary trace reader hash disagrees for ID {}", prompt.id).into(),
                );
            }
        }
        captures.push(Capture {
            id: prompt.id,
            arm,
            response_bytes: result.stdout,
            trace,
        });
        fs::remove_file(&trace_path)?;
    }
    let mut writer = BufWriter::new(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(output)?,
    );
    for capture in captures {
        serde_json::to_writer(&mut writer, &capture)?;
        writeln!(writer)?;
    }
    writer.flush()?;
    Ok(())
}

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_file(self.0.join("messages.json"));
        let _ = fs::remove_file(self.0.join("trace.json"));
        let _ = fs::remove_dir(&self.0);
    }
}

fn main() -> Result<()> {
    collect(&std::env::args_os().skip(1).collect::<Vec<_>>())
}
