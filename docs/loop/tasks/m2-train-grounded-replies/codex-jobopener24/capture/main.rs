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

const BUDGET: usize = 48;
const EOS: u32 = 1;
const JOB_OPENER: u32 = 2997;
const JOB_SUCCESSOR: u32 = 1541;

struct Expected {
    ids: Vec<u32>,
    copy: Vec<Option<usize>>,
    units: Vec<Value>,
    periods: Vec<usize>,
}

fn answer(
    codec: &ByteBpeTokenizer,
    row: &Value,
    sources: &Value,
    prompt: Option<&[u32]>,
) -> Result<Expected> {
    let mut answer = Expected {
        ids: vec![],
        copy: vec![],
        units: vec![],
        periods: vec![],
    };
    let sentences = if row["pending"] == "stop" {
        &["job", "home"][..]
    } else {
        &["job", "home", "third"]
    };
    for (sentence, name) in sentences.iter().enumerate() {
        let role = if *name == "third" { "job" } else { *name };
        let mut tokens = ids(&whole(codec, role, &row[role])?)?;
        if tokens.pop() != Some(EOS) {
            return Err("incomplete isolated sentence".into());
        }
        let source = &sources[*name];
        let mut addresses = vec![None; tokens.len()];
        if let Some(tape) = prompt {
            let [start, end]: [usize; 2] = serde_json::from_value(bounds(source))?;
            if end < start || tokens.len() != 3 + end - start + 1 {
                return Err("reference and original span lengths disagree".into());
            }
            for (i, address) in (start..=end).enumerate() {
                if tape.get(address) != tokens.get(3 + i) {
                    return Err("expected reply differs from original token at address".into());
                }
                addresses[3 + i] = Some(address);
            }
        }
        let start = answer.ids.len();
        answer.ids.extend_from_slice(&tokens);
        answer.copy.extend(addresses);
        answer.periods.push(answer.ids.len() - 1);
        let mut standalone = tokens;
        standalone.push(EOS);
        answer.units.push(
            json!({"sentence":sentence+1,"role":role,"value":row[role]["value"],
            "ids":standalone,"source":source,"output":[start,answer.ids.len()]}),
        );
    }
    if answer.ids.len() >= BUDGET || codec.encode(&codec.decode(&answer.ids)) != answer.ids {
        return Err("joined reference exceeds budget or changes tokenization".into());
    }
    answer.ids.push(EOS);
    answer.copy.push(None);
    Ok(answer)
}

fn prepare(root: &Path, design: &Path, codec: &ByteBpeTokenizer) -> Result<()> {
    fs::create_dir(root.join("scripts"))?;
    let rows = panel::make(design)?;
    let mut expected = Vec::with_capacity(rows.len());
    for row in &rows {
        let job = codec.encode(&format!(" {}", field(&row["job"], "value")?));
        let home = codec.encode(&format!(" {}", field(&row["home"], "value")?));
        if job.len() < 2 || home.len() < 2 || job[0] != home[0] || job[1] == home[1] {
            return Err(format!(
                "values require common head and distinct immediate tails for {} (job {job:?}, home {home:?})",
                row["id"],
            )
            .into());
        }
        let reply = answer(codec, row, &Value::Null, None)?;
        expected.push(json!({"id":row["id"],"expected":reply.ids,
            "expected_text":codec.decode(&reply.ids[..reply.ids.len()-1]),"periods":reply.periods}));
        write(
            root,
            &format!("scripts/{}.json", field(row, "id")?),
            &script(row),
        )?;
    }
    write(root, "manifest.json", &json!(rows))?;
    write(root, "expected-unlocated.json", &json!({"rows":expected}))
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

fn decoy_address(
    codec: &ByteBpeTokenizer,
    tape: &[u32],
    user: [usize; 2],
    home_period: usize,
    text: &str,
) -> Result<usize> {
    let [opener] = tape
        .iter()
        .enumerate()
        .filter_map(|(index, &token)| (token == JOB_OPENER).then_some(index))
        .collect::<Vec<_>>()[..]
    else {
        return Err("expected exactly one physical prompt occurrence of the opener".into());
    };
    let successor = opener + 1;
    let (before, _) = text
        .split_once(" Your")
        .ok_or("decoy has no literal opener")?;
    let before = codec.encode(&format!(" {before}"));
    let note = codec.encode(&format!(" {text}"));
    let note_start = opener
        .checked_sub(before.len())
        .ok_or("decoy starts before tape")?;
    if note_start <= home_period
        || note_start < user[0]
        || note_start + note.len() > user[1]
        || successor >= user[1]
        || tape[successor] == JOB_SUCCESSOR
        || tape.get(note_start..note_start + note.len()) != Some(note.as_slice())
        || codec.decode(&tape[opener..successor]) != " Your"
    {
        return Err(
            "decoy does not match its literal user source or lacks a divergent successor".into(),
        );
    }
    Ok(opener)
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
    let mut reference = vec![];
    let mut blind = vec![];
    let mut roles = vec![];
    let mut spans = vec![];
    let mut copy = vec![];
    let mut wrong_spans = vec![];
    let mut first_home = vec![];
    let mut pending = vec![];
    let mut swapped = vec![];
    let mut rival = vec![];
    let mut opener_reference = vec![];
    for row in design.as_array().ok_or("invalid design")? {
        let id = field(row, "id")?;
        let state = field(row, "pending")?;
        let mut prompt = Vec::new();
        let mut uranges = Vec::new();
        let mut first_prompt = Vec::new();
        let mut first_reply = Vec::new();
        let mut first_stop = Value::Null;
        let mut stock_reply = Value::Null;
        let mut stock_stop = Value::Null;
        let mut sources = json!({"job":null,"home":null,"third":null});
        let exit: u32 = fs::read_to_string(root.join(format!("exits/{id}.txt")))?
            .trim()
            .parse()?;
        if script(row) != read(root, &format!("scripts/{id}.json"))? {
            return Err("dispatched script differs from manifest".into());
        }
        let reached = if exit == 0 {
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
            {
                return Err(format!("stock identity mismatch for {id}").into());
            }
            let turns = t["turns"].as_array().ok_or("missing turns")?;
            if turns.is_empty()
                || turns.len() > 2
                || t["completed_turns"] != turns.iter().filter(|x| x["stop"] == "eos").count()
            {
                return Err(format!("invalid stock completion census for {id}").into());
            }
            let first = &turns[0];
            let first_text = field(first, "user")?;
            first_prompt = ids(&first["prompt_ids"])?;
            first_reply = verify_stop(first)?;
            let first_content =
                &first_reply[..first_reply.len() - usize::from(first_reply.last() == Some(&EOS))];
            if codec.decode(first_content) != field(first, "reply_text")? {
                return Err(format!(
                    "first reply text differs from its genuine emitted tape for {id}"
                )
                .into());
            }
            first_stop = first["stop"].clone();
            let framed = encoder
                .encode_assistant_prefix(&[Message {
                    role: "user",
                    content: first_text,
                }])
                .tokens;
            if first_prompt != framed
                || first["user"] != row["turns"][0]
                || !first_prompt.ends_with(&ASSISTANT)
            {
                return Err(format!("first user tape differs for {id}").into());
            }
            uranges.push([
                first_prompt.len()
                    - ASSISTANT.len()
                    - codec.encode(&format!(" {first_text}")).len(),
                first_prompt.len() - ASSISTANT.len(),
            ]);
            let reached = turns.len() == 2;
            if reached != (first_stop == "eos") {
                return Err(format!("second turn requires emitted first EOS for {id}").into());
            }
            if reached {
                let second = &turns[1];
                let text = field(second, "user")?;
                let reply = verify_stop(second)?;
                let reply_content = &reply[..reply.len() - usize::from(reply.last() == Some(&EOS))];
                if codec.decode(reply_content) != field(second, "reply_text")? {
                    return Err(format!(
                        "second reply text differs from its genuine emitted tape for {id}"
                    )
                    .into());
                }
                stock_reply = json!(reply);
                stock_stop = second["stop"].clone();
                let history = [&first_prompt[..], &first_reply[..]].concat();
                let tail = encoder.encode_user_prefix(text, true).tokens;
                prompt = ids(&second["prompt_ids"])?;
                if second["user"] != row["turns"][1]
                    || prompt != [&history[..], &tail[..]].concat()
                    || !tail.starts_with(&USER)
                    || !tail.ends_with(&ASSISTANT)
                {
                    return Err(format!("second tape lacks literal stock history for {id}").into());
                }
                let user = [history.len() + USER.len(), prompt.len() - ASSISTANT.len()];
                uranges.push(user);
                let job = source(codec, &prompt, user, text, &row["job"], 2)?;
                let home = source(codec, &prompt, user, text, &row["home"], 2)?;
                if job["period"].as_u64() >= home["start"].as_u64()
                    || job["punctuation_token"] != 16
                    || home["punctuation_token"] != 16
                {
                    return Err(format!("source order or periods fail for {id}").into());
                }
                spans.push(json!({"id":id,"job":bounds(&job),"home":bounds(&home)}));
                wrong_spans.push(json!({"id":id,"job":bounds(&home),"home":bounds(&job)}));
                let home_period: usize = serde_json::from_value(home["period"].clone())?;
                let decoy = decoy_address(codec, &prompt, user, home_period, field(row, "decoy")?)?;
                rival.push(json!({"id":id,"decoy_opener_index":decoy}));
                opener_reference.push(json!({"id":id,
                    "decoy_opener_index":decoy,
                    "decoy_successor_index":decoy+1,
                    "decoy_successor_token_id":prompt[decoy+1],
                    "assistant_opener_index":prompt.len(),
                    "assistant_successor_index":prompt.len()+1,
                    "assistant_successor_token_id":JOB_SUCCESSOR
                }));
                sources = json!({"job":job,"home":home,"third":job});
            }
            reached
        } else {
            false
        };
        let reply = answer(codec, row, &sources, reached.then_some(prompt.as_slice()))?;
        if reached {
            blind.push(json!({"id":id,"prompt":prompt}));
            roles.push(json!({"id":id,"role":"job"}));
            copy.push(json!({"id":id,"copy":reply.copy}));
            first_home.push(json!({"id":id,"pending":"home"}));
            pending.push(json!({"id":id,"pending":state}));
            swapped.push(json!({"id":id,"pending":if state=="stop" {"job"} else {"stop"}}));
        }
        reference.push(json!({"id":id,"pair":row["pair"],"cohort":row["cohort"],"conditions":row["conditions"],
            "role":"job","answerable":true,"reached":reached,"stock_exit":exit,
            "expected":reply.ids,"expected_text":codec.decode(&reply.ids[..reply.ids.len()-1]),
            "item_count":reply.units.len(),"expected_units":reply.units,"first_period":reply.periods[0],
            "home_period":reply.periods[1],"third_period":reply.periods.get(2),"pending":state,
            "copy":reached.then_some(reply.copy),"context":row["context"],"decoy":row["decoy"],"question":row["question"],
            "instruction":row["instruction"],"common_instruction":row["common_instruction"],
            "sources":sources,"user_ranges":uranges,"first_prompt":first_prompt,"first_reply":first_reply,
            "first_stop":first_stop,"prompt":reached.then_some(prompt),
            "stock_reply":stock_reply,"stock_stop":stock_stop}));
    }
    for (name, rows) in [
        ("reference.json", reference),
        ("blind.json", blind),
        ("roles.json", roles),
        ("spans.json", spans),
        ("ctrl-spans.json", wrong_spans),
        ("copy.json", copy),
        ("first-home.json", first_home),
        ("pending.json", pending),
        ("pending-swapped.json", swapped),
        ("rival.json", rival),
        ("opener-reference.json", opener_reference),
    ] {
        write(root, name, &json!({"rows":rows}))?;
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    match args.as_slice() {
        [_, mode, root, design] if mode == "prepare" => {
            prepare(Path::new(root), Path::new(design), &codec)
        }
        [_, mode, root] if mode == "verify" => verify(Path::new(root), &codec),
        _ => Err("usage: capture prepare ROOT DESIGN | verify ROOT".into()),
    }
}
