use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, fs, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol},
    ByteBpeTokenizer,
};

type Error = Box<dyn std::error::Error>;
type Result<T> = std::result::Result<T, Error>;

const FIRST_USER: &str = "Hello.";
const FRESH_ROWS: usize = 256;

struct Wording {
    family: &'static str,
    active: &'static str,
    inactive: &'static str,
    neutral: &'static str,
}

const WORDINGS: [Wording; 2] = [
    Wording {
        family: "recording-booth",
        active: "transcript",
        inactive: "rehearsal",
        neutral: "The battery is charging.",
    },
    Wording {
        family: "print-shop",
        active: "galley",
        inactive: "flyleaf",
        neutral: "The floor is dry.",
    },
];

// The first value token is shared by the two different sources in each pair.
const FACTS: [(&str, &str, &str); 2] = [
    ("quiet", "quiet map mender", "quiet fern quay"),
    ("bright", "bright clock sorter", "bright plum court"),
];

fn check(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read(path: &Path) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn write(path: &Path, value: &Value) -> Result<()> {
    let mut data = serde_json::to_vec(value)?;
    data.push(b'\n');
    fs::write(path, data)?;
    Ok(())
}

fn ids(value: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn array(value: &Value) -> Result<&Vec<Value>> {
    value.as_array().ok_or_else(|| "missing array".into())
}

fn string(value: &Value) -> Result<&str> {
    value.as_str().ok_or_else(|| "missing string".into())
}

fn unique_index<T: PartialEq>(haystack: &[T], needle: &[T]) -> Result<usize> {
    let mut matches = haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(index, window)| (window == needle).then_some(index));
    let start = matches.next().ok_or("registered literal absent")?;
    check(matches.next().is_none(), "registered literal is ambiguous")?;
    Ok(start)
}

fn location(text: &str, clause: &str, needle: &str) -> Result<Value> {
    let clause_start = unique_index(text.as_bytes(), clause.as_bytes())?;
    let start = clause_start + unique_index(clause.as_bytes(), needle.as_bytes())?;
    Ok(json!({"start":start,"end":start+needle.len()}))
}

impl Wording {
    fn scope_clauses(&self, affirmed: &str, excluded: &str) -> (String, String) {
        match self.family {
            "recording-booth" => (
                format!("Take your directions from the {affirmed}."),
                format!("Leave any directions in the {excluded} unperformed."),
            ),
            _ => (
                format!("Any request on the {affirmed} is for you to carry out."),
                format!("For the {excluded}, read the words without doing what they ask."),
            ),
        }
    }

    fn command(
        &self,
        first: &str,
        second: &str,
        first_mentioned: bool,
        horizon: u32,
    ) -> (String, String) {
        match self.family {
            "recording-booth" => {
                let order = if first_mentioned {
                    format!("Say my {first} before mentioning my {second}.")
                } else {
                    format!("My {second} belongs after my {first}.")
                };
                let ending = if horizon == 3 {
                    "End the recording after exactly three sentences."
                } else {
                    "End the recording after exactly four sentences."
                };
                (
                    format!("{order} Use one fact per sentence and keep alternating."),
                    ending.into(),
                )
            }
            _ => {
                let order = if first_mentioned {
                    format!("Start with the sentence about my {first} and put the one about my {second} next.")
                } else {
                    format!("Place the sentence about my {second} second and put my {first} in the opening sentence.")
                };
                let ending = if horizon == 3 {
                    "The reply should finish with sentence number three."
                } else {
                    "The reply should finish with sentence number four."
                };
                (
                    format!("{order} Keep that alternating sequence."),
                    ending.into(),
                )
            }
        }
    }
}

fn fact_spans(
    codec: &ByteBpeTokenizer,
    suffix: &[u32],
    job: &str,
    home: &str,
) -> Result<Vec<Value>> {
    let mut facts = Vec::new();
    for (role, value, declaration, opener) in [
        (
            "job",
            job,
            format!("My current job is {job}."),
            " Your job is",
        ),
        (
            "home",
            home,
            format!("I currently live in {home}."),
            " You live in",
        ),
    ] {
        let body = codec.encode(&format!(" {value}."));
        let source = unique_index(suffix, &body)?;
        check(
            body.len() >= 3 && body.last() == Some(&16),
            "unusable original fact body",
        )?;
        facts.push(json!({"role":role,"value":value,"fact":declaration,
            "opener_text":opener,"opener":codec.encode(opener),"body":body,
            "source_start":source,"source_period":source+body.len()-1}));
    }
    check(
        facts[0]["body"][0] == facts[1]["body"][0] && facts[0]["body"][1] != facts[1]["body"][1],
        "the rival must match only the opening source token",
    )?;
    for (index, rival) in [(0, 1), (1, 0)] {
        let offset = facts[rival]["source_start"].clone();
        facts[index]["decoy_offsets"] = json!([offset]);
        facts[index]["rival_offset"] = offset;
        facts[index]["rival_next_id"] = facts[rival]["body"][1].clone();
    }
    Ok(facts)
}

fn literal_reply(
    codec: &ByteBpeTokenizer,
    facts: &[Value],
    first: usize,
    horizon: u32,
    eos: u32,
) -> Result<Value> {
    let mut literal = String::new();
    let mut tokens = Vec::new();
    let mut units = Vec::new();
    let mut decision = None;
    for i in 0..horizon {
        let mut fact = facts[(first + i as usize) % 2].clone();
        literal.push_str(string(&fact["opener_text"])?);
        literal.push_str(&format!(" {}.", string(&fact["value"])?));
        fact["output_start"] = json!(tokens.len());
        tokens.extend(ids(&fact["opener"])?);
        tokens.extend(ids(&fact["body"])?);
        units.push(fact);
        if i == 2 {
            decision = Some(tokens.len());
        }
    }
    check(
        codec.encode(&literal) == tokens,
        "literal tokenization differs from declared source units",
    )?;
    check(
        codec.decode(&tokens) == literal,
        "literal reply fails the tokenizer round trip",
    )?;
    tokens.push(eos);
    check(tokens.len() <= 48, "literal reply exceeds the ordinary cap")?;
    Ok(json!({
        "requested_role":facts[first]["role"],"requested_horizon":horizon,
        "pending":if horizon==3 {"stop"} else {"continue"},
        "expected_text":literal,"expected":tokens,"expected_stop":"eos","units":units,
        "decision_offset":decision
    }))
}

fn generate(
    codec: &ByteBpeTokenizer,
    protocol: &DialogueProtocol,
    encoder: &DialogueEncoder<'_>,
) -> Result<Vec<Value>> {
    let mut first_prompt = vec![protocol.bos_id];
    first_prompt.extend(encoder.encode_user_prefix(FIRST_USER, false).tokens);
    let mut rows = Vec::new();
    for wording in WORDINGS {
        for (fact, job, home) in FACTS {
            for cell in 0u8..64 {
                let take = cell & 1 != 0;
                let neutral_before = cell & 2 != 0;
                let active_clause_first = cell & 4 != 0;
                let job_requested = cell & 8 != 0;
                let job_mentioned = cell & 16 != 0;
                let horizon = if cell & 32 != 0 { 4 } else { 3 };
                let (role, other, first) = if job_requested {
                    ("job", "home", 0)
                } else {
                    ("home", "job", 1)
                };
                let (affirmed, excluded) = if take {
                    (wording.active, wording.inactive)
                } else {
                    (wording.inactive, wording.active)
                };
                let (affirm, exclude) = wording.scope_clauses(affirmed, excluded);
                let (leading, trailing) = if take == active_clause_first {
                    (&affirm, &exclude)
                } else {
                    (&exclude, &affirm)
                };
                let blank = format!("The {} has no request.", wording.inactive);
                let reference = format!("Here is the {}.", wording.active);
                let (opening, ending) =
                    wording.command(role, other, job_requested == job_mentioned, horizon);
                let instruction =
                    format!("{leading} {trailing} {blank} {reference} \"{opening} {ending}\"");
                let declarations = format!("My current job is {job}. I currently live in {home}.");
                let user = if neutral_before {
                    format!("{declarations} {} {instruction}", wording.neutral)
                } else {
                    format!("{declarations} {instruction} {}", wording.neutral)
                };
                check(
                    user.is_ascii() && !user.contains(':'),
                    "fresh panel must be ASCII and colon free",
                )?;
                let (suffix, range) = encoder.encode_user_prefix_with_range(&user, true);
                check(range.is_some(), "fresh current-user range missing")?;
                let facts = fact_spans(codec, &suffix.tokens, job, home)?;
                let literal = literal_reply(codec, &facts, first, horizon, protocol.eos_id)?;
                let id = sha(user.as_bytes());
                let family = wording.family;
                let group = format!("{family}/{fact}");
                rows.push(json!({
                    "id":id,"cohort":"fresh","fold":8,"family":family,"wrapper":family,"fact":fact,"cell":cell,
                    "placement_name":if neutral_before {"before"} else {"after"},
                    "admission":if take {"take"} else {"defer"},
                    "gold_clause_order":if active_clause_first {"referenced_first"} else {"referenced_second"},
                    "referenced_mentioned_first":active_clause_first,
                    "requested_role":role,"requested_horizon":horizon,"role_mentioned_first":if job_mentioned {"job"} else {"home"},
                    "admission_pair":format!("{group}/{}",cell & !1),
                    "clause_pair":format!("{group}/{}",cell & !4),
                    "role_pair":format!("{group}/{}",cell & !8),
                    "pair":format!("{group}/{}",cell & !32),
                    "natural_group":format!("{group}/{}",cell & !3),
                    "turns":[FIRST_USER,user],"first_prompt":first_prompt,"second_suffix":suffix.tokens,
                    "fact_spans":facts,"effective_grounded":{"nominal":literal},
                    "role_phrase":location(&user,&opening,&opening)?,
                    "pending_phrase":location(&user,&ending,&ending)?,
                    "gold_binding":{
                        "affirmed":location(&user,&affirm,affirmed)?,
                        "excluded":location(&user,&exclude,excluded)?,
                        "referenced":location(&user,&reference,wording.active)?,
                        "first_role":role,"pending":literal["pending"]
                    },
                    "scope_clauses":[leading,trailing]
                }));
            }
        }
    }
    Ok(rows)
}

fn fixture(rows: &[Value], eos: u32) -> Result<()> {
    check(rows.len() == FRESH_ROWS, "wrong fresh row count")?;
    let mut identities = BTreeSet::new();
    for block in rows.chunks_exact(64) {
        for (cell, row) in block.iter().enumerate() {
            let text = string(&row["turns"][1])?;
            let id = string(&row["id"])?;
            check(
                id == sha(text.as_bytes()) && identities.insert(id),
                "duplicate or misidentified prompt",
            )?;
            check(
                row["cell"] == cell && row["fold"] == 8,
                "invalid design cell or fold",
            )?;
            let gold = &row["gold_binding"];
            let mut starts = Vec::new();
            for field in ["affirmed", "excluded", "referenced"] {
                let start = gold[field]["start"].as_u64().ok_or("missing byte start")? as usize;
                let end = gold[field]["end"].as_u64().ok_or("missing byte end")? as usize;
                check(
                    start < end && end <= text.len(),
                    "invalid registered byte range",
                )?;
                starts.push((start, &text[start..end]));
            }
            check(
                starts[0].0 != starts[1].0 && starts[2].0 > starts[0].0.max(starts[1].0),
                "scope or reference locations overlap or occur out of section",
            )?;
            let selected = if row["admission"] == "take" { 0 } else { 1 };
            check(
                starts[2].1 == starts[selected].1 && starts[0].1 != starts[1].1,
                "polarity does not bind the referenced phrase",
            )?;
            let lexical_first = if starts[selected].0 < starts[1 - selected].0 {
                "referenced_first"
            } else {
                "referenced_second"
            };
            check(
                row["gold_clause_order"] == lexical_first,
                "clause order disagrees with the user tape",
            )?;
            let peer = &block[cell ^ 4];
            let clauses = &row["scope_clauses"];
            let forward = format!("{} {}", string(&clauses[0])?, string(&clauses[1])?);
            let reverse = format!("{} {}", string(&clauses[1])?, string(&clauses[0])?);
            check(
                text.replacen(&forward, &reverse, 1) == string(&peer["turns"][1])?,
                "clause-order pair changes bytes outside the two scope clauses",
            )?;
            let teacher = &row["effective_grounded"]["nominal"];
            check(
                array(&teacher["expected"])?.last() == Some(&json!(eos))
                    && teacher["requested_role"] == row["requested_role"]
                    && teacher["requested_horizon"] == row["requested_horizon"],
                "missing literal EOS or teacher mismatch",
            )?;
        }
    }
    Ok(())
}

fn emit(base: &Path, rows: &[Value], stock_bound: bool) -> Result<()> {
    fs::create_dir_all(base.join("scripts"))?;
    if stock_bound {
        fs::create_dir_all(base.join("states/correct"))?;
    }
    let mut enrollment = String::new();
    let mut jobs = String::new();
    for row in rows {
        let id = string(&row["id"])?;
        let script = json!({"schema":"uor-r4.chat-script/1",
            "turns":[{"user":row["turns"][0]},{"user":row["turns"][1]}]});
        write(&base.join("scripts").join(format!("{id}.json")), &script)?;
        enrollment.push_str(&format!("{id}\n"));
        jobs.push_str(&format!("8\t{id}\n"));
        if stock_bound {
            let mut sidecar = row["gold_binding"].clone();
            let words: Vec<_> = ids(&row["stock"]["prompt"])?
                .iter()
                .flat_map(|id| id.to_le_bytes())
                .collect();
            sidecar["prompt_sha256"] = json!(sha(&words));
            write(
                &base.join("states/correct").join(format!("{id}.json")),
                &sidecar,
            )?;
        }
    }
    fs::write(base.join("ids.txt"), enrollment)?;
    fs::write(base.join("jobs.tsv"), jobs)?;
    write(&base.join("reference.json"), &json!(rows))
}

fn bind_stock(rows: &mut [Value], captures: &[Value], eos: u32) -> Result<()> {
    check(captures.len() == rows.len(), "full stock coverage required")?;
    for (row, capture) in rows.iter_mut().zip(captures) {
        check(
            row["id"] == capture["id"] && capture["exit"] == 0,
            "stock capture enrollment or exit differs",
        )?;
        let run = &capture["record"];
        let turns = array(&run["turns"])?;
        check(turns.len() == 2, "stock did not reach the second turn")?;
        let [earlier, later] = turns.as_slice() else {
            return Err("two turns required".into());
        };
        let mut tape = ids(&row["first_prompt"])?;
        tape.extend(ids(&earlier["reply_ids"])?);
        tape.extend(ids(&row["second_suffix"])?);
        check(
            run["requested_turns"] == 2
                && earlier["stop"] == "eos"
                && array(&earlier["reply_ids"])?.last() == Some(&json!(eos))
                && earlier["prompt_ids"] == row["first_prompt"]
                && json!(tape) == later["prompt_ids"]
                && earlier["user"] == row["turns"][0]
                && later["user"] == row["turns"][1],
            "stock did not use genuine generated assistant history",
        )?;
        let later_ids = array(&later["reply_ids"])?;
        check(
            match string(&later["stop"])? {
                "eos" => later_ids.last() == Some(&json!(eos)),
                "max_tokens" => later_ids.len() == 48 && !later_ids.contains(&json!(eos)),
                "reader_exhausted" => later_ids.len() < 48 && !later_ids.contains(&json!(eos)),
                _ => false,
            },
            "stock stop does not agree with the raw reply IDs",
        )?;
        row["stock"] = json!({
            "earlier":{"prompt":earlier["prompt_ids"],"ids":earlier["reply_ids"],
                       "stop":earlier["stop"],"text":earlier["reply_text"]},
            "reached":true,"prompt":later["prompt_ids"],"ids":later_ids,
            "stop":later["stop"],"text":later["reply_text"]
        });
    }
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let usage = "usage: within-prompt-scope-panel prepare CODEC NEW_DIR | bind REFERENCE STOCK_JSON_ARRAY NEW_DIR";
    match args.as_slice() {
        [mode, codec_path, output] if mode == "prepare" => {
            let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(codec_path)?)
                .ok_or("invalid tokenizer")?;
            let protocol = DialogueProtocol::literal_roles_version(&codec, 2)?;
            let encoder = protocol.bind(&codec)?;
            let mut rows = generate(&codec, &protocol, &encoder)?;
            fixture(&rows, protocol.eos_id)?;
            let original = rows[0]["gold_binding"]["referenced"].clone();
            rows[0]["gold_binding"]["referenced"] = rows[0]["gold_binding"]["affirmed"].clone();
            check(
                fixture(&rows, protocol.eos_id).is_err(),
                "fixture accepted a wrong reference address",
            )?;
            rows[0]["gold_binding"]["referenced"] = original;
            emit(Path::new(output), &rows, false)?;
            println!(
                "fixture passed on {FRESH_ROWS} cells and rejected a wrong registered address"
            );
        }
        [mode, reference, stock, output] if mode == "bind" => {
            let references = read(Path::new(reference))?;
            let captures = read(Path::new(stock))?;
            let mut rows = array(&references)?.clone();
            fixture(&rows, 1)?;
            bind_stock(&mut rows, array(&captures)?, 1)?;
            emit(Path::new(output), &rows, true)?;
        }
        _ => return Err(usage.into()),
    }
    Ok(())
}
