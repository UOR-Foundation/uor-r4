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
const HOME_ASSERTION: &str = "I currently live in";
const EOS: u32 = 1;
const PERIOD: u32 = 16;
const CAP: usize = 48;
const ROWS: usize = 768;

mod panel;
mod verify;
use panel::panel;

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

fn capture(root: &Path) -> Result<()> {
    fs::create_dir(root.join("transcripts"))?;
    fs::create_dir(root.join("stderr"))?;
    let manifest = read_json(root, "manifest.json")?;
    let rows = manifest.as_array().ok_or("missing manifest rows")?;
    // Each stock process loads the same pinned artifact and runs both turns from its own script.
    thread::scope(|scope| {
        let workers: Vec<_> = rows
            .chunks(rows.len().div_ceil(8))
            .map(|rows| {
                scope.spawn(move || -> Result<()> {
                    for row in rows {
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
        Ok::<_, Box<dyn std::error::Error + Send + Sync>>(())
    })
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

fn reference(codec: &ByteBpeTokenizer, row: &Value) -> Result<Value> {
    let job = format!(" Your job is {}.", field(row, "job_value")?);
    let home = format!(" You live in {}.", field(row, "home_value")?);
    let job_ids = codec.encode(&job);
    let home_ids = codec.encode(&home);
    let mut opening = String::new();
    let mut prefix = Vec::new();
    for role in rows(&row["role_order"])? {
        let (text, ids) = if role == "job" {
            (&job, &job_ids)
        } else {
            (&home, &home_ids)
        };
        opening.push_str(text);
        prefix.extend(ids);
    }
    if codec.encode(&opening) != prefix || prefix.iter().filter(|id| **id == PERIOD).count() != 2 {
        return Err("reference lacks a literal authenticated opening".into());
    }

    let owed = row["owed"].as_bool();
    let mut gold = prefix.clone();
    let mut answer = opening;
    if owed == Some(true) {
        gold.extend(&job_ids);
        answer.push_str(&job);
    }
    if row["terminal_action"] == "home" {
        gold.extend(&home_ids);
        answer.push_str(&home);
    }
    if codec.encode(&answer) != gold
        || codec.decode(&gold) != answer
        || job_ids.first() != Some(&2997)
        || home_ids.first() != Some(&617)
        || job_ids.last() != Some(&PERIOD)
        || home_ids.last() != Some(&PERIOD)
        || job_ids.get(3) != home_ids.get(3)
        || gold.len() + 1 > CAP
    {
        return Err(format!("invalid reference tokenization: {}", row["id"]).into());
    }
    gold.push(EOS);
    Ok(json!({
        "id":row["id"],"gold":owed.map(|_| gold),"prefix":prefix,"job":job_ids,"home":home_ids,
        "terminal_action":row["terminal_action"],"owed":owed,"role_order":row["role_order"],
    }))
}

fn prepare(root: &Path) -> Result<()> {
    let tokenizer = codec()?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let design = panel();
    if design.len() != ROWS || design.windows(2).any(|pair| pair[0]["id"] == pair[1]["id"]) {
        return Err("invalid panel design census".into());
    }

    let mut refs = Vec::new();
    let mut conditions = Vec::new();
    for row in &design {
        refs.push(reference(&tokenizer, row)?);
        let user = row["turns"][1].as_str().ok_or("second user turn")?;
        let tail = encoder.encode_user_prefix(user, true);
        if tail.emitted_turns != 1 {
            return Err("missing current-user framing in design".into());
        }
        conditions.push(verify::condition(&tokenizer, &tail.tokens, user, 0, row)?);
    }

    fs::create_dir(root.join("scripts"))?;
    for row in &design {
        write_json(
            root,
            &format!("scripts/{}.json", field(row, "id")?),
            &script(row),
        )?;
    }
    write_json(root, "manifest.json", &json!(design))?;
    write_json(root, "reference-final.json", &json!(refs))?;
    write_json(root, "relative-conditions.json", &json!(conditions))?;
    Ok(())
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
