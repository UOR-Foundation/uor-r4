use serde_json::{json, Value};
use std::{env, fs, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const GREETING: &str = "Hello.";
const ROLES: [&str; 2] = ["job", "home"];
const OPENERS: [&str; 2] = [" Your job is", " You live in"];

fn array(value: &Value) -> Result<&Vec<Value>> {
    value.as_array().ok_or_else(|| "expected an array".into())
}

fn string(value: &Value) -> Result<&str> {
    value.as_str().ok_or_else(|| "expected a string".into())
}

fn write(root: &Path, file: &str, value: &Value) -> Result<()> {
    let mut output = serde_json::to_vec(value)?;
    output.push(b'\n');
    use std::io::Write;
    fs::File::create_new(root.join(file))?.write_all(&output)?;
    Ok(())
}

fn unique_offset(haystack: &[u32], needle: &[u32], name: &str) -> Result<usize> {
    if needle.is_empty() {
        return Err(format!("empty token span: {name}").into());
    }
    let mut offsets = haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(start, tokens)| (tokens == needle).then_some(start));
    let start = offsets
        .next()
        .ok_or_else(|| format!("missing token span: {name}"))?;
    if offsets.next().is_some() {
        return Err(format!("nonunique token span: {name}").into());
    }
    Ok(start)
}

struct Reply {
    ids: Vec<u32>,
    units: Vec<Value>,
}

fn add_sentence(
    codec: &ByteBpeTokenizer,
    suffix: &[u32],
    value: &str,
    fact: &str,
    role: usize,
    reply: &mut Reply,
) -> Result<()> {
    let opener = codec.encode(OPENERS[role]);
    let body = codec.encode(&format!(" {value}."));
    let sentence = codec.encode(&format!("{} {value}.", OPENERS[role]));
    let assertion = codec.encode(&format!(" {fact}"));
    let start = unique_offset(suffix, &assertion, fact)?;
    let period = codec.encode(".");
    if opener.len() != 3
        || body.len() <= period.len() + 1
        || period.len() != 1
        || !body.ends_with(&period)
        || !assertion.ends_with(&body)
        || sentence != [opener.as_slice(), body.as_slice()].concat()
    {
        return Err(format!("source and reply disagree on token boundaries: {fact}").into());
    }
    let body_start = start + assertion.len() - body.len();
    let decoys: Vec<_> = suffix
        .iter()
        .enumerate()
        .filter_map(|(address, id)| (*id == body[0] && address != body_start).then_some(address))
        .collect();
    let output_start = reply.ids.len();
    reply.ids.extend(sentence);
    reply.units.push(json!({
        "role": ROLES[role],
        "value": value,
        "fact": fact,
        "output_start":output_start,
        "opener":opener,
        "body":body,
        "source_start":body_start,
        "source_period":body_start + body.len() - 1,
        "decoy_offsets":decoys
    }));
    Ok(())
}

struct Panel<'a> {
    codec: &'a ByteBpeTokenizer,
    protocol: DialogueProtocol,
    root: &'a Path,
    first_prompt: Vec<u32>,
    rows: Vec<Value>,
}

impl Panel<'_> {
    fn add(
        &mut self,
        labels: Value,
        second: String,
        facts: [&str; 2],
        values: [&str; 2],
        sequence: &[usize],
    ) -> Result<()> {
        let id = blake3::hash(format!("{GREETING}\n{second}").as_bytes())
            .to_hex()
            .to_string();
        let suffix = self
            .protocol
            .bind(self.codec)?
            .encode_user_prefix(&second, true)
            .tokens;
        let mut answer = Reply {
            ids: Vec::new(),
            units: Vec::new(),
        };
        for &role in sequence {
            add_sentence(
                self.codec,
                &suffix,
                values[role],
                facts[role],
                role,
                &mut answer,
            )?;
        }
        let text = self.codec.decode(&answer.ids);
        if self.codec.encode(&text) != answer.ids
            || answer.ids.contains(&self.protocol.eos_id)
            || answer.ids.len() + 1 > 48
        {
            return Err(format!("invalid gold reply: {id}").into());
        }
        answer.ids.push(self.protocol.eos_id);
        write(
            self.root,
            &format!("scripts/{id}.json"),
            &json!({
                "schema":"uor-r4.chat-script/1","turns":[{"user":GREETING},{"user":second}]
            }),
        )?;
        let mut row = labels;
        row["id"] = json!(id);
        row["turns"] = json!([GREETING, second]);
        row["expected"] = json!(answer.ids);
        row["expected_text"] = json!(text);
        row["units"] = json!(answer.units);
        row["first_prompt"] = json!(self.first_prompt);
        row["second_suffix"] = json!(suffix);
        self.rows.push(row);
        Ok(())
    }
}

fn roles(panel: &mut Panel<'_>, design: &Value) -> Result<()> {
    for (fact, pair) in array(&design["values"])?.iter().enumerate() {
        for swap in 0..2 {
            let values = [string(&pair[swap])?, string(&pair[1 - swap])?];
            for order in 0..2 {
                for word in array(&design["wordings"])? {
                    let wording = string(&word["name"])?;
                    let job = format!("{} {}.", string(&word["facts"][0])?, values[0]);
                    let home = format!("{} {}.", string(&word["facts"][1])?, values[1]);
                    let facts = [job.as_str(), home.as_str()];
                    for (role, name) in ROLES.iter().enumerate() {
                        let ask = string(&word["questions"][role])?;
                        let second = format!("{} {} {ask}", facts[order], facts[1 - order]);
                        panel.add(
                            json!({
                                "cohort":"roles","wording":wording,"style":word["style"],
                                "fact":fact,"swap":swap,"order":order,"role":name,"question":ask,
                                "pair":format!("roles-{fact}-{swap}-{order}-{wording}")
                            }),
                            second,
                            facts,
                            values,
                            &[role],
                        )?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn long(panel: &mut Panel<'_>, design: &Value) -> Result<()> {
    let question = "What is my current job?";
    for (fact, pair) in array(&design["values"])?.iter().enumerate() {
        let values = [string(&pair[0])?, string(&pair[1])?];
        let job = format!("My current job is {}.", values[0]);
        let home = format!("I currently live in {}.", values[1]);
        let facts = [job.as_str(), home.as_str()];
        let left = panel.codec.encode(&format!(" {}", values[0]));
        let right = panel.codec.encode(&format!(" {}", values[1]));
        let same_head = left.first() == right.first();
        if left.len() <= 1
            || right.len() <= 1
            || same_head != (fact < 4)
            || (same_head && left[1] == right[1])
        {
            return Err(format!("incorrect first-token contrast in long fact {fact}").into());
        }
        for word in array(&design["wordings"])? {
            let wording = string(&word["name"])?;
            let common = string(&word["common"])?;
            for role in ["stop", "home"] {
                let ending = string(&word[role])?;
                let second = format!(
                    "{job} {home} A thank-you note says: Your help is appreciated. \
                    The label reads: Your job title goes here. {common} {ending} {question}"
                );
                let sequence = if role == "stop" {
                    &[0, 1, 0][..]
                } else {
                    &[0, 1, 0, 1][..]
                };
                panel.add(
                    json!({
                        "cohort":"long","fact":fact,"role":role,"style":if same_head {"same_token"} else {"separate_words"},
                        "wording":wording,"question":question,"pair":format!("long-{fact}-{wording}")
                    }),
                    second, facts, values, sequence,
                )?;
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, design, output] = args.as_slice() else {
        return Err("usage: panel-targets TOKENIZER DESIGN OUTPUT".into());
    };
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let mut first_prompt = vec![protocol.bos_id];
    first_prompt.extend(
        protocol
            .bind(&codec)?
            .encode_user_prefix(GREETING, false)
            .tokens,
    );
    let design: Value = serde_json::from_slice(&fs::read(design)?)?;
    for (name, target_count) in [("roles", 128), ("long", 64)] {
        let root = Path::new(output).join(name);
        fs::create_dir(&root)?;
        fs::create_dir(root.join("scripts"))?;
        let mut panel = Panel {
            codec: &codec,
            protocol: protocol.clone(),
            root: &root,
            first_prompt: first_prompt.clone(),
            rows: Vec::new(),
        };
        if name == "roles" {
            roles(&mut panel, &design[name])?;
        } else {
            long(&mut panel, &design[name])?;
        }
        if panel.rows.len() != target_count {
            return Err(format!("wrong number of {name} replies").into());
        }
        write(&root, "reference.json", &json!(panel.rows))?;
    }
    Ok(())
}
