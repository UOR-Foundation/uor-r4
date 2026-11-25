use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File},
    io::{BufRead, BufReader},
    path::Path,
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{key_distance, Action, Candidate, Key, Reader, State, COPY, STOP},
};

use crate::{
    device_packet::{self, Case, DeviceRow, Frame, Tape},
    sha, Result,
};

type Phase = (u32, [u32; 2]);

#[derive(Deserialize)]
struct TeacherUnit {
    output_start: usize,
    opener: Vec<u32>,
    body: Vec<u32>,
    source: usize,
    period: usize,
    rival: usize,
}

#[derive(Deserialize)]
struct TeacherTurn {
    id: String,
    pair: String,
    role_pair: String,
    wording: String,
    first_prompt: Vec<u32>,
    generated_history: Vec<u32>,
    second_suffix: Vec<u32>,
    prompt_ids: Vec<u32>,
    frame: Frame,
    expected: Vec<u32>,
    units: Vec<TeacherUnit>,
    decision_offset: usize,
}

#[derive(Deserialize, Serialize)]
pub struct Prepared {
    pub schema: String,
    pub parent_sha256: String,
    pub teacher_sha256: String,
    pub fit_request_sha256: String,
    pub vocabulary: u32,
    pub signatures: Vec<[u32; 2]>,
    pub cases: usize,
    pub rows: usize,
    pub turns: usize,
    pub instruction_separation: Value,
    pub source_ties: Value,
}

struct Observation {
    offset: usize,
    key: Key,
    target: Candidate,
}

impl TeacherTurn {
    fn into_tape(&self, vocabulary: u32, eos: u32) -> Result<Tape> {
        if !self.generated_history.starts_with(&self.first_prompt)
            || self.generated_history.len() <= self.first_prompt.len()
            || self.generated_history.last() != Some(&eos)
            || self.frame.user_start < self.generated_history.len()
            || self.prompt_ids.len() != self.generated_history.len() + self.second_suffix.len()
            || !self.prompt_ids.starts_with(&self.generated_history)
            || !self.prompt_ids.ends_with(&self.second_suffix)
        {
            return Err(format!("{} has no consistent real assistant history", self.id).into());
        }
        let tape = Tape {
            ids: self.prompt_ids.clone(),
            frame: self.frame.clone(),
            eos,
        };
        tape.check(vocabulary)?;
        Ok(tape)
    }

    fn observations(&self, tape: &Tape, instruction: [i16; 32]) -> Result<Vec<Observation>> {
        let turn = tape.turn();
        let mut state = State::default();
        let mut samples = Vec::new();
        let mut offset = 0;
        let choose = |action,
                      offset,
                      state: &mut State,
                      samples: &mut Vec<Observation>|
         -> Result<Candidate> {
            let target = turn.resolve(action).ok_or_else(|| {
                format!("{} has no unique physical source for {action:?}", self.id)
            })?;
            if self.expected.get(offset) != Some(&target.token) {
                return Err(format!("{} differs from its expected ID at {offset}", self.id).into());
            }
            samples.push(Observation {
                offset,
                key: state.key(instruction),
                target,
            });
            state.apply(&turn, target)?;
            Ok(target)
        };
        if !(3..=4).contains(&self.units.len())
            || self.expected.last() != Some(&tape.eos)
            || self.expected.len() > crate::CAP
        {
            return Err(format!("{} has invalid train completion", self.id).into());
        }
        for (span_index, unit) in self.units.iter().enumerate() {
            if unit.output_start != offset
                || (span_index == 3 && self.decision_offset != offset)
                || !self.expected[offset..].starts_with(&unit.opener)
                || unit.opener.is_empty()
                || unit.body.len() < 2
                || unit.source >= unit.period
                || tape.ids.get(unit.source..=unit.period) != Some(unit.body.as_slice())
                || !turn.user_content.contains(&unit.rival)
                || unit.rival == unit.source
                || tape.ids.get(unit.rival) != unit.body.first()
            {
                return Err(format!(
                    "{} has an invalid aligned source at output {offset}",
                    self.id
                )
                .into());
            }
            for &id in &unit.opener {
                choose(Action::literal(id), offset, &mut state, &mut samples)?;
                offset += 1;
            }
            let target = choose(
                Action::copy(signature(tape, unit.source)?),
                offset,
                &mut state,
                &mut samples,
            )?;
            if usize::try_from(target.source)? != unit.source
                || usize::try_from(target.period)? != unit.period
            {
                return Err(
                    format!("{} reader resolved a different source than TRAIN", self.id).into(),
                );
            }
            offset += 1;
            for source in unit.source + 1..=unit.period {
                let step = state
                    .advance(&turn)?
                    .ok_or("TRAIN cursor released before period")?;
                if step.candidate.source as usize != source
                    || self.expected.get(offset) != Some(&step.candidate.token)
                {
                    return Err(format!(
                        "{} failed physical cursor replay at output {offset}",
                        self.id
                    )
                    .into());
                }
                offset += 1;
            }
        }
        if offset + 1 != self.expected.len()
            || (self.units.len() == 3 && self.decision_offset != offset)
            || state.completed as usize != self.units.len()
        {
            return Err(format!("{} has invalid EOS alignment", self.id).into());
        }
        choose(Action::stop(), offset, &mut state, &mut samples)?;
        Ok(samples)
    }
}

fn signature(tape: &Tape, source: usize) -> Result<[u32; 2]> {
    if source < tape.frame.user_start + 2 || source >= tape.frame.user_end {
        return Err("TRAIN source has no current-user declaration signature".into());
    }
    Ok(tape.ids[source - 2..source].try_into()?)
}

fn comparison<'a>(
    turns: &'a [TeacherTurn],
    rows: &'a [Vec<Observation>],
    pair: impl Fn(&'a TeacherTurn) -> &'a str,
    decision: impl Fn(&TeacherTurn) -> usize,
) -> Result<Value> {
    let mut groups = BTreeMap::<&str, Vec<&Observation>>::new();
    for (turn, samples) in turns.iter().zip(rows) {
        let offset = decision(turn);
        let observed = samples
            .iter()
            .find(|item| item.offset == offset)
            .ok_or("missing measured TRAIN decision")?;
        groups.entry(pair(turn)).or_default().push(observed);
    }
    let mut distances = BTreeMap::<u32, u32>::new();
    for (pair, rows) in &groups {
        if rows.len() != 2 || rows[0].target.action == rows[1].target.action {
            return Err(
                format!("TRAIN pair {pair} does not contain two opposite target actions").into(),
            );
        }
        let distance =
            key_distance(&rows[0].key, &rows[1].key).ok_or("TRAIN pair changed decision state")?;
        *distances.entry(distance).or_default() += 1;
    }
    let collisions = distances.get(&0).copied().unwrap_or(0);
    if groups.is_empty() || collisions as usize == groups.len() {
        return Err("all opposite TRAIN pairs collide in the actual projected keys".into());
    }
    Ok(json!({"pairs": groups.len(), "collisions": collisions, "distance_counts": distances}))
}

fn phase(key: Key) -> Phase {
    (key.completed, key.recent)
}

fn nearest(
    turns: &[TeacherTurn],
    train: &[Vec<Observation>],
    select: impl Fn(usize, &Observation) -> bool,
) -> Value {
    let actions: Vec<_> = train
        .iter()
        .enumerate()
        .flat_map(|(id, rows)| {
            rows.iter()
                .filter(move |row| row.key.recent == [u32::MAX; 2])
                .map(move |row| (id, row))
        })
        .filter(|(id, row)| select(*id, row))
        .collect();
    let mut counts = [0usize; 4];
    for &(id, needle) in &actions {
        let mut same = None;
        let mut other = None;
        for &(neighbor, row) in &actions {
            if turns[neighbor].wording == turns[id].wording {
                continue;
            }
            if let Some(distance) = key_distance(&needle.key, &row.key) {
                let best = if needle.target.action == row.target.action {
                    &mut same
                } else {
                    &mut other
                };
                if best.is_none_or(|current| distance < current) {
                    *best = Some(distance);
                }
            }
        }
        let category = match (same, other) {
            (Some(same), Some(other)) if same < other => 0,
            (Some(same), Some(other)) if same == other => 1,
            (Some(_), Some(_)) => 2,
            _ => 3,
        };
        counts[category] += 1;
    }
    json!({"observations": actions.len(), "leave_out_same_wording_family": true, "nearer_same": counts[0], "tie": counts[1],
        "nearer_other": counts[2], "missing_alternative": counts[3]})
}

pub fn prepare(parent: &Path, teacher: &Path, out: &Path) -> Result<()> {
    let started = std::time::Instant::now();
    let model_bytes = fs::read(parent)?;
    let model = IntegerDiscreteModel::from_bytes(&model_bytes)?;
    if model.role_action().is_some() || model.question_reader().is_none() {
        return Err("TRAIN preparation needs the ordinary parent artifact".into());
    }
    let vocabulary = model.shape().vocabulary;
    let roots = model.packed_codebook_roots();
    if roots.len() != vocabulary as usize || model.shape().blocks != 4 {
        return Err("parent has no four-block projected token geometry".into());
    }
    let turns: Vec<TeacherTurn> = BufReader::new(File::open(teacher)?)
        .lines()
        .map(|line| -> Result<TeacherTurn> { Ok(serde_json::from_str(&line?)?) })
        .collect::<Result<_>>()?;
    if turns.is_empty()
        || turns
            .iter()
            .map(|row| &row.id)
            .collect::<BTreeSet<_>>()
            .len()
            != turns.len()
    {
        return Err("empty or repeated TRAIN IDs".into());
    }
    let tapes = turns
        .iter()
        .map(|row| row.into_tape(vocabulary, crate::EOS))
        .collect::<Result<Vec<_>>>()?;
    let context = model.shape().context as usize;
    if tapes.iter().any(|tape| {
        tape.ids.len() > context
            || tape.frame.period != tapes[0].frame.period
            || tape.frame.other_sentence_ends != tapes[0].frame.other_sentence_ends
    }) {
        return Err("TRAIN context or punctuation disagrees with the shared frame".into());
    }
    let mut signatures = BTreeSet::new();
    for (row, tape) in turns.iter().zip(&tapes) {
        for unit in &row.units {
            signatures.insert(signature(tape, unit.source)?);
        }
    }
    let signatures: Vec<_> = signatures.into_iter().collect();
    let observations = turns
        .iter()
        .zip(&tapes)
        .map(|(teacher, tape)| {
            teacher.observations(tape, tape.turn().instruction(&roots, &signatures)?)
        })
        .collect::<Result<Vec<_>>>()?;
    let pairs = comparison(
        &turns,
        &observations,
        |row| &row.pair,
        |row| row.decision_offset,
    )?;
    let roles = comparison(&turns, &observations, |row| &row.role_pair, |_| 0)?;
    let distinct_instruction_keys = observations
        .iter()
        .map(|rows| rows[0].key.instruction)
        .collect::<BTreeSet<_>>()
        .len();
    let distinct_keys = observations
        .iter()
        .flatten()
        .map(|row| row.key)
        .collect::<BTreeSet<_>>();
    let first_role = nearest(&turns, &observations, |_, row| row.offset == 0);
    let third_release = nearest(&turns, &observations, |index, row| {
        row.offset == turns[index].decision_offset
    });
    let instruction_separation = json!({"distinct_instruction_keys": distinct_instruction_keys,
        "distinct_state_keys": distinct_keys.len(), "matched_third_period": pairs,
        "matched_first_role": roles, "train_nearest_first_role": first_role,
        "train_nearest_third_period": third_release });
    let mut phases = BTreeMap::<Phase, BTreeSet<Action>>::new();
    for sample in observations.iter().flatten() {
        let candidates = phases.entry(phase(sample.key)).or_default();
        candidates.insert(sample.target.action);
        if sample.target.action.kind == COPY {
            candidates.extend(signatures.iter().copied().map(Action::copy));
        }
    }
    let rows: Vec<_> = distinct_keys
        .into_iter()
        .flat_map(|key| {
            phases[&phase(key)]
                .iter()
                .copied()
                .map(move |action| DeviceRow {
                    key,
                    action,
                    votes: [0; 2],
                })
        })
        .collect();
    Reader::new(
        vocabulary,
        signatures.clone(),
        rows.iter().map(|row| row.arm(0)).collect(),
    )?;
    let cases: Vec<_> = observations
        .iter()
        .zip(&tapes)
        .flat_map(|(rows, tape)| {
            rows.iter().map(move |row| Case {
                tape,
                key: row.key,
                target: Some(row.target),
            })
        })
        .collect();
    let copy_count = cases
        .iter()
        .filter(|case| case.target.is_some_and(|target| target.action.kind == COPY))
        .count();
    let eos_count = cases
        .iter()
        .filter(|case| case.target.is_some_and(|target| target.action.kind == STOP))
        .count();
    let mut same_id_earlier = 0;
    let mut same_id_later = 0;
    for case in cases
        .iter()
        .filter(|case| case.target.is_some_and(|target| target.action.kind == COPY))
    {
        let target = case.target.expect("copy target");
        for competing in signatures
            .iter()
            .filter_map(|&signature| case.tape.turn().resolve(Action::copy(signature)))
        {
            if competing.token == target.token && competing.source != target.source {
                if competing.source < target.source {
                    same_id_earlier += 1;
                } else {
                    same_id_later += 1;
                }
            }
        }
    }
    if same_id_earlier == 0 || same_id_later == 0 {
        return Err("TRAIN has no resolvable same-ID wrong source in both site orders".into());
    }
    let source_ties = json!({"source_entry_targets": copy_count, "real_eos_targets": eos_count,
        "same_id_rivals_at_earlier_address": same_id_earlier, "same_id_rivals_at_later_address": same_id_later,
        "tie_rule": "distance ascending, votes descending, source address ascending, canonical action ascending"});
    let packet = device_packet::fit_request(&rows, &cases, &roots, &signatures)?;
    let prepared = Prepared {
        schema: "uor-r4.role-action-prefit/1".into(),
        parent_sha256: sha(&model_bytes),
        teacher_sha256: sha(&fs::read(teacher)?),
        fit_request_sha256: sha(&packet),
        vocabulary,
        signatures,
        cases: cases.len(),
        rows: rows.len(),
        turns: turns.len(),
        instruction_separation,
        source_ties,
    };
    fs::create_dir(out)?;
    device_packet::write_new(&out.join("fit.request"), &packet)?;
    device_packet::write_new(
        &out.join("prefit.json"),
        &serde_json::to_vec_pretty(&prepared)?,
    )?;
    println!(
        "{}",
        json!({"prefit": prepared, "elapsed_us": started.elapsed().as_micros()})
    );
    Ok(())
}
