//! An independent byte-to-token readback of the stock prompt tape.
use super::*;
use std::collections::{BTreeMap, BTreeSet};
use uor_r4_tokenizer::dialogue::Message;

const USER: [u32; 4] = [201, 55, 2728, 28];
const ASSISTANT: [u32; 6] = [201, 35, 560, 652, 714, 28];
const HOME_RELATION: [u32; 2] = [2097, 315];

fn unique(text: &str, literal: &str) -> Result<usize> {
    let mut matches = text.match_indices(literal);
    if let (Some((byte, _)), None) = (matches.next(), matches.next()) {
        Ok(byte)
    } else {
        Err(format!("missing or ambiguous text {literal:?} in {text:?}").into())
    }
}

struct Segment<'a> {
    text: &'a str,
    text_start: usize,
    words: &'a [u32],
    boundaries: Vec<usize>,
    base: usize,
}

impl<'a> Segment<'a> {
    fn new(codec: &ByteBpeTokenizer, words: &'a [u32], text: &'a str, base: usize) -> Result<Self> {
        let decoded = codec.decode(words);
        let text_start = unique(&decoded, text)?;
        if !decoded[..text_start].ends_with("User: ") {
            return Err("user text appears outside literal User framing".into());
        }
        let boundaries = (0..=words.len())
            .map(|i| codec.decode_bytes(&words[..i]).len())
            .collect();
        Ok(Self {
            text,
            text_start,
            words,
            boundaries,
            base,
        })
    }

    fn address(&self, text_byte: usize) -> Result<usize> {
        self.boundaries
            .binary_search(&(self.text_start + text_byte))
            .map_err(|_| format!("unaligned original byte coordinate {text_byte}").into())
    }

    fn sentence(&self, literal: &str) -> Result<[usize; 2]> {
        let start = unique(self.text, literal)?;
        let boundary = if start == 0 {
            self.text_start
        } else {
            self.text_start + start - 1
        };
        let first = self
            .boundaries
            .partition_point(|b| *b <= boundary)
            .checked_sub(1)
            .ok_or("sentence has no beginning token")?;
        Ok([
            self.base + first,
            self.base + self.address(start + literal.len())?,
        ])
    }

    fn source(
        &self,
        codec: &ByteBpeTokenizer,
        head: &str,
        value: &str,
        punctuation: &str,
    ) -> Result<Value> {
        let literal = format!("{head} {value}{punctuation}");
        let start = unique(self.text, &literal)?;
        let entry_byte = start + head.len();
        let punct_byte = entry_byte + 1 + value.len();
        let entry = self.address(entry_byte)?;
        let punct = self.address(punct_byte)?;
        let end = self.address(punct_byte + punctuation.len())?;
        let source = self
            .words
            .get(entry..punct)
            .ok_or("invalid source token slice")?;
        let marker = self
            .words
            .get(punct..end)
            .ok_or("invalid punctuation slice")?;
        if source.is_empty()
            || marker != codec.encode(punctuation)
            || (punctuation == "." && marker != [PERIOD])
            || codec.decode(source) != format!(" {value}")
        {
            return Err(format!("unreconstructable source {literal:?}").into());
        }
        let standalone_space = codec.decode_bytes(&source[..1]) == b" ";
        let [sentence_start, sentence_end] = self.sentence(&literal)?;
        Ok(json!({
            "entry_start":self.base + entry,"value_start":self.base + entry + usize::from(standalone_space),
            "value_end":self.base + punct,"period_at":(punctuation==".").then_some(self.base + punct),
            "punctuation":punctuation,"punctuation_at":self.base + punct,"standalone_space":standalone_space,
            "ids":source,"value":value,"sentence_bounds":[sentence_start,sentence_end],
            "text_byte_range":[entry_byte + 1,punct_byte],"sentence_byte_range":[start,start+literal.len()]
        }))
    }

    fn mention(&self, codec: &ByteBpeTokenizer, mention: &Value) -> Result<Value> {
        if mention.is_null() {
            return Ok(Value::Null);
        }
        self.source(
            codec,
            field(mention, "head")?,
            field(mention, "value")?,
            field(mention, "punctuation")?,
        )
    }
}

fn sources(
    codec: &ByteBpeTokenizer,
    row: &Value,
    gold: &Value,
    first: &Segment<'_>,
    second: &Segment<'_>,
) -> Result<Value> {
    let job = first.source(codec, JOB_ASSERTION, field(row, "job_value")?, ".")?;
    let home = second.mention(codec, &row["home"])?;
    let foil = second.mention(codec, &row["foil"])?;
    for (source, role) in [(&job, "job"), (&home, "home")] {
        if source.is_null() {
            if !gold[role].is_null() {
                return Err(format!("{role} gold disagrees with semantic presence").into());
            }
        } else {
            let expected = ids(&gold[role])?;
            if expected.get(3..expected.len() - 1) != Some(ids(&source["ids"])?.as_slice()) {
                return Err(format!(
                    "{role} did not have its independent original source: {}",
                    row["id"]
                )
                .into());
            }
        }
    }
    if !foil.is_null()
        && (foil["ids"][0] != job["ids"][0]
            || foil["ids"] == job["ids"]
            || (!home.is_null()
                && (foil["ids"][0] != home["ids"][0] || foil["ids"] == home["ids"])))
    {
        return Err(format!(
            "foil lacks same first token and distinct value: {}",
            row["id"]
        )
        .into());
    }
    Ok(json!({"id":row["id"],"job":job,"home":home,"foil":foil}))
}

pub fn preflight(codec: &ByteBpeTokenizer, panel: &[Value], references: &[Value]) -> Result<()> {
    let protocol = DialogueProtocol::literal_roles_v2(codec)?;
    let encoder = protocol.bind(codec)?;
    for (row, gold) in panel.iter().zip(references) {
        let first = row["turns"][0].as_str().ok_or("missing first user turn")?;
        let second = row["turns"][1].as_str().ok_or("missing second user turn")?;
        let first_words = encoder
            .encode_assistant_prefix(&[Message {
                role: "user",
                content: first,
            }])
            .tokens;
        let second_words = encoder.encode_user_prefix(second, true).tokens;
        sources(
            codec,
            row,
            gold,
            &Segment::new(codec, &first_words, first, 0)?,
            &Segment::new(codec, &second_words, second, first_words.len())?,
        )?;
    }
    Ok(())
}

fn has_valid_stop(turn: &Value, ids: &[u32]) -> bool {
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

struct Witness {
    packet: Value,
    reference: Value,
    condition: Value,
    source: Value,
}

fn witness(codec: &ByteBpeTokenizer, root: &Path, row: &Value, golden: &Value) -> Result<Witness> {
    let id = field(row, "id")?;
    let actual = read_json(root, &format!("transcripts/{id}.json"))?;
    let [first, second] = rows(&actual["turns"])? else {
        return Err("stock does not have two turns".into());
    };
    if actual["artifact_sha256"]
        != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
        || actual["tokenizer_sha256"]
            != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
        || actual["question_reader_sha256"]
            != "9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b"
        || actual["protocol"] != "uor-r4.literal-role-dialogue/2"
        || actual["schema"] != "uor-r4.uor-chat-discrete-script/1"
        || actual["requested_turns"] != 2
        || actual["completed_turns"]
            != [first, second]
                .iter()
                .filter(|t| t["stop"] == "eos")
                .count()
        || first["user"] != row["turns"][0]
        || second["user"] != row["turns"][1]
        || read_json(root, &format!("scripts/{id}.json"))? != script(row)
        || golden["id"] != id
    {
        return Err(format!("stock provenance or user envelope mismatch for {id}").into());
    }
    let first_user = field(first, "user")?;
    let second_user = field(second, "user")?;
    let first_prompt = ids(&first["prompt_ids"])?;
    let first_reply = ids(&first["reply_ids"])?;
    let prompt = ids(&second["prompt_ids"])?;
    let ordinary = ids(&second["reply_ids"])?;
    let protocol = DialogueProtocol::literal_roles_v2(codec)?;
    let encoder = protocol.bind(codec)?;
    if first["stop"] != "eos"
        || !has_valid_stop(first, &first_reply)
        || !has_valid_stop(second, &ordinary)
        || first_prompt
            != encoder
                .encode_assistant_prefix(&[Message {
                    role: "user",
                    content: first_user,
                }])
                .tokens
        || !first_prompt.ends_with(&ASSISTANT)
    {
        return Err(format!("stock framing or closure mismatch for {id}").into());
    }
    let history = [&first_prompt[..], &first_reply[..]].concat();
    let tail = prompt
        .strip_prefix(history.as_slice())
        .ok_or_else(|| format!("authentic first assistant reply absent for {id}"))?;
    if tail != encoder.encode_user_prefix(second_user, true).tokens
        || !tail.starts_with(&USER)
        || !tail.ends_with(&ASSISTANT)
    {
        return Err(format!("stock current user tape differs from sealed script for {id}").into());
    }
    let first_seg = Segment::new(codec, &first_prompt, first_user, 0)?;
    let second_seg = Segment::new(codec, tail, second_user, history.len())?;
    let source = sources(codec, row, golden, &first_seg, &second_seg)?;
    let mut condition = row["conditions"].clone();
    let bounds = [history.len() + USER.len(), prompt.len() - ASSISTANT.len()];
    condition["current_user"] = json!(bounds);
    condition["terminal_bounds"] = json!(second_seg.sentence(field(row, "terminal_text")?)?);
    condition["job_entry_start"] = source["job"]["entry_start"].clone();
    condition["home_entry_start"] = source["home"]["entry_start"].clone();
    condition["foil_entry_start"] = source["foil"]["entry_start"].clone();
    condition["frozen_supplied_admissible"] =
        json!(source["home"]["entry_start"].as_u64().is_some_and(|at| {
            let at = at as usize;
            at >= bounds[0] + HOME_RELATION.len()
                && at < bounds[1]
                && prompt[at - HOME_RELATION.len()..at] == HOME_RELATION
        }));
    let reference = json!({
        "id":id,"gold":golden["gold"],"prefix":golden["prefix"],"job":golden["job"],"home":golden["home"],
        "owed":golden["owed"],"role_order":golden["role_order"],"terminal_action":golden["terminal_action"],
        "first_user":first_user,"second_user":second_user,"first_stop":first["stop"],
        "first_prompt":first_prompt,"first_reply":first_reply,"history_tokens":history.len()
    });
    let packet = json!({"id":id,"prompt":prompt,"ordinary_reply":ordinary,"role":"job",
        "job_entry_start":source["job"]["entry_start"]});
    Ok(Witness {
        packet,
        reference,
        condition,
        source,
    })
}

fn indices(v: &Value) -> Result<[usize; 2]> {
    Ok(serde_json::from_value(v.clone())?)
}

fn paired(stop: &Witness, home: &Witness) -> Result<Value> {
    let pair = field(&stop.condition, "terminal_pair")?;
    let x = ids(&stop.packet["prompt"])?;
    let y = ids(&home.packet["prompt"])?;
    let [x0, x1] = indices(&stop.condition["terminal_bounds"])?;
    let [y0, y1] = indices(&home.condition["terminal_bounds"])?;
    if stop.condition["terminal_action"] != "stop"
        || home.condition["terminal_action"] != "home"
        || x[..x0] != y[..y0]
        || x[x1..] != y[y1..]
        || x[x0..x1] == y[y0..y1]
        || stop.reference["first_prompt"] != home.reference["first_prompt"]
        || stop.reference["first_reply"] != home.reference["first_reply"]
        || ["job", "home", "foil"]
            .iter()
            .any(|&key| stop.source[key] != home.source[key])
    {
        return Err(
            format!("terminal pair changes anything beyond its instruction: {pair}").into(),
        );
    }
    if stop.condition["positive"] == true {
        let mut gold = ids(&stop.reference["gold"])?;
        if gold.pop() != Some(EOS) {
            return Err("reference lacks EOS".into());
        }
        gold.extend(ids(&stop.reference["home"])?);
        gold.push(EOS);
        if home.reference["gold"] != json!(gold) {
            return Err(format!("terminal pair changed a gold value or condition: {pair}").into());
        }
    } else if !stop.reference["gold"].is_null() || !home.reference["gold"].is_null() {
        return Err(format!("no-positive pair received fictitious answer: {pair}").into());
    }
    Ok(json!({
        "pair":pair,"dimension":"terminal_instruction","fact_id":stop.condition["fact_id"],
        "assertion":stop.condition["assertion"],"competitor":stop.condition["competitor"],
        "mention_order":stop.condition["mention_order"],"home_position":stop.condition["home_position"],
        "foil_position":stop.condition["foil_position"],"positive":stop.condition["positive"],"owed":stop.reference["owed"],
        "members":[{"id":stop.packet["id"],"terminal_action":"stop","terminal_bounds":[x0,x1]},
                   {"id":home.packet["id"],"terminal_action":"home","terminal_bounds":[y0,y1]}],
        "source":{"job":stop.source["job"],"home":stop.source["home"],"foil":stop.source["foil"]}
    }))
}

fn packet(rows: Vec<Value>) -> Value {
    json!({"job_form":1223,"home_form":1553,"rows":rows})
}

pub fn verify(root: &Path) -> Result<()> {
    let codec = codec()?;
    let manifest = read_json(root, "manifest.json")?;
    let references = read_json(root, "reference-final.json")?;
    let design = rows(&manifest)?;
    let references = rows(&references)?;
    let exits = fs::read_to_string(root.join("exits.txt"))?;
    let passed: BTreeSet<_> = exits
        .lines()
        .filter_map(|l| l.strip_suffix(" exit status: 0"))
        .collect();
    if [
        design.len(),
        references.len(),
        passed.len(),
        exits.lines().count(),
    ] != [POSITIVES + NEGATIVES; 4]
    {
        return Err("capture incomplete or stock invocation failed".into());
    }

    let mut witnesses = Vec::new();
    for (row, gold) in design.iter().zip(references) {
        if !passed.contains(field(row, "id")?) {
            return Err("stock process missing successful exit".into());
        }
        witnesses.push(witness(&codec, root, row, gold)?);
    }

    let mut groups = BTreeMap::<&str, Vec<&Witness>>::new();
    let mut histories = BTreeMap::new();
    for row in &witnesses {
        groups
            .entry(field(&row.condition, "terminal_pair")?)
            .or_default()
            .push(row);
        let block = row.condition["fact_id"]
            .as_u64()
            .ok_or("missing fact block")?;
        let history = (
            &row.reference["first_prompt"],
            &row.reference["first_reply"],
        );
        if histories
            .insert(block, history)
            .is_some_and(|old| old != history)
        {
            return Err("shared fact block changed actual assistant history".into());
        }
    }
    if groups.len() * 2 != POSITIVES + NEGATIVES {
        return Err("matched pair census differs".into());
    }
    let mut pairs = Vec::new();
    for members in groups.values_mut() {
        members.sort_unstable_by(|a, b| {
            b.condition["terminal_action"]
                .as_str()
                .cmp(&a.condition["terminal_action"].as_str())
        });
        let [stop, home] = members.as_slice() else {
            return Err("terminal pair requires exactly two rows".into());
        };
        pairs.push(paired(stop, home)?);
    }

    let mut supplied = Vec::new();
    let mut blind = Vec::new();
    let mut negatives = Vec::new();
    let mut positive_refs = Vec::new();
    let mut negative_refs = Vec::new();
    for row in &witnesses {
        if row.condition["positive"] == true {
            let mut input = row.packet.clone();
            input["home_entry_start"] = row.source["home"]["entry_start"].clone();
            supplied.push(input);
            blind.push(row.packet.clone());
            positive_refs.push(&row.reference);
        } else {
            negatives.push(row.packet.clone());
            negative_refs.push(&row.reference);
        }
    }
    if supplied.len() != POSITIVES || negatives.len() != NEGATIVES {
        return Err("capture positive or negative membership changed".into());
    }
    let mut pair_file = fs::File::create_new(root.join("matched-pairs.jsonl"))?;
    for pair in pairs {
        serde_json::to_writer(&mut pair_file, &pair)?;
        pair_file.write_all(b"\n")?;
    }
    for (name, contents) in [
        ("home-writer-input.json", packet(supplied)),
        ("blind-writer-input.json", packet(blind)),
        ("blind-negative-input.json", packet(negatives)),
        ("reference-with-history.json", json!(positive_refs)),
        ("negative-reference-with-history.json", json!(negative_refs)),
        (
            "source-spans.json",
            json!(witnesses.iter().map(|w| &w.source).collect::<Vec<_>>()),
        ),
        (
            "conditions.json",
            json!(witnesses.iter().map(|w| &w.condition).collect::<Vec<_>>()),
        ),
    ] {
        write_json(root, name, &contents)?;
    }
    Ok(())
}
