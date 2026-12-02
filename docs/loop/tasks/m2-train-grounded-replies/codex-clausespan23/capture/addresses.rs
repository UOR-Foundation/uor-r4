use super::{codec, field, id_list, read_json, write_json, Result, PERIOD};
use serde_json::{json, Value};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

struct Clause<'a> {
    text: &'a str,
    byte_start: usize,
    previous_period: usize,
    start: usize,
    end: usize,
    ids: Vec<u32>,
}

impl<'a> Clause<'a> {
    fn locate(
        tokenizer: &ByteBpeTokenizer,
        user: &str,
        current_tape: &[u32],
        sentence: &'a str,
    ) -> Result<Self> {
        let text = sentence.strip_suffix('.').ok_or("clause has no period")?;
        let literal = format!(" {text}");
        let fenced = format!(". {text}.");
        let mut occurrences = user.match_indices(&fenced);
        let (preceding_period, _) = occurrences
            .next()
            .ok_or("clause absent from current user")?;
        if occurrences.next().is_some() {
            return Err("clause repeats in current user".into());
        }
        let ids = tokenizer.encode(&literal);
        let first = ids.first().ok_or("empty independent clause encoding")?;
        if ids.contains(&PERIOD) || tokenizer.decode_bytes(&ids) != literal.as_bytes() {
            return Err("clause encoding contains a period or differs from its literal".into());
        }
        let skip_space = usize::from(tokenizer.decode_bytes(&[*first]) == b" ");
        let mut fenced_ids = Vec::with_capacity(ids.len() + 2);
        fenced_ids.push(PERIOD);
        fenced_ids.extend_from_slice(&ids);
        fenced_ids.push(PERIOD);
        let mut ranges = current_tape
            .windows(fenced_ids.len())
            .enumerate()
            .filter_map(|(at, tokens)| (tokens == fenced_ids).then_some(at));
        let previous_period = ranges.next().ok_or("independent clause tokens absent")?;
        if ranges.next().is_some() {
            return Err("independent clause tokens repeat".into());
        }
        let start = previous_period + 1 + skip_space;
        let ids = ids[skip_space..].to_vec();
        let end = start + ids.len();
        let user_frame = tokenizer.decode(current_tape);
        let mut user_offsets = user_frame.match_indices(user);
        let (user_start, _) = user_offsets
            .next()
            .ok_or("user text absent from dialogue tape")?;
        let byte_start = preceding_period + 2;
        if user_offsets.next().is_some()
            || tokenizer.decode_bytes(&current_tape[..start]).len()
                != user_start + byte_start - 1 + skip_space
            || tokenizer.decode_bytes(&current_tape[..end]).len()
                != user_start + byte_start + text.len()
        {
            return Err("independent clause token and literal byte offsets disagree".into());
        }
        Ok(Self {
            text,
            byte_start,
            previous_period,
            start,
            end,
            ids,
        })
    }

    fn proof(&self, offset: usize) -> Value {
        json!({
            "text": self.text, "byte_range": [self.byte_start,self.byte_start+self.text.len()],
            "token_range": [self.start+offset,self.end+offset], "ids": self.ids,
            "previous_period": self.previous_period+offset, "period_at": self.end+offset
        })
    }

    fn address(&self, id: &str, offset: usize) -> Value {
        json!({"id":id,"start":self.start+offset,"end":self.end+offset})
    }
}

fn clauses<'a>(
    tokenizer: &ByteBpeTokenizer,
    row: &'a Value,
    current_tape: &[u32],
) -> Result<[Clause<'a>; 2]> {
    let user = row["turns"][1].as_str().ok_or("missing current user")?;
    let pending = Clause::locate(
        tokenizer,
        user,
        current_tape,
        field(row, "repeat_instruction")?,
    )?;
    let neutral = Clause::locate(tokenizer, user, current_tape, field(row, "neutral_clause")?)?;
    let adjacent = match field(row, "location")? {
        "early" => pending.end == neutral.previous_period,
        "late" => neutral.end == pending.previous_period,
        _ => return Err("unknown pending-clause position".into()),
    };
    if !adjacent {
        return Err("clause placement or physical adjacency mismatch".into());
    }
    Ok([pending, neutral])
}

pub fn plan(root: &Path) -> Result<()> {
    let tokenizer = codec()?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let manifest = read_json(root, "manifest.json")?;
    let rows = manifest.as_array().ok_or("missing manifest rows")?;
    let mut plans = Vec::with_capacity(rows.len());
    for row in rows {
        let user = row["turns"][1].as_str().ok_or("missing current user")?;
        let current = encoder.encode_user_prefix(user, true);
        let [pending, neutral] = clauses(&tokenizer, row, &current.tokens)?;
        plans.push(json!({"id":row["id"],"pending":pending.proof(0),"neutral":neutral.proof(0)}));
    }
    write_json(root, "clause-address-plan.json", &json!(plans))
}

fn write_lines(root: &Path, name: &str, rows: Vec<Value>) -> Result<()> {
    let mut out = BufWriter::new(fs::File::create_new(root.join(name))?);
    for row in rows {
        serde_json::to_writer(&mut out, &row)?;
        out.write_all(b"\n")?;
    }
    out.flush()?;
    Ok(())
}

pub fn bind(root: &Path) -> Result<()> {
    let tokenizer = codec()?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let manifest = read_json(root, "manifest.json")?;
    let plans = read_json(root, "clause-address-plan.json")?;
    let strict = read_json(root, "writer-input.json")?;
    let evidence = read_json(root, "reference-with-history.json")?;
    let rows = manifest.as_array().ok_or("missing manifest rows")?;
    let plans = plans.as_array().ok_or("missing address plans")?;
    let prompts = strict["rows"].as_array().ok_or("missing strict prompts")?;
    let histories = evidence.as_array().ok_or("missing captured histories")?;
    if [plans.len(), prompts.len(), histories.len()]
        .iter()
        .any(|&n| n != rows.len())
    {
        return Err("address binding cardinality mismatch".into());
    }
    let mut pending_addresses = Vec::with_capacity(rows.len());
    let mut neutral_addresses = Vec::with_capacity(rows.len());
    let mut proof = Vec::with_capacity(rows.len());
    for (((row, plan), prompt), history) in rows.iter().zip(plans).zip(prompts).zip(histories) {
        let id = field(row, "id")?;
        let user = row["turns"][1].as_str().ok_or("missing current user")?;
        let prefix: Vec<_> = id_list(&history["first_prompt"])?
            .into_iter()
            .chain(id_list(&history["first_reply"])?)
            .collect();
        let tape = id_list(&prompt["prompt"])?;
        let current = tape
            .strip_prefix(prefix.as_slice())
            .ok_or("wrong history prefix")?;
        if plan["id"] != id
            || prompt["id"] != id
            || history["id"] != id
            || current != encoder.encode_user_prefix(user, true).tokens
        {
            return Err(format!("address tape identity mismatch for {id}").into());
        }
        let [pending, neutral] = clauses(&tokenizer, row, current)?;
        if plan["pending"] != pending.proof(0) || plan["neutral"] != neutral.proof(0) {
            return Err(format!("presealed clause address plan differs for {id}").into());
        }
        pending_addresses.push(pending.address(id, prefix.len()));
        neutral_addresses.push(neutral.address(id, prefix.len()));
        proof.push(json!({"id":id,"history_tokens":prefix.len(),
            "pending":pending.proof(prefix.len()),"neutral":neutral.proof(prefix.len())}));
    }
    write_lines(root, "pending-addresses.jsonl", pending_addresses)?;
    write_lines(root, "neutral-addresses.jsonl", neutral_addresses)?;
    write_json(root, "clause-address-proof.json", &json!(proof))
}
