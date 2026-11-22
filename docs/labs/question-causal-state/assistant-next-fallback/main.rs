use serde::Deserialize;
use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;
use uor_r4_reader_runtime::conjunction::saved::Reader;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Input {
    id: String,
    pair: String,
    intent: String,
    wording: String,
    home_value: String,
    cohort: String,
    prompt: Vec<u32>,
    job: Vec<u32>,
    home: Vec<u32>,
    assistant_start: usize,
    home_start: usize,
    passes: Vec<Pass>,
}

#[derive(Deserialize)]
struct Pass {
    reply: Vec<u32>,
    steps: Vec<Step>,
    discarded: bool,
}

#[derive(Deserialize)]
struct Step {
    index: usize,
    emitted: u32,
    source: Option<usize>,
    stock_token: Option<u32>,
    stock_source: Option<usize>,
    action: String,
    raw: Vec<u32>,
    proposal_raw: Option<Vec<u32>>,
}

fn audit_pass(reader: &Reader, row: &Input, pass: &Pass) -> Result<Value> {
    let job_end = row.job.len();
    let span_start = job_end + 3;
    let span_end = span_start + row.home.len() - 3;
    let mut prefix = row.prompt.clone();
    let mut sites = Vec::new();
    for (index, (step, &token)) in pass.steps.iter().zip(&pass.reply).enumerate() {
        if step.index != index
            || step.emitted != token
            || step
                .source
                .is_some_and(|address| prefix.get(address) != Some(&token))
        {
            return Err(format!("invalid emitted step for {} at {index}", row.id).into());
        }
        if (span_start - 1..=span_end).contains(&index) {
            let relative = index + 1 - span_start;
            let is_in = relative == 0;
            let after_period = index == span_end;
            let home_target = if is_in {
                row.home_start.checked_sub(1)
            } else {
                Some(row.home_start + relative - 1)
            };
            let expected = if after_period {
                *row.prompt
                    .get(home_target.ok_or("missing post-period address")?)
                    .ok_or("missing post-period user token")?
            } else {
                row.home[relative + 2]
            };
            let home_target =
                home_target.filter(|&address| row.prompt.get(address) == Some(&expected));
            let assistant_target = is_in.then_some(row.assistant_start + 2);
            let mut ladder = Value::Null;
            let mut cause = "other_writer";
            if step.proposal_raw.as_ref().and_then(|words| words.first()) == Some(&2) {
                ladder = reader.asked.audit_ladder(&reader.ladder, &prefix);
                let copy = ladder["copy_token"].as_u64();
                let copy_pos = ladder["copy_address"].as_u64().map(|addr| addr as usize);
                let copy_from_prefix = copy_pos.and_then(|address| prefix.get(address).copied());
                if step.stock_source.is_some()
                    || ladder["token"].as_u64() != step.stock_token.map(u64::from)
                    || copy_from_prefix.map(u64::from) != copy
                {
                    return Err(format!(
                        "native fallback replay mismatch for {} at {index}",
                        row.id
                    )
                    .into());
                }
                let row_token = ladder["rows"]
                    .as_array()
                    .ok_or("missing ladder inventory")?
                    .iter()
                    .find_map(|entry| entry["output"].as_u64());
                if step.proposal_raw.as_ref() == Some(&step.raw) && step.source.is_none() {
                    cause = match (copy, row_token) {
                        (Some(_), None) => "copy_without_row",
                        (Some(copy), Some(row)) if copy == row => "row_copy_agree",
                        (Some(copy), Some(_)) if copy == u64::from(token) => "copy_over_row",
                        (Some(_), Some(_)) => "row_beats_copy",
                        (None, Some(_)) => "row_only",
                        _ => return Err("empty native fallback emitted a token".into()),
                    };
                }
                ladder["copy_is_expected_user"] =
                    json!(copy_pos.is_some() && copy_pos == home_target);
                ladder["copy_is_original_assistant_in"] =
                    json!(copy_pos.is_some() && copy_pos == assistant_target);
            }
            if step.source.is_some() {
                cause = "writer_address";
            }
            let exact_writer =
                home_target.is_some() && step.source == home_target && token == expected;
            let exact_fallback = matches!(cause, "copy_without_row" | "copy_over_row")
                && ladder["copy_is_expected_user"] == true
                && token == expected;
            let agreement = cause == "row_copy_agree"
                && ladder["copy_is_expected_user"] == true
                && token == expected;
            sites.push(json!({"index":index, "site":if is_in {"in"} else if after_period {"after_period"} else {"home"},
                "expected":expected,"observed":token,"expected_user_address":home_target,
                "expected_original_assistant_address":assistant_target,
                "source":step.source,"action":step.action,"stock":step.stock_token,
                "cause":cause,"at_user_writer_address":exact_writer,
                "at_user_fallback_address":exact_fallback,"at_user_row_copy_agree":agreement,
                "ladder":ladder}));
        }
        prefix.push(token);
    }
    let opened = pass.reply.get(..job_end) == Some(&row.job)
        && pass.steps.get(job_end).is_some_and(|step| {
            step.emitted == row.home[0] && step.source == Some(row.assistant_start)
        });
    let arrived = opened && pass.reply.get(job_end..span_start) == Some(&row.home[..3]);
    let exact = arrived && pass.reply.get(span_start..span_end) == Some(&row.home[3..]);
    let home = sites.iter().filter(|site| site["site"] == "home");
    let full = |field| exact && home.clone().all(|site| site[field] == true);
    Ok(
        json!({"discarded":pass.discarded,"opened":opened,"arrived":arrived,
        "home_surface":exact,"full_writer_address":full("at_user_writer_address"),
        "full_fallback_copy":full("at_user_fallback_address"),
        "full_current_user_copy":exact && home.clone().all(|site| {
            site["at_user_writer_address"] == true || site["at_user_fallback_address"] == true
        }),
        "all_current_user_including_agreement":exact && home.clone().all(|site| {
            site["at_user_writer_address"] == true || site["at_user_fallback_address"] == true ||
            site["at_user_row_copy_agree"] == true
        }),
        "sites":sites}),
    )
}

fn main() -> Result<()> {
    let [_, artifact, input]: [String; 3] = env::args()
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: assistant-next-fallback ARTIFACT INPUT")?;
    let model = IntegerDiscreteModel::from_bytes(&fs::read(artifact)?)?;
    if model.artifact_sha256() != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
        || model.question_reader_sha256()
            != Some("9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b")
    {
        return Err("artifact binding mismatch".into());
    }
    let reader = model.question_reader().ok_or("missing reader")?;
    let rows: Vec<Input> = serde_json::from_slice(&fs::read(input)?)?;
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        if row.home.len() < 5
            || row.passes.is_empty()
            || row.prompt.get(row.assistant_start..row.assistant_start + 3) != Some(&row.home[..3])
            || row
                .prompt
                .get(row.home_start..row.home_start + row.home.len() - 3)
                != Some(&row.home[3..])
            || row
                .passes
                .iter()
                .any(|pass| pass.reply.len() != pass.steps.len())
        {
            return Err(format!("invalid reference or recorded output for {}", row.id).into());
        }
        let passes = row
            .passes
            .iter()
            .map(|pass| audit_pass(reader, &row, pass))
            .collect::<Result<Vec<_>>>()?;
        out.push(
            json!({"id":row.id,"intent":row.intent,"pair":row.pair,"wording":row.wording,
            "cohort":row.cohort,"home_value":row.home_value,"passes":passes}),
        );
    }
    println!("{}", serde_json::to_string(&out)?);
    Ok(())
}
