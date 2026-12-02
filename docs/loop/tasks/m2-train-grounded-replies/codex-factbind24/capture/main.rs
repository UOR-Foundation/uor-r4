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

fn prepare(root: &Path, codec: &ByteBpeTokenizer, bridge: bool) -> Result<()> {
    fs::create_dir(root.join("scripts"))?;
    let rows = panel::make(bridge)?;
    for r in &rows {
        let j = &r["job"];
        let h = &r["home"];
        let f = &r["foil"];
        let sources = [j, h, f]
            .into_iter()
            .filter(|m| !m.is_null())
            .map(|m| Ok(codec.encode(&format!(" {}", field(m, "value")?))))
            .collect::<Result<Vec<_>>>()?;
        if sources.iter().any(|v| v.len() < 2 || v[0] != sources[0][0])
            || sources
                .iter()
                .map(|v| v[1])
                .collect::<std::collections::BTreeSet<_>>()
                .len()
                != sources.len()
        {
            return Err("sources lack one common head and distinct immediate tails".into());
        }
        whole(codec, "job", j)?;
        whole(codec, "home", h)?;
        write(
            root,
            &format!("scripts/{}.json", field(r, "id")?),
            &script(r),
        )?;
    }
    write(root, "manifest.json", &json!(rows))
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
    let original = &tape[bounds[0]..bounds[1]];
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
    if tape[start..period] != codec.encode(&format!(" {value}"))
        || codec.decode(&tape[start..period]) != format!(" {value}")
        || codec.encode(mark) != [tape[period]]
        || period >= bounds[1]
    {
        return Err("source slice or punctuation differs".into());
    }
    Ok(
        json!({"turn":turn,"start":start,"period":period,"ids":&tape[start..period],
        "value":value,"punctuation":mark,"punctuation_token":tape[period],"role":m["role"]}),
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
        let st = row["source_turn"].as_u64().ok_or("invalid source turn")?;
        let sidx = st as usize - 1;
        let mut sources = json!({});
        let mut alternatives = json!({});
        let mut interval = json!({"id":id});
        for name in ["job", "home", "foil"] {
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
            if name != "foil" {
                alternatives[name] = whole(codec, name, m)?;
                interval[name] = if s.is_null() {
                    Value::Null
                } else {
                    json!([s["start"], s["period"]])
                };
            }
            sources[name] = s;
        }
        if reached {
            blind.push(json!({"id":id,"prompt":prompt}));
            roles.push(json!({"id":id,"role":role}));
            spans.push(interval)
        }
        let expected = alternatives[role].clone();
        let answerable = !expected.is_null();
        let expected_units = if answerable {
            json!([{"role":role,"value":row[role]["value"],"ids":&expected,"source":sources[role]}])
        } else {
            json!([])
        };
        refs.push(json!({"id":id,"pair":row["pair"],"cohort":row["cohort"],"conditions":row["conditions"],"role":role,"answerable":answerable,
            "reached":reached,"expected":expected,"alternatives":alternatives,"item_count":usize::from(answerable),"expected_units":expected_units,
            "sources":sources,"user_ranges":uranges,"first_prompt":fp,"first_reply":fr,"first_stop":first["stop"],
            "stock_reply":sr,"stock_stop":ss}));
    }
    write(root, "reference.json", &json!({"rows":refs}))?;
    write(root, "blind.json", &json!({"rows":blind}))?;
    write(root, "roles.json", &json!({"rows":roles}))?;
    write(root, "spans.json", &json!({"rows":spans}))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    let [_, mode, path] = args.as_slice() else {
        return Err("usage: capture prepare|bridge|verify ROOT".into());
    };
    let root = Path::new(path);
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    match mode.as_str() {
        "prepare" => prepare(root, &codec, false),
        "bridge" => prepare(root, &codec, true),
        "verify" => verify(root, &codec),
        _ => Err("unknown mode".into()),
    }
}
