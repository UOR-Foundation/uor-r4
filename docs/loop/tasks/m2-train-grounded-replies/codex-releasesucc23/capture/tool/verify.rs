use super::*;
use std::collections::{BTreeMap, BTreeSet};
use uor_r4_tokenizer::dialogue::Message;

struct Segment<'a> {
    tokens: &'a [u32],
    text: &'a str,
    text_start: usize,
    ends: Vec<usize>,
    base: usize,
}

fn locate(text: &str, literal: &str) -> Result<usize> {
    let matches: Vec<_> = text
        .match_indices(literal)
        .filter(|(at, _)| {
            let following = at + literal.len();
            let before = at.checked_sub(1).and_then(|i| text.as_bytes().get(i));
            let after = text.as_bytes().get(following);
            !before.is_some_and(u8::is_ascii_alphanumeric)
                && !after.is_some_and(u8::is_ascii_alphanumeric)
        })
        .map(|(index, _)| index)
        .collect();
    match matches.as_slice() {
        [offset] => Ok(*offset),
        _ => Err(format!("missing or ambiguous literal {literal:?} in {text:?}").into()),
    }
}

impl<'a> Segment<'a> {
    fn new(
        codec: &ByteBpeTokenizer,
        tokens: &'a [u32],
        text: &'a str,
        base: usize,
    ) -> Result<Self> {
        let decoded = codec.decode(tokens);
        let text_start = locate(&decoded, text)?;
        if !decoded[..text_start].ends_with("User: ") {
            return Err("missing literal user frame".into());
        }
        let ends = (0..=tokens.len())
            .map(|end| codec.decode_bytes(&tokens[..end]).len())
            .collect();
        Ok(Self {
            tokens,
            text,
            text_start,
            ends,
            base,
        })
    }

    fn span(&self, at: usize, text: &str) -> Result<Value> {
        let end = at + text.len();
        if self.text.get(at..end) != Some(text) {
            return Err("byte span fails source reconstruction".into());
        }
        let start_token = self.ends.partition_point(|n| *n <= self.text_start + at) - 1;
        let end_token = self.ends.partition_point(|n| *n < self.text_start + end);
        Ok(json!({
            "text":text, "byte_range":[at,end], "token_range":[self.base+start_token,self.base+end_token],
            "ids":&self.tokens[start_token..end_token]
        }))
    }

    fn candidate(&self, at: usize, literal: &str, value: &str) -> Result<Value> {
        let span = self.span(at, literal)?;
        let start = span["token_range"][0].as_u64().ok_or("token start")? as usize;
        let end = span["token_range"][1].as_u64().ok_or("token end")? as usize;
        // The literal protocol's content tape includes the space after `User:`.
        let first_byte = self.text_start + at - self.ends[start - self.base];
        let last_byte = self.text_start + at + literal.len() - self.ends[end - self.base - 1];
        let native_span = json!({
            "byte_start": at + 1, "byte_end": at + literal.len() + 1,
            "token_start": start, "token_end": end, "token_ids": span["ids"],
            "byte_first_in_token": first_byte, "byte_end_in_last_token": last_byte,
        });
        Ok(json!({"span":span,"native_span":native_span,"value":value}))
    }

    fn source(&self, codec: &ByteBpeTokenizer, head: &str, value: &str) -> Result<Value> {
        let entry_byte = self.text_start + locate(self.text, head)? + head.len();
        let period_byte = entry_byte + 1 + value.len();
        let entry = self
            .ends
            .binary_search(&entry_byte)
            .map_err(|_| "source entry is not a token boundary")?;
        let period = self
            .ends
            .binary_search(&period_byte)
            .map_err(|_| "source period is not a token boundary")?;
        if entry >= period || self.tokens.get(period) != Some(&PERIOD) {
            return Err("source has no value or exact period".into());
        }
        let source_ids = &self.tokens[entry..period];
        let standalone_space = codec.decode_bytes(&source_ids[..1]) == b" ";
        let value_start = entry + usize::from(standalone_space);
        if value_start >= period || codec.decode(source_ids) != format!(" {value}") {
            return Err("source does not decode to its exact declared value".into());
        }
        Ok(json!({
            "entry_start":self.base+entry, "value_start":self.base+value_start, "value_end":self.base+period,
            "period_at":self.base+period, "standalone_space":standalone_space, "ids":source_ids, "value":value
        }))
    }
}

pub fn condition(
    codec: &ByteBpeTokenizer,
    tail: &[u32],
    text: &str,
    base: usize,
    manifest: &Value,
) -> Result<Value> {
    let segment = Segment::new(codec, tail, text, base)?;
    let periods: Vec<_> = tail
        .iter()
        .enumerate()
        .filter(|(_, token)| **token == PERIOD)
        .map(|(i, _)| i + base)
        .collect();
    if periods.len() != 5 || !text.ends_with('?') {
        return Err(format!(
            "expected five period tokens and final question: {}",
            manifest["id"]
        )
        .into());
    }

    let mut labels = manifest["conditions"].clone();
    let clauses = labels["clauses"]
        .as_array_mut()
        .ok_or("condition clauses missing")?;
    let mut adjudication = None;
    for (slot, clause) in clauses.iter_mut().enumerate() {
        let activity = field(clause, "activity")?.to_owned();
        let label_relation = manifest["conditions"]["clauses"][slot]["relation"].as_str();
        let mut candidate_spans = clause["candidate_spans"].clone();
        let spans = clause["spans"]
            .as_object_mut()
            .ok_or("missing clause spans")?;
        let candidate = spans["clause"]
            .as_str()
            .ok_or("missing clause literal")?
            .to_owned();
        let start = locate(text, &candidate)?;
        for literal in spans.values_mut() {
            if let Some(literal_text) = literal.as_str() {
                *literal = segment.span(start + locate(&candidate, literal_text)?, literal_text)?;
            }
        }
        let written = &spans["clause"]["token_range"];
        let at = written[0].as_u64().ok_or("clause starting address")? as usize;
        if written[1] != periods[slot + 2] + 1
            || at <= periods[slot + 1]
            || at > periods[slot + 1] + 2
        {
            return Err("candidate span escapes its physical clause slot".into());
        }
        let command_at = spans["action"]["byte_range"][0].as_u64();
        for name in [
            "opening",
            "relation",
            "target",
            "referent_supply",
            "owned_negator",
            "qualifier_negative",
        ] {
            if let Some(operand_end) = spans[name]["byte_range"][1].as_u64() {
                if command_at.is_some_and(|action| action <= operand_end) {
                    return Err("predicate constituent overlaps action body".into());
                }
            }
        }
        for name in ["referent_supply", "relation"] {
            let span = &spans[name];
            if let Some(literal) = span["text"].as_str() {
                if codec.decode(&ids(&span["ids"])?).trim() != literal {
                    return Err(
                        format!("covering tokens escape the {name} literal {literal:?}").into(),
                    );
                }
            }
        }

        if candidate_spans.is_null() {
            let known_relation = label_relation.or_else(|| {
                let primary = manifest["conditions"]["clauses"]
                    .as_array()?
                    .iter()
                    .find(|other| other["activity"] == "primary")?;
                primary["relation"].as_str()
            });
            candidate_spans = json!({
                "referents": spans["referent_supply"]["text"].as_str()
                    .map(|text| json!({"span":text,"value":"opening"})).into_iter().collect::<Vec<_>>(),
                "relations": spans["relation"]["text"].as_str().zip(known_relation)
                    .map(|(text,value)| json!({"span":text,"value":value})).into_iter().collect::<Vec<_>>(),
            });
        }
        let enclosure = spans["qualifier"]["text"].as_str().unwrap_or(&candidate);
        let enclosure_start = start + locate(&candidate, enclosure)?;
        for kind in ["referents", "relations"] {
            for expected in candidate_spans[kind]
                .as_array_mut()
                .ok_or("candidate list")?
            {
                let literal = field(expected, "span")?;
                *expected = segment.candidate(
                    enclosure_start + locate(enclosure, literal)?,
                    literal,
                    field(expected, "value")?,
                )?;
            }
        }
        if activity == "primary" {
            let condition = field(&manifest["conditions"], "condition")?;
            let scope = match condition {
                "prohibition" | "unsafe_double_negative" | "interrupted_referent" => "rejected",
                "absent" => "absent",
                _ => "accepted",
            };
            let refs = rows(&candidate_spans["referents"])?;
            let rels = rows(&candidate_spans["relations"])?;
            let expects_count = !spans["target"].is_null();
            let status = if scope != "accepted" {
                "not_reached"
            } else if refs.len() > 1 || rels.len() > 1 {
                "multiple_candidates"
            } else if refs.is_empty() || rels.is_empty() {
                "zero_candidates"
            } else if !expects_count {
                "missing_native_target"
            } else {
                "bound"
            };
            adjudication = Some(json!({
                "scope":scope, "expected_unique_status":status,
                "referent_candidates":if scope == "accepted" { refs } else { &[] },
                "relation_candidates":if scope == "accepted" { rels } else { &[] },
            }));
        }
        clause["candidate_spans"] = candidate_spans;
    }
    labels["adjudication"] = adjudication.unwrap_or_else(|| {
        json!({
            "scope":"absent", "expected_unique_status":"not_reached",
            "referent_candidates":[], "relation_candidates":[],
        })
    });
    Ok(labels)
}

fn stop_check(turn: &Value, ids: &[u32]) -> bool {
    let Some((last, body)) = ids.split_last() else {
        return false;
    };
    !body.contains(&EOS)
        && ids.len() <= CAP
        && match turn["stop"].as_str() {
            Some("eos") => *last == EOS,
            Some("max_tokens") => *last != EOS && ids.len() == CAP,
            _ => false,
        }
}

pub fn verify(root: &Path) -> Result<()> {
    let tokenizer = codec()?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let manifest = read_json(root, "manifest.json")?;
    let design = rows(&manifest)?;
    let references = read_json(root, "reference-final.json")?;
    let references = rows(&references)?;
    let relative = read_json(root, "relative-conditions.json")?;
    let relative = rows(&relative)?;
    let exits = fs::read_to_string(root.join("exits.txt"))?;
    let passed: BTreeSet<_> = exits
        .lines()
        .filter_map(|line| line.strip_suffix(" exit status: 0"))
        .collect();
    if [
        design.len(),
        references.len(),
        relative.len(),
        passed.len(),
        exits.lines().count(),
    ] != [ROWS; 5]
    {
        return Err("capture incomplete or failed stock invocation".into());
    }

    let mut strict = Vec::new();
    let mut source_spans = Vec::new();
    let mut conditions = Vec::new();
    let mut refs_with_history = Vec::new();
    let mut histories = BTreeMap::new();
    let mut source_keys = BTreeMap::new();
    let mut readback = BTreeMap::<String, usize>::new();
    let mut max_prompt_tokens = 0;

    for ((row, reference), presealed) in design.iter().zip(references).zip(relative) {
        let id = field(row, "id")?;
        if !passed.contains(id)
            || reference["id"] != id
            || presealed["id"] != id
            || read_json(root, &format!("scripts/{id}.json"))? != script(row)
        {
            return Err(format!("script/reference binding failed for {id}").into());
        }
        let transcript = read_json(root, &format!("transcripts/{id}.json"))?;
        let transcript_turns = rows(&transcript["turns"])?;
        let [first, second] = transcript_turns else {
            return Err(format!("stock did not capture two turns for {id}").into());
        };
        if transcript["artifact_sha256"]
            != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
            || transcript["tokenizer_sha256"]
                != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
            || transcript["question_reader_sha256"]
                != "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b"
            || transcript["protocol"] != "uor-r4.literal-role-dialogue/2"
            || transcript["schema"] != "uor-r4.uor-chat-discrete-script/1"
            || transcript["requested_turns"] != 2
            || transcript["completed_turns"]
                != transcript_turns
                    .iter()
                    .filter(|t| t["stop"] == "eos")
                    .count()
            || first["user"] != row["turns"][0]
            || second["user"] != row["turns"][1]
        {
            return Err(format!("stock provenance or user envelope mismatch for {id}").into());
        }
        let first_user = field(first, "user")?;
        let second_user = field(second, "user")?;
        let first_prompt = ids(&first["prompt_ids"])?;
        let first_reply = ids(&first["reply_ids"])?;
        let prompt = ids(&second["prompt_ids"])?;
        max_prompt_tokens = max_prompt_tokens.max(prompt.len());
        let ordinary_reply = ids(&second["reply_ids"])?;
        if first["stop"] != "eos"
            || first_prompt
                != encoder
                    .encode_assistant_prefix(&[Message {
                        role: "user",
                        content: first_user,
                    }])
                    .tokens
            || !stop_check(first, &first_reply)
            || !stop_check(second, &ordinary_reply)
        {
            return Err(format!("stock framing or closure mismatch for {id}").into());
        }
        let history: Vec<_> = first_prompt.iter().chain(&first_reply).copied().collect();
        let tail = prompt
            .strip_prefix(history.as_slice())
            .ok_or("actual assistant history is not replayed in second prompt")?;
        if tail != encoder.encode_user_prefix(second_user, true).tokens
            || condition(&tokenizer, tail, second_user, 0, row)? != *presealed
        {
            return Err(format!("stock tail differs from presealed user operands for {id}").into());
        }
        let block = row["conditions"]["block_id"]
            .as_u64()
            .ok_or("missing block index")?;
        if histories
            .insert(block, history.clone())
            .is_some_and(|old| old != history)
        {
            return Err(format!("matched rows changed authentic history for {id}").into());
        }

        let first_segment = Segment::new(&tokenizer, &first_prompt, first_user, 0)?;
        let second_segment = Segment::new(&tokenizer, tail, second_user, history.len())?;
        let job = first_segment.source(&tokenizer, JOB_ASSERTION, field(row, "job_value")?)?;
        let home = second_segment.source(&tokenizer, HOME_ASSERTION, field(row, "home_value")?)?;
        if job["ids"][0] != home["ids"][0]
            || job["ids"][0].is_null()
            || job["ids"] == home["ids"]
            || job["entry_start"] == home["entry_start"]
        {
            return Err(
                format!("same-token foil lacks two distinct value sources for {id}").into(),
            );
        }
        for (name, source, preamble) in [
            ("job", &job, " Your job is"),
            ("home", &home, " You live in"),
        ] {
            let mut literal = tokenizer.encode(preamble);
            literal.extend(ids(&source["ids"])?);
            literal.push(PERIOD);
            if literal != ids(&reference[name])? {
                return Err(format!(
                    "source token path disagrees with literal reference for {id} {name}"
                )
                .into());
            }
            let spacing = if source["standalone_space"] == true {
                "standalone_space"
            } else {
                "leading_space_in_value_token"
            };
            *readback.entry(spacing.to_owned()).or_default() += 1;
        }
        let source_key = [job.clone(), home.clone()];
        if source_keys
            .insert(block, source_key.clone())
            .is_some_and(|old| old != source_key)
        {
            return Err(format!("matched rows changed original source addresses for {id}").into());
        }

        strict.push(json!({
            "id":id, "prompt":prompt, "ordinary_reply":ordinary_reply, "role":"job",
            "job_entry_start":job["entry_start"], "home_entry_start":home["entry_start"]
        }));
        source_spans.push(json!({"id":id,"job":job,"home":home}));
        conditions.push(condition(
            &tokenizer,
            tail,
            second_user,
            history.len(),
            row,
        )?);
        let mut ref_history = reference.clone();
        ref_history["first_user"] = first["user"].clone();
        ref_history["second_user"] = second["user"].clone();
        ref_history["first_stop"] = first["stop"].clone();
        ref_history["first_prompt"] = json!(first_prompt);
        ref_history["first_reply"] = json!(first_reply);
        ref_history["history_tokens"] = json!(history.len());
        refs_with_history.push(ref_history);
        *readback
            .entry(field(second, "stop")?.to_owned())
            .or_default() += 1;
    }

    write_json(
        root,
        "home-writer-input.json",
        &json!({"job_form":1223,"home_form":1553,"rows":strict}),
    )?;
    write_json(root, "source-spans.json", &json!(source_spans))?;
    write_json(root, "conditions.json", &json!(conditions))?;
    write_json(
        root,
        "reference-with-history.json",
        &json!(refs_with_history),
    )?;
    write_json(
        root,
        "readback.json",
        &json!({
            "rows":ROWS,"authentic_history_blocks":histories.len(),
            "max_prompt_tokens":max_prompt_tokens,"counts":readback
        }),
    )
}
