use serde::Deserialize;
use serde_json::{json, Value};
use std::{collections::HashSet, env, fs};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;
use uor_r4_reader_runtime::conjunction::{
    saved::Reader, valid_home_entry, CursorArm, IsWitnessPolicy, ThirdPeriodPolicy, NO_WORD,
    POST_HOME_EOS_FORM, POST_HOME_JOB_FORM, STEP_WORDS,
};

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
    home_entry_start: Option<usize>,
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
        "entry":raw[16..21],"emitted":token,"fallback":matches!(raw[0], 2 | 3),"raw":raw
    }))
}

fn verify_ordinary(reader: &Reader, prompt: &[u32], expected: &[u32]) -> Result<()> {
    let (reply, raw, _) = reader.asked.reply_words(&reader.ladder, prompt, LIMIT);
    if reply != expected || raw.len() != reply.len() * STEP_WORDS {
        return Err("ordinary reply replay mismatch".into());
    }
    let mut prefix = prompt.to_vec();
    for (i, (&token, words)) in reply.iter().zip(raw.chunks_exact(STEP_WORDS)).enumerate() {
        step(&prefix, i, words, token)?;
        prefix.push(token);
    }
    Ok(())
}

fn run_arm(
    reader: &Reader,
    prompt: &[u32],
    forms: &[u32],
    arm: CursorArm,
    policy: ThirdPeriodPolicy,
    policy_witness: IsWitnessPolicy,
    source: Option<usize>,
) -> Result<Value> {
    let raw = reader.asked.is_witness_diagnostic(
        &reader.ladder,
        prompt,
        LIMIT,
        forms,
        arm,
        policy,
        policy_witness,
        source,
    );
    let mut passes = Vec::with_capacity(raw.len());
    for pass in raw {
        if pass.reply.len() != pass.steps.len() {
            return Err("pass output length mismatch".into());
        }
        let mut prefix = prompt.to_vec();
        let mut steps = Vec::with_capacity(pass.steps.len());
        let mut incoming_cursor = None;
        let mut release_pending = false;
        for (i, (event, token)) in pass.steps.iter().zip(&pass.reply).enumerate() {
            let words = (!event.native_exhausted).then_some(&event.proposal_raw);
            let stock_token = (!event.native_exhausted).then_some(event.stock_token);
            let decision = event.decision;
            if (
                decision.index,
                decision.incoming_cursor,
                decision.release_pending,
            ) != (i, incoming_cursor, release_pending)
                || words.as_ref().is_some_and(|raw| {
                    raw[14] != decision.lookup_cursor.map_or(NO_WORD, |addr| addr as u32)
                })
            {
                return Err(format!("invalid decision at step {i}").into());
            }
            match (words, stock_token) {
                (Some(raw), Some(stock))
                    if raw[21] == event.stock_source.map_or(NO_WORD, |addr| addr as u32) =>
                {
                    step(&prefix, i, raw, stock)?;
                }
                (None, None)
                    if event.stock_source.is_none()
                        && matches!(
                            event.action,
                            "assistant_next"
                                | "job_is_successor"
                                | "job_value_assistant"
                                | "job_value_user"
                                | "job_value_copy"
                        ) => {}
                _ => return Err("invalid stock proposal".into()),
            }
            let mut value = step(&prefix, i, &event.raw, *token)?;
            let fields = value.as_object_mut().ok_or("step JSON must be object")?;
            fields.extend([
                ("proposal_raw".into(), json!(words)),
                ("stock_source".into(), json!(event.stock_source)),
                ("stock_token".into(), json!(stock_token)),
                ("active_before".into(), json!(event.active_before)),
                ("active_after".into(), json!(event.active_after)),
                ("attempt_source".into(), json!(event.attempt_source)),
                ("action".into(), json!(event.action)),
                ("incoming_cursor".into(), json!(decision.incoming_cursor)),
                ("lookup_cursor".into(), json!(decision.lookup_cursor)),
                ("release_pending".into(), json!(decision.release_pending)),
                ("release_consumed".into(), json!(decision.release_consumed)),
                ("release_armed".into(), json!(event.release_armed)),
            ]);
            steps.push(value);
            prefix.push(*token);
            incoming_cursor = (event.raw[21] != NO_WORD).then_some(event.raw[21] as usize);
            release_pending = event.release_armed;
        }
        if let Some(decision) = pass.exhaustion {
            if (
                decision.index,
                decision.incoming_cursor,
                decision.release_pending,
            ) != (steps.len(), incoming_cursor, release_pending)
                || pass.terminal != "exhausted"
            {
                return Err("invalid exhaustion decision".into());
            }
            release_pending = false;
        }
        if release_pending != pass.release_pending_at_end {
            return Err("invalid pending state at pass end".into());
        }
        let mut value = json!({
            "discarded":pass.discarded,"empty_read":pass.empty_read,"missed":pass.missed,
            "reply":pass.reply,"steps":steps,"terminal":pass.terminal,
            "exhaustion":pass.exhaustion,"release_pending_at_end":pass.release_pending_at_end,
            "form_lookup":pass.form_lookup,"retry_policy":pass.retry_policy,
            "unresolved_missed":pass.unresolved_missed,"miss_events":pass.miss_events,
            "is_witness":pass.is_witness,
            "home_entry":pass.home_entry,"home_gate":pass.home_gate,
            "home_span":pass.home_span,"home_release_lookup":pass.home_release_lookup,
            "post_home_probe":pass.post_home_probe,"job_carry":pass.job_carry,
            "form_order":pass.form_order,"job_is":pass.form_order.as_ref().and_then(|order| order.job_is()),"home_handoff":pass.home_handoff,"third_period":pass.third_period,"assistant_next":pass.assistant_next
        });
        let mut job_value =
            serde_json::to_value(pass.form_order.as_ref().and_then(|order| order.job_value()))?;
        if let Some(index) = job_value["event"]["index"].as_u64() {
            let index = usize::try_from(index)?;
            job_value["event"]["emitted_step"] = json!(steps.get(index));
            job_value["event"]["next_lookup"] = json!(steps.get(index + 1));
            job_value["event"]["next_exhaustion"] = json!(pass
                .exhaustion
                .filter(|decision| decision.index == index + 1));
        }
        value["job_value"] = job_value;
        let mut job_advance = serde_json::to_value(
            pass.form_order
                .as_ref()
                .and_then(|order| order.job_advance()),
        )?;
        if let Some(index) = job_advance["event"]["index"].as_u64() {
            let index = usize::try_from(index)?;
            let event = &mut job_advance["event"];
            let emitted_step = steps.get(index);
            if let Some(step) = emitted_step {
                let expected = json!({
                    "entry": step["proposal_raw"].as_array().and_then(|raw| raw.get(16..21)),
                    "source": step["stock_source"], "token": step["stock_token"],
                });
                if event["native"] != expected
                    || event["incoming_cursor"] != step["incoming_cursor"]
                    || event["lookup_cursor"] != step["lookup_cursor"]
                {
                    return Err(format!("advance/native proposal mismatch at {index}").into());
                }
                if !event["supplied"].is_null() {
                    let emitted = json!({
                        "entry": step["entry"], "source": step["source"], "token": step["emitted"],
                    });
                    if event["supplied"] != emitted
                        || step["action"] != "job_value_advance"
                        || step["kind"] != 7
                    {
                        return Err(format!("advance/emitted read mismatch at {index}").into());
                    }
                }
            } else if !event["native"].is_null()
                || !pass
                    .exhaustion
                    .is_some_and(|decision| decision.index == index)
            {
                return Err(format!("advance decision missing at {index}").into());
            }
            event["emitted_step"] = json!(emitted_step);
            event["next_lookup"] = json!(steps.get(index + 1));
            event["next_exhaustion"] = json!(pass
                .exhaustion
                .filter(|decision| decision.index == index + 1));
        }
        value["job_advance"] = job_advance;
        let mut job_copy =
            serde_json::to_value(pass.form_order.as_ref().and_then(|order| order.job_copy()))?;
        if let Some(index) = job_copy["release"]["index"].as_u64() {
            let next = usize::try_from(index)? + 1;
            job_copy["next_lookup"] = json!(steps.get(next));
            job_copy["next_exhaustion"] =
                json!(pass.exhaustion.filter(|decision| decision.index == next));
        } else if let Some(object) = job_copy.as_object_mut() {
            object.insert("next_lookup".into(), serde_json::Value::Null);
            object.insert("next_exhaustion".into(), serde_json::Value::Null);
        }
        value["job_copy"] = job_copy;
        if value["home_handoff"]["event"]["status"] == "latched" {
            value["home_handoff"]["period"] = value["home_span"]["period_index"]
                .as_u64()
                .and_then(|index| steps.get(index as usize))
                .cloned()
                .unwrap_or(Value::Null);
            value["home_handoff"]["release"] = value["home_span"]["release_index"].as_u64()
                .map(|index| json!({
                    "index": index,
                    "state": value["home_release_lookup"]["state"],
                    "incoming_cursor": value["home_release_lookup"]["incoming_cursor"],
                    "lookup_cursor": value["home_release_lookup"]["lookup_cursor"],
                    "outcome": value["home_release_lookup"]["outcome"],
                    "step": steps.get(index as usize),
                    "exhaustion": pass.exhaustion.filter(|decision| decision.index == index as usize),
                })).unwrap_or(Value::Null);
        }
        if let Some(fourth) = &pass.fourth_home {
            value["fourth_home"] = serde_json::to_value(fourth)?;
        }
        let with_emission = |mut lookup: Value| -> Result<Value> {
            let index = lookup["index"].as_u64().ok_or("missing post-job index")? as usize;
            lookup["emitted_token"] = json!(pass.reply.get(index));
            lookup["emitted_step"] = steps.get(index).cloned().unwrap_or(Value::Null);
            Ok(lookup)
        };
        let openings = pass
            .opening_reads
            .into_iter()
            .map(with_emission)
            .collect::<Result<Vec<_>>>()?;
        value["opening_reads"] = json!(openings);
        if let Some(lookup) = pass.post_job {
            let mut lookup = with_emission(lookup)?;
            let index = lookup["index"].as_u64().ok_or("missing post-job index")? as usize;
            lookup["period_index"] = json!(index - 1);
            lookup["period_step"] = steps.get(index - 1).cloned().ok_or("missing period step")?;
            value["post_job"] = lookup;
        }
        passes.push(value);
    }
    let retained = passes.last().ok_or("no retained pass")?;
    Ok(json!({
        "reply":retained["reply"],"steps":retained["steps"],"empty_read_retry":retained["empty_read"],
        "passes":passes
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    if args.len() != 5 {
        return Err(
            "usage: is-witness-writer ARTIFACT nothing|home baseline|authenticated|wrong INPUT"
                .into(),
        );
    }
    let policy = match args[2].as_str() {
        "nothing" => ThirdPeriodPolicy::PopulatedNothing,
        "home" => ThirdPeriodPolicy::PopulatedHome,
        _ => return Err("unknown third-period policy".into()),
    };
    let witness = match args[3].as_str() {
        "baseline" => IsWitnessPolicy::Baseline,
        "authenticated" => IsWitnessPolicy::Authenticated,
        "wrong" => IsWitnessPolicy::Wrong,
        _ => return Err("unknown is-witness policy".into()),
    };
    let model = IntegerDiscreteModel::from_bytes(&fs::read(&args[1])?)?;
    let reader = model.question_reader().ok_or("missing reader")?;
    let input: Dispatch = serde_json::from_slice(&fs::read(&args[4])?)?;
    if (input.job_form, input.home_form) != (1223, 1553)
        || model.artifact_sha256()
            != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
        || model.question_reader_sha256()
            != Some("9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b")
    {
        return Err("fixed form or artifact binding mismatch".into());
    }
    let form_words = reader.asked.forms_by_id();
    let carrier_forms = [POST_HOME_JOB_FORM, POST_HOME_EOS_FORM]
        .map(|id| json!({"id":id,"words":form_words.get(&id)}));
    if carrier_forms
        .iter()
        .any(|binding| binding["words"].is_null())
    {
        return Err("fixed carrier form missing".into());
    }
    let mut out = Vec::with_capacity(input.rows.len());
    let mut ids = HashSet::with_capacity(input.rows.len());
    for row in input.rows {
        if row.id.is_empty() || !ids.insert(row.id.clone()) {
            return Err(format!("empty or repeated row id: {}", row.id).into());
        }
        let (form, entry_start) = match (row.role, row.job_entry_start) {
            (Role::Job, Some(start)) if start < row.prompt.len() => (input.job_form, Some(start)),
            (Role::Home, None) => (input.home_form, None),
            _ => return Err(format!("invalid job_entry_start on {}", row.id).into()),
        };
        match (entry_start, row.home_entry_start) {
            (Some(job), Some(home))
                if valid_home_entry(&row.prompt, reader.asked.eos(), job, home) => {}
            (None, None) => {}
            _ => return Err(format!("invalid home_entry_start on {}", row.id).into()),
        }
        verify_ordinary(&reader, &row.prompt, &row.ordinary_reply)
            .map_err(|e| format!("row {}: {e}", row.id))?;
        let unpromoted = reader.asked.form_ids(&row.prompt);
        let mut forms = vec![form];
        forms.extend(unpromoted.iter().copied().filter(|&f| f != form));
        let arm = entry_start.map_or(CursorArm::Promoted, CursorArm::Combined);
        let mut baseline = run_arm(
            &reader,
            &row.prompt,
            &forms,
            arm,
            policy,
            witness,
            row.home_entry_start,
        )?;
        let candidate_words: Vec<_> = forms
            .iter()
            .map(|id| json!({"id":id,"words":form_words.get(id)}))
            .collect();
        baseline["form_route"] = json!({
            "unpromoted_forms":unpromoted,
            "promoted_forms":forms,
            "candidate_words":candidate_words,
            "carrier_forms":carrier_forms,
        });
        out.push(json!({"id":row.id, "prompt":row.prompt, "baseline":baseline}));
    }
    println!("{}", serde_json::to_string_pretty(&out)?);
    Ok(())
}
