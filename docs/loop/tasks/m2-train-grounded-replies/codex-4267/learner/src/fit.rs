use std::{collections::BTreeMap, path::Path};

use serde::Serialize;
use serde_json::{json, Value};
use uor_r4_integer::role_action::{
    instruction::{Bank, Feature, Features, Match, Mode},
    Reader, ABSENT, ADVANCE, COPY,
};

use crate::{
    input::{self, Census, Row, Source},
    packet::{self, Fitted, Frame, Replay, Request, Score, Trajectory, Words, BANKS, WIDTHS},
    Result,
};

const BANK_NAMES: [&str; BANKS] = [
    "admission",
    "whole",
    "opening",
    "home-release",
    "job-release",
];

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
enum Relation {
    Correct,
    Opposite,
    Equal,
    Missing,
}
impl Relation {
    fn from_distances(wanted: u32, other: u32) -> Self {
        if wanted == ABSENT || other == ABSENT {
            return Self::Missing;
        }
        match wanted.cmp(&other) {
            std::cmp::Ordering::Less => Self::Correct,
            std::cmp::Ordering::Equal => Self::Equal,
            std::cmp::Ordering::Greater => Self::Opposite,
        }
    }
    fn as_str(self) -> &'static str {
        match self {
            Self::Correct => "correct",
            Self::Opposite => "opposite",
            Self::Equal => "equal",
            Self::Missing => "missing",
        }
    }
}

#[derive(Default, Serialize)]
struct Counts {
    correct: usize,
    opposite: usize,
    equal: usize,
    missing: usize,
}
impl Counts {
    fn record(&mut self, value: Relation) {
        match value {
            Relation::Correct => self.correct += 1,
            Relation::Opposite => self.opposite += 1,
            Relation::Equal => self.equal += 1,
            Relation::Missing => self.missing += 1,
        }
    }
    fn total(&self) -> usize {
        self.correct + self.opposite + self.equal + self.missing
    }
    fn majority(&self) -> bool {
        self.correct * 2 > self.total()
    }
}

#[derive(Default, Serialize)]
struct Winners {
    class: usize,
    other: usize,
    abstain: usize,
}
impl Winners {
    fn add(&mut self, chosen: Option<bool>) {
        match chosen {
            Some(true) => self.class += 1,
            Some(false) => self.other += 1,
            None => self.abstain += 1,
        }
    }
}

#[derive(Default, Serialize)]
struct Axis {
    total: Counts,
    by_category: BTreeMap<String, Counts>,
    by_family: BTreeMap<String, Counts>,
    deterministic: Winners,
}
impl Axis {
    fn record(&mut self, row: &Row, wanted: &str, relation: Relation, chosen: Option<bool>) {
        self.total.record(relation);
        self.by_category
            .entry(wanted.to_owned())
            .or_default()
            .record(relation);
        self.by_family
            .entry(row.family.clone())
            .or_default()
            .record(relation);
        self.deterministic.add(chosen);
    }
}

#[derive(Serialize)]
struct AxisPairs {
    pairs: usize,
    both_strict: usize,
    both_role_and_remaining_strict: usize,
}
fn paired(
    pairs: &BTreeMap<String, [usize; 2]>,
    axis: &[Relation],
    other: &[Relation],
) -> AxisPairs {
    let both = |relation: &[Relation], a, b| {
        relation[a] == Relation::Correct && relation[b] == Relation::Correct
    };
    AxisPairs {
        pairs: pairs.len(),
        both_strict: pairs.values().filter(|&&[a, b]| both(axis, a, b)).count(),
        both_role_and_remaining_strict: pairs
            .values()
            .filter(|&&[a, b]| both(axis, a, b) && both(other, a, b))
            .count(),
    }
}

pub struct Fit {
    pub banks: [Bank; BANKS],
    pub admission_pass: bool,
    pub instruction_pass: bool,
    pub report: Value,
}

pub fn geometry(
    frames: &[Frame],
    roots: &[u32],
    reader: &Reader,
) -> Result<Vec<(Features, usize)>> {
    frames
        .iter()
        .map(|frame| {
            let turn = frame.turn();
            let len = turn.instruction_ids(reader.signatures())?.len();
            Ok((turn.instruction_features(roots, reader.signatures())?, len))
        })
        .collect()
}

pub fn project_check(device: &[u8], projection: &[(Features, usize)]) -> Result<()> {
    let borrowed: Vec<_> = projection
        .iter()
        .map(|(features, len)| (features, *len))
        .collect();
    packet::compare_projections(device, &borrowed)
}

fn decoded_trajectories(result: &[u8], count: usize) -> Result<Vec<Trajectory>> {
    if result.len() != count * packet::TRAJECTORY_BYTES {
        return Err("unexpected CUDA trajectory byte count".into());
    }
    let mut words = Words::new(result);
    let decoded = (0..count)
        .map(|_| Trajectory::read(&mut words))
        .collect::<Result<Vec<_>>>()?;
    words.finish()?;
    Ok(decoded)
}

pub fn replay(
    device: &Path,
    out: &Path,
    requests: &[Request<'_>],
    projection: &[(Features, usize)],
    roots: &[u32],
    replay: Replay<'_>,
) -> Result<(Vec<Trajectory>, Value)> {
    let encoded = packet::encode(
        roots,
        replay.reader.signatures(),
        requests,
        &[],
        0,
        Some(replay),
    )?;
    let result = packet::execute(device, &encoded, out)?;
    project_check(&result.projection, projection)?;
    let trajectories = decoded_trajectories(&result.output, requests.len())?;
    Ok((trajectories, result.receipt))
}

fn released_prefix(row: &Row, replay: &Trajectory) -> bool {
    let Some(first) = replay.verified_first.as_ref() else {
        return false;
    };
    if row.units.len() < 3
        || first.source != row.units[0].source
        || first.period != row.units[0].period
        || first.token != row.units[0].body[0]
    {
        return false;
    }
    for (index, unit) in row.units.iter().take(3).enumerate() {
        let start = unit.output_start + unit.opener.len();
        let end = start + unit.body.len();
        let Some(steps) = replay.steps.get(start..end) else {
            return false;
        };
        if !steps.iter().enumerate().all(|(step, w)| {
            w[0] == if step == 0 { COPY } else { ADVANCE }
                && w[3] == unit.body[step]
                && w[4] == unit.source + step as u32
                && w[5] == unit.period
        }) || steps.last().is_none_or(|last| {
            last[6] != index as u32 + 1 || last[9] != ABSENT || last[10] != ABSENT
        }) {
            return false;
        }
    }
    let release = row.units[2].output_start + row.units[2].opener.len() + row.units[2].body.len();
    replay
        .steps
        .iter()
        .take(release)
        .map(|w| w[3])
        .eq(row.expected[..release].iter().copied())
}

fn train_anchors(
    device: &Path,
    out: &Path,
    rows: &[Row],
    frames: &[Frame],
    source: &Source,
    projection: &[(Features, usize)],
) -> Result<(Vec<bool>, Value)> {
    let positives: Vec<_> = rows
        .iter()
        .enumerate()
        .filter(|(_, r)| r.is_take())
        .collect();
    let requests: Vec<_> = positives
        .iter()
        .map(|(i, r)| {
            let mut q = Request::replay(&frames[*i]);
            q.category = r.category() & !1;
            q
        })
        .collect();
    let projections: Vec<_> = positives
        .iter()
        .map(|(i, _)| projection[*i].clone())
        .collect();
    let empty = std::array::from_fn(|_| Bank {
        width: 0,
        prototypes: Vec::new(),
    });
    let oracle = input::policy(&source.anchors, empty);
    let (trajectories, receipt) = replay(
        device,
        out,
        &requests,
        &projections,
        &source.roots,
        Replay {
            reader: source.reader()?,
            policy: &oracle,
            anchors: &source.anchors,
            teacher: true,
        },
    )?;
    let mut witnessed = vec![false; rows.len()];
    let mut stats = BTreeMap::<String, [usize; 2]>::new();
    for ((i, row), actual) in positives.into_iter().zip(trajectories) {
        let matched = actual.release_reached && released_prefix(row, &actual);
        witnessed[i] = matched;
        let summary = stats.entry(row.family.clone()).or_default();
        summary[0] += usize::from(matched);
        summary[1] += 1;
    }
    packet::write_new(
        &out.join("physical-summary.json"),
        &serde_json::to_vec_pretty(&stats)?,
    )?;
    Ok((
        witnessed,
        json!({"receipt":receipt,"verified_and_total_by_family":stats}),
    ))
}

fn setup<'a>(
    frames: &'a [Frame],
    rows: &[Row],
    family: &[u32],
    witnessed: &[bool],
    projections: &[(Features, usize)],
) -> (Vec<Request<'a>>, Vec<u32>) {
    type Profile = (u32, u32, bool, bool, usize, Vec<Feature>);
    let mut groups = BTreeMap::<Profile, usize>::new();
    let mut active = Vec::<u32>::new();
    let mut requests = Vec::<Request<'a>>::with_capacity(rows.len());
    for (i, row) in rows.iter().enumerate() {
        let features = &projections[i].0;
        let geometry = (0..WIDTHS as u32)
            .flat_map(|width| features.windows(width).iter().copied())
            .collect();
        let key = (
            family[i],
            row.category(),
            row.is_take(),
            witnessed[i],
            projections[i].1,
            geometry,
        );
        let index = *groups.entry(key).or_insert_with(|| {
            active.push(i as u32);
            active.len() - 1
        });
        requests.push(Request {
            frame: &frames[i],
            family: family[i],
            category: row.category(),
            take: row.is_take(),
            weight: 1,
            active: index as u32,
            witnessed: witnessed[i],
        });
        let representative = active[index] as usize;
        if representative != i {
            requests[representative].weight += 1;
        }
    }
    (requests, active)
}

pub fn grouped_whole(bank: &Bank, features: &Features) -> Score {
    let mut score = Score::oracle(bank, features);
    let [a, b, c, d] = score.distances;
    let (first, other) = (a.min(b), c.min(d));
    score.chosen = if first == other {
        None
    } else {
        let target = if first < other {
            u32::from(b < a)
        } else {
            2 + u32::from(d < c)
        };
        bank.distance_by_target(features, target)
    };
    score
}

fn fit_readback(
    device_words: &[u8],
    requests: &[Request<'_>],
    active: &[u32],
    family_count: usize,
    projection: &[(Features, usize)],
) -> Result<(Vec<Fitted>, Vec<Fitted>, Vec<[Score; BANKS]>)> {
    let tasks = (family_count + 1) * BANKS;
    let mut words = Words::new(device_words);
    let final_fit: Vec<_> = (0..tasks)
        .map(|_| Fitted::read(&mut words))
        .collect::<Result<_>>()?;
    let options: Vec<_> = (0..tasks * WIDTHS)
        .map(|_| Fitted::read(&mut words))
        .collect::<Result<_>>()?;
    for (i, selected) in final_fit.iter().enumerate() {
        let fold = i / BANKS;
        let bank = i % BANKS;
        let mut best = None;
        for width in 0..WIDTHS {
            let option = &options[width * tasks + i];
            if option.bank.prototypes.is_empty() {
                continue;
            }
            if (option.bank.width as usize != width)
                || (bank == 1 && width != 0)
                || (bank >= 2 && width == 0)
                || option.bank.prototypes.len() != if matches!(bank, 1 | 2) { 4 } else { 2 }
            {
                return Err("unexpected width or support from native fitter".into());
            }
            for (label, (point, &[row, slot])) in option
                .bank
                .prototypes
                .iter()
                .zip(&option.origins)
                .enumerate()
            {
                let example = requests
                    .get(row as usize)
                    .ok_or("fit referenced absent origin")?;
                let [category, low, high] =
                    [example.category, example.category / 2, example.category % 2];
                let (eligible, target) = match bank {
                    0 => (usize::from(example.take) == label, label as u32),
                    1 => (
                        example.take && example.witnessed && category as usize == label,
                        label as u32,
                    ),
                    2 => (
                        example.take && example.witnessed && category as usize == label,
                        low * 2,
                    ),
                    _ => (
                        example.take
                            && example.witnessed
                            && low as usize == bank - 3
                            && high as usize == label,
                        2 * (bank as u32 - 3) + label as u32,
                    ),
                };
                if !eligible
                    || example.family as usize == fold
                    || point.votes == 0
                    || !active.contains(&row)
                    || point.target != target
                    || projection[row as usize]
                        .0
                        .windows(width as u32)
                        .get(slot as usize)
                        != Some(&point.feature)
                {
                    return Err(format!(
                        "fold {fold} bank {} used invalid supervised geometry",
                        BANK_NAMES[bank]
                    )
                    .into());
                }
            }
            if best.is_none_or(|current: &Fitted| {
                (option.minimum_recall, option.correct) > (current.minimum_recall, current.correct)
            }) {
                best = Some(option);
            }
        }
        if best != Some(selected) {
            return Err(format!(
                "fold {fold} bank {} selected unavailable in-fold width",
                BANK_NAMES[bank]
            )
            .into());
        }
    }
    let mut scores = Vec::with_capacity(requests.len());
    for (row, req) in requests.iter().enumerate() {
        let mut decisions = Vec::with_capacity(BANKS);
        for bank in 0..BANKS {
            let decision = Score::read(&mut words)?;
            let weights = &final_fit[req.family as usize * BANKS + bank].bank;
            let expected = if bank == 1 {
                grouped_whole(weights, &projection[row].0)
            } else {
                Score::oracle(weights, &projection[row].0)
            };
            if decision != expected {
                return Err(format!(
                    "out-of-family device and shared serving rank differ at row {row} bank {}",
                    BANK_NAMES[bank]
                )
                .into());
            }
            decisions.push(decision);
        }
        scores.push(
            decisions
                .try_into()
                .map_err(|_| "invalid score bank count")?,
        );
    }
    words.finish()?;
    Ok((final_fit, options, scores))
}

fn by_route(score: &Score, category: u32) -> (Relation, Option<Match>) {
    let other = category ^ 1;
    let d = score.distances[category as usize];
    let alt = score.distances[other as usize];
    let relation = Relation::from_distances(d, alt);
    let best = if d == alt || d.min(alt) == ABSENT {
        None
    } else {
        Some(Match {
            target: if d < alt { category } else { other },
            distance: d.min(alt),
            votes: 0,
        })
    };
    (relation, best)
}

#[derive(Default, Serialize)]
struct Operational {
    rows: usize,
    classified_first: usize,
    correct_first_choice: usize,
    actual_first_source_correct: usize,
    actual_labelled_third_period: usize,
    release_reached: usize,
    release_selected: usize,
    release_correct_after_actual_first_and_third: usize,
    exact_through_eos: usize,
    steps: usize,
}
fn operational(
    rows: &[Row],
    frames: &[Frame],
    projection: &[(Features, usize)],
    family: &Census,
    fitted: &[Fitted],
    source: &Source,
    device: &Path,
    out: &Path,
) -> Result<Value> {
    let mut outputs = serde_json::Map::new();
    for (f, name) in family.families.iter().enumerate() {
        let selected: Vec<_> = rows
            .iter()
            .enumerate()
            .filter(|(i, r)| family.family_ids[*i] as usize == f && r.is_take())
            .collect();
        let inputs: Vec<_> = selected
            .iter()
            .map(|(i, _)| Request::replay(&frames[*i]))
            .collect();
        let projections: Vec<_> = selected
            .iter()
            .map(|(i, _)| projection[*i].clone())
            .collect();
        let banks = std::array::from_fn(|i| fitted[f * BANKS + i].bank.clone());
        let mut policy = input::policy(&source.anchors, banks);
        for (label, mode) in [("whole", Mode::Whole), ("phased", Mode::Phased)] {
            policy.mode = mode;
            let folder = out.join(format!("fold-{f}-{label}"));
            let (paths, receipt) = replay(
                device,
                &folder,
                &inputs,
                &projections,
                &source.roots,
                Replay {
                    reader: source.reader()?,
                    policy: &policy,
                    anchors: &source.anchors,
                    teacher: false,
                },
            )?;
            let mut stats = Operational::default();
            let mut details = Vec::new();
            for ((_, row), actual) in selected.iter().zip(paths) {
                let expected = row.category();
                let first_choice = actual
                    .opening
                    .chosen
                    .is_some_and(|s| s.target / 2 == expected / 2);
                let first_source = actual.verified_first.as_ref().is_some_and(|s| {
                    s.source == row.units[0].source && s.period == row.units[0].period
                });
                let third = released_prefix(row, &actual);
                let release = actual.release.chosen.is_some_and(|r| r.target == expected);
                let exact = actual.outcome == 1
                    && actual
                        .steps
                        .iter()
                        .map(|w| w[3])
                        .eq(row.expected.iter().copied());
                stats.rows += 1;
                stats.classified_first += usize::from(actual.opening.chosen.is_some());
                stats.correct_first_choice += usize::from(first_choice);
                stats.actual_first_source_correct += usize::from(first_source);
                stats.actual_labelled_third_period += usize::from(third);
                stats.release_reached += usize::from(actual.release_reached);
                stats.release_selected += usize::from(actual.release.chosen.is_some());
                stats.release_correct_after_actual_first_and_third +=
                    usize::from(first_source && third && release);
                stats.exact_through_eos += usize::from(exact);
                stats.steps += actual.steps.len();
                let first_wrong =
                    (0..row.expected.len().max(actual.steps.len())).find_map(|offset| {
                        let expected = row.expected.get(offset).copied();
                        let returned = actual.steps.get(offset).map(|words| words[3]);
                        (expected != returned)
                            .then(|| json!({"offset":offset,"expected":expected,"actual":returned}))
                    });
                let release_period = actual.steps.iter().enumerate().find_map(|(offset, words)| {
                    (words[0] == ADVANCE
                        && words[4] == words[5]
                        && words[6] == 3
                        && words[9] == ABSENT)
                        .then(|| json!({"offset":offset,"source":words[4],"period":words[5]}))
                });
                details.push(json!({"id":row.id,"first_correct":first_choice,"source_correct":first_source,
                    "labelled_third_period":third,"release_reached":actual.release_reached,"release_correct":release,
                    "exact_eos":exact,"first_wrong":first_wrong,"third_physical_release":release_period,
                    "opening_route":actual.opening_route,"release_route":actual.release_route,
                    "admission":actual.admission,"opening":actual.opening,"released":actual.release}));
            }
            packet::write_new(
                &folder.join("operational.json"),
                &serde_json::to_vec_pretty(&details)?,
            )?;
            outputs.insert(
                format!("{name}/{label}"),
                json!({"counts":stats,"device":receipt}),
            );
        }
    }
    Ok(Value::Object(outputs))
}

pub fn train(
    rows: &[Row],
    frames: &[Frame],
    census: &Census,
    source: &Source,
    device: &Path,
    out: &Path,
) -> Result<Fit> {
    let reader = source.reader()?;
    let projection = geometry(frames, &source.roots, reader)?;
    let (witnessed, anchor) = train_anchors(
        device,
        &out.join("anchor"),
        rows,
        frames,
        source,
        &projection,
    )?;
    let (request, active) = setup(frames, rows, &census.family_ids, &witnessed, &projection);
    let bytes = packet::encode(
        &source.roots,
        reader.signatures(),
        &request,
        &active,
        census.families.len(),
        None,
    )?;
    let device_fit = packet::execute(device, &bytes, &out.join("fit"))?;
    project_check(&device_fit.projection, &projection)?;
    let (fitted, options, scores) = fit_readback(
        &device_fit.output,
        &request,
        &active,
        census.families.len(),
        &projection,
    )?;
    packet::write_new(
        &out.join("width-options.json"),
        &serde_json::to_vec_pretty(&options)?,
    )?;
    packet::write_new(
        &out.join("fit-words.json"),
        &serde_json::to_vec_pretty(&fitted)?,
    )?;
    let mut admission = Axis::default();
    let mut admission_kind = BTreeMap::<String, Counts>::new();
    let mut whole_first = Axis::default();
    let mut phased_first = Axis::default();
    let mut whole_release = Axis::default();
    let mut phased_release = Axis::default();
    let mut admission_rows = vec![Relation::Missing; rows.len()];
    let mut first_whole_rows = admission_rows.clone();
    let mut first_phase_rows = admission_rows.clone();
    let mut release_whole_rows = admission_rows.clone();
    let mut release_phase_rows = admission_rows.clone();
    let mut rows_json = Vec::new();
    for (i, (row, [a, w, o, h, j])) in rows.iter().zip(&scores).enumerate() {
        let a_label = usize::from(row.is_take());
        let a_target = if row.is_take() { "take" } else { "defer" };
        let a_cmp = Relation::from_distances(a.distances[a_label], a.distances[1 - a_label]);
        admission_rows[i] = a_cmp;
        admission.record(
            row,
            a_target,
            a_cmp,
            a.chosen.map(|s| s.target as usize == a_label),
        );
        admission_kind
            .entry(row.kind.clone())
            .or_default()
            .record(a_cmp);
        let category = row.category();
        if !row.is_take() {
            rows_json.push(
                json!({"id":row.id,"family":row.family,"kind":row.kind,"admission":a,
                "strict_admission":a_cmp.as_str()}),
            );
            continue;
        }
        let role = (category & !1) as usize;
        let other = role ^ 2;
        let role_name = if role == 0 { "home" } else { "job" };
        let remaining = if category % 2 == 0 { "yield" } else { "copy" };
        let w_role = Relation::from_distances(
            w.distances[role].min(w.distances[role + 1]),
            w.distances[other].min(w.distances[other + 1]),
        );
        let o_role = Relation::from_distances(o.distances[role], o.distances[other]);
        whole_first.record(
            row,
            role_name,
            w_role,
            w.chosen.map(|s| s.target as usize / 2 == role / 2),
        );
        phased_first.record(
            row,
            role_name,
            o_role,
            o.chosen.map(|s| s.target as usize == role),
        );
        let release = if role == 0 { h } else { j };
        let (w_stop, whole_choice) = if witnessed[i] {
            by_route(w, category)
        } else {
            (Relation::Missing, None)
        };
        let (p_stop, phase_choice) = if witnessed[i] {
            by_route(release, category)
        } else {
            (Relation::Missing, None)
        };
        whole_release.record(
            row,
            remaining,
            w_stop,
            whole_choice.map(|s| s.target == category),
        );
        phased_release.record(
            row,
            remaining,
            p_stop,
            phase_choice.map(|s| s.target == category),
        );
        first_whole_rows[i] = w_role;
        first_phase_rows[i] = o_role;
        release_whole_rows[i] = w_stop;
        release_phase_rows[i] = p_stop;
        rows_json.push(json!({"id":row.id,"family":row.family,"kind":row.kind,"category":category,
            "admission":a,"strict_admission":a_cmp.as_str(),"whole":w,"phased_opening":o,"phased_release":release,
            "witnessed_teacher_third_period":witnessed[i],"strict_whole_opening":w_role.as_str(),
            "strict_phased_opening":o_role.as_str(),"strict_whole_remaining":w_stop.as_str(),
            "strict_phased_remaining":p_stop.as_str()}));
    }
    let a_pairs = paired(&census.admission, &admission_rows, &admission_rows);
    let w_pairs = paired(&census.roles, &first_whole_rows, &release_whole_rows);
    let p_pairs = paired(&census.roles, &first_phase_rows, &release_phase_rows);
    let w_horizon = paired(&census.horizon, &release_whole_rows, &first_whole_rows);
    let p_horizon = paired(&census.horizon, &release_phase_rows, &first_phase_rows);
    let admission_pass = admission.by_category.values().all(Counts::majority);
    let did_not_worsen = phased_first.total.correct >= whole_first.total.correct
        && phased_release.total.correct >= whole_release.total.correct
        && p_pairs.both_strict >= w_pairs.both_strict
        && p_horizon.both_strict >= w_horizon.both_strict;
    let improved_axes = phased_first.total.correct > whole_first.total.correct
        || phased_release.total.correct > whole_release.total.correct;
    let improved_pairs =
        p_pairs.both_strict > w_pairs.both_strict || p_horizon.both_strict > w_horizon.both_strict;
    let instruction_pass = phased_first.total.majority()
        && phased_release.total.majority()
        && p_pairs.both_strict > 0
        && p_horizon.both_strict > 0
        && did_not_worsen
        && improved_axes
        && improved_pairs;
    let report = json!({
        "families":census.families,"rows":rows.len(),"unique_weighted_framings":active.len(),
        "fit":device_fit.receipt,"anchor":anchor,
        "admission":{"pass":admission_pass,"counts":admission,"by_kind":admission_kind,"matched_pairs":a_pairs},
        "instruction":{"pass":instruction_pass,"did_not_worsen":did_not_worsen,"improved_axes":improved_axes,"improved_pairs":improved_pairs},
        "whole":{"opening":whole_first,"remaining":whole_release,"role_pairs":w_pairs,"horizon_pairs":w_horizon},
        "phased":{"opening":phased_first,"remaining":phased_release,"role_pairs":p_pairs,"horizon_pairs":p_horizon},
    });
    packet::write_new(&out.join("lofo.json"), &serde_json::to_vec_pretty(&report)?)?;
    packet::write_new(
        &out.join("lofo-rows.json"),
        &serde_json::to_vec_pretty(&rows_json)?,
    )?;
    let operations = operational(
        rows,
        frames,
        &projection,
        census,
        &fitted,
        source,
        device,
        out,
    )?;
    packet::write_new(
        &out.join("lofo-operational.json"),
        &serde_json::to_vec_pretty(&operations)?,
    )?;
    let final_start = census.families.len() * BANKS;
    let banks = std::array::from_fn(|i| fitted[final_start + i].bank.clone());
    Ok(Fit {
        banks,
        admission_pass,
        instruction_pass,
        report,
    })
}
