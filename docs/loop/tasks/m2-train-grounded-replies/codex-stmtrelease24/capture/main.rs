use serde_json::{json, Value};
use std::{env, fs, io::Write, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error + Send + Sync>>;
const TOKENIZER: &str = "/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json";
const ASSISTANT: [u32; 6] = [201, 35, 560, 652, 714, 28];
const USER: [u32; 4] = [201, 55, 2728, 28];
mod panel;
fn field<'a>(j: &'a Value, k: &str) -> Result<&'a str> {
    j[k].as_str().ok_or_else(|| format!("missing {k}").into())
}
fn ids(j: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(j.clone())?)
}
fn write(root: &Path, name: &str, j: &Value) -> Result<()> {
    let mut f = fs::File::create_new(root.join(name))?;
    serde_json::to_writer(&mut f, j)?;
    f.write_all(b"\n")?;
    Ok(())
}
fn read(root: &Path, name: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(root.join(name))?)?)
}
fn script(r: &Value) -> Value {
    json!({"schema":"uor-r4.chat-script/1","turns":[{"user":r["turns"][0]},{"user":r["turns"][1]}]})
}

fn whole(codec: &ByteBpeTokenizer, role: &str, m: &Value) -> Result<Value> {
    if m.is_null() {
        return Ok(Value::Null);
    }
    let prefix = if role == "job" {
        " Your job is"
    } else {
        " You live in"
    };
    let v = field(m, "value")?;
    let words = codec.encode(&format!("{prefix} {v}."));
    let marker = if role == "job" {
        [2997, 1541, 435]
    } else {
        [617, 2097, 315]
    };
    let mut separate = marker.to_vec();
    separate.extend(codec.encode(&format!(" {v}")));
    separate.push(16);
    if words != separate {
        return Err("canonical complete answer failed token boundaries".into());
    }
    separate.push(1);
    Ok(json!(separate))
}

fn bounds(source: &Value) -> Value {
    if source.is_null() {
        Value::Null
    } else {
        json!([source["start"], source["period"]])
    }
}

fn answer(
    codec: &ByteBpeTokenizer,
    row: &Value,
    alternatives: &Value,
    sources: &Value,
    prompt: Option<&[u32]>,
) -> Result<(Value, Vec<Option<usize>>, Vec<Value>, Option<usize>)> {
    let role = field(row, "role")?;
    if alternatives[role].is_null() {
        return Ok((Value::Null, vec![], vec![], None));
    }
    let mut requested = vec![role];
    if row["pending"] == "home" {
        requested.push("home");
    }
    let mut expected = vec![];
    let mut positions = vec![];
    let mut units = vec![];
    let mut first_period = None;
    for requested_role in requested {
        let mut one = ids(&alternatives[requested_role])?;
        let source = &sources[requested_role];
        if one.pop() != Some(1) {
            return Err("complete reference has no EOS".into());
        }
        let mut local = vec![None; one.len()];
        if let Some(tape) = prompt {
            let [start, end]: [usize; 2] = serde_json::from_value(bounds(source))?;
            if end < start || one.len() != 3 + end - start + 1 {
                return Err("reference and source lengths disagree".into());
            }
            for (offset, position) in (start..=end).enumerate() {
                if tape.get(position) != one.get(3 + offset) {
                    return Err("expected reply differs from original copy address".into());
                }
                local[3 + offset] = Some(position);
            }
        }
        let first = expected.len();
        expected.extend_from_slice(&one);
        positions.extend(local);
        first_period.get_or_insert(expected.len() - 1);
        units.push(
            json!({"role":requested_role,"value":row[requested_role]["value"],
          "ids":alternatives[requested_role],"source":source,"output":[first,expected.len()]}),
        );
    }
    if codec.encode(&codec.decode(&expected)) != expected {
        return Err("concatenated answer is not a canonical D11 tokenization".into());
    }
    expected.push(1);
    positions.push(None);
    Ok((json!(expected), positions, units, first_period))
}

fn prepare(root: &Path, codec: &ByteBpeTokenizer, cohort: &str) -> Result<()> {
    fs::create_dir(root.join("scripts"))?;
    let rows = panel::make(cohort)?;
    let mut expected_unlocated = vec![];
    for r in &rows {
        let j = &r["job"];
        let h = &r["home"];
        let sources = [j, h, &r["focal"], &r["foil"]]
            .into_iter()
            .filter(|m| !m.is_null())
            .map(|m| Ok(codec.encode(&format!(" {}", field(m, "value")?))))
            .collect::<Result<std::collections::BTreeSet<_>>>()?
            .into_iter()
            .collect::<Vec<_>>();
        if sources.iter().any(|v| v.len() < 2 || v[0] != sources[0][0])
            || sources
                .iter()
                .map(|v| v[1])
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != sources.len()
        {
            return Err(format!(
                "sources lack one common head and distinct immediate tails: {}",
                r["id"]
            )
            .into());
        }
        let alternatives = json!({"job":whole(codec, "job", j)?,"home":whole(codec, "home", h)?});
        let (expected, _, _, _) = answer(codec, r, &alternatives, &Value::Null, None)?;
        expected_unlocated.push(json!({"id":r["id"],"expected":expected}));
        write(
            root,
            &format!("scripts/{}.json", field(r, "id")?),
            &script(r),
        )?;
    }
    write(root, "manifest.json", &json!(rows))?;
    write(
        root,
        "expected-unlocated.json",
        &json!({"rows":expected_unlocated}),
    )
}

fn verify_stop(t: &Value) -> Result<Vec<u32>> {
    let w = ids(&t["reply_ids"])?;
    let valid = match field(t, "stop")? {
        "eos" => w.last() == Some(&1) && !w[..w.len() - 1].contains(&1),
        "max_tokens" => w.len() == 48 && !w.contains(&1),
        "reader_exhausted" => w.len() < 48 && !w.contains(&1),
        _ => false,
    };
    if !valid || w.len() > 48 {
        return Err("invalid emitted EOS/budget/exhaustion".into());
    }
    Ok(w)
}

fn source(
    codec: &ByteBpeTokenizer,
    tape: &[u32],
    bounds: [usize; 2],
    user: &str,
    m: &Value,
    turn: u64,
) -> Result<Value> {
    if m.is_null() {
        return Ok(Value::Null);
    }
    let original = tape
        .get(bounds[0]..bounds[1])
        .ok_or("invalid user bounds")?;
    let decoded = codec.decode(original);
    let framed = if decoded == format!(" {user}") {
        1
    } else if decoded == user {
        0
    } else {
        return Err("user range differs from original text".into());
    };
    let literal = field(m, "text")?;
    let matches = user
        .match_indices(literal)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    let [byte] = matches.as_slice() else {
        return Err("ambiguous or missing original declaration".into());
    };
    let entry = framed + byte + field(m, "head")?.len();
    let punct = entry + 1 + field(m, "value")?.len();
    let offsets = (0..=original.len())
        .map(|end| codec.decode_bytes(&original[..end]).len())
        .collect::<Vec<_>>();
    let start = bounds[0]
        + offsets
            .binary_search(&entry)
            .map_err(|_| "unaligned source entry")?;
    let period = bounds[0]
        + offsets
            .binary_search(&punct)
            .map_err(|_| "unaligned source end")?;
    let value = field(m, "value")?;
    let mark = field(m, "punctuation")?;
    if period >= bounds[1]
        || start >= period
        || tape[start..period] != codec.encode(&format!(" {value}"))
        || codec.decode(&tape[start..period]) != format!(" {value}")
        || codec.encode(mark) != [tape[period]]
    {
        return Err("source slice or punctuation differs".into());
    }
    Ok(
        json!({"turn":turn,"start":start,"period":period,"ids":&tape[start..period],
        "value":value,"punctuation":mark,"punctuation_token":tape[period],"role":m["role"],"stance":m["stance"],"text":literal}),
    )
}

fn verify(root: &Path, codec: &ByteBpeTokenizer) -> Result<()> {
    let protocol = DialogueProtocol::literal_roles_v2(codec)?;
    let encoder = protocol.bind(codec)?;
    let design = read(root, "manifest.json")?;
    let mut refs = vec![];
    let mut blind = vec![];
    let mut roles = vec![];
    let mut spans = vec![];
    let mut copy = vec![];
    let mut control_spans = vec![];
    let mut pending = vec![];
    let mut pending_swapped = vec![];
    for row in design.as_array().ok_or("invalid design")? {
        let id = field(row, "id")?;
        let role = field(row, "role")?;
        let t = read(root, &format!("transcripts/{id}.json"))?;
        if t["artifact_sha256"]
            != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
            || t["tokenizer_sha256"]
                != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
            || t["question_reader_sha256"]
                != "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b"
            || t["protocol"] != "uor-r4.literal-role-dialogue/2"
            || t["schema"] != "uor-r4.uor-chat-discrete-script/1"
            || t["requested_turns"] != 2
            || script(row) != read(root, &format!("scripts/{id}.json"))?
        {
            return Err("stock identity or script mismatch".into());
        }
        let turns = t["turns"].as_array().ok_or("missing turns")?;
        if turns.is_empty()
            || turns.len() > 2
            || t["completed_turns"] != turns.iter().filter(|x| x["stop"] == "eos").count()
        {
            return Err("invalid stock completion census".into());
        }
        let first = &turns[0];
        let ftext = field(first, "user")?;
        let fp = ids(&first["prompt_ids"])?;
        let fr = verify_stop(first)?;
        let framed = encoder
            .encode_assistant_prefix(&[Message {
                role: "user",
                content: ftext,
            }])
            .tokens;
        if fp != framed
            || first["user"] != row["turns"][0]
            || fp.last() != Some(&28)
            || !fp.ends_with(&ASSISTANT)
        {
            return Err("first user tape differs".into());
        }
        let mut uranges = vec![[
            fp.len() - ASSISTANT.len() - codec.encode(&format!(" {ftext}")).len(),
            fp.len() - ASSISTANT.len(),
        ]];
        let mut prompt = fp.clone();
        let mut sr = Value::Null;
        let mut ss = Value::Null;
        let reached = turns.len() == 2;
        if reached != (first["stop"] == "eos") {
            return Err("second turn requires physical first EOS".into());
        }
        if reached {
            let second = &turns[1];
            let stext = field(second, "user")?;
            let rr = verify_stop(second)?;
            let history = [&fp[..], &fr[..]].concat();
            let tail = encoder.encode_user_prefix(stext, true).tokens;
            prompt = ids(&second["prompt_ids"])?;
            if second["user"] != row["turns"][1]
                || prompt != [&history[..], &tail[..]].concat()
                || !tail.starts_with(&USER)
                || !tail.ends_with(&ASSISTANT)
            {
                return Err("second tape lacks literal stock history".into());
            }
            uranges.push([history.len() + USER.len(), prompt.len() - ASSISTANT.len()]);
            sr = json!(rr);
            ss = second["stop"].clone();
        }
        let st = 2;
        let sidx = 1;
        let mut sources = json!({});
        let mut alternatives = json!({});
        let mut interval = json!({"id":id});
        for name in ["job", "home", "focal", "foil"] {
            let m = &row[name];
            let s = if let Some(&bounds) = uranges.get(sidx) {
                source(
                    codec,
                    &prompt,
                    bounds,
                    row["turns"][sidx].as_str().ok_or("invalid user text")?,
                    m,
                    st,
                )?
            } else {
                Value::Null
            };
            if name == "job" || name == "home" {
                alternatives[name] = whole(codec, name, m)?;
                interval[name] = bounds(&s);
            }
            sources[name] = s;
        }
        let (expected, positions, expected_units, first_period) = answer(
            codec,
            row,
            &alternatives,
            &sources,
            reached.then_some(prompt.as_slice()),
        )?;
        let answerable = !expected.is_null();
        if reached {
            let other = if role == "job" { "home" } else { "job" };
            let control = [&sources["foil"], &sources["focal"], &sources[other]]
                .into_iter()
                .find(|s| s["punctuation"] == "." && bounds(s) != interval[role])
                .ok_or("no physical wrong-address control")?;
            if answerable
                && (control["ids"][0] != sources[role]["ids"][0]
                    || control["ids"][1] == sources[role]["ids"][1])
            {
                return Err("wrong-address control does not preserve the first token".into());
            }
            let mut wrong = interval.clone();
            wrong[role] = bounds(control);
            control_spans.push(wrong);
            blind.push(json!({"id":id,"prompt":prompt}));
            roles.push(json!({"id":id,"role":role}));
            spans.push(interval);
            copy.push(json!({"id":id,"copy":answerable.then_some(positions.clone())}));
            if let Some(state) = row["pending"].as_str() {
                pending.push(json!({"id":id,"pending":state}));
                pending_swapped
                    .push(json!({"id":id,"pending":if state=="stop" {"home"} else {"stop"}}));
            }
        }
        let observed_claim = |name: &str| {
            let mention = &row[name];
            if mention.is_null() {
                Ok(Value::Null)
            } else {
                whole(codec, field(mention, "role")?, mention)
            }
        };
        let claims = json!({"focal":observed_claim("focal")?,"foil":observed_claim("foil")?});
        refs.push(json!({"id":id,"pair":row["pair"],"cohort":row["cohort"],"conditions":row["conditions"],"role":role,"answerable":answerable,
            "reached":reached,"expected":expected,"alternatives":alternatives,"claim_tokens":claims,
            "item_count":expected_units.len(),"expected_units":expected_units,"first_period":first_period,"pending":row["pending"],
            "copy":reached.then_some(positions).filter(|_| answerable),"context":row["context"],"question":row["question"],
            "instruction":row["instruction"],"mentions":{"job":row["job"],"home":row["home"],"focal":row["focal"],"foil":row["foil"]},
            "sources":sources,"user_ranges":uranges,"first_prompt":fp,"first_reply":fr,"first_stop":first["stop"],
            "prompt":reached.then_some(prompt),
            "stock_reply":sr,"stock_stop":ss}));
    }
    write(root, "reference.json", &json!({"rows":refs}))?;
    write(root, "blind.json", &json!({"rows":blind}))?;
    write(root, "roles.json", &json!({"rows":roles}))?;
    write(root, "spans.json", &json!({"rows":spans}))?;
    write(root, "copy.json", &json!({"rows":copy}))?;
    write(root, "ctrl-spans.json", &json!({"rows":control_spans}))?;
    if !pending.is_empty() {
        write(root, "pending.json", &json!({"rows":pending}))?;
        write(
            root,
            "pending-swapped.json",
            &json!({"rows":pending_swapped}),
        )?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    let [_, mode, path] = args.as_slice() else {
        return Err("usage: capture statement|release|verify ROOT".into());
    };
    let root = Path::new(path);
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    match mode.as_str() {
        "statement" | "release" => prepare(root, &codec, mode),
        "verify" => verify(root, &codec),
        _ => Err("unknown mode".into()),
    }
}
