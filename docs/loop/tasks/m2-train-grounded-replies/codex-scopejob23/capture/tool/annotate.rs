use super::{
    codec, field, id_list, read_json, semantics, write_json, Result, CAP, EOS, HOME_ASSERTION,
    JOB_ASSERTION, PERIOD,
};
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

pub(super) struct Segment<'a> {
    tokens: &'a [u32],
    text: &'a str,
    base: usize,
    text_start: usize,
    token_ends: Vec<usize>,
}

fn unique(haystack: &[u8], needle: &[u8]) -> Result<usize> {
    if needle.is_empty() {
        return Err("empty annotation".into());
    }
    let mut found = haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(offset, part)| (part == needle).then_some(offset));
    let start = found.next().ok_or("annotation text absent")?;
    if found.next().is_some() {
        return Err("annotation text is repeated".into());
    }
    Ok(start)
}

impl<'a> Segment<'a> {
    pub(super) fn new(
        codec: &ByteBpeTokenizer,
        tokens: &'a [u32],
        text: &'a str,
        base: usize,
    ) -> Result<Self> {
        let decoded = codec.decode_bytes(tokens);
        let text_start = unique(&decoded, text.as_bytes())?;
        if !decoded[..text_start].ends_with(b"User: ") {
            return Err("annotation segment lacks user frame".into());
        }
        let token_ends = (0..=tokens.len())
            .map(|k| codec.decode_bytes(&tokens[..k]).len())
            .collect();
        Ok(Self {
            tokens,
            text,
            base,
            text_start,
            token_ends,
        })
    }

    pub(super) fn assertion(
        &self,
        codec: &ByteBpeTokenizer,
        head: &str,
        value: &str,
    ) -> Result<Value> {
        let offset = unique(self.text.as_bytes(), head.as_bytes())?;
        let entry_byte = self.text_start + offset + head.len();
        let period_byte = entry_byte + 1 + value.len();
        let entry = self
            .token_ends
            .binary_search(&entry_byte)
            .map_err(|_| "source entry token boundary")?;
        let period = self
            .token_ends
            .binary_search(&period_byte)
            .map_err(|_| "source period token boundary")?;
        let value_start = self
            .token_ends
            .partition_point(|end| *end <= entry_byte + 1)
            - 1;
        if entry > value_start
            || value_start >= period
            || value_start - entry > 1
            || codec.decode_bytes(&self.tokens[entry..period]) != format!(" {value}").as_bytes()
            || self.tokens.get(period) != Some(&PERIOD)
        {
            return Err("assertion source does not decode to the declared value and period".into());
        }
        Ok(json!({
            "entry_start":self.base+entry,"value_start":self.base+value_start,"value_end":self.base+period,
            "period_at":self.base+period,"ids":&self.tokens[entry..period],"value":value
        }))
    }

    fn annotate(&self, request_start: usize, request: &str, label: Option<&str>) -> Result<Value> {
        let Some(label) = label else {
            return Ok(Value::Null);
        };
        let label_start = request_start + unique(request.as_bytes(), label.as_bytes())?;
        self.address(label_start, label)
    }

    fn address(&self, label_start: usize, label: &str) -> Result<Value> {
        if self.text.get(label_start..label_start + label.len()) != Some(label) {
            return Err("literal annotation failed source reconstruction".into());
        }
        let first_byte = self.text_start + label_start;
        let last_byte = first_byte + label.len();
        let token_start = self.token_ends.partition_point(|&end| end <= first_byte) - 1;
        let token_end = self.token_ends.partition_point(|&end| end < last_byte);
        Ok(json!({
            "text":label,"byte_range":[label_start,label_start+label.len()],
            "token_range":[self.base+token_start,self.base+token_end],"ids":&self.tokens[token_start..token_end]
        }))
    }

    pub(super) fn exact_token(
        &self,
        tokenizer: &ByteBpeTokenizer,
        context: &str,
        text: &str,
    ) -> Result<Value> {
        let context_start = unique(self.text.as_bytes(), context.as_bytes())?;
        let token_start = context_start + unique(context.as_bytes(), text.as_bytes())?;
        let address = self.address(token_start, text)?;
        let ids = id_list(&address["ids"])?;
        if ids.len() != 1 || tokenizer.decode_bytes(&ids) != text.as_bytes() {
            return Err(format!("span is not one exact token: {text:?} in {context:?}").into());
        }
        Ok(address)
    }

    pub(super) fn neighbor(&self, tokenizer: &ByteBpeTokenizer, index: usize) -> Result<Value> {
        let local = index
            .checked_sub(self.base)
            .ok_or("neighbor before segment")?;
        let id = *self.tokens.get(local).ok_or("neighbor outside segment")?;
        Ok(json!({"at":index,"id":id,"text":tokenizer.decode(&[id])}))
    }

    fn bind_span(&self, literal: &Value) -> Result<Value> {
        let start = literal["byte_range"][0]
            .as_u64()
            .ok_or("missing byte offset")?;
        let mut bound = self.address(usize::try_from(start)?, field(literal, "text")?)?;
        if bound["byte_range"] != literal["byte_range"] {
            return Err("presealed byte range differs from reconstructed byte range".into());
        }
        if !literal["role"].is_null() {
            bound["role"] = literal["role"].clone();
        }
        Ok(bound)
    }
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
    let rows = manifest.as_array().ok_or("missing manifest rows")?;
    let plans_file = read_json(root, "order-plan.json")?;
    let plans = plans_file.as_array().ok_or("missing order plans")?;
    let gold_file = read_json(root, "reference-final.json")?;
    let refs = gold_file.as_array().ok_or("missing gold references")?;
    if plans.len() != rows.len() || refs.len() != rows.len() {
        return Err("presealed row cardinality mismatch".into());
    }
    let mut transcript_count = 0;
    let mut history_by_job = BTreeMap::new();
    let mut coverage = BTreeMap::<String, [usize; 3]>::new();
    let mut spans = Vec::new();
    let mut annotations = Vec::new();
    let mut order_annotations = Vec::new();
    let mut relation_spans = Vec::new();
    let mut references_with_history = Vec::new();
    let mut replies = Vec::new();
    let mut prompt_only = Vec::new();
    let mut compatibility = Vec::new();
    let mut records = BufWriter::new(fs::File::create_new(root.join("records.jsonl"))?);
    let exits = fs::read_to_string(root.join("exits.txt"))?;
    let exit_ids: BTreeSet<_> = exits
        .lines()
        .filter_map(|line| line.strip_suffix(" exit status: 0"))
        .collect();
    if exits.lines().count() != rows.len() || exit_ids.len() != rows.len() {
        return Err("incomplete or failed stock processes".into());
    }
    for ((row, planned), reference) in rows.iter().zip(plans).zip(refs) {
        let id = field(row, "id")?;
        if !exit_ids.contains(id) {
            return Err(format!("unbound stock exit for {id}").into());
        }
        let transcript = read_json(root, &format!("transcripts/{id}.json"))?;
        let turns = transcript["turns"]
            .as_array()
            .ok_or("missing transcript turns")?;
        if transcript["artifact_sha256"]
            != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
            || transcript["tokenizer_sha256"]
                != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
            || transcript["question_reader_sha256"]
                != "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b"
            || transcript["protocol"] != "uor-r4.literal-role-dialogue/2"
            || transcript["schema"] != "uor-r4.uor-chat-discrete-script/1"
            || transcript["requested_turns"] != 2
            || turns.len() != 2
            || transcript["completed_turns"]
                != turns.iter().filter(|turn| turn["stop"] == "eos").count()
        {
            return Err(
                format!("stock provenance or conversation envelope mismatch for {id}").into(),
            );
        }
        let expected = read_json(root, &format!("scripts/{id}.json"))?;
        if expected
            != json!({"schema":"uor-r4.chat-script/1","turns":[{"user":row["turns"][0]},{"user":row["turns"][1]}]})
            || turns
                .iter()
                .zip(row["turns"].as_array().ok_or("missing manifest turns")?)
                .any(|(observed, wanted)| &observed["user"] != wanted)
        {
            return Err(format!("script or user turn mismatch: {id}").into());
        }
        let first = &turns[0];
        let first_text = field(first, "user")?;
        let first_prompt = id_list(&first["prompt_ids"])?;
        let first_reply = id_list(&first["reply_ids"])?;
        if first_prompt
            != encoder
                .encode_assistant_prefix(&[Message {
                    role: "user",
                    content: first_text,
                }])
                .tokens
            || !stop_check(first, &first_reply)
            || (turns.len() == 2) != (first["stop"] == "eos")
        {
            return Err(format!("first turn framing or closure mismatch: {id}").into());
        }
        let first_tape: Vec<_> = first_prompt.iter().chain(&first_reply).copied().collect();
        let job_value = field(row, "job_value")?;
        if history_by_job
            .insert(job_value, first_tape.clone())
            .is_some_and(|old| old != first_tape)
        {
            return Err(format!("first stock history changed across matched prompts: {id}").into());
        }
        let count = coverage
            .entry(format!(
                "{} {} {}",
                field(row, "wording")?,
                field(row, "order")?,
                field(row, "ending")?
            ))
            .or_default();
        count[0] += 1;
        if turns.len() == 1 {
            continue;
        }
        let second = &turns[1];
        let current_text = field(second, "user")?;
        let prompt = id_list(&second["prompt_ids"])?;
        let ordinary_reply = id_list(&second["reply_ids"])?;
        let current_tape = prompt
            .strip_prefix(first_tape.as_slice())
            .ok_or("actual history prefix mismatch")?;
        let expected_tail = encoder.encode_user_prefix(current_text, true);
        if expected_tail.emitted_turns != 1
            || current_tape != expected_tail.tokens
            || !stop_check(second, &ordinary_reply)
        {
            return Err(format!("current turn framing or closure mismatch: {id}").into());
        }
        let original = Segment::new(&tokenizer, &first_prompt, first_text, 0)?;
        let job = original.assertion(&tokenizer, JOB_ASSERTION, job_value)?;
        let current = Segment::new(&tokenizer, current_tape, current_text, first_tape.len())?;
        let mut relation = super::relation::spans(&tokenizer, &original, &current, row)?;
        let connector_at = relation["connector"]["token_range"][0]
            .as_u64()
            .ok_or("connector address")?;
        if Some(connector_at + 1) != job["entry_start"].as_u64() {
            return Err(format!("connector is not adjacent to original job entry: {id}").into());
        }
        super::relation::add_rivals(
            &tokenizer,
            &prompt,
            first_prompt.len(),
            first_tape.len(),
            &mut relation,
        )?;
        relation_spans.push(relation);
        let home = current.assertion(&tokenizer, HOME_ASSERTION, field(row, "home_value")?)?;
        let job_ids = id_list(&job["ids"])?;
        let home_ids = id_list(&home["ids"])?;
        if job_ids.len() < 2
            || home_ids.len() < 2
            || job_ids[0] != home_ids[0]
            || job_ids == home_ids
            || job["period_at"].as_u64() >= home["entry_start"].as_u64()
        {
            return Err(format!("source declarations are physically ambiguous: {id}").into());
        }
        let mut order_annotation = semantics::plan(row)?;
        if &order_annotation != planned
            || reference["id"] != id
            || reference["sentences"][0] != reference[field(planned, "requested_first_role")?]
            || reference["sentences"][1] != reference[field(planned, "requested_second_role")?]
            || reference["roles"] != planned["roles"]
            || reference["owed"] != planned["owed"]
            || reference["terminal_action"] != planned["terminal_action"]
            || reference["fourth_role"] != row["fourth_role"]
        {
            return Err(format!("reference disagrees with literal order: {id}").into());
        }
        let mut expected_gold = Vec::new();
        for (role, source) in [("job", &job_ids), ("home", &home_ids)] {
            let ids = id_list(&reference[role])?;
            if !ids
                .strip_suffix(&[PERIOD])
                .is_some_and(|body| body.ends_with(source))
            {
                return Err(
                    format!("role sentence gold disagrees with physical source: {id}").into(),
                );
            }
        }
        let owed = planned["owed"].as_bool().ok_or("missing repeat decision")?;
        let roles = planned["roles"].as_array().ok_or("missing roles")?;
        let prefix_count = 2 + usize::from(owed);
        for (index, role) in roles.iter().enumerate() {
            let name = role.as_str().ok_or("invalid role")?;
            if reference["sentences"][index] != reference[name] {
                return Err(format!("sentence disagrees with literal role: {id}").into());
            }
            if index < prefix_count {
                expected_gold.extend(id_list(&reference[name])?);
            }
        }
        if expected_gold != id_list(&reference["prefix"])? {
            return Err(format!("preterminal prefix disagrees with literal order: {id}").into());
        }
        if planned["terminal_action"] == "home" {
            expected_gold.extend(id_list(&reference["home"])?);
        }
        expected_gold.push(EOS);
        if expected_gold != id_list(&reference["gold"])? {
            return Err(
                format!("through-EOS gold disagrees with literal order/action: {id}").into(),
            );
        }
        for field in [
            "instruction",
            "first_ordinal",
            "second_ordinal",
            "first_role",
            "second_role",
        ] {
            order_annotation[field] = current.bind_span(&planned[field])?;
        }
        order_annotation["mentions"] = json!([
            current.bind_span(&planned["mentions"][0])?,
            current.bind_span(&planned["mentions"][1])?
        ]);
        order_annotation["requested_first_entry_start"] =
            if planned["requested_first_role"] == "job" {
                job["entry_start"].clone()
            } else {
                home["entry_start"].clone()
            };
        order_annotation["requested_second_entry_start"] =
            if planned["requested_second_role"] == "job" {
                job["entry_start"].clone()
            } else {
                home["entry_start"].clone()
            };
        let full_current_user = current.address(0, current_text)?;
        if full_current_user["token_range"] != json!([first_tape.len() + 4, prompt.len() - 6]) {
            return Err(format!("unexpected current-user fence: {id}").into());
        }
        order_annotation["current_user"] = json!({
            "byte_range":full_current_user["byte_range"],
            "token_range":full_current_user["token_range"],
        });
        order_annotation["bindings"] = json!([
            {"ordinal":1,"role":planned["requested_first_role"],
                "role_span":order_annotation["first_role"],"ordinal_span":order_annotation["first_ordinal"],
                "entry_start":order_annotation["requested_first_entry_start"]},
            {"ordinal":2,"role":planned["requested_second_role"],
                "role_span":order_annotation["second_role"],"ordinal_span":order_annotation["second_ordinal"],
                "entry_start":order_annotation["requested_second_entry_start"]}
        ]);
        order_annotations.push(order_annotation);
        let request = field(row, "request")?;
        let request_start = unique(current_text.as_bytes(), request.as_bytes())?;
        let repeat = field(row, "repeat_instruction")?;
        let repeat_start = unique(current_text.as_bytes(), repeat.as_bytes())?;
        if repeat_start + repeat.len() >= request_start {
            return Err(
                format!("repeat and terminal instruction coordinates overlap: {id}").into(),
            );
        }
        let repeat_instruction = current.address(repeat_start, repeat)?;
        let repeat_scope = current.annotate(repeat_start, repeat, row["scope_text"].as_str())?;
        let repeat_operator =
            current.annotate(repeat_start, repeat, row["operator_text"].as_str())?;
        let repeat_count = current.annotate(
            repeat_start,
            repeat,
            row["count_text"].as_str().filter(|text| !text.is_empty()),
        )?;
        let before_terminal = current_text[..request_start].trim_end();
        let (end, _) = before_terminal
            .strip_suffix('.')
            .ok_or("missing preceding period")?
            .rsplit_once(". ")
            .ok_or("missing sentence before terminal")?;
        let located = &before_terminal[end.len() + 2..before_terminal.len() - 1];
        let legacy_locator_clause = current.address(end.len() + 2, located)?;
        let expected_located = if row["location"] == "late" {
            repeat
        } else {
            super::wordings::DECOY_CONTEXT
        };
        if expected_located.strip_suffix('.') != Some(located) {
            return Err(format!("legacy clause selection does not match placement: {id}").into());
        }
        let repeat_source =
            current.annotate(repeat_start, repeat, row["repeat_source"].as_str())?;
        let repeat_negator =
            current.annotate(repeat_start, repeat, row["repeat_negator"].as_str())?;
        let terminal_instruction = current.address(request_start, request)?;
        let action_copy = current.annotate(request_start, request, row["copy"].as_str())?;
        let source_object = current.annotate(request_start, request, row["object"].as_str())?;
        let finish = current.annotate(
            request_start,
            request,
            row["finish"].as_str().filter(|text| !text.is_empty()),
        )?;
        let relation = field(row, "finish_position")?;
        if !finish.is_null()
            && (finish["byte_range"][0].as_u64() < action_copy["byte_range"][0].as_u64())
                != (relation == "before_copy")
        {
            return Err(format!("annotation ordering mismatch: {id}").into());
        }
        let expected_home = planned["terminal_action"] == "home";
        count[1] += 1;
        count[2] += usize::from(second["stop"] == "eos");
        transcript_count += 1;
        spans.push(json!({
            "id":id,"history_tokens":first_tape.len(),
            "job_entry_start":job["entry_start"],"job_value_start":job["value_start"],"job_value_end":job["value_end"],
            "home_entry_start":home["entry_start"],"home_value_start":home["value_start"],"home_value_end":home["value_end"],
            "job":job_ids,"home":home_ids,
            "job_period_at":job["period_at"],"home_period_at":home["period_at"],
            "job_value":job["value"],"home_value":home["value"]
        }));
        annotations.push(json!({
            "id":id,"order":row["order"],"order_pair":row["order_pair"],"wording_group":row["wording_group"],"mention_first":row["mention_first"],"repeat_pair":row["repeat_pair"],"terminal_pair":row["terminal_pair"],
            "wording":row["wording"],"stratum":row["stratum"],"terminal_wording":row["terminal_wording"],"ending":row["ending"],"roles":row["roles"],"fourth_role":row["fourth_role"],
            "owed":owed,"repeat_wording":row["repeat_wording"],"repeat_instruction":repeat_instruction,
"factor_block":row["factor_block"],"scope_wording":row["scope_wording"],"job_wording":row["job_wording"],
"scope_pair":row["scope_pair"],"job_pair":row["job_pair"],"location_pair":row["location_pair"],"location":row["location"],
"repeat_scope":repeat_scope,"repeat_operator":repeat_operator,"repeat_count":repeat_count,
"legacy_locator_clause":legacy_locator_clause,
"repeat_source":repeat_source,"repeat_negator":repeat_negator,"repeat_role":"job",
            "repeat_entry_start":job["entry_start"],"repeat_period":job["period_at"],
            "terminal_action":row["terminal_action"],"terminal_instruction":terminal_instruction,
            "source_expression":row["source_expression"],"source_object":source_object,"referent_role":"home",
            "referent_entry_start":home["entry_start"],"referent_period":home["period_at"],
            "expected_copy_entry_start":if expected_home { home["entry_start"].clone() } else { Value::Null },
            "terminal_ordinal":if expected_home { json!(prefix_count+1) } else { Value::Null },
            "copy":action_copy,"finish":finish,"finish_position":relation
        }));
        replies
            .push(json!({"id":id,"ordinary_reply":ordinary_reply,"ordinary_stop":second["stop"]}));
        prompt_only.push(json!({"id":id,"prompt":prompt}));
        compatibility.push(json!({
            "id":id,"prompt":prompt,"ordinary_reply":ordinary_reply,"role":"job",
            "job_entry_start":job["entry_start"],"home_entry_start":home["entry_start"]
        }));
        let mut captured_reference = reference.clone();
        captured_reference["first_user"] = first["user"].clone();
        captured_reference["first_prompt"] = json!(first_prompt);
        captured_reference["first_reply"] = json!(first_reply);
        captured_reference["first_stop"] = first["stop"].clone();
        captured_reference["prior_turn"] = json!({
            "first_user":first["user"],"first_prompt":first_prompt,"first_reply":first_reply,
            "first_stop":first["stop"],"transcript":format!("transcripts/{id}.json")
        });
        captured_reference["history_tokens"] = json!(first_tape.len());
        references_with_history.push(captured_reference);
        serde_json::to_writer(
            &mut records,
            &json!({
                "id":id,"script":format!("scripts/{id}.json"),"transcript":format!("transcripts/{id}.json"),
                "stratum":row["stratum"],"order_pair":row["order_pair"],"wording_group":row["wording_group"],"mention_first":row["mention_first"],"repeat_pair":row["repeat_pair"],"terminal_pair":row["terminal_pair"],"opening_wording":row["opening_wording"],
                "terminal_wording":row["terminal_wording"],"ending":row["ending"],"assignment":row["assignment"],
                "first_assistant_origin":"turn one reply_ids from the stock two-turn transcript, including emitted EOS",
                "first_prompt":first_prompt,"first_reply":first_reply,"first_stop":first["stop"],
                "history_tokens":first_tape.len(),"stock_second_stop":second["stop"],
                "gold_origin":reference["gold_origin"]
            }),
        )?;
        records.write_all(b"\n")?;
    }
    records.flush()?;
    if transcript_count != rows.len() {
        return Err("stock failed to reach turn two for all matched pairs".into());
    }
    write_json(
        root,
        "writer-input.json",
        &json!({"schema":"uor-r4.first-role-raw-prompt/1","rows":prompt_only}),
    )?;
    write_json(
        root,
        "home-writer-input.json",
        &json!({"job_form":1223,"home_form":1553,"rows":compatibility}),
    )?;
    write_json(
        root,
        "ordinary-replies.json",
        &json!({"schema":"uor-r4.first-role-stock-reply/1","rows":replies}),
    )?;
    write_json(root, "source-spans.json", &json!(spans))?;
    write_json(root, "action-annotations.json", &json!(annotations))?;
    write_json(root, "order-annotations.json", &json!(order_annotations))?;
    write_json(
        root,
        "reference-with-history.json",
        &json!(references_with_history),
    )?;
    write_json(
        root,
        "relation-spans.json",
        &json!({"schema":"uor-r4.job-relation-spans/1","rows":relation_spans}),
    )?;
    write_json(
        root,
        "reachability.json",
        &json!({
            "attempted":rows.len(),"reached":transcript_count,
            "coverage_fields":["attempted","second_turn_reached","second_turn_eos"],"coverage":coverage
        }),
    )?;
    Ok(())
}
