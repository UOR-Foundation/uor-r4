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
    values: [&str; 2],
    facts: [&str; 2],
    role: usize,
    reply: &mut Reply,
) -> Result<()> {
    let value = values[role];
    let fact = facts[role];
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
    let rival_body = codec.encode(&format!(" {}.", values[1 - role]));
    let rival_fact = codec.encode(&format!(" {}", facts[1 - role]));
    let rival_fact_start = unique_offset(suffix, &rival_fact, facts[1 - role])?;
    if rival_body.len() < 3 || !rival_fact.ends_with(&rival_body) {
        return Err(format!("invalid rival source boundaries: {}", facts[1 - role]).into());
    }
    let rival_offset = rival_fact_start + rival_fact.len() - rival_body.len();
    let decoys: Vec<_> = suffix
        .iter()
        .enumerate()
        .filter_map(|(address, id)| (*id == body[0] && address != body_start).then_some(address))
        .collect();
    if decoys != [rival_offset] || suffix[rival_offset + 1] == body[1] {
        return Err(format!("nonunique equal-ID different-successor rival: {fact}").into());
    }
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
        "decoy_offsets":decoys,
        "rival_offset":rival_offset,
        "rival_next_id":suffix[rival_offset + 1],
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
            add_sentence(self.codec, &suffix, values, facts, role, &mut answer)?;
        }
        let text = self.codec.decode(&answer.ids);
        if self.codec.encode(&text) != answer.ids
            || answer.ids.contains(&self.protocol.eos_id)
            || answer.ids.len() + 1 > 48
        {
            return Err(format!(
                "invalid gold reply: {id}, {} tokens for {values:?}",
                answer.ids.len() + 1
            )
            .into());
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
        row["alternate_offset"] = answer.units[2]["output_start"].clone();
        row["home_decision_offset"] = row["alternate_offset"].clone();
        row["decision_offset"] = if answer.units.len() == 3 {
            json!(answer.ids.len() - 1)
        } else {
            answer.units[3]["output_start"].clone()
        };
        row["horizon"] = json!(answer.units.len());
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

fn generate(panel: &mut Panel<'_>, design: &Value, cohort: &str) -> Result<()> {
    let context = string(&design["context"])?;
    let question = string(&design["question"])?;
    for (fact, pair) in array(&design["values"])?.iter().enumerate() {
        let values = [string(&pair[0])?, string(&pair[1])?];
        let job = format!("My current job is {}.", values[0]);
        let home = format!("I currently live in {}.", values[1]);
        let facts = [job.as_str(), home.as_str()];
        let left = panel.codec.encode(&format!(" {}", values[0]));
        let right = panel.codec.encode(&format!(" {}", values[1]));
        if left.len() < 2 || right.len() < 2 || left[0] != right[0] || left[1] == right[1] {
            return Err(format!("no equal-ID different-successor contrast: {values:?}").into());
        }
        for order in 0..2 {
            for word in array(&design["wordings"])? {
                let wording = string(&word["name"])?;
                let endings = array(&word["endings"])?;
                if endings.len() != 2 {
                    return Err(format!("expected two action instructions: {wording}").into());
                }
                let common = string(&word["common"])?;
                let reverse = word["reverse_common"].as_str();
                for (start, directions) in [Some(common), reverse].into_iter().enumerate() {
                    let Some(directions) = directions else {
                        continue;
                    };
                    let requested_order = if start == 0 { "job-home" } else { "home-job" };
                    let route = [start, 1 - start, start, 1 - start];
                    let prefix = format!(
                        "{} {} {context} {directions}",
                        facts[order],
                        facts[1 - order]
                    );
                    let pair = format!("{cohort}-{fact}-{order}-{wording}-{requested_order}");
                    for (extra, completion) in ["stop", ROLES[route[3]]].into_iter().enumerate() {
                        let instruction = string(&endings[extra])?;
                        let second = format!("{prefix} {instruction} {question}");
                        let horizon = 3 + extra;
                        let role_pair = format!("{cohort}-{fact}-{order}-{wording}-{horizon}");
                        panel.add(
                            json!({
                                "cohort":cohort, "fact":fact, "order":order, "wording":wording,
                                "completion":completion, "requested_order":requested_order, "question":question,
                                "directions":directions, "prefix":prefix, "instruction":instruction,
                                "pair":pair, "role_pair":role_pair
                            }),
                            second,
                            facts,
                            values,
                            &route[..horizon],
                        )?;
                    }
                }
            }
        }
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, design, cohort, output] = args.as_slice() else {
        return Err("usage: panel-targets TOKENIZER DESIGN COHORT OUTPUT".into());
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
    let root = Path::new(output).join(cohort);
    fs::create_dir(&root)?;
    fs::create_dir(root.join("scripts"))?;
    let mut panel = Panel {
        codec: &codec,
        protocol,
        root: &root,
        first_prompt,
        rows: Vec::new(),
    };
    generate(&mut panel, &design[cohort], cohort)?;
    write(&root, "reference.json", &json!(panel.rows))?;
    Ok(())
}
