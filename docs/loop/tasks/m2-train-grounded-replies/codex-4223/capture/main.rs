#![recursion_limit = "256"]

use serde_json::{json, Value};
use std::{env, fs, io::Write, path::Path, process::Command, thread};
use uor_r4_tokenizer::dialogue::DialogueProtocol;
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const TOKENIZER: &str = "/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json";
const CLIENT: &str = "/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/integrated-client-v1/integrated-features-target/release/uor-chat";
const ARTIFACT: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11";
const JOB_ASSERTION: &str = "My current job is";
const EOS: u32 = 1;
const PERIOD: u32 = 16;
const CAP: usize = 48;
const POSITIVES: usize = 200;
const NEGATIVES: usize = 24;

mod panel;
mod verify;

fn codec() -> Result<ByteBpeTokenizer> {
    ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(TOKENIZER)?)
        .ok_or_else(|| "invalid tokenizer".into())
}

fn write_json(root: &Path, name: &str, value: &Value) -> Result<()> {
    let mut file = fs::File::create_new(root.join(name))?;
    serde_json::to_writer(&mut file, value)?;
    file.write_all(b"\n")?;
    Ok(())
}

fn read_json(root: &Path, name: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(root.join(name))?)?)
}

fn field<'a>(row: &'a Value, name: &str) -> Result<&'a str> {
    row[name]
        .as_str()
        .ok_or_else(|| format!("missing text field {name}").into())
}

fn ids(value: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn rows(value: &Value) -> Result<&[Value]> {
    value
        .as_array()
        .map(Vec::as_slice)
        .ok_or_else(|| "invalid row array".into())
}

fn script(row: &Value) -> Value {
    json!({"schema":"uor-r4.chat-script/1","turns":[{"user":row["turns"][0]},{"user":row["turns"][1]}]})
}

fn reply(
    codec: &ByteBpeTokenizer,
    head: &str,
    value: &str,
    marker: &[u32],
) -> Result<(String, Vec<u32>)> {
    let text = format!("{head} {value}.");
    let ids = codec.encode(&text);
    if !ids.starts_with(marker) || ids.last() != Some(&PERIOD) || codec.decode(&ids) != text {
        return Err(format!("invalid reference sentence {text:?}").into());
    }
    Ok((text, ids))
}

fn reference(codec: &ByteBpeTokenizer, row: &Value) -> Result<Value> {
    let (job_text, job) = reply(
        codec,
        " Your job is",
        field(row, "job_value")?,
        &[2997, 1541, 435],
    )?;
    let mut result = json!({"id":row["id"],"job":job,"gold":null,"prefix":null,"home":null,
        "terminal_action":row["terminal_action"],"owed":row["owed"],"role_order":row["role_order"]});
    if let Some(value) = row["home_value"].as_str() {
        let (home_text, home) = reply(codec, " You live in", value, &[617, 2097, 315])?;
        if job.get(3) != home.get(3) || job.get(4..job.len() - 1) == home.get(4..home.len() - 1) {
            return Err(format!(
                "job/home values lack same first token with divergent tails: {}",
                row["id"]
            )
            .into());
        }
        let prefix = [&job[..], &home[..]].concat();
        let prefix_text = format!("{job_text}{home_text}");
        let mut gold = prefix.clone();
        let mut answer = prefix_text.clone();
        if row["owed"] == true {
            gold.extend(&job);
            answer.push_str(&job_text);
        }
        if row["terminal_action"] == "home" {
            gold.extend(&home);
            answer.push_str(&home_text);
        }
        if codec.encode(&prefix_text) != prefix
            || codec.encode(&answer) != gold
            || gold.len() + 1 > CAP
        {
            return Err(format!("reference tokenization differs for {}", row["id"]).into());
        }
        gold.push(EOS);
        result["gold"] = json!(gold);
        result["prefix"] = json!(prefix);
        result["home"] = json!(home);
    }
    Ok(result)
}

fn prepare(root: &Path) -> Result<()> {
    let codec = codec()?;
    let design = panel::panel()?;
    let positives = design
        .iter()
        .filter(|r| r["conditions"]["positive"] == true)
        .count();
    if positives != POSITIVES
        || design.len() != POSITIVES + NEGATIVES
        || design.windows(2).any(|p| p[0]["id"] == p[1]["id"])
    {
        return Err("invalid panel design census".into());
    }
    let reference = design
        .iter()
        .map(|row| reference(&codec, row))
        .collect::<Result<Vec<_>>>()?;
    verify::preflight(&codec, &design, &reference)?;
    fs::create_dir(root.join("scripts"))?;
    for row in &design {
        write_json(
            root,
            &format!("scripts/{}.json", field(row, "id")?),
            &script(row),
        )?;
    }
    write_json(root, "manifest.json", &json!(design))?;
    write_json(root, "reference-final.json", &json!(reference))?;
    Ok(())
}

fn capture(root: &Path) -> Result<()> {
    fs::create_dir(root.join("transcripts"))?;
    fs::create_dir(root.join("stderr"))?;
    let manifest = read_json(root, "manifest.json")?;
    let panel = rows(&manifest)?;
    thread::scope(|scope| {
        let workers: Vec<_> = panel
            .chunks(panel.len().div_ceil(8))
            .map(|chunk| {
                scope.spawn(move || -> Result<()> {
                    for row in chunk {
                        let id = field(row, "id")?;
                        let out = Command::new(CLIENT)
                            .args([
                                "--discrete",
                                ARTIFACT,
                                "--tokenizer",
                                TOKENIZER,
                                "--protocol",
                                "2",
                                "--max-tokens",
                                "48",
                                "--script",
                            ])
                            .arg(root.join(format!("scripts/{id}.json")))
                            .output()?;
                        fs::write(root.join(format!("transcripts/{id}.json")), out.stdout)?;
                        fs::write(root.join(format!("stderr/{id}.txt")), out.stderr)?;
                        eprintln!("{id} {}", out.status);
                    }
                    Ok(())
                })
            })
            .collect();
        for worker in workers {
            worker.join().map_err(|_| "capture worker panicked")??;
        }
        Ok(())
    })
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let [_, root, mode] = args.as_slice() else {
        return Err("usage: release-successor-ordinary-capture ROOT prepare|capture|verify".into());
    };
    let root = Path::new(root);
    match mode.as_str() {
        "prepare" => prepare(root),
        "capture" => capture(root),
        "verify" => verify::verify(root),
        _ => Err("unknown mode".into()),
    }
}
