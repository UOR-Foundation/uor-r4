use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;
use uor_r4_reader_runtime::conjunction::{saved::Reader, CursorArm, NO_WORD, STEP_WORDS};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const LIMIT: usize = 48;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Dispatch {
    job_form: u32,
    home_form: u32,
    rows: Vec<Row>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Row {
    id: String,
    role: Role,
    prompt: Vec<u32>,
    ordinary_reply: Vec<u32>,
    job_entry_start: Option<usize>,
}

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Role {
    Job,
    Home,
}

fn step(prefix: &[u32], i: usize, raw: &[u32], token: u32) -> Result<Value> {
    let optional = |word| (word != NO_WORD).then_some(word);
    if raw.len() != STEP_WORDS || raw[22] != token {
        return Err("invalid emitted step".into());
    }
    let source = optional(raw[21]);
    if let Some(addr) = source {
        if prefix.get(addr as usize) != Some(&token) {
            return Err(format!("invalid emitted source at step {i}, address {addr}").into());
        }
    }
    Ok(json!({
        "index":i,"kind":raw[0],"form_index":optional(raw[1]),"form":optional(raw[2]),
        "empty_pass":raw[3],"empty_row":raw[4],"cursor":optional(raw[14]),"source":source,
        "entry":raw[16..21],"emitted":token,"fallback":raw[0]>=2,"raw":raw
    }))
}

fn ordinary(reader: &Reader, prompt: &[u32], expected: &[u32]) -> Result<Value> {
    let (reply, raw, retry) = reader.asked.reply_words(&reader.ladder, prompt, LIMIT);
    if reply != expected || raw.len() != reply.len() * STEP_WORDS {
        return Err("ordinary reply replay mismatch".into());
    }
    let mut prefix = prompt.to_vec();
    let mut steps = Vec::with_capacity(reply.len());
    for (i, (&token, words)) in reply.iter().zip(raw.chunks_exact(STEP_WORDS)).enumerate() {
        steps.push(step(&prefix, i, words, token)?);
        prefix.push(token);
    }
    Ok(json!({"reply":reply,"steps":steps,"empty_read_retry":retry}))
}

fn run_arm(reader: &Reader, prompt: &[u32], forms: &[u32], arm: CursorArm) -> Result<Value> {
    let raw = reader
        .asked
        .persistent_cursor_diagnostic(&reader.ladder, prompt, LIMIT, forms, arm);
    let mut passes = Vec::with_capacity(raw.len());
    for pass in raw {
        if pass.reply.len() != pass.steps.len() {
            return Err("pass output length mismatch".into());
        }
        let mut prefix = prompt.to_vec();
        let mut steps = Vec::with_capacity(pass.steps.len());
        for (i, (event, token)) in pass.steps.iter().zip(&pass.reply).enumerate() {
            let words = &event.proposal_raw;
            if words[21] != event.stock_source.map_or(NO_WORD, |addr| addr as u32) {
                return Err("stock source field mismatch".into());
            }
            step(&prefix, i, words, event.stock_token)?;
            let mut value = step(&prefix, i, &event.raw, *token)?;
            let fields = value.as_object_mut().ok_or("step JSON must be object")?;
            fields.extend([
                ("proposal_raw".into(), json!(words)),
                ("stock_source".into(), json!(event.stock_source)),
                ("stock_token".into(), json!(event.stock_token)),
                ("active_before".into(), json!(event.active_before)),
                ("active_after".into(), json!(event.active_after)),
                ("attempt_source".into(), json!(event.attempt_source)),
                ("action".into(), json!(event.action)),
            ]);
            steps.push(value);
            prefix.push(*token);
        }
        passes.push(json!({
            "discarded":pass.discarded,"empty_read":pass.empty_read,"missed":pass.missed,
            "reply":pass.reply,"steps":steps,"terminal":pass.terminal
        }));
    }
    let retained = passes.last().ok_or("no retained pass")?;
    Ok(json!({
        "reply":retained["reply"],"steps":retained["steps"],"empty_read_retry":retained["empty_read"],
        "passes":passes
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 4 || args[2] != "predict" {
        return Err("usage: persistent-cursor-trace ARTIFACT predict INPUT".into());
    }
    let model = IntegerDiscreteModel::from_bytes(&fs::read(&args[1])?)?;
    let reader = model.question_reader().ok_or("missing reader")?;
    let input: Dispatch = serde_json::from_slice(&fs::read(&args[3])?)?;
    if (input.job_form, input.home_form) != (1223, 1553)
        || model.artifact_sha256()
            != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
        || model.question_reader_sha256()
            != Some("9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b")
    {
        return Err("fixed form or artifact binding mismatch".into());
    }
    let mut out = Vec::with_capacity(input.rows.len());
    for row in input.rows {
        let (role, form, entry_start) = match (row.role, row.job_entry_start) {
            (Role::Job, Some(start)) if start < row.prompt.len() => {
                ("job", input.job_form, Some(start))
            }
            (Role::Home, None) => ("home", input.home_form, None),
            _ => return Err(format!("invalid job_entry_start on {}", row.id).into()),
        };
        let lexical = ordinary(&reader, &row.prompt, &row.ordinary_reply)
            .map_err(|e| format!("row {}: {e}", row.id))?;
        let mut forms = vec![form];
        forms.extend(
            reader
                .asked
                .form_ids(&row.prompt)
                .into_iter()
                .filter(|&f| f != form),
        );
        let promoted = run_arm(&reader, &row.prompt, &forms, CursorArm::Promoted)?;
        let (current, entry, continuation, combined) = if let Some(start) = entry_start {
            (
                run_arm(&reader, &row.prompt, &forms, CursorArm::Current)?,
                run_arm(&reader, &row.prompt, &forms, CursorArm::Entry(start))?,
                run_arm(&reader, &row.prompt, &forms, CursorArm::Continuation)?,
                run_arm(&reader, &row.prompt, &forms, CursorArm::Combined(start))?,
            )
        } else {
            (
                promoted.clone(),
                promoted.clone(),
                promoted.clone(),
                promoted.clone(),
            )
        };
        out.push(json!({
            "id":row.id,"role":role,"prompt":row.prompt,"promoted_forms":forms,"lexical":lexical,
            "promoted":promoted,"current":current,"entry":entry,"continuation":continuation,"combined":combined
        }));
    }
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}
