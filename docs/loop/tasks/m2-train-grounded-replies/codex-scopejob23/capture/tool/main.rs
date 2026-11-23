#![recursion_limit = "256"]

use serde_json::{json, Value};
use std::{env, fs, io::Write, path::Path, process::Command, thread};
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
const ROWS: usize = 1024;

mod wordings;
use wordings::panel;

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

fn id_list(value: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn reference(tokenizer: &ByteBpeTokenizer, row: &Value) -> Result<Value> {
    let job = format!(" Your job is {}.", field(row, "job_value")?);
    let home = format!(" You live in {}.", field(row, "home_value")?);
    let roles = row["roles"].as_array().ok_or("missing references roles")?;
    let bytes: Vec<_> = roles
        .iter()
        .map(|role| {
            if role == "job" {
                job.as_str()
            } else {
                home.as_str()
            }
        })
        .collect();
    let answer = bytes.concat();
    let sentences: Vec<_> = bytes.iter().map(|text| tokenizer.encode(text)).collect();
    let mut gold = tokenizer.encode(&answer);
    if gold != sentences.concat()
        || tokenizer.decode(&gold) != answer
        || sentences.iter().any(|ids| ids.last() != Some(&PERIOD))
        || tokenizer.encode(&job).first() != Some(&2997)
        || tokenizer.encode(&home).first() != Some(&617)
        || gold.len() + 1 > CAP
    {
        eprintln!(
            "segments={sentences:?} gold={gold:?} decoded={:?} answer={answer:?}",
            tokenizer.decode(&gold)
        );
        return Err(format!("invalid gold tokenization or cap: {}", row["id"]).into());
    }
    let owed = row["owed"].as_bool().ok_or("missing repeat decision")?;
    let prefix = sentences[..2 + usize::from(owed)].concat();
    gold.push(EOS);
    Ok(json!({
        "id":row["id"],"pair":row["pair"],"ending":row["ending"],"wording":row["wording"],
        "intent":row["intent"],"job":tokenizer.encode(&job),"home":tokenizer.encode(&home),
        "gold":gold,"prefix":prefix,"sentences":sentences,"order":row["order"],
        "order_pair":row["order_pair"],"wording_group":row["wording_group"],"mention_first":row["mention_first"],"repeat_pair":row["repeat_pair"],"terminal_pair":row["terminal_pair"],"cube":row["cube"],
        "fourth_role":row["fourth_role"],"question":row["question"],"roles":row["roles"],
        "owed":owed,"terminal_action":row["terminal_action"],"repeat_wording":row["repeat_wording"],
        "variant":row["variant"],"variant_pair":row["variant_pair"],
        "assignment":row["assignment"],"value_pair":row["value_pair"],
        "opening_wording":row["opening_wording"],"terminal_wording":row["terminal_wording"],
        "stratum":row["stratum"],"opening_control":row["opening_control"],"mention_order":row["mention_order"],
        "requested_first_role":row["requested_first_role"],"first_mention_role":row["first_mention_role"],
        "historical_exact_opening":row["historical_exact_opening"],
        "factor_block":row["factor_block"],"scope_wording":row["scope_wording"],"job_wording":row["job_wording"],
        "scope_pair":row["scope_pair"],"job_pair":row["job_pair"],"location_pair":row["location_pair"],"location":row["location"],
        "scope_text":row["scope_text"],"repeat_source":row["repeat_source"],"operator_text":row["operator_text"],
        "count_text":row["count_text"],"repeat_instruction":row["repeat_instruction"],
        "gold_origin":"literal role sentence specification encoded with pinned ByteBPE, then EOS 1",
        "answer_text":answer
    }))
}

fn prepare(root: &Path) -> Result<()> {
    let tokenizer = codec()?;
    let rows = panel();
    if rows.len() != ROWS || rows.windows(2).any(|pair| pair[0]["id"] == pair[1]["id"]) {
        return Err("invalid panel design census".into());
    }
    let refs: Vec<_> = rows
        .iter()
        .map(|row| reference(&tokenizer, row))
        .collect::<Result<_>>()?;
    let specs: Vec<_> = rows.iter().map(semantics::plan).collect::<Result<_>>()?;
    fs::create_dir(root.join("scripts"))?;
    for row in &rows {
        let script = json!({"schema":"uor-r4.chat-script/1","turns":[{"user":row["turns"][0]},{"user":row["turns"][1]}]});
        write_json(
            root,
            &format!("scripts/{}.json", field(row, "id")?),
            &script,
        )?;
    }
    write_json(root, "manifest.json", &json!(rows))?;
    write_json(root, "reference-final.json", &json!(refs))?;
    write_json(root, "order-plan.json", &json!(specs))?;
    Ok(())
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

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let [_, root, mode] = args.as_slice() else {
        return Err(
            "usage: third-period-ordinary-capture ROOT prepare|capture|verify|check-relation"
                .into(),
        );
    };
    let root = Path::new(root);
    match mode.as_str() {
        "prepare" => prepare(root),
        "capture" => capture(root),
        "verify" => annotate::verify(root),
        "check-relation" => relation::preflight(root),
        _ => Err("unknown mode".into()),
    }
}

mod annotate;
mod relation;
mod semantics;
