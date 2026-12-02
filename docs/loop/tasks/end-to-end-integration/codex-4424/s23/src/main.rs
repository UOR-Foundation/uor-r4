#![forbid(unsafe_code)]
mod inference;
mod roster;

use inference::{generate, prefix, prefix_hash, Reply, CAP};
use roster::Row;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    error::Error,
    fs::{self, File, OpenOptions},
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::ByteBpeTokenizer;

type DynResult<T> = Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const NCQ: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const WICK: &str = "2770e0d00d5ed5dc7b1f1d1e42e667069941ca4a463abc7025e076b7ffb4b66d";
fn hash(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn jsonl(out: &mut impl Write, r: &Value) -> DynResult<()> {
    serde_json::to_writer(&mut *out, r)?;
    writeln!(out)?;
    Ok(())
}
fn fresh(path: &str) -> DynResult<BufWriter<File>> {
    Ok(BufWriter::new(
        OpenOptions::new().create_new(true).write(true).open(path)?,
    ))
}
fn metadata(r: &Row) -> Value {
    json!({"id":r.id,"split":r.split,"task":r.task,"article":r.article,"load":r.load,
    "form":r.form,"swapped":r.swapped,"reversed":r.reversed,"side":r.side,"values":r.values,
    "value_steps":r.value_steps,"expected":r.expected, "prefix_sha":prefix_hash(&r.tokens)})
}

fn surface(tok: &ByteBpeTokenizer, output: &str) -> DynResult<()> {
    let rows = roster::rows(tok)?;
    let mut out = fresh(output)?;
    for r in &rows {
        if r.tokens != prefix(tok, &r.turns)? {
            return Err("ordinary prefix mismatch".into());
        }
        let mut s = metadata(r);
        s["event"] = "surface".into();
        s["turns"] = json!(r.turns);
        s["tokens"] = json!(r.tokens);
        s["query_step"] = r.query_step.into();
        s["actor_steps"] = json!(r.actor_steps);
        s["suffix_step"] = r.suffix_step.into();
        s["boundary_step"] = r.boundary_step.into();
        jsonl(&mut out, &s)?;
    }
    out.flush()?;
    Ok(())
}

fn append_reply(record: &mut Value, reply: &Reply) -> DynResult<()> {
    let fields = serde_json::to_value(reply)?;
    record
        .as_object_mut()
        .ok_or("invalid output record")?
        .extend(fields.as_object().ok_or("invalid reply object")?.clone());
    Ok(())
}

fn infer(
    tok: &ByteBpeTokenizer,
    checkpoint: &[u8],
    pin: &str,
    trained: Option<Value>,
    output: &str,
) -> DynResult<()> {
    let model = ButterflyV4Model::from_bytes(checkpoint)?;
    if model.to_bytes() != checkpoint {
        return Err("lossless roundtrip failed".into());
    }
    let prep = ButterflyV4Prepared::from_model(&model)?;
    let rows = roster::rows_for_split(tok, "dev")?;
    let mut out = fresh(output)?;
    jsonl(
        &mut out,
        &json!({"event":"identity","schema":"s23-infer/v1","checkpoint_sha":pin,
        "tokenizer_sha":TOKENIZER,"registered_training":trained,"output_cap":CAP,
        "roster_sha":hash(include_bytes!("roster.rs")), "inference_sha":hash(include_bytes!("inference.rs")),
        "driver_sha":hash(include_bytes!("main.rs"))}),
    )?;
    let mut control_cache = BTreeMap::<Vec<u16>, String>::new();
    let mut count = 0;
    for r in &rows {
        if trained.is_some() && (r.task != "actor" || r.load != 2) {
            continue;
        }
        if r.tokens != prefix(tok, &r.turns)? {
            return Err("ordinary prefix mismatch".into());
        }
        let q = r.turns.last().ok_or("missing question")?;
        let qids = prefix(tok, std::slice::from_ref(q))?;
        let control_ref = if let Some(id) = control_cache.get(&qids) {
            id.clone()
        } else {
            let id = prefix_hash(&qids);
            let reply = generate(&prep, tok, &qids, &[])?;
            let mut v = json!({"event":"no_memory","control_ref":id});
            append_reply(&mut v, &reply)?;
            jsonl(&mut out, &v)?;
            control_cache.insert(qids, id.clone());
            id
        };
        let reply = generate(&prep, tok, &r.tokens, &r.value_steps)?;
        let mut v = metadata(r);
        v["event"] = "row".into();
        v["control_ref"] = control_ref.into();
        v["exact"] = reply.exact(&r.expected).into();
        v["own_value_emitted"] = reply.ids.contains(&r.tokens[r.value_steps[r.side]]).into();
        v["rival_value_emitted"] = reply
            .ids
            .contains(&r.tokens[r.value_steps[1 - r.side]])
            .into();
        append_reply(&mut v, &reply)?;
        jsonl(&mut out, &v)?;
        count += 1;
    }
    let required = if trained.is_some() { 48 } else { 192 };
    if count != required {
        return Err(format!("DEV inventory mismatch: {count} expected {required}").into());
    }
    jsonl(
        &mut out,
        &json!({"event":"complete","active":count,"control_prefixes":control_cache.len()}),
    )?;
    out.flush()?;
    Ok(())
}

fn trusted_trained(
    cp: &str,
    digest: &str,
    receipt_path: &str,
    receipt_sha: &str,
) -> DynResult<Value> {
    let bytes = fs::read(receipt_path)?;
    if hash(&bytes) != receipt_sha {
        return Err("trained receipt pin mismatch".into());
    }
    let doc: Value = serde_json::from_slice(&bytes)?;
    if doc["base_sha"] != NCQ {
        return Err("training did not start from registered base".into());
    }
    let filename = Path::new(cp)
        .file_name()
        .and_then(|s| s.to_str())
        .ok_or("invalid checkpoint filename")?;
    let matches: Vec<_> = doc["models"]
        .as_array()
        .ok_or("training receipt missing models")?
        .iter()
        .filter(|m| m["checkpoint_sha"] == digest && m["filename"] == filename)
        .collect();
    if matches.len() != 1 {
        return Err(
            "checkpoint filename and digest must uniquely match the registered receipt".into(),
        );
    }
    let entry = matches[0];
    let arm = entry["arm"].as_str().ok_or("missing arm")?;
    let seed = entry["seed"].as_u64().ok_or("missing seed")?;
    Ok(json!({"receipt_sha":receipt_sha,"base_sha":NCQ,"arm":arm,"seed":seed,"filename":filename}))
}

fn main() -> DynResult<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, tok_path, rest @ ..] = args.as_slice() else {
        return Err("expected mode and tokenizer path".into());
    };
    let tok_bytes = fs::read(tok_path)?;
    if hash(&tok_bytes) != TOKENIZER {
        return Err("unregistered tokenizer".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("invalid tokenizer")?;
    match (mode.as_str(),rest){
        ("surface",[out])=>surface(&tok,out),
        ("infer",[cp,out])=>{
            let bytes=fs::read(cp)?;let pin=hash(&bytes);
            if pin!=NCQ && pin!=WICK{return Err("unregistered frozen checkpoint".into())}
            infer(&tok,&bytes,&pin,None,out)
        },
        ("infer-trained",[cp,receipt,receipt_sha,out])=>{
            let bytes=fs::read(cp)?;let pin=hash(&bytes);
            let attest=trusted_trained(cp,&pin,receipt,receipt_sha)?;
            infer(&tok,&bytes,&pin,Some(attest),out)
        },
        _=>Err("usage: surface TOK NEW_JSONL | infer TOK CHECKPOINT NEW_JSONL | infer-trained TOK CHECKPOINT RECEIPT RECEIPT_SHA NEW_JSONL".into()),
    }
}
