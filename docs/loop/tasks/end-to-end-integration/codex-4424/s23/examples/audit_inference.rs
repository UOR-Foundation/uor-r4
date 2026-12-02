//! Independently re-grade archived native inference without a checkpoint or model forward.
#[path = "../src/roster.rs"]
#[allow(dead_code)]
mod roster;

use roster::Row;
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::{env, fs};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct Reply {
    stop: String,
    ids: Vec<u32>,
    text: String,
    bytes_hex: String,
    steps: Vec<Step>,
}
#[derive(Deserialize)]
struct Step {
    next: u32,
    gate: i64,
    visible: usize,
    cursor: Vec<(usize, u32, i64)>,
    picks: Vec<(usize, u32, i64, i64)>,
    values: Vec<(usize, u32, i64, usize, i64, i64)>,
}
struct Outcome {
    row: Row,
    read: bool,
    top1: bool,
    mass: bool,
    vote: bool,
    first: bool,
    emitted: bool,
    emitted_with_vote: bool,
    emitted_with_cursor: bool,
    rival: bool,
    complete: bool,
    eos: bool,
    no_memory_complete: bool,
    no_memory_emitted: bool,
}

fn sha(s: &[u8]) -> String {
    format!("{:x}", Sha256::digest(s))
}
fn bytes_hex(s: &[u8]) -> String {
    s.iter().map(|x| format!("{x:02x}")).collect()
}

fn check_reply(tok: &ByteBpeTokenizer, reply: &Reply) -> Result<bool> {
    let bytes = tok.decode_bytes(&reply.ids);
    let eos = reply.steps.last().is_some_and(|step| step.next == 1);
    let bos = reply.steps.last().is_some_and(|s| s.next == 0);
    let stop_valid = match reply.stop.as_str() {
        "eos" => eos,
        "invalid_bos" => bos,
        "cap" => !eos && !bos && reply.steps.len() == 32,
        _ => false,
    };
    if !stop_valid
        || reply.steps.is_empty()
        || reply.steps.len() > 32
        || bytes_hex(&bytes) != reply.bytes_hex
        || String::from_utf8_lossy(&bytes) != reply.text
        || reply.ids.iter().any(|&x| x < 2)
        || reply.ids.len() + usize::from(eos || bos) != reply.steps.len()
        || reply
            .steps
            .iter()
            .take(reply.ids.len())
            .zip(&reply.ids)
            .any(|(s, id)| s.next != *id)
    {
        return Err("reply bytes, EOS/cap, or self-fed trace disagree".into());
    }
    Ok(eos)
}

fn outcome(tok: &ByteBpeTokenizer, row: Row, v: &Value, ctrl: &Reply) -> Result<Outcome> {
    let reply: Reply = serde_json::from_value(v.clone())?;
    let eos = check_reply(tok, &reply)?;
    let ctrl_eos = check_reply(tok, ctrl)?;
    let ids: Vec<_> = row.tokens.iter().flat_map(|x| x.to_le_bytes()).collect();
    let dims = json!([
        row.split,
        row.task,
        row.article,
        row.form,
        row.load,
        row.reversed,
        row.swapped,
        row.side
    ]);
    let logged = json!([
        v["split"],
        v["task"],
        v["article"],
        v["form"],
        v["load"],
        v["reversed"],
        v["swapped"],
        v["side"]
    ]);
    if logged != dims
        || v["expected"] != json!(row.expected)
        || v["values"] != json!(row.values)
        || v["value_steps"] != json!(row.value_steps)
        || v["prefix_sha"] != sha(&ids)
    {
        return Err(format!("roster/label/prefix identity differs in {}", row.id).into());
    }
    let question = row.turns.last().ok_or("missing final question")?;
    let proto = DialogueProtocol::literal_roles_v2(tok)?;
    let alone = proto.bind(tok)?.encode_assistant_prefix(&[Message {
        role: "user",
        content: question,
    }]);
    let control_words: Vec<_> = alone
        .tokens
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<_, _>>()?;
    if v["control_ref"]
        != sha(&control_words
            .iter()
            .flat_map(|i| i.to_le_bytes())
            .collect::<Vec<_>>())
        || ctrl.steps.iter().any(|s| !s.values.is_empty())
    {
        return Err("wrong source-removed control".into());
    }
    for step in &reply.steps {
        if !(0..=32768).contains(&step.gate)
            || step.values.len() != row.load
            || step.picks.len() > 8
            || step.picks.len() > step.visible
        {
            return Err(format!("invalid native read shape in {}", row.id).into());
        }
        let unique: BTreeSet<_> = step.picks.iter().map(|p| p.0).collect();
        if unique.len() != step.picks.len() {
            return Err("duplicated picked address".into());
        }
        for (j, &(source, token, score, rank, mass, vote)) in step.values.iter().enumerate() {
            let pick = step.picks.iter().find(|p| p.0 == source);
            if source != row.value_steps[j]
                || token != u32::from(row.tokens[source])
                || rank == 0
                || rank > step.visible
                || !(0..=32768).contains(&mass)
                || !(0..=32768).contains(&vote)
                || vote
                    != if step.cursor.is_empty() {
                        mass
                    } else {
                        step.cursor
                            .iter()
                            .find(|x| x.0 == source)
                            .map_or(0, |x| x.2)
                    }
                || mass != pick.map_or(0, |p| p.3)
                || pick.is_some_and(|p| p.1 != token || p.2 != score)
                || (rank <= step.picks.len()) != pick.is_some()
            {
                return Err(format!("source trace mismatch in {}", row.id).into());
            }
        }
    }
    let first = &reply.steps.first().ok_or("empty reply")?.values;
    let own = first[row.side];
    let partner = first[1 - row.side];
    let complete = eos && row.expected.contains(&reply.text);
    let emitted = reply.ids.contains(&own.1);
    let rival = reply.ids.contains(&partner.1);
    if v["exact"] != complete
        || v["own_value_emitted"] != emitted
        || v["rival_value_emitted"] != rival
    {
        return Err(format!("individual grading mismatch in {}", row.id).into());
    }
    let emitted_with_vote = reply
        .steps
        .iter()
        .any(|step| step.next == own.1 && step.gate > 0 && step.values[row.side].5 > 0);
    let emitted_with_cursor = reply.steps.iter().any(|step| {
        step.next == own.1
            && step.gate > 0
            && !step.cursor.is_empty()
            && step.values[row.side].5 > 0
    });
    let control_ok = ctrl_eos && row.expected.contains(&ctrl.text);
    Ok(Outcome {
        row,
        read: own.2 > partner.2,
        top1: own.3 == 1,
        mass: own.4 > 0,
        vote: own.5 > 0,
        first: reply.ids.first() == Some(&own.1),
        emitted,
        emitted_with_vote,
        emitted_with_cursor,
        rival,
        complete,
        eos,
        no_memory_complete: control_ok,
        no_memory_emitted: ctrl.ids.contains(&own.1),
    })
}

fn counts(rows: &[&Outcome]) -> Value {
    let n = |f: fn(&Outcome) -> bool| rows.iter().filter(|r| f(r)).count();
    json!({"questions":rows.len(),"own_beats_rival":n(|r|r.read),"full_rank1":n(|r|r.top1),
        "positive_mass":n(|r|r.mass),"positive_effective_copy_vote":n(|r|r.vote),
        "first_id_is_own_value":n(|r|r.first),"own_value_emitted":n(|r|r.emitted),
        "own_emission_with_source_vote_and_gate":n(|r|r.emitted_with_vote),
        "own_emission_with_advancing_cursor_and_gate":n(|r|r.emitted_with_cursor),
        "complete_with_zero_opening_mass":n(|r|r.complete && !r.mass),
        "opening_rank1_and_complete":n(|r|r.top1 && r.complete),
        "rival_value_emitted":n(|r|r.rival),"complete_eos":n(|r|r.complete),"natural_eos":n(|r|r.eos),
        "own_beats_rival_and_complete":n(|r|r.read && r.complete),
        "positive_mass_and_complete":n(|r|r.mass && r.complete),
        "no_memory_complete_eos":n(|r|r.no_memory_complete),
        "no_memory_own_value_emitted":n(|r|r.no_memory_emitted)})
}

fn factorial(rows: &[&Outcome]) -> Result<Value> {
    let mut pairs = BTreeMap::new();
    let mut articles = BTreeMap::new();
    for r in rows {
        pairs
            .entry((r.row.article, r.row.swapped, r.row.reversed))
            .or_insert_with(Vec::new)
            .push(*r);
        articles
            .entry(r.row.article)
            .or_insert_with(Vec::new)
            .push(*r);
    }
    for pair in pairs.values() {
        let sides: BTreeSet<_> = pair.iter().map(|r| r.row.side).collect();
        if sides.len() != 2 || pair.len() != 2 || pair[0].row.values != pair[1].row.values {
            return Err("missing or mismatched paired example".into());
        }
    }
    if articles.values().any(|rs| rs.len() != 8) {
        return Err("incomplete article factorial".into());
    }
    let both =
        |f: fn(&Outcome) -> bool| pairs.values().filter(|rs| rs.iter().all(|r| f(r))).count();
    let all = |f: fn(&Outcome) -> bool| {
        articles
            .values()
            .filter(|rs| rs.iter().all(|r| f(r)))
            .count()
    };
    Ok(
        json!({"contexts":pairs.len(),"reciprocal_contexts":both(|r|r.read),
        "both_values_emitted_contexts":both(|r|r.emitted),"both_complete_contexts":both(|r|r.complete),
        "articles":articles.len(),"all_eight_read":all(|r|r.read),
        "all_eight_answers":all(|r|r.complete),"all_eight_values_emitted":all(|r|r.emitted),
        "all_eight_read_and_answers":all(|r|r.read && r.complete)}),
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 2 {
        return Err("usage: audit_inference TOKENIZER EVIDENCE_JSONL".into());
    }
    let tb = fs::read(&args[0])?;
    if sha(&tb) != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" {
        return Err("wrong tokenizer".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).ok_or("invalid tokenizer")?;
    let raw = fs::read(&args[1])?;
    let records: Vec<Value> = std::str::from_utf8(&raw)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let identity = records.first().ok_or("empty evidence")?;
    if identity["event"] != "identity" {
        return Err("missing model identity".into());
    }
    let mut refs = BTreeMap::new();
    let mut active = BTreeMap::new();
    let finished = records.last().ok_or("unsealed evidence")?;
    if finished["event"] != "complete" {
        return Err("missing completed receipt".into());
    }
    for v in &records[1..records.len() - 1] {
        match v["event"].as_str() {
            Some("no_memory") => {
                let k = v["control_ref"].as_str().ok_or("control ID")?;
                if refs
                    .insert(k, serde_json::from_value::<Reply>(v.clone())?)
                    .is_some()
                {
                    return Err("duplicate control".into());
                }
            }
            Some("row") => {
                let k = v["id"].as_str().ok_or("row ID")?;
                if active.insert(k, v).is_some() {
                    return Err("duplicate active row".into());
                }
            }
            _ => return Err("unexpected inference record".into()),
        }
    }
    let scope = match active.len() {
        192 => "baseline",
        48 => "trained",
        _ => return Err("unregistered scope".into()),
    };
    let dev = roster::rows_for_split(&tok, "dev")?;
    let mut used = BTreeSet::new();
    let mut result = Vec::new();
    for row in dev {
        if scope == "trained" && !(row.task == "actor" && row.load == 2) {
            continue;
        }
        let v = active
            .get(row.id.as_str())
            .ok_or("missing registered active row")?;
        let ctrl_id = v["control_ref"]
            .as_str()
            .ok_or("missing control reference")?;
        let ctrl = refs.get(ctrl_id).ok_or("unknown control reference")?;
        used.insert(ctrl_id);
        result.push(outcome(&tok, row, v, ctrl)?);
    }
    if finished["active"] != result.len()
        || finished["control_prefixes"] != refs.len()
        || (identity["registered_training"].is_null() != (scope == "baseline"))
        || identity["tokenizer_sha"] != sha(&tb)
        || identity["roster_sha"] != sha(include_bytes!("../src/roster.rs"))
        || identity["output_cap"] != 32
        || identity["schema"] != "s23-infer/v1"
    {
        return Err("input identity or completed scope mismatch".into());
    }
    if used.len() != refs.len() {
        return Err("unreferenced control".into());
    }
    let mut groups = BTreeMap::new();
    for r in &result {
        groups
            .entry((r.row.task, r.row.form, r.row.load))
            .or_insert_with(Vec::new)
            .push(r);
    }
    let mut cells = Vec::new();
    for ((task, form, load), rs) in groups {
        let a: Vec<_> = rs.iter().copied().filter(|r| !r.row.swapped).collect();
        let b: Vec<_> = rs.iter().copied().filter(|r| r.row.swapped).collect();
        cells.push(json!({"task":task,"form":form,"load":load,"factorial":factorial(&rs)?,
            "combined":counts(&rs),"original_assignment":counts(&a),"exchanged_assignment":counts(&b)}));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"evidence_sha":sha(&raw),"scope":scope,"identity":identity,
        "model_forwards_by_verifier":0,"active_rows":result.len(),"shared_no_memory_rows":refs.len(),"cells":cells})
        )?
    );
    Ok(())
}
