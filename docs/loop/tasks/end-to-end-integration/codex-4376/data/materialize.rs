#[path = "../../codex-4375/supply-next/census.rs"]
mod supply;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use supply::Candidate;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn normalize(s: &str) -> String {
    s.to_lowercase()
        .split(|ch: char| !ch.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn token_hash(ids: impl Iterator<Item = u32>) -> String {
    let bytes: Vec<_> = ids
        .flat_map(|id| {
            u16::try_from(id)
                .expect("native ID must fit u16")
                .to_le_bytes()
        })
        .collect();
    hash(&bytes)
}

fn successor_pin(prefix_hash: &str, index: usize) -> String {
    hash(format!("uor-r4.v3-release-successor/1\n{prefix_hash}\n{index}\n").as_bytes())
}

struct Row {
    case: Value,
    component: usize,
    record: String,
    turn: String,
    question: String,
    release: String,
    answer: String,
    source_tokens: usize,
    history_turns: usize,
    prompt_tokens: usize,
    question_tokens: usize,
    release_tokens: usize,
    continuing: bool,
    left_context: String,
    right_context: String,
}

fn materialize(c: Candidate<'_>) -> Option<Row> {
    let source_end = c.source_start + c.released.len();
    let successor = *c.prefix.get(source_end)?;
    let body_end = c.body_byte_start + c.release.len();
    let after = c.body.get(body_end..)?;
    let next = after.strip_prefix(' ')?;
    let before = &c.body[..c.body_byte_start];
    if !next.starts_with(|ch: char| ch.is_ascii_uppercase())
        || c.prefix.get(c.user_range.clone()) != Some(c.source)
        || source_end >= c.user_range.end
        || c.tokenizer.decode_bytes(&[*c.released.last()?]) != b"."
        || successor <= c.eos
    {
        return None;
    }
    let continuation = c.content.get(c.released.len()).copied();
    if continuation.is_some_and(|next| next != successor) {
        return None;
    }

    // The direct source uses one synthetic leading space. All original indexes below are bytes.
    let first = c.history.first()?.content;
    let body_start = c.raw_start.checked_sub(c.body_byte_start)?;
    let prefix_hash = token_hash(c.prefix.iter().copied());
    let mut token_end = 0;
    let successor_bytes = c.tokenizer.decode_bytes(&[successor]);
    let mut other = None;
    for (index, &id) in c.source.iter().enumerate() {
        let token_start = token_end;
        token_end += c.tokenizer.decode_bytes(&[id]).len();
        let absolute = c.user_range.start + index;
        if absolute == source_end {
            if token_start != c.raw_start + c.release.len() + 1
                || !after.as_bytes().starts_with(&successor_bytes)
                || token_end > body_start + c.body.len() + 1
            {
                return None;
            }
        }
        if (c.source_start..=source_end).contains(&absolute)
            || id != successor
            || c.prefix[absolute] != successor
        {
            continue;
        }
        let (Some(raw_start), Some(raw_end)) =
            (token_start.checked_sub(1), token_end.checked_sub(1))
        else {
            continue;
        };
        if raw_start >= body_start && raw_end <= body_start + c.body.len() {
            other.get_or_insert(json!({
                "absolute_index":absolute,
                "token_id":id,
                "pin":successor_pin(&prefix_hash, absolute),
                "encoded_byte_range":[token_start,token_end],
                "raw_bytes_if_char_aligned":first.get(raw_start..raw_end).map(|_| [raw_start,raw_end]),
            }));
        }
    }
    let raw_end = c.raw_start + c.release.len();
    if first.get(c.raw_start..raw_end) != Some(c.release) {
        return None;
    }
    let message_hash = hash(first.as_bytes());
    let pin = hash(
        format!(
            "uor-r4.v3-source-authority/1\n{prefix_hash}\n{message_hash}\n{}\n{raw_end}\n",
            c.raw_start,
        )
        .as_bytes(),
    );
    let raw_bytes = [c.raw_start, raw_end];
    let binding =
        json!({"prefix_sha256":prefix_hash,"first_user_sha256":message_hash,"raw_bytes":raw_bytes});
    let expected: Vec<_> = c.content.iter().copied().chain([c.eos]).collect();
    let messages: Vec<_> = c
        .history
        .iter()
        .map(|m| json!({"role":m.role,"content":m.content}))
        .collect();
    let release_hash = token_hash(c.prefix.iter().chain(c.released).copied());
    Some(Row {
        case: json!({
            "condition":if continuation.is_some() {"continue"} else {"stop"},
            "prompt_ids":c.prefix,"source_range":[c.source_start,source_end],"emitted_ids":c.released,
            "expected_ids":expected,"expected_release_id":expected[c.released.len()],
            "release_prefix_sha256":release_hash,
            "record_sha256":hash(c.record.as_bytes()),"turn_sha256":hash(c.turn.as_bytes()),
            "claim":{"authority":binding,"claim":binding},"claim_pin":pin,"raw_bytes":raw_bytes,"route":"direct",
            "first_span":c.release,"expected_reply":c.answer,"instruction":c.question,"question_ids":c.question_ids,
            "messages":messages,"messages_sha256":hash(&serde_json::to_vec(&messages).expect("JSON messages")),
            "source_successor_index":source_end,"source_successor_id":successor,
            "source_successor_pin":successor_pin(&prefix_hash, source_end),"wrong_occurrence":other,
            "original_article":c.article,"original_dialogue_id":c.record,"original_turn_id":c.turn,
            "original_turn_one_based":c.ordinal+1,"source_component":c.component,
        }),
        component: c.component,
        record: c.record.into(),
        turn: c.turn.into(),
        question: normalize(c.question),
        release: normalize(c.release),
        answer: normalize(c.answer),
        source_tokens: c.source.len(),
        history_turns: c.ordinal,
        prompt_tokens: c.prefix.len(),
        question_tokens: c.question_ids,
        release_tokens: c.released.len(),
        continuing: continuation.is_some(),
        left_context: before
            .chars()
            .rev()
            .take(95)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect(),
        right_context: after.chars().take(95).collect(),
    })
}

#[derive(Default)]
struct Disjoint {
    components: BTreeSet<usize>,
    records: BTreeSet<String>,
    turns: BTreeSet<String>,
    questions: BTreeSet<String>,
    releases: BTreeSet<String>,
    answers: BTreeSet<String>,
}

impl Disjoint {
    fn contains(&self, row: &Row) -> bool {
        self.components.contains(&row.component)
            || self.records.contains(&row.record)
            || self.turns.contains(&row.turn)
            || self.questions.contains(&row.question)
            || self.releases.contains(&row.release)
            || self.answers.contains(&row.answer)
    }

    fn insert(&mut self, row: &Row) {
        self.components.insert(row.component);
        self.records.insert(row.record.clone());
        self.turns.insert(row.turn.clone());
        self.questions.insert(row.question.clone());
        self.releases.insert(row.release.clone());
        self.answers.insert(row.answer.clone());
    }
}

fn same_family(a: &Row, b: &Row) -> bool {
    a.component == b.component
        || a.record == b.record
        || a.turn == b.turn
        || a.question == b.question
        || a.release == b.release
        || a.answer == b.answer
}

fn pairs(rows: &[Row]) -> Vec<(&Row, &Row)> {
    let mut stops = BTreeMap::<usize, Vec<usize>>::new();
    for (i, row) in rows.iter().enumerate().filter(|(_, r)| !r.continuing) {
        stops.entry(row.question_tokens).or_default().push(i);
    }
    let mut edges = Vec::new();
    for (i, b) in rows.iter().enumerate().filter(|(_, r)| r.continuing) {
        for &j in stops.get(&b.question_tokens).into_iter().flatten() {
            let a = &rows[j];
            if !same_family(a, b) {
                edges.push((
                    a.release_tokens.abs_diff(b.release_tokens),
                    a.history_turns.abs_diff(b.history_turns),
                    a.prompt_tokens.abs_diff(b.prompt_tokens),
                    a.source_tokens.abs_diff(b.source_tokens),
                    j,
                    i,
                ));
            }
        }
    }
    edges.sort_unstable();
    let mut used = Disjoint::default();
    let mut output = Vec::new();
    for (_, _, _, _, j, i) in edges {
        let (a, b) = (&rows[j], &rows[i]);
        if !used.contains(a) && !used.contains(b) {
            output.push((a, b));
            used.insert(a);
            used.insert(b);
        }
    }
    output
}

fn forbidden(paths: &[String]) -> Result<(BTreeSet<String>, BTreeSet<String>)> {
    let mut releases = BTreeSet::new();
    let mut answers = BTreeSet::new();
    for f in paths {
        for line in fs::read_to_string(f)?.lines() {
            let row: Value = serde_json::from_str(line)?;
            releases.insert(normalize(
                row["shared_release_text"].as_str().ok_or("prior release")?,
            ));
            for side in row["sides"].as_array().ok_or("prior sides")? {
                answers.insert(normalize(
                    side["original_answer"].as_str().ok_or("prior answer")?,
                ));
            }
        }
    }
    Ok((releases, answers))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.len() != 8 {
        return Err("usage: materialize TRAIN TOKENIZER PRIOR_ACCEPTANCE PRIOR_TRAIN_RESERVATION OLD_FIT OLD_RESERVATION REVIEW_JSON OUTPUT".into());
    }
    let (releases, answers) = forbidden(&args[4..6])?;
    let review: BTreeMap<String, String> = serde_json::from_slice(&fs::read(&args[6])?)?;
    let output = Path::new(&args[7]);
    fs::create_dir(output)?;
    let mut rows = Vec::new();
    let mut initial = [0usize; 2];
    let mut eligible = [0usize; 2];
    let mut reviewed_out = [0usize; 2];
    let census = supply::scan(&args[..6], |c| {
        let idx = usize::from(c.answer != c.release);
        initial[idx] += 1;
        if releases.contains(&normalize(c.release)) || answers.contains(&normalize(c.answer)) {
            return;
        }
        if let Some(row) = materialize(c) {
            eligible[idx] += 1;
            if review.contains_key(row.case["turn_sha256"].as_str().expect("turn hash")) {
                reviewed_out[idx] += 1;
            } else {
                rows.push(row);
            }
        }
    })?;
    if initial != [6980, 410] {
        return Err(format!("unexpected strict candidate counts: {initial:?}").into());
    }
    let all = pairs(&rows);
    let supply_count = all.len();
    let selected_count = 36.min(supply_count);
    let reserve_count = selected_count / 3;
    let train_count = selected_count - reserve_count;
    // Spread reserve pairs across the same matching-quality ranks as fit.
    let (train, reserve): (Vec<_>, Vec<_>) = all
        .into_iter()
        .take(train_count + reserve_count)
        .enumerate()
        .partition(|(rank, _)| rank % 3 != 2);
    assert_eq!(train.len(), train_count);
    assert_eq!(reserve.len(), reserve_count);
    let selected: Vec<_> = train
        .into_iter()
        .chain(reserve)
        .map(|(_, pair)| pair)
        .collect();
    let cases = output.join("cases");
    fs::create_dir(&cases)?;
    let mut flat = BufWriter::new(fs::File::create(cases.join("cases.jsonl"))?);
    let mut device = BufWriter::new(fs::File::create(cases.join("pairs.jsonl"))?);
    let mut inspection = BufWriter::new(fs::File::create(output.join("inspection.jsonl"))?);
    let mut rivals = [[0; 2]; 2];
    let mut release_lengths_equal = [0; 2];
    let mut prompt_deltas = Vec::new();
    let mut question_lengths = BTreeMap::<usize, usize>::new();
    for (idx, &(stop, cont)) in selected.iter().enumerate() {
        let split = usize::from(idx >= train_count);
        let pair = idx + 1;
        release_lengths_equal[split] += usize::from(stop.release_tokens == cont.release_tokens);
        prompt_deltas.push(stop.prompt_tokens.abs_diff(cont.prompt_tokens));
        *question_lengths.entry(stop.question_tokens).or_default() += 1;
        let mut sides = Vec::new();
        for (side, row) in [stop, cont].into_iter().enumerate() {
            let id = 2 * idx + side + 1;
            let mut case = row.case.clone();
            case["id"] = json!(id);
            case["pair"] = json!(pair);
            case["split"] = json!(if split == 0 {
                "train"
            } else {
                "reserved_from_public_train"
            });
            let dir = cases.join(format!("{id:04}"));
            fs::create_dir(&dir)?;
            fs::write(
                dir.join("messages.json"),
                serde_json::to_vec(&case["messages"])?,
            )?;
            fs::write(dir.join("true.json"), serde_json::to_vec(&case["claim"])?)?;
            if case["wrong_occurrence"].is_object() {
                rivals[split][side] += 1;
                fs::write(
                    dir.join("wrong-successor.json"),
                    serde_json::to_vec(&case["wrong_occurrence"])?,
                )?;
            }
            writeln!(flat, "{}", case)?;
            writeln!(
                inspection,
                "{}",
                json!({
                    "id":id,"turn_sha256":case["turn_sha256"],"question":case["instruction"],
                    "first_span":case["first_span"],"left":row.left_context,"right":row.right_context,
                    "answer":case["expected_reply"],"condition":case["condition"]
                })
            )?;
            let released = case["emitted_ids"].as_array().ok_or("release ids")?;
            let prefix: Vec<_> = case["prompt_ids"]
                .as_array()
                .ok_or("prompt ids")?
                .iter()
                .chain(released)
                .collect();
            let suffix = &case["expected_ids"].as_array().ok_or("expected ids")?[released.len()..];
            sides.push(json!({"prefix":prefix,"expected":suffix}));
        }
        writeln!(
            device,
            "{}",
            json!({"pair_id":pair,"a":sides[0],"b":sides[1]})
        )?;
    }
    flat.flush()?;
    device.flush()?;
    inspection.flush()?;
    prompt_deltas.sort_unstable();
    let gate = json!({
        "schema":"uor-r4.quac-release-action-data/1",
        "input_sha256":census["input_sha256"],
        "strict_candidates_stop_continue":initial,
        "eligible_stop_continue_before_review":eligible,
        "human_rejected_stop_continue":reviewed_out,
        "review_sha256":hash(&fs::read(&args[6])?),
        "greedy_disjoint_supply_pairs":supply_count,
        "selected_train_reserve_pairs":[train_count,reserve_count],
        "exact_question_length_pairs":selected.len(),
        "exact_release_length_pairs_train_reserve":release_lengths_equal,
        "question_length_histogram":question_lengths,
        "prompt_length_delta_sorted":prompt_deltas,
        "wrong_successor_candidates_train_reserve_stop_continue":rivals,
        "genuine_history_rows":selected.len()*2,
        "distinct_source_components_records_turns_and_target_families":selected.len()*2,
        "model_executions":0,
    });
    fs::write(output.join("gate.json"), serde_json::to_vec_pretty(&gate)?)?;
    println!("{gate}");
    Ok(())
}
