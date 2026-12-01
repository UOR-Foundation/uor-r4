//! Prepare a private blind ballot for the held donor prompts. Never provide the key to raters.
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    env, fs,
    io::Read,
    path::{Path, PathBuf},
};
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
#[derive(Deserialize)]
struct Capture {
    id: usize,
    response_bytes: Vec<u8>,
}
#[derive(Deserialize)]
struct Tape {
    projection_sha256: String,
    rows: Vec<Capture>,
}
fn write(path: &Path, data: &Value) -> Result<()> {
    fs::write(path, serde_json::to_vec_pretty(data)?)?;
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(Into::into).collect();
    let [panel, ordinary, output] = args.as_slice() else {
        return Err("usage: PANEL ORDINARY NEW_PRIVATE_DIRECTORY".into());
    };
    let bytes = fs::read(panel.join("projection.json"))?;
    let pin = format!("{:x}", Sha256::digest(&bytes));
    let projection: Value = serde_json::from_slice(&bytes)?;
    let truth: Value = serde_json::from_slice(&fs::read(panel.join("truth.json"))?)?;
    if truth["projection_sha256"] != pin {
        return Err("projection hash".into());
    }
    let mut tapes = BTreeMap::new();
    for arm in ["frozen", "aligned1x", "aligned4x"] {
        let tape: Tape =
            serde_json::from_slice(&fs::read(ordinary.join(arm).join("capture.json"))?)?;
        if tape.projection_sha256 != pin || tape.rows.len() != 128 {
            return Err("capture provenance".into());
        }
        tapes.insert(arm, tape.rows);
    }
    let mut seed = [0; 32];
    fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
    let mut cases = Vec::new();
    let mut key = Vec::new();
    for row in truth["rows"].as_array().ok_or("truth rows")? {
        if row["domain"] != "d87" || row["cohort"] != "held" {
            continue;
        }
        let id = row["id"].as_u64().ok_or("case ID")? as usize;
        let prompt = &projection["rows"][id];
        if prompt["id"] != id {
            return Err("prompt case ID".into());
        }
        let mut order = Vec::new();
        for (arm, tape) in &tapes {
            let response = tape
                .get(id)
                .filter(|r| r.id == id)
                .ok_or("capture ordering")?;
            let mut digest = Sha256::new();
            digest.update(seed);
            digest.update((id as u64).to_le_bytes());
            digest.update(arm.as_bytes());
            order.push((digest.finalize(), *arm, response));
        }
        order.sort_by_key(|entry| entry.0);
        let mut replies = Vec::new();
        for (index, (_, arm, response)) in order.iter().enumerate() {
            let label = ["A", "B", "C"][index];
            replies.push(json!({"label":label,"reply":String::from_utf8_lossy(&response.response_bytes),"addresses_request":null,"factually_supported":null,"coherent_and_readable":null,"complete":null,"notes":""}));
            key.push(json!({"case":cases.len()+1,"source_row":id,"label":label,"checkpoint":arm,"raw_response_sha256":format!("{:x}",Sha256::digest(&response.response_bytes))}));
        }
        cases.push(json!({"case":cases.len()+1,"messages":prompt["messages"],"replies":replies}));
    }
    if cases.len() != 32 || key.len() != 96 {
        return Err("incomplete ballot".into());
    }
    fs::create_dir(output)?;
    write(
        &output.join("ballot.json"),
        &json!({"instructions":"Read the user message. Rate each reply independently on each criterion: 0 fails, 1 partial, 2 meets, or null if you cannot judge. Leave a short reason. Other correct phrasings are acceptable. The replacement character represents invalid UTF-8 output.","cases":cases}),
    )?;
    write(&output.join("private-key.json"), &json!(key))?;
    Ok(())
}
