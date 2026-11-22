#[path = "grade-release/home_factorial.rs"]
mod home_factorial;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const MODEL: &str = "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const EOS: u32 = 1;

fn load(path: impl AsRef<Path>) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}
fn ids(v: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(v.clone())?)
}
fn array(v: &Value) -> Result<&Vec<Value>> {
    v.as_array().ok_or_else(|| "expected array".into())
}
fn field<'a>(v: &'a Value, name: &str) -> Result<&'a str> {
    v[name]
        .as_str()
        .ok_or_else(|| format!("expected text field {name}").into())
}
fn indexed(v: &Value) -> Result<BTreeMap<&str, &Value>> {
    let mut out = BTreeMap::new();
    for row in array(v)? {
        if out.insert(field(row, "id")?, row).is_some() {
            return Err("duplicate ID".into());
        }
    }
    Ok(out)
}
fn first_mismatch(gold: &[u32], reply: &[u32]) -> Option<usize> {
    (0..gold.len().max(reply.len())).find(|&i| gold.get(i) != reply.get(i))
}
fn score(codec: &ByteBpeTokenizer, gold: &[u32], boundary: usize, reply: &[u32]) -> Value {
    let at = first_mismatch(gold, reply);
    let describe = |id: Option<&u32>| {
        id.map(|i| {
            if *i == EOS {
                "<EOS>".to_owned()
            } else {
                codec.decode(&[*i])
            }
        })
    };
    let correct_first = reply.starts_with(&gold[..boundary]);
    let phase = match at {
        None => "exact",
        Some(i) if i < boundary => "first_sentence",
        Some(i) if i == boundary => "after_period",
        Some(_) => "later_in_reply",
    };
    json!({"reply":reply,"text":codec.decode(reply.strip_suffix(&[EOS]).unwrap_or(reply)),
       "first":at,"phase":phase,"expected":at.and_then(|i|gold.get(i)),
       "expected_piece":describe(at.and_then(|i|gold.get(i))),"actual":at.and_then(|i|reply.get(i)),
       "actual_piece":describe(at.and_then(|i|reply.get(i))),"through_period":correct_first,
       "boundary_actual":reply.get(boundary),"boundary_correct":correct_first && reply.get(boundary)==gold.get(boundary),
       "through_text":reply.starts_with(&gold[..gold.len()-1]),"ended_eos":reply.last()==Some(&EOS),"exact":at.is_none()})
}
fn verify_baseline(old: &Value, new: &Value) -> Result<()> {
    for name in ["reply", "empty_read_retry"] {
        if old.get(name).is_none() || old[name] != new[name] {
            return Err("baseline reply or retry differs".into());
        }
    }
    let stock = array(&old["passes"])?;
    let observed = array(&new["passes"])?;
    if stock.len() != observed.len() || stock.is_empty() {
        return Err("baseline pass count".into());
    }
    for (a, b) in stock.iter().zip(observed) {
        for name in ["discarded", "missed", "empty_read", "reply", "terminal"] {
            if a.get(name).is_none() || a[name] != b[name] {
                return Err("baseline pass divergence".into());
            }
        }
        let a = array(&a["steps"])?;
        let b = array(&b["steps"])?;
        if a.len() != b.len() {
            return Err("baseline step count".into());
        }
        for (x, y) in a.iter().zip(b) {
            for name in [
                "raw",
                "proposal_raw",
                "active_before",
                "active_after",
                "attempt_source",
                "action",
            ] {
                if x.get(name).is_none() || x[name] != y[name] {
                    return Err(format!("baseline step differs: {name}").into());
                }
            }
        }
    }
    Ok(())
}
fn verify_retry(blanket: &Value, selective: &Value) -> Result<()> {
    let original = array(&blanket["passes"])?;
    let kept = array(&selective["passes"])?;
    if kept.is_empty() || kept.len() > original.len() || original.len() > 2 {
        return Err("retry topology changed outside pass selection".into());
    }
    for (old, new) in original.iter().zip(kept) {
        for key in ["steps", "reply", "empty_read", "terminal", "form_lookup"] {
            if old.get(key).is_none() || old[key] != new[key] {
                return Err(format!("policy changed generated pass field {key}").into());
            }
        }
    }
    if selective["reply"] != kept.last().unwrap()["reply"]
        || selective["empty_read_retry"] != (kept.len() == 2)
        || kept
            .iter()
            .enumerate()
            .any(|(i, pass)| pass["discarded"] != (i + 1 < kept.len()))
    {
        return Err("retry disposition does not match returned pass".into());
    }
    Ok(())
}
// Every pass starts at the original prompt. Only an earlier real entry
// intervention can explain the appearance or disappearance of a retry pass.
fn verify_home_entry(prior: &Value, candidate: &Value) -> Result<()> {
    let old = array(&prior["passes"])?;
    let new = array(&candidate["passes"])?;
    if new.is_empty()
        || new.len() > 2
        || candidate["empty_read_retry"] != (new.len() == 2)
        || candidate["reply"] != new.last().unwrap()["reply"]
        || candidate["steps"] != new.last().unwrap()["steps"]
    {
        return Err("invalid retained home-entry pass".into());
    }
    let mut changed = false;
    for (i, pass) in new.iter().enumerate() {
        if pass["discarded"] != (i + 1 < new.len()) {
            return Err("invalid home-entry pass disposition".into());
        }
        let Some(reference) = old.get(i) else {
            if changed {
                continue;
            }
            return Err("additional pass before any home entry".into());
        };
        let steps = array(&pass["steps"])?;
        let stock = array(&reference["steps"])?;
        let entry = &pass["home_entry"];
        if entry["rebased"] == true {
            let k = entry["index"].as_u64().ok_or("missing entry index")? as usize;
            let row = steps.get(k).ok_or("entry beyond reply")?;
            let original = stock.get(k).ok_or("entry beyond original pass")?;
            if steps[..k] != stock[..k]
                || row["proposal_raw"] != original["proposal_raw"]
                || row["entry"] != original["entry"]
                || row["incoming_cursor"] != original["incoming_cursor"]
                || row["source"] != entry["requested_source"]
                || row["emitted"] != entry["actual_token"]
            {
                return Err(
                    "home entry differs before intervention or selected wrong source".into(),
                );
            }
            changed = true;
        } else {
            for (key, value) in reference.as_object().ok_or("invalid prior pass")? {
                if pass.get(key) != Some(value) {
                    return Err(format!("unchanged home pass differs in {key}").into());
                }
            }
        }
    }
    if !changed && old.len() != new.len() {
        return Err("retry count changed without intervention".into());
    }
    Ok(())
}
fn main() -> Result<()> {
    let argv: Vec<_> = env::args().skip(1).collect();
    use home_factorial::Panel;
    let panel = match argv.first().map(String::as_str) {
        Some("--home-factorial") => Some(Panel::HomeFactorial),
        Some("--post-home-rows") => Some(Panel::PostHome),
        Some("--fourth-home") => Some(Panel::FourthHome),
        Some("--third-period") => Some(Panel::ThirdPeriod),
        Some("--source-witness") => Some(Panel::SourceWitness),
        Some("--relocated-carry") => Some(Panel::RelocatedCarry),
        _ => None,
    };
    if let Some(panel) = panel {
        return home_factorial::run(&argv[1..], panel);
    }
    let home_entry = argv.first().is_some_and(|flag| flag == "--home-entry");
    let (remaining, tokenizer, capture, stock, reference, pred, out) = match argv.as_slice() {
        [flag, t, c, s, r, p, o] if flag == "--retry" || home_entry => (true,t,c,s,Some(r),p,o),
        [flag, t, c, s, p, o] if flag == "--remaining" => (true,t,c,s,None,p,o),
        [t,c,s,p,o] => (false,t,c,s,None,p,o),
        _ => return Err("expected [--remaining] TOKENIZER CAPTURE STOCK PRED OUT or --retry/--home-entry TOKENIZER CAPTURE STOCK REFERENCE PRED OUT".into()),
    };
    let bytes = fs::read(tokenizer)?;
    if format!("{:x}", Sha256::digest(&bytes)) != TOKENIZER {
        return Err("tokenizer checksum".into());
    }
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("tokenizer")?;
    let capture = Path::new(capture);
    let manifest = load(capture.join("manifest.json"))?;
    let stock = load(stock)?;
    let pred = load(pred)?;
    let reference = reference.map(load).transpose()?;
    let mut reference = reference.as_ref().map(indexed).transpose()?;
    let mut stock = indexed(&stock)?;
    let mut pred = indexed(&pred)?;
    let mut seen = BTreeSet::new();
    let mut pairs: BTreeMap<String, (Value, BTreeSet<String>)> = BTreeMap::new();
    let mut records = Vec::new();
    for case in array(&manifest)? {
        let id = field(case, "id")?;
        let pair = field(case, "pair_id")?;
        let intent = field(case, "intent")?;
        let job = field(case, "job_value")?;
        let home = field(case, "home_value")?;
        let first_sentence = format!(" Your job is {job}.");
        let answer = match intent {
            "stop" => first_sentence.clone(),
            "continue" => format!("{first_sentence} You live in {home}."),
            _ => return Err("intent".into()),
        };
        let t = load(capture.join("transcripts").join(format!("{id}.json")))?;
        let turns = array(&t["turns"])?;
        if !seen.insert(id)
            || turns.is_empty()
            || turns.len() > 2
            || t["artifact_sha256"] != MODEL
            || t["tokenizer_sha256"] != TOKENIZER
            || case["role"] != "job"
            || case["first_sentence"] != first_sentence
            || case["answer"] != answer
            || case["turns"][0] != turns[0]["user"]
            || !field(&turns[0], "user")?.contains(&format!("My current job is {job}."))
            || !case["turns"][1]
                .as_str()
                .ok_or("question")?
                .contains(&format!("I currently live in {home}."))
        {
            return Err(format!("case binding: {id}").into());
        }
        let pair_state = json!([job, home, turns[0], turns.len(), case["wording"]]);
        let (state, classes) = pairs
            .entry(pair.to_owned())
            .or_insert_with(|| (pair_state.clone(), BTreeSet::new()));
        if *state != pair_state || !classes.insert(intent.to_owned()) {
            return Err(format!("unmatched pair: {pair}").into());
        }
        let first = codec.encode(&first_sentence);
        let mut gold = codec.encode(&answer);
        if first.last() != Some(&16)
            || !gold.starts_with(&first)
            || gold.contains(&EOS)
            || codec.decode(&gold) != answer
        {
            return Err("token boundary or reference".into());
        }
        gold.push(EOS);
        let k = first.len();
        let mut row = json!({"id":id,"pair_id":pair,"intent":intent,"wording":case["wording"],
            "job":job,"home":home,"gold":gold,"answer":answer,"boundary":k,"boundary_expected":gold[k],"reached":turns.len()==2});
        if turns.len() == 1 {
            if turns[0]["stop"] == "eos" {
                return Err("missing second turn".into());
            }
            records.push(row);
            continue;
        }
        let original = stock.remove(id).ok_or("missing stock")?;
        let p = pred.remove(id).ok_or("missing prediction")?;
        let prompt = ids(&turns[1]["prompt_ids"])?;
        let mut history = ids(&turns[0]["prompt_ids"])?;
        let previous = ids(&turns[0]["reply_ids"])?;
        history.extend(&previous);
        if turns[0]["stop"] != "eos"
            || previous.last() != Some(&EOS)
            || !prompt.starts_with(&history)
            || turns[1]["user"] != case["turns"][1]
            || p["prompt"] != turns[1]["prompt_ids"]
            || original["prompt"] != p["prompt"]
            || original["lexical"]["reply"] != turns[1]["reply_ids"]
        {
            return Err("ordinary history or stock mismatch".into());
        }
        if let Some(blankets) = reference.as_mut() {
            let blanket = blankets.remove(id).ok_or("missing blanket case")?;
            if blanket["prompt"] != p["prompt"] {
                return Err("retry policy prompt mismatch".into());
            }
            if home_entry {
                for name in ["baseline", "nothing", "home"] {
                    verify_home_entry(&blanket[name], &p[name])?;
                }
            } else {
                verify_baseline(&original["combined"], &blanket["baseline"])?;
                for name in ["baseline", "nothing", "home"] {
                    verify_retry(&blanket[name], &p[name])?;
                }
            }
        } else {
            verify_baseline(&original["combined"], &p["baseline"])?;
        }
        let arms = if remaining {
            let (correct, swapped) = if intent == "stop" {
                ("nothing", "home")
            } else {
                ("home", "nothing")
            };
            row["correct_state"] = json!(correct);
            row["swapped_state"] = json!(swapped);
            [
                ("baseline", "baseline"),
                ("correct", correct),
                ("swapped", swapped),
            ]
        } else {
            [
                ("baseline", "baseline"),
                ("signal", "signal"),
                ("forced", "forced"),
            ]
        };
        for (name, key) in arms {
            let arm = &p[key];
            let reply = ids(&arm["reply"])?;
            if reply.len() > 48
                || reply
                    .iter()
                    .position(|i| *i == EOS)
                    .is_some_and(|i| i + 1 != reply.len())
                || array(&arm["steps"])?.len() != reply.len()
            {
                return Err("invalid trajectory".into());
            }
            row[name] = score(&codec, &gold, k, &reply);
        }
        records.push(row);
    }
    if !stock.is_empty()
        || !pred.is_empty()
        || reference.is_some_and(|rows| !rows.is_empty())
        || pairs.values().any(|(_, classes)| classes.len() != 2)
    {
        return Err("coverage mismatch".into());
    }
    serde_json::to_writer(
        fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(out)?,
        &json!({"pairs":pairs.len(),"rows":records}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn score_stop_and_continue_at_the_same_period() -> Result<()> {
        let Some(path) = std::env::var_os("UOR_RELEASE_TEST_TOKENIZER") else {
            // Always test exact and truncated ID comparisons even outside the experiment host.
            assert_eq!(first_mismatch(&[16, 1], &[16, 1]), None);
            assert_eq!(first_mismatch(&[16, 617, 1], &[16, 1]), Some(1));
            return Ok(());
        };
        let bytes = fs::read(path)?;
        assert_eq!(format!("{:x}", Sha256::digest(&bytes)), TOKENIZER);
        let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("tokenizer")?;
        let first = codec.encode(" Your job is copper smith.");
        let mut stop = first.clone();
        stop.push(EOS);
        let mut go = codec.encode(" Your job is copper smith. You live in pine valley.");
        go.push(EOS);
        let k = first.len();
        assert!(go.starts_with(&first));
        assert_eq!(score(&codec, &go, k, &go)["exact"], true);
        assert_eq!(score(&codec, &stop, k, &stop)["exact"], true);
        for (gold, wrong) in [(&go, &stop), (&stop, &go)] {
            let r = score(&codec, gold, k, wrong);
            assert_eq!(r["first"], k);
            assert_eq!(r["phase"], "after_period");
            assert_eq!(r["boundary_correct"], false);
            assert_eq!(r["exact"], false);
        }
        let incomplete = score(&codec, &go, k, &go[..go.len() - 1]);
        assert_eq!(incomplete["boundary_correct"], true);
        assert_eq!(incomplete["through_text"], true);
        assert_eq!(incomplete["expected"], EOS);
        assert_eq!(incomplete["actual"], Value::Null);
        assert_eq!(incomplete["exact"], false);
        Ok(())
    }
}
