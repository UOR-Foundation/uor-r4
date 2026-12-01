use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, io::Write, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: &str = "fdf550806d80059cfcc203bf9b3570f113bab35fad07d95957825a826d1268e4";
const GUARD_PROJECTION: &str = "4285e72459902edbec58823a49aa7a93b406d8aa97a1f4634ffb127d9c2c8162";
const GUARD_TRUTH: &str = "1f0c13306a85bb1dbc978b3dd712a989e6e9edd8295567ee2f48bb1603f2c482";

struct Slot {
    name: &'static str,
    passage: &'static str,
    answer: &'static str,
    target: &'static [u16],
}
const SLOTS: [Slot; 4] = [
    Slot {
        name: "city_rank",
        passage: "rank",
        answer: "first",
        target: &[1180, 1],
    },
    Slot {
        name: "education_rank",
        passage: "rank",
        answer: "second",
        target: &[459, 1257, 264, 1],
    },
    Slot {
        name: "founding_year",
        passage: "date",
        answer: "1891",
        target: &[223, 19, 26, 27, 19, 1],
    },
    Slot {
        name: "degree_year",
        passage: "date",
        answer: "1873",
        target: &[223, 19, 26, 25, 21, 1],
    },
];

fn require(condition: bool, message: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn authenticated(path: &Path, hash: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        sha(&bytes) == hash,
        &format!("input digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read(path: &Path, hash: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&authenticated(path, hash)?)?)
}

fn text(value: &Value) -> Result<&str> {
    value
        .as_str()
        .ok_or_else(|| "expected editorial or role text".into())
}

fn ensure_prefix(prefix: &[u16]) -> Result<()> {
    require(
        prefix.first() == Some(&0)
            && prefix.len() <= 3968
            && prefix[1..].iter().all(|i| (1..4096).contains(i)),
        "invalid bounded original-ID prefix",
    )
}

fn validate_question(question: &str) -> Result<()> {
    require(
        question.ends_with('?')
            && question.trim() == question
            && !question.contains('\n')
            && question
                .split(|c: char| !c.is_ascii_alphanumeric())
                .all(|part| {
                    SLOTS
                        .iter()
                        .all(|slot| !part.eq_ignore_ascii_case(slot.answer))
                }),
        "malformed question or literal answer leakage",
    )
}

fn boundary(encoder: &DialogueEncoder<'_>, message: &str, target: &Slot) -> Result<Vec<u16>> {
    let user = || Message {
        role: "user",
        content: message,
    };
    let pre = encoder.encode_assistant_prefix(&[user()]);
    let complete = encoder.encode_document(&[
        user(),
        Message {
            role: "assistant",
            content: target.answer,
        },
    ]);
    let suffix = complete
        .tokens
        .strip_prefix(pre.tokens.as_slice())
        .ok_or("answer changed causal prefix")?;
    require(
        pre.emitted_turns == 1
            && complete.emitted_turns == 2
            && pre.special_token_occurrences == 0
            && complete.special_token_occurrences == 0
            && suffix
                .iter()
                .copied()
                .eq(target.target.iter().map(|&i| u32::from(i))),
        "role segmentation or complete answer tape differs from authenticated expected IDs",
    )?;
    let prefix = pre
        .tokens
        .into_iter()
        .map(u16::try_from)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    ensure_prefix(&prefix)?;
    Ok(prefix)
}

fn lines(rows: &[Value]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for row in rows {
        serde_json::to_writer(&mut bytes, row)?;
        bytes.write_all(b"\n")?;
    }
    Ok(bytes)
}

fn document(value: &Value) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn write_packet(out: &Path, files: &[(&str, Vec<u8>)]) -> Result<()> {
    fs::create_dir(out)?;
    let mut manifest = String::new();
    for (file, bytes) in files {
        fs::write(out.join(file), bytes)?;
        manifest.push_str(&format!("{}  {file}\n", sha(bytes)));
    }
    fs::write(out.join("members.sha256"), &manifest)?;
    fs::write(
        out.join("SEALED"),
        format!("{}  members.sha256\n", sha(manifest.as_bytes())),
    )?;
    Ok(())
}

#[derive(Default)]
struct Tape {
    seen: BTreeMap<Vec<u16>, usize>,
    blind: Vec<Value>,
    labels: Vec<Value>,
    joins: Vec<Value>,
}

impl Tape {
    fn add(&mut self, prefix: &[u16], target: &[u16], row: usize) -> Result<()> {
        for (offset, &label) in target.iter().enumerate() {
            let sequence = [prefix, &target[..offset]].concat();
            require(
                !self.seen.contains_key(&sequence),
                "distinct canonical question boundaries collide exactly",
            )?;
            let id = self.blind.len();
            self.seen.insert(sequence.clone(), id);
            self.blind.push(json!({"id":id,"prefix":sequence}));
            self.labels.push(json!({"id":id,"target":label}));
            self.joins
                .push(json!({"request":id,"id":row,"offset":offset,"target":label}));
        }
        Ok(())
    }
}

fn reversal(original: &str, a: &str, b: &str) -> Result<String> {
    require(
        original.matches(a).count() == 1 && original.matches(b).count() == 1,
        "fact span is not unique",
    )?;
    let left = original.find(a).ok_or("missing first fact slot")?;
    let right = original.find(b).ok_or("missing second fact slot")?;
    require(
        left + a.len() <= right,
        "fact spans overlap or reverse order",
    )?;
    Ok(format!(
        "{}{b}{}{a}{}",
        &original[..left],
        &original[left + a.len()..right],
        &original[right + b.len()..]
    ))
}

const OLD_TEACHER: &str = "75414fa164f474f1b362db19c150aec20149ceec104b3c7709890171b00e7bb9";
const OLD_HELD: &str = "b2f8e70afc8f88d2f259112c2b59a7a3973afdc1ffabb1464df7912796c70ca6";
const TRAIN_FAMILIES: [&str; 3] = ["canonical", "training1", "training2"];
const HELD_FAMILIES: [&str; 2] = ["held1", "held2"];
// Within each four-answer block: (target slot order, answer-block indices
// whose source slot is exchanged under crossed training). The placement of
// exchanged blocks counterbalances summed question ordinal across families.
const SCHEDULE: [[([usize; 4], [usize; 2]); 2]; 3] = [
    [([0, 0, 1, 1], [0, 3]), ([0, 0, 1, 1], [0, 2])],
    [([0, 1, 0, 1], [1, 2]), ([0, 1, 1, 0], [2, 3])],
    [([1, 0, 0, 1], [0, 2]), ([1, 0, 0, 1], [0, 1])],
];

#[derive(Default)]
struct Panel {
    projection: Vec<Value>,
    truth: Vec<Value>,
    tape: Tape,
    request_begin: Vec<usize>,
}

struct Variant<'a> {
    cohort: &'a str,
    passage: &'a str,
    slot: &'a str,
    family: &'a str,
    facts: &'a str,
    context: &'a str,
    question: &'a str,
}

impl Panel {
    fn add(
        &mut self,
        encoder: &DialogueEncoder<'_>,
        v: Variant<'_>,
        target: &Slot,
        opposite: &Slot,
    ) -> Result<()> {
        validate_question(v.question)?;
        let message = format!("{} {}", v.context, v.question);
        let prefix = boundary(encoder, &message, target)?;
        let id = self.projection.len();
        self.request_begin.push(self.tape.blind.len());
        self.tape.add(&prefix, target.target, id)?;
        self.projection
            .push(json!({"id":id,"messages":[{"role":"user","content":message}],"prefix":prefix}));
        self.truth
            .push(json!({"id":id,"cohort":v.cohort,"passage":v.passage,
            "slot":v.slot,"family":v.family,"facts":v.facts,"target":target.target,
            "opposite_target":opposite.target,"prefix_u16le_sha256":ids_sha(&prefix)}));
        Ok(())
    }
}

fn train_panel(encoder: &DialogueEncoder<'_>, editorial: &Value) -> Result<Panel> {
    let mut panel = Panel::default();
    for facts in ["original", "swapped"] {
        for (family_index, family) in TRAIN_FAMILIES.into_iter().enumerate() {
            for (slot_index, slot) in SLOTS.iter().enumerate() {
                let pair = 2 * (slot_index / 2);
                let other = &SLOTS[slot_index ^ 1];
                let original = text(&editorial["passages"][slot.passage])?;
                let swapped = reversal(original, SLOTS[pair].answer, SLOTS[pair + 1].answer)?;
                let (context, target, opposite) = if facts == "original" {
                    (original, slot, other)
                } else {
                    (swapped.as_str(), other, slot)
                };
                panel.add(
                    encoder,
                    Variant {
                        cohort: "train_wording",
                        passage: slot.passage,
                        slot: slot.name,
                        family,
                        facts,
                        context,
                        question: text(&editorial["questions"][slot.name][family_index])?,
                    },
                    target,
                    opposite,
                )?;
            }
        }
    }
    require(
        panel.projection.len() == 24 && panel.tape.blind.len() == 108,
        "wrong training roster",
    )?;
    Ok(panel)
}

#[derive(Clone, Copy, Default)]
struct Census {
    answers: usize,
    token_events: usize,
    answer_ordinal_sum: usize,
    token_start_sum: usize,
}

fn train_files(panel: &Panel) -> Result<Vec<(&'static str, Vec<u8>)>> {
    let mut labels = [Vec::new(), Vec::new()];
    let mut order = Vec::new();
    let mut counts = [[[Census::default(); 4]; 3]; 2];
    let mut by_facts = [[[[0usize; 2]; 4]; 3]; 2];
    for (family, schedule) in SCHEDULE.into_iter().enumerate() {
        for (pair, (target_slots, swapped_positions)) in schedule.into_iter().enumerate() {
            for (ordinal, local_slot) in target_slots.into_iter().enumerate() {
                let target_slot = pair * 2 + local_slot;
                let crossed_swapped = swapped_positions.contains(&ordinal);
                let crossed_slot = if crossed_swapped {
                    target_slot ^ 1
                } else {
                    target_slot
                };
                let target = SLOTS[target_slot].target;
                let answer_ordinal = order.len();
                let token_start = labels[0].len();
                let mut prompts = Vec::new();
                for (arm, (slot, swapped)) in
                    [(target_slot, false), (crossed_slot, crossed_swapped)]
                        .into_iter()
                        .enumerate()
                {
                    let row = 12 * usize::from(swapped) + 4 * family + slot;
                    let first = panel.request_begin[row];
                    let real: Vec<u16> =
                        serde_json::from_value(panel.truth[row]["target"].clone())?;
                    require(
                        real == target,
                        "supervised complete original IDs differ between arms",
                    )?;
                    labels[arm].extend_from_slice(&panel.tape.labels[first..first + target.len()]);
                    counts[arm][family][slot].answers += 1;
                    counts[arm][family][slot].token_events += target.len();
                    counts[arm][family][slot].answer_ordinal_sum += answer_ordinal;
                    counts[arm][family][slot].token_start_sum += token_start;
                    by_facts[arm][family][slot][usize::from(swapped)] += 1;
                    prompts.push(json!({"row":row,"first_request":first}));
                }
                order.push(
                    json!({"family":TRAIN_FAMILIES[family],"answer_ordinal":answer_ordinal,
                    "token_start":token_start,"target_id_count":target.len(),
                    "single":prompts[0],"crossed":prompts[1]}),
                );
            }
        }
    }
    require(
        labels.iter().all(|v| v.len() == 108)
            && labels[0]
                .iter()
                .zip(&labels[1])
                .all(|(a, b)| a["target"] == b["target"])
            && by_facts[0].iter().flatten().all(|c| *c == [2, 0])
            && by_facts[1].iter().flatten().all(|c| *c == [1, 1]),
        "target tape or question/fact exposure census mismatch",
    )?;
    let mut balance = Vec::new();
    for (slot, spec) in SLOTS.iter().enumerate() {
        let sum = |arm: usize| {
            counts[arm]
                .iter()
                .map(|row| row[slot])
                .fold(Census::default(), |mut a, b| {
                    a.answers += b.answers;
                    a.token_events += b.token_events;
                    a.answer_ordinal_sum += b.answer_ordinal_sum;
                    a.token_start_sum += b.token_start_sum;
                    a
                })
        };
        let a = sum(0);
        let b = sum(1);
        let token_start_delta = b.token_start_sum as i64 - a.token_start_sum as i64;
        require(
            a.answers == 6
                && b.answers == 6
                && a.answer_ordinal_sum == b.answer_ordinal_sum
                && token_start_delta == [-2, 2, 0, 0][slot],
            "answer order counterbalance differs",
        )?;
        balance.push(json!({"slot":spec.name,"answers_per_arm":6,
            "summed_answer_ordinal":a.answer_ordinal_sum,"crossed_minus_single_summed_token_start":token_start_delta,
            "single_token_events":a.token_events,"crossed_token_events":b.token_events}));
    }
    Ok(vec![
        ("blind.jsonl", lines(&panel.tape.blind)?),
        ("single.jsonl", lines(&labels[0])?),
        ("crossed.jsonl", lines(&labels[1])?),
        ("joins.jsonl", lines(&panel.tape.joins)?),
        (
            "order.json",
            document(&json!({"schedule":order,"balance":balance,
            "target_order_exact":true,"target_multiset_exact":true,"question_by_family_counts_exact":true}))?,
        ),
    ])
}

fn novel_questions(train: &Value, old_held: &Value, held: &Value) -> Result<()> {
    let mut wording = std::collections::BTreeSet::new();
    let mut validate = |items: &Value, n: usize| -> Result<()> {
        let items = items.as_array().ok_or("missing question family")?;
        require(items.len() == n, "wrong question family count")?;
        for q in items {
            let q = text(q)?;
            validate_question(q)?;
            let normalized: String = q
                .chars()
                .filter(|c| c.is_alphanumeric())
                .flat_map(char::to_lowercase)
                .collect();
            require(
                wording.insert(normalized),
                "normalized questions overlap an earlier family",
            )?;
        }
        Ok(())
    };
    for slot in &SLOTS {
        validate(&train["questions"][slot.name], 3)?;
        validate(&old_held["questions"][slot.name], 2)?;
        validate(&held["known_questions"][slot.name], 2)?;
    }
    for category in ["rank", "date"] {
        let q = &held["fresh"][category]["questions"];
        require(
            q.as_array().is_some_and(|q| q.len() == 2),
            "fresh passage must have two semantic slots",
        )?;
        for slot in 0..2 {
            validate(&q[slot], 2)?;
        }
    }
    require(
        wording.len() == 36,
        "unexpected globally unique question census",
    )
}

fn add_held(
    encoder: &DialogueEncoder<'_>,
    panel: &mut Panel,
    train: &Value,
    held: &Value,
) -> Result<()> {
    for (cohort, fresh) in [("held_known", false), ("held_fresh", true)] {
        for facts in ["original", "swapped"] {
            for (family_idx, family) in HELD_FAMILIES.into_iter().enumerate() {
                for (idx, slot) in SLOTS.iter().enumerate() {
                    let first = 2 * (idx / 2);
                    let a = &SLOTS[first];
                    let b = &SLOTS[first + 1];
                    let other = &SLOTS[idx ^ 1];
                    let old_original = text(&train["passages"][slot.passage])?;
                    let original = if fresh {
                        text(&held["fresh"][slot.passage]["original"])?
                    } else {
                        old_original
                    };
                    let swapped = reversal(original, a.answer, b.answer)?;
                    if fresh {
                        require(SLOTS.iter().all(|s|train["passages"][s.passage].as_str()!=Some(original)) &&
                            text(&held["fresh"][slot.passage]["swapped"])?==swapped,
                            "fresh context repeats a known passage or changes text outside the two values")?;
                    }
                    let (context, target, opposite) = if facts == "original" {
                        (original, slot, other)
                    } else {
                        (swapped.as_str(), other, slot)
                    };
                    let (passage, semantic_slot, questions) = if fresh {
                        let (p, s) = match idx {
                            0 => ("fresh_rank", "fresh_rank_0"),
                            1 => ("fresh_rank", "fresh_rank_1"),
                            2 => ("fresh_date", "fresh_date_0"),
                            _ => ("fresh_date", "fresh_date_1"),
                        };
                        (p, s, &held["fresh"][slot.passage]["questions"][idx % 2])
                    } else {
                        (slot.passage, slot.name, &held["known_questions"][slot.name])
                    };
                    panel.add(
                        encoder,
                        Variant {
                            cohort,
                            passage,
                            slot: semantic_slot,
                            family,
                            facts,
                            context,
                            question: text(&questions[family_idx])?,
                        },
                        target,
                        opposite,
                    )?;
                }
            }
        }
    }
    require(
        panel.projection.len() == 56 && panel.tape.blind.len() == 252,
        "unexpected fact prompts or complete teacher positions",
    )
}

fn add_guards(
    encoder: &DialogueEncoder<'_>,
    panel: &mut Panel,
    prev_proj: &Value,
    prev_truth: &Value,
) -> Result<()> {
    let mut seen = std::collections::BTreeSet::new();
    let guard = prev_truth["rows"]
        .as_array()
        .ok_or("missing prior guard records")?
        .iter()
        .filter(|r| r["cohort"] == "guard");
    for reference in guard {
        let original_id = reference["id"].as_u64().ok_or("invalid guard ID")? as usize;
        let old = &prev_proj["rows"][original_id];
        require(old["id"] == original_id, "invalid guard join")?;
        let prefix: Vec<u16> = serde_json::from_value(old["prefix"].clone())?;
        ensure_prefix(&prefix)?;
        let target: Vec<u16> = serde_json::from_value(reference["target"].clone())?;
        let hash = ids_sha(&prefix);
        require(
            reference["prefix_u16le_sha256"] == hash
                && !panel.tape.seen.contains_key(&prefix)
                && seen.insert(prefix.clone())
                && target.last() == Some(&1)
                && target[..target.len() - 1]
                    .iter()
                    .all(|i| (2..4096).contains(i)),
            "invalid or colliding guard reference",
        )?;
        let messages = old["messages"]
            .as_array()
            .ok_or("missing guard roles")?
            .iter()
            .map(|r| {
                Ok(Message {
                    role: text(&r["role"])?,
                    content: text(&r["content"])?,
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let encoded = encoder.encode_assistant_prefix(&messages);
        require(
            encoded.emitted_turns == messages.len()
                && encoded.special_token_occurrences == 0
                && encoded
                    .tokens
                    .iter()
                    .copied()
                    .eq(prefix.iter().map(|&i| u32::from(i))),
            "ordinary guard prefix differs from stock role encoder",
        )?;
        let id = panel.projection.len();
        panel
            .projection
            .push(json!({"id":id,"messages":old["messages"],"prefix":prefix}));
        panel.truth.push(
            json!({"id":id,"cohort":"guard","passage":null,"slot":null,"family":null,
            "facts":null,"target":target,"opposite_target":null,"prefix_u16le_sha256":hash}),
        );
    }
    require(
        panel.projection.len() == 88,
        "expected 32 prior unrelated guard rows",
    )
}

fn eval(
    encoder: &DialogueEncoder<'_>,
    train: &Value,
    mut panel: Panel,
    previous: &Path,
    old_held: &Value,
    held: &Value,
    out: &Path,
) -> Result<()> {
    novel_questions(train, old_held, held)?;
    let prev_proj = read(&previous.join("projection.json"), GUARD_PROJECTION)?;
    let prev_truth = read(&previous.join("truth.json"), GUARD_TRUTH)?;
    require(
        prev_proj["tokenizer_sha256"] == TOKENIZER
            && prev_truth["projection_sha256"] == GUARD_PROJECTION
            && prev_truth["schema"] == "uor-r4.4407-wording-fact-truth/1",
        "prior guard receipt mismatch",
    )?;
    let bytes = authenticated(&previous.join("blind.jsonl"), OLD_TEACHER)?;
    let mut previous_prefixes = std::collections::BTreeSet::new();
    for record in std::str::from_utf8(&bytes)?.lines() {
        let r: Value = serde_json::from_str(record)?;
        previous_prefixes.insert(serde_json::from_value::<Vec<u16>>(r["prefix"].clone())?);
    }
    for row in prev_proj["rows"]
        .as_array()
        .ok_or("missing prior projection roster")?
    {
        previous_prefixes.insert(serde_json::from_value::<Vec<u16>>(row["prefix"].clone())?);
    }
    add_held(encoder, &mut panel, train, held)?;
    for row in &panel.tape.blind[108..] {
        let prefix: Vec<u16> = serde_json::from_value(row["prefix"].clone())?;
        require(
            !previous_prefixes.contains(&prefix),
            "held BPE prefix exactly overlaps an earlier released ordinary or teacher prefix",
        )?;
    }
    add_guards(encoder, &mut panel, &prev_proj, &prev_truth)?;
    let projection = document(&json!({"schema":"uor-r4.4402-natural-prefixes/1",
        "tokenizer_sha256":TOKENIZER,"rows":panel.projection}))?;
    let truth = document(
        &json!({"schema":"uor-r4.4408-crossed-facts-truth/1","projection_sha256":sha(&projection),
        "rows":panel.truth}),
    )?;
    write_packet(
        out,
        &[
            ("projection.json", projection),
            ("truth.json", truth),
            ("blind.jsonl", lines(&panel.tape.blind)?),
            ("labels.jsonl", lines(&panel.tape.labels)?),
            ("joins.jsonl", lines(&panel.tape.joins)?),
            ("empty.jsonl", vec![]),
        ],
    )
}

fn verify_train(path: &Path, files: &[(&str, Vec<u8>)]) -> Result<()> {
    let manifest = fs::read(path.join("members.sha256"))?;
    let seal = fs::read(path.join("SEALED"))?;
    require(
        seal == format!("{}  members.sha256\n", sha(&manifest)).as_bytes(),
        "unsealed training packet",
    )?;
    let mut expected = String::new();
    for (name, bytes) in files {
        require(
            fs::read(path.join(name))? == *bytes,
            "sealed training packet differs from a fresh build",
        )?;
        expected.push_str(&format!("{}  {name}\n", sha(bytes)));
    }
    require(
        manifest == expected.as_bytes(),
        "unexpected training manifest",
    )
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [mode, tokenizer, train, rest @ ..] = args.as_slice() else {
        return Err("usage: train TOKENIZER 4407_TRAIN_EDITORIAL NEW_TRAIN | eval TOKENIZER 4407_TRAIN_EDITORIAL SEALED_TRAIN 4407_EVAL 4407_HELD_EDITORIAL 4408_HELD_EDITORIAL HELD_SHA NEW_EVAL".into());
    };
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&authenticated(
        Path::new(tokenizer),
        TOKENIZER,
    )?)
    .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let train = read(Path::new(train), TRAIN)?;
    let panel = train_panel(&encoder, &train)?;
    let files = train_files(&panel)?;
    match (mode.as_str(), rest) {
        ("train", [out]) => write_packet(Path::new(out), &files),
        ("eval", [train_panel, previous, old_held, held, held_sha, out]) => {
            verify_train(Path::new(train_panel), &files)?;
            let old_held = read(Path::new(old_held), OLD_HELD)?;
            let held = read(Path::new(held), held_sha)?;
            eval(
                &encoder,
                &train,
                panel,
                Path::new(previous),
                &old_held,
                &held,
                Path::new(out),
            )
        }
        _ => Err("invalid panel command".into()),
    }
}
