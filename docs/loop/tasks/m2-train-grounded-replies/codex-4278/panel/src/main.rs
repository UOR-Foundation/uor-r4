use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs, io, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol},
    ByteBpeTokenizer,
};

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

fn check(ok: bool, what: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, what).into())
    }
}

fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn write(path: &Path, value: &Value) -> Result<()> {
    let mut bytes = serde_json::to_vec(value)?;
    bytes.push(b'\n');
    Ok(fs::write(path, bytes)?)
}

fn string<'a>(row: &'a Value, key: &str) -> Result<&'a str> {
    row[key]
        .as_str()
        .ok_or_else(|| format!("missing string {key} in {}", row["id"]).into())
}

fn ids(value: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn text_ids(tokens: &[u32]) -> Vec<u8> {
    tokens.iter().flat_map(|id| id.to_le_bytes()).collect()
}

fn other_role(role: &str) -> Result<&str> {
    match role {
        "home" => Ok("job"),
        "job" => Ok("home"),
        _ => Err(format!("unknown requested role {role}").into()),
    }
}

fn pending_name(horizon: usize) -> Result<&'static str> {
    match horizon {
        3 => Ok("stop"),
        4 => Ok("continue"),
        _ => Err(format!("unknown horizon {horizon}").into()),
    }
}

fn whole_word_offsets(haystack: &str, needle: &str) -> Vec<usize> {
    let haystack = haystack.to_ascii_lowercase();
    haystack
        .match_indices(needle)
        .filter_map(|(start, _)| {
            let bytes = haystack.as_bytes();
            let end = start + needle.len();
            let starts_word = start == 0 || !bytes[start - 1].is_ascii_alphanumeric();
            let ends_word = end == bytes.len() || !bytes[end].is_ascii_alphanumeric();
            (starts_word && ends_word).then_some(start)
        })
        .collect()
}

fn span(start: usize, len: usize) -> Value {
    json!({"start":start, "end":start+len})
}

fn unique_offset(text: &str, phrase: &str) -> Result<usize> {
    let mut hits = text.match_indices(phrase);
    let (start, _) = hits
        .next()
        .ok_or_else(|| format!("missing registered literal {phrase}"))?;
    check(hits.next().is_none(), "ambiguous registered literal")?;
    Ok(start)
}

fn inherited_nouns(family: &str, wrapper: &str) -> Result<(&'static str, &'static str)> {
    let nouns = match family {
        "binding-desk" => ("excerpt", "caption"),
        "catalog-slip" if wrapper == "negated" => ("wording", "heading"),
        "catalog-slip" => ("quotation", "heading"),
        "dispatch-draft" => ("passage", "margin"),
        "gallery-proof" => ("citation", "label"),
        "index-entry" => ("inscription", "tag"),
        "notes-copy" => ("specimen", "footer"),
        "office-card" => ("sample", "legend"),
        "register-proof" => ("speech", "greeting"),
        _ => return Err(format!("unknown inherited family {family}").into()),
    };
    Ok(nouns)
}

fn binding(
    text: &str,
    qualifier: &str,
    active: &str,
    inactive: &str,
    take: bool,
    role: &str,
    pending: &str,
) -> Result<Value> {
    check(text.is_ascii(), "panel byte-offset contract is ASCII")?;
    let base = unique_offset(text, qualifier)?;
    let active_hits = whole_word_offsets(qualifier, active);
    let inactive_hits = whole_word_offsets(qualifier, inactive);
    check(
        active_hits.len() == 2 && inactive_hits.len() == 2,
        "expected exactly two mentions of each scope referent",
    )?;
    let active_span = span(base + active_hits[0], active.len());
    let inactive_span = span(base + inactive_hits[0], inactive.len());
    let (affirmed, excluded) = if take {
        (active_span, inactive_span)
    } else {
        (inactive_span, active_span)
    };
    Ok(json!({
        "affirmed":affirmed, "excluded":excluded,
        "referenced":span(base + active_hits[1], active.len()),
        "first_role":role, "pending":pending
    }))
}

fn build_teachers(
    fact_spans: &[Value],
    base: &[u32],
    role: &str,
    horizon: usize,
    eos: u32,
    codec: &ByteBpeTokenizer,
) -> Result<Value> {
    let rival = other_role(role)?;
    let mut units = Vec::new();
    let mut tokens = Vec::new();
    let mut decision = None;
    for i in 0..horizon {
        let wanted = if i % 2 == 0 { role } else { rival };
        let unit = fact_spans
            .iter()
            .find(|unit| unit["role"] == wanted)
            .ok_or("missing fact span")?;
        let mut unit = unit.clone();
        let source = unit["source_start"].as_u64().ok_or("missing source")? as usize;
        let period = unit["source_period"].as_u64().ok_or("missing period")? as usize;
        let body = ids(&unit["body"])?;
        check(
            base.get(source..=period) == Some(body.as_slice()),
            "source body differs from actual suffix",
        )?;
        unit["output_start"] = json!(tokens.len());
        tokens.extend(ids(&unit["opener"])?);
        tokens.extend(body);
        units.push(unit);
        if i == 2 {
            decision = Some(tokens.len());
        }
    }
    let expected_text = codec.decode(&tokens);
    tokens.push(eos);
    check(
        tokens.len() <= 48,
        "registered positive teacher exceeds 48 tokens",
    )?;
    Ok(json!({
        "expected":tokens, "expected_text":expected_text, "units":units,
        "decision_offset":decision, "requested_role":role,
        "requested_horizon":horizon, "pending":pending_name(horizon)?
    }))
}

fn add_teachers(row: &mut Value, codec: &ByteBpeTokenizer, eos: u32) -> Result<()> {
    let suffix = ids(&row["second_suffix"])?;
    let role = string(row, "requested_role")?;
    let horizon = row["requested_horizon"].as_u64().ok_or("missing horizon")? as usize;
    let fact_spans = row["fact_spans"].as_array().ok_or("missing fact spans")?;
    let nominal = build_teachers(fact_spans, &suffix, role, horizon, eos, codec)?;
    let role_swap = build_teachers(fact_spans, &suffix, other_role(role)?, horizon, eos, codec)?;
    let pending_swap = build_teachers(fact_spans, &suffix, role, 7 - horizon, eos, codec)?;
    if row["admission"] == "take" && row.get("expected").is_some() {
        for key in ["expected", "expected_text", "units", "decision_offset"] {
            check(
                row[key] == nominal[key],
                &format!("frozen {} teacher disagrees for {}", key, row["id"]),
            )?;
        }
    }
    row["effective_grounded"] = json!({
        "nominal":nominal, "role-swap":role_swap, "pending-swap":pending_swap
    });
    Ok(())
}

fn prompt_hash(prompt: &Value) -> Result<String> {
    Ok(format!("{:x}", Sha256::digest(text_ids(&ids(prompt)?))))
}

fn inherited(
    row: &mut Value,
    stock: &Value,
    fold: usize,
    missing: bool,
    codec: &ByteBpeTokenizer,
    protocol: &DialogueProtocol,
    encoder: &DialogueEncoder<'_>,
) -> Result<()> {
    let text = row["turns"][1].as_str().ok_or("missing second user turn")?;
    let qualifier = string(row, "qualifier")?;
    let (active, inactive) = inherited_nouns(string(row, "family")?, string(row, "wrapper")?)?;
    let role = string(row, "requested_role")?;
    let horizon = row["requested_horizon"].as_u64().ok_or("missing horizon")? as usize;
    let gold = binding(
        text,
        qualifier,
        active,
        inactive,
        row["admission"] == "take",
        role,
        pending_name(horizon)?,
    )?;

    let clean = string(row, "command")?.trim_matches('"');
    let split = clean.rfind(". ").ok_or("missing completion sentence")? + 2;
    let command_start = unique_offset(text, clean)?;
    let (suffix, user) = encoder.encode_user_prefix_with_range(text, true);
    check(
        json!(suffix.tokens) == row["second_suffix"],
        "current codec does not bind frozen suffix",
    )?;
    check(user.is_some(), "actual second-user token range missing")?;
    let first = row["turns"][0].as_str().ok_or("missing first user turn")?;
    check(
        json!([
            vec![protocol.bos_id],
            encoder.encode_user_prefix(first, false).tokens
        ]
        .concat())
            == row["first_prompt"],
        "frozen first prompt differs from protocol encoder",
    )?;
    let mut tape = ids(&stock["earlier"]["prompt"])?;
    tape.extend(ids(&stock["earlier"]["ids"])?);
    tape.extend(suffix.tokens);
    check(
        json!(tape) == stock["prompt"]
            && stock["earlier"]["prompt"] == row["first_prompt"]
            && stock["earlier"]["stop"] == "eos"
            && stock["earlier"]["ids"].as_array().and_then(|i| i.last())
                == Some(&json!(protocol.eos_id)),
        "stock reference does not include generated first-turn history",
    )?;
    if missing {
        check(
            row["admission"] == "take",
            "previously unobserved TAKE is not a positive",
        )?;
    }
    let pending_phrase = span(command_start + split, clean.len() - split);
    row["role_phrase"] = span(command_start, split - 1);
    row["pending_phrase"] = pending_phrase;
    row["gold_binding"] = gold;
    row["fold"] = json!(fold);
    row["stock"] = stock.clone();
    row["prior_take_unobserved"] = json!(missing);
    add_teachers(row, codec, protocol.eos_id)
}

fn emit_rows(base: &Path, rows: &[Value], stock_bound: bool) -> Result<()> {
    fs::create_dir(base)?;
    let scripts = base.join("scripts");
    fs::create_dir(&scripts)?;
    let states = base.join("states");
    let arms = [
        "correct",
        "scope-swap",
        "role-swap",
        "pending-swap",
        "invalid",
    ];
    if stock_bound {
        fs::create_dir(&states)?;
        for arm in arms {
            fs::create_dir(states.join(arm))?;
        }
    }
    let mut enrollment = String::new();
    let mut job_rows = String::new();
    for row in rows {
        let id = string(row, "id")?;
        let turns = row["turns"].as_array().ok_or("missing literal turns")?;
        check(turns.len() == 2, "expected exactly two literal user turns")?;
        let script = json!({
            "schema":"uor-r4.chat-script/1",
            "turns":turns.iter().map(|user| json!({"user":user})).collect::<Vec<_>>()
        });
        write(&scripts.join(format!("{id}.json")), &script)?;
        enrollment.push_str(&format!("{id}\n"));
        job_rows.push_str(&format!("{}\t{id}\n", row["fold"]));
        if !stock_bound || row["gold_binding"].is_null() {
            continue;
        }
        let gold = &row["gold_binding"];
        for arm in arms {
            let mut state = gold.clone();
            state["prompt_sha256"] = json!(prompt_hash(&row["stock"]["prompt"])?);
            match arm {
                "correct" => {}
                "scope-swap" => {
                    state["affirmed"] = gold["excluded"].clone();
                    state["excluded"] = gold["affirmed"].clone();
                }
                "role-swap" => {
                    state["first_role"] = json!(other_role(string(gold, "first_role")?)?)
                }
                "pending-swap" => {
                    state["pending"] = json!(if gold["pending"] == "stop" {
                        "continue"
                    } else {
                        "stop"
                    });
                }
                "invalid" => state["referenced"] = gold["affirmed"].clone(),
                _ => unreachable!(),
            }
            write(&states.join(arm).join(format!("{id}.json")), &state)?;
        }
    }
    fs::write(base.join("ids.txt"), enrollment)?;
    fs::write(base.join("jobs.tsv"), job_rows)?;
    write(&base.join("reference.json"), &json!(rows))
}

#[path = "../../counterbalance/design.rs"]
mod counterbalance;
mod natural;

fn prepare(args: &[String]) -> Result<()> {
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[0])?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_version(&codec, 2)?;
    let encoder = protocol.bind(&codec)?;
    let compiled = Path::new(&args[1]);
    let comparison = Path::new(&args[2]);
    let regress_input = Path::new(&args[3]);
    let prior = read(Path::new(&args[4]))?;
    let base = Path::new(&args[5]);
    let dev_old = read(&comparison.join("dev/readback.json"))?;
    let controls_old = read(&comparison.join("regress/readback.json"))?;
    let previous_rows = dev_old["rows"]
        .as_array()
        .ok_or("missing frozen stock rows")?;
    let absent = prior["conditional_perfect_admission"]["unknown_takes"]
        .as_array()
        .ok_or("missing prior TAKE panel")?;
    check(
        absent.len() == 36,
        "expected 36 previously unobserved TAKE cases",
    )?;
    let mut rows = Vec::new();
    for fold in 0..8 {
        let directory = compiled.join(format!("fold-{fold}/held"));
        let frozen = read(&directory.join("reference.json"))?;
        let frozen = frozen.as_array().ok_or("missing enrollment array")?;
        let enrolled = fs::read_to_string(directory.join("runtime-ids.txt"))?;
        check(
            frozen.len() == 64 && enrolled.lines().count() == 64,
            "invalid fold size",
        )?;
        for (value, id) in frozen.iter().zip(enrolled.lines()) {
            check(
                value["id"] == id && value["family_id"] == fold,
                "held fold identity changed",
            )?;
            let old = previous_rows
                .iter()
                .find(|old| old["id"] == id)
                .ok_or("stock enrollment absent")?;
            check(
                old["expected_admission"] == value["admission"],
                "stock enrollment target differs",
            )?;
            let mut row = value.clone();
            inherited(
                &mut row,
                &old["stock"],
                fold,
                absent.contains(&value["id"]),
                &codec,
                &protocol,
                &encoder,
            )?;
            let script = read(&directory.join("scripts").join(format!("{id}.json")))?;
            check(
                script["turns"] == json!([{"user":row["turns"][0]},{"user":row["turns"][1]}]),
                "frozen literal script mismatch",
            )?;
            rows.push(row);
        }
    }
    check(
        rows.iter()
            .filter(|r| r["prior_take_unobserved"] == true)
            .count()
            == 36,
        "incomplete 36-case TAKE audit",
    )?;
    check(
        rows.iter()
            .filter(|r| r["admission"] == "defer" && r["stock"]["stop"] == "max_tokens")
            .count()
            == 100,
        "expected 100 historical DEFER cap hits",
    )?;
    let source = read(&regress_input.join("reference.json"))?;
    let mut controls = Vec::new();
    let regs = controls_old["rows"]
        .as_array()
        .ok_or("missing original 16 controls")?;
    for reference in source.as_array().ok_or("missing regression reference")? {
        let mut row = reference.clone();
        let id = string(&row, "id")?;
        let old = regs
            .iter()
            .find(|old| old["id"] == id)
            .ok_or("stock regression row missing")?;
        row["stock"] = old["stock"].clone();
        row["fold"] = json!(8);
        row["admission"] = json!("defer");
        row["first_prompt"] = old["stock"]["earlier"]["prompt"].clone();
        let offset = ids(&old["stock"]["earlier"]["prompt"])?.len()
            + ids(&old["stock"]["earlier"]["ids"])?.len();
        row["second_suffix"] = json!(&ids(&old["stock"]["prompt"])?[offset..]);
        controls.push(row);
    }
    check(
        controls.len() == 16,
        "historical control population changed",
    )?;
    let natural_rows = natural::rows(&rows, &codec, &protocol, &encoder, false)?;
    fs::create_dir(base)?;
    emit_rows(&base.join("dev"), &rows, true)?;
    emit_rows(&base.join("regress"), &controls, false)?;
    emit_rows(&base.join("natural"), &natural_rows, false)
}

fn bind_natural(args: &[String]) -> Result<()> {
    let references = read(Path::new(&args[0]))?;
    let results = read(Path::new(&args[1]))?;
    let mut rows = references
        .as_array()
        .ok_or("missing natural references")?
        .clone();
    let captures = results.as_array().ok_or("missing stock captures")?;
    check(
        rows.len() == 128 && captures.len() == 128,
        "incomplete natural stock panel",
    )?;
    for (row, capture) in rows.iter_mut().zip(captures) {
        check(
            capture["id"] == row["id"] && capture["exit"] == 0,
            "wrong or failed natural stock enrollment",
        )?;
        let run = &capture["record"];
        let earlier = &run["turns"][0];
        let later = &run["turns"][1];
        let mut tape = ids(&earlier["prompt_ids"])?;
        tape.extend(ids(&earlier["reply_ids"])?);
        tape.extend(ids(&row["second_suffix"])?);
        check(
            earlier["user"] == row["turns"][0] && earlier["prompt_ids"] == row["first_prompt"]
                && earlier["stop"] == "eos" && earlier["reply_ids"].as_array().and_then(|a| a.last()) == Some(&json!(1))
                && later["user"] == row["turns"][1] && later["prompt_ids"] == json!(tape)
                && (later["stop"] == "eos" || later["stop"] == "max_tokens"),
            "native natural stock diverged from literal protocol 2 or never reached the second turn",
        )?;
        row["stock"] = json!({
            "earlier":{"prompt":earlier["prompt_ids"], "ids":earlier["reply_ids"], "stop":earlier["stop"], "text":earlier["reply_text"]},
            "reached":true, "prompt":later["prompt_ids"], "ids":later["reply_ids"],
            "stop":later["stop"], "text":later["reply_text"]
        });
    }
    emit_rows(Path::new(&args[2]), &rows, true)
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("prepare") if args.len() == 7 => prepare(&args[1..]),
        Some("prepare-complement") if args.len() == 4 => counterbalance::prepare(&args[1..]),
        Some("bind-natural") if args.len() == 4 => bind_natural(&args[1..]),
        _ => Err("usage: bound-instruction-panel prepare CODEC DEV_PANEL OLD_COMPARISON HISTORICAL_CONTROLS PRIOR_AUDIT OUTPUT | prepare-complement CODEC ORIGINAL_PANEL OUTPUT | bind-natural REFERENCE STOCK_CAPTURE OUTPUT".into()),
    }
}
