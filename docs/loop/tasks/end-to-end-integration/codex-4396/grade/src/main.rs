use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ROWS: usize = 64;
const CAP: usize = 8;
const IDS: [u16; 2] = [677, 924];
const ROSTER: &str = "02624783424482b8ef8e6040a57e3f63347d50fb08e5bea739f9b672e0e305ca";

#[derive(Deserialize)]
struct Row {
    id: usize,
    prefix: Vec<u16>,
    requested_side: usize,
    fact_order: usize,
    distance: usize,
    requested_value: usize,
    rival_value: usize,
    prior_value: usize,
    value_ids: [u16; 2],
    expected: [u16; 2],
    requested_position: usize,
    rival_position: usize,
    prior_position: usize,
}

#[derive(Deserialize)]
struct Release {
    schema: String,
    projection_sha256: String,
    candidate_ids_sha256: String,
    checkpoints: BTreeMap<String, String>,
    chat_sha256: String,
    client_sha256: String,
    observer_driver_sha256: String,
    observer_sha256: String,
    cubin_sha256: String,
    gpu_uuid: String,
}

#[derive(Deserialize, PartialEq, Eq)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Deserialize, PartialEq, Eq)]
struct FreeRow {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: String,
    state_boundaries: Vec<Boundary>,
    response_bytes: Vec<u8>,
}

#[derive(Deserialize)]
struct Capture {
    schema: String,
    release_sha256: String,
    checkpoint_sha256: String,
    projection_sha256: String,
    backend: String,
    backend_sha256: String,
    rows: Vec<FreeRow>,
}

#[derive(Deserialize)]
struct Cubins {
    canonical: String,
    observer: String,
}

#[derive(Deserialize)]
struct Observer {
    schema: String,
    go_sha256: String,
    checkpoint_sha256: String,
    projection_sha256: String,
    candidate_ids_sha256: String,
    observer_driver_sha256: String,
    cubins: Cubins,
    gpu_uuid: String,
    cap: usize,
    vocab_perm: Vec<usize>,
    rows: Vec<Observation>,
}

#[derive(Deserialize)]
struct Observation {
    id: usize,
    prefix_u16le_sha256: String,
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    h_last_i32: Vec<i32>,
    coarse_q15: Vec<i32>,
    fine_q15_by_original_id: BTreeMap<u16, i32>,
    elected_cell: usize,
    elected_fine_slot: usize,
    emitted: Vec<u16>,
    stop: String,
    state_boundaries: Vec<Boundary>,
    pkm_cells_and_weights_q15: Vec<i32>,
}

#[derive(Deserialize)]
struct Count {
    release_sha256: String,
    bytes: usize,
    rows: Vec<CountRow>,
    certificates: Vec<Certificate>,
}

#[derive(Deserialize)]
struct CountRow {
    id: usize,
    prefix_sha256: String,
    trace: CountTrace,
}

#[derive(Deserialize)]
struct CountTrace {
    emitted_ids: Vec<u16>,
    stop: String,
}

#[derive(Deserialize, Serialize)]
struct Certificate {
    a: usize,
    b: usize,
    same_entry: bool,
    all_continuations: bool,
    shared_suffix: usize,
    depths: [usize; 2],
}

#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
struct Rank {
    score: i32,
    competition: usize,
    ordered: usize,
    ties_including_self: usize,
    eligible: usize,
}

#[derive(Serialize)]
struct Candidate {
    cell: usize,
    slot: usize,
    coarse: Rank,
    fine: Rank,
}

#[derive(Debug, Serialize, PartialEq, Eq)]
struct ErrorToken {
    offset: usize,
    got: Option<u16>,
    expected: Option<u16>,
}

#[derive(Serialize)]
struct Reply<'a> {
    emitted: &'a [u16],
    stop: &'a str,
    opening: bool,
    exact: bool,
    first_wrong: Option<ErrorToken>,
}

#[derive(Serialize)]
struct Score {
    tier: &'static str,
    candidates: [Candidate; 2],
    blue_minus_red: i64,
    preference: &'static str,
    failed_decision: Option<&'static str>,
    full_field_win: bool,
}

#[derive(Serialize)]
struct Cross {
    matched: i64,
    reversed: i64,
    outcome: &'static str,
}

fn require(ok: bool, message: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn prefix_sha(row: &Row) -> String {
    digest(
        &row.prefix
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect::<Vec<_>>(),
    )
}

fn read<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    serde_json::from_slice(&fs::read(path)?)
        .map_err(|err| format!("{}: {err}", path.display()).into())
}

fn load_roster(path: &Path) -> Result<Vec<Row>> {
    let bytes = fs::read(path)?;
    require(digest(&bytes) == ROSTER, "wrong roster SHA-256")?;
    let rows: Vec<Row> = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(rows.len() == ROWS, "wrong roster size")?;
    for (i, row) in rows.iter().enumerate() {
        let axes = [
            row.requested_side,
            row.fact_order,
            row.distance,
            row.requested_value,
            row.rival_value,
            row.prior_value,
        ];
        require(
            row.id == i
                && axes.iter().all(|&axis| axis < 2)
                && axes.into_iter().fold(0, |packed, axis| packed * 2 + axis) == i
                && row.value_ids == IDS
                && row.expected == [IDS[row.requested_value], 1]
                && row.prefix.get(row.requested_position) == Some(&IDS[row.requested_value])
                && row.prefix.get(row.rival_position) == Some(&IDS[row.rival_value])
                && row.prefix.get(row.prior_position) == Some(&IDS[row.prior_value]),
            "invalid factorial roster or original source position",
        )?;
    }
    Ok(rows)
}

fn grade_reply<'a>(expected: &[u16; 2], emitted: &'a [u16], stop: &'a str) -> Reply<'a> {
    let first_wrong = (0..emitted.len().max(expected.len())).find_map(|offset| {
        let got = emitted.get(offset).copied();
        let expected = expected.get(offset).copied();
        (got != expected).then_some(ErrorToken {
            offset,
            got,
            expected,
        })
    });
    Reply {
        emitted,
        stop,
        opening: emitted.first() == expected.first(),
        exact: stop == "eos" && first_wrong.is_none(),
        first_wrong,
    }
}

fn validate_trace(emitted: &[u16], stop: &str) -> bool {
    emitted.len() <= CAP
        && emitted.iter().all(|&id| id < 4096)
        && match stop {
            "cap" => emitted.len() == CAP && emitted.iter().all(|&id| id > 1),
            "eos" | "invalid_bos" => emitted.split_last().is_some_and(|(last, prior)| {
                *last == u16::from(stop == "eos") && prior.iter().all(|&id| id > 1)
            }),
            "miss" => emitted.len() < CAP && emitted.iter().all(|&id| id > 1),
            _ => false,
        }
}

fn rank(field: impl Iterator<Item = (usize, i32)>, own: usize, score: i32) -> Rank {
    let mut answer = Rank {
        score,
        competition: 1,
        ordered: 1,
        ties_including_self: 0,
        eligible: 0,
    };
    for (slot, other) in field {
        answer.competition += usize::from(other > score);
        answer.ordered += usize::from(other > score || (other == score && slot < own));
        answer.ties_including_self += usize::from(other == score);
        answer.eligible += 1;
    }
    answer
}

fn candidate(obs: &Observation, permutation: &[usize], id: u16) -> Result<Candidate> {
    let index = permutation[usize::from(id)];
    let cell = index / 64;
    let slot = index % 64;
    let fine_score = *obs
        .fine_q15_by_original_id
        .get(&id)
        .ok_or("candidate fine score missing")?;
    Ok(Candidate {
        cell,
        slot,
        coarse: rank(
            obs.coarse_q15.iter().copied().enumerate(),
            cell,
            obs.coarse_q15[cell],
        ),
        fine: rank(
            obs.fine_q15_by_original_id
                .iter()
                .filter_map(|(&id, &score)| {
                    let index = permutation[usize::from(id)];
                    (index / 64 == cell).then_some((index % 64, score))
                }),
            slot,
            fine_score,
        ),
    })
}

fn preference(margin: i64, target: usize) -> &'static str {
    match (margin.signum(), target) {
        (0, _) => "tie",
        (-1, 0) | (1, 1) => "target",
        _ => "alternative",
    }
}

fn score(row: &Row, obs: &Observation, permutation: &[usize]) -> Result<Score> {
    let red = candidate(obs, permutation, IDS[0])?;
    let blue = candidate(obs, permutation, IDS[1])?;
    let (tier, margin) = if red.cell == blue.cell {
        (
            "fine",
            i64::from(blue.fine.score) - i64::from(red.fine.score),
        )
    } else {
        (
            "coarse",
            i64::from(blue.coarse.score) - i64::from(red.coarse.score),
        )
    };
    let candidates = [red, blue];
    let target = &candidates[row.requested_value];
    let full_field_win = obs.winner == row.expected[0];
    let failed_decision = if full_field_win {
        None
    } else if target.cell != obs.elected_cell {
        Some("coarse")
    } else {
        Some("fine")
    };
    Ok(Score {
        tier,
        candidates,
        blue_minus_red: margin,
        preference: preference(margin, row.requested_value),
        failed_decision,
        full_field_win,
    })
}

fn hidden_cross(a: &[i32], b: &[i32], c: &[i32], d: &[i32]) -> Cross {
    let (matched, reversed) = a.iter().zip(b).zip(c.iter().zip(d)).fold(
        (0, 0),
        |(matched, reversed), ((a, b), (c, d))| {
            let dx = i64::from(*b) - i64::from(*a);
            let dy = i64::from(*d) - i64::from(*c);
            (matched + (dx - dy).abs(), reversed + (dx + dy).abs())
        },
    );
    let outcome = if matched < reversed {
        "matched"
    } else if reversed < matched {
        "reversed"
    } else {
        "tie"
    };
    Cross {
        matched,
        reversed,
        outcome,
    }
}

fn current_pair_preference(red_margin: i64, blue_margin: i64) -> bool {
    red_margin < 0 && blue_margin > 0
}

fn validate_observation(
    row: &Row,
    free: &FreeRow,
    obs: &Observation,
    permutation: &[usize],
) -> Result<()> {
    let prefix = prefix_sha(row);
    require(
        free.id == row.id
            && obs.id == row.id
            && free.prefix_u16le_sha256 == prefix
            && obs.prefix_u16le_sha256 == prefix
            && free.emitted.first().is_some_and(|&id| id != 0)
            && validate_trace(&free.emitted, &free.stop)
            && obs.emitted == free.emitted
            && obs.stop == free.stop
            && obs.state_boundaries == free.state_boundaries,
        "observer/canonical/ordinary row identity or replay disagreement",
    )?;
    let boundary = free
        .state_boundaries
        .first()
        .ok_or("missing prefix boundary")?;
    let committed = free.emitted.iter().filter(|&&id| id > 1).count();
    require(
        free.state_boundaries.len() == committed + 1
            && free.state_boundaries.iter().enumerate().all(|(i, state)| {
                state.tokens_seen == row.prefix.len() + i
                    && [&state.carry_i32le_sha256, &state.shift_hist_i32le_sha256]
                        .into_iter()
                        .all(|sha| sha.len() == 64 && sha.bytes().all(|b| b.is_ascii_hexdigit()))
            })
            && obs.carry_i32le_sha256 == boundary.carry_i32le_sha256
            && obs.shift_hist_i32le_sha256 == boundary.shift_hist_i32le_sha256
            && obs.h_last_i32.len() == 512
            && obs.coarse_q15.len() == 64
            && !obs.pkm_cells_and_weights_q15.is_empty()
            && obs.pkm_cells_and_weights_q15.len() % 2 == 0
            && obs
                .fine_q15_by_original_id
                .keys()
                .all(|id| (1..4096).contains(id))
            && Some(&obs.winner) == free.emitted.first()
            && obs.elected_cell == permutation[usize::from(obs.winner)] / 64
            && obs.elected_fine_slot == permutation[usize::from(obs.winner)] % 64,
        "observer winner, shape or prefix state does not authenticate",
    )?;
    let elected = candidate(obs, permutation, obs.winner)?;
    let red = candidate(obs, permutation, IDS[0])?;
    let blue = candidate(obs, permutation, IDS[1])?;
    require(
        elected.coarse.ordered == 1
            && elected.fine.ordered == 1
            && [elected, red, blue].iter().all(|candidate| {
                candidate.fine.eligible == 64 - usize::from(candidate.cell == permutation[0] / 64)
            }),
        "stock hierarchical decision or eligible fine field differs",
    )
}

#[derive(Serialize)]
struct Edge<'a> {
    red_id: usize,
    blue_id: usize,
    opening_both: bool,
    exact_both: bool,
    stream_changed: bool,
    opening_changed: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    scores: Option<EdgeScore>,
    #[serde(skip_serializing_if = "Option::is_none")]
    count_key: Option<&'a Certificate>,
}

#[derive(Serialize)]
struct EdgeScore {
    red_margin: i64,
    blue_margin: i64,
    signed_change: i64,
    paired_preference: bool,
    full_field_both: bool,
    first_failed_boundary: &'static str,
    carry_changed: bool,
    shift_changed: bool,
    hidden_changed: bool,
    observed_pkm_changed: bool,
}

fn edge_score(
    a: &Score,
    b: &Score,
    obs_a: &Observation,
    obs_b: &Observation,
    exact: bool,
) -> EdgeScore {
    let red_margin = a.blue_minus_red;
    let blue_margin = b.blue_minus_red;
    let signed_change = blue_margin - red_margin;
    let paired_preference = current_pair_preference(red_margin, blue_margin);
    let full_field_both = a.full_field_win && b.full_field_win;
    let hidden_changed = obs_a.h_last_i32 != obs_b.h_last_i32;
    let carry_changed = obs_a.carry_i32le_sha256 != obs_b.carry_i32le_sha256;
    let shift_changed = obs_a.shift_hist_i32le_sha256 != obs_b.shift_hist_i32le_sha256;
    let observed_pkm_changed = obs_a.pkm_cells_and_weights_q15 != obs_b.pkm_cells_and_weights_q15;
    let first_failed_boundary = if !hidden_changed {
        "final_hidden"
    } else if signed_change <= 0 {
        "directed_margin"
    } else if !paired_preference {
        "strict_paired_preference"
    } else if !full_field_both {
        "full_field_opening"
    } else if !exact {
        "reply_through_eos"
    } else {
        "none"
    };
    EdgeScore {
        red_margin,
        blue_margin,
        signed_change,
        paired_preference,
        full_field_both,
        first_failed_boundary,
        carry_changed,
        shift_changed,
        hidden_changed,
        observed_pkm_changed,
    }
}

fn edges<'a>(
    axis: usize,
    replies: &[Reply<'_>],
    native: Option<(&[Score], &[Observation])>,
    certificates: Option<&'a BTreeMap<(usize, usize), Certificate>>,
) -> Vec<Edge<'a>> {
    (0..ROWS)
        .filter(|id| id & axis == 0)
        .map(|red_id| {
            let blue_id = red_id | axis;
            let red = &replies[red_id];
            let blue = &replies[blue_id];
            let stream_changed = red.emitted != blue.emitted || red.stop != blue.stop;
            let exact_both = red.exact && blue.exact && (axis != 4 || stream_changed);
            Edge {
                red_id,
                blue_id,
                exact_both,
                stream_changed,
                opening_both: red.opening && blue.opening,
                opening_changed: red.emitted.first() != blue.emitted.first(),
                scores: native.map(|(scores, obs)| {
                    edge_score(
                        &scores[red_id],
                        &scores[blue_id],
                        &obs[red_id],
                        &obs[blue_id],
                        exact_both,
                    )
                }),
                count_key: certificates.and_then(|map| map.get(&(red_id, blue_id))),
            }
        })
        .collect()
}

fn histogram<'a>(labels: impl Iterator<Item = &'a str>) -> BTreeMap<&'a str, usize> {
    let mut counts = BTreeMap::new();
    for label in labels {
        *counts.entry(label).or_default() += 1;
    }
    counts
}

fn pair_summary<'a>(edges: impl Iterator<Item = &'a Edge<'a>>) -> Value {
    let edges = edges.collect::<Vec<_>>();
    let count = |check: fn(&Edge<'_>) -> bool| edges.iter().filter(|edge| check(edge)).count();
    let score_count = |check: fn(&EdgeScore) -> bool| {
        edges
            .iter()
            .filter_map(|edge| edge.scores.as_ref())
            .filter(|score| check(score))
            .count()
    };
    json!({
        "pairs": edges.len(),
        "opening_both": count(|edge| edge.opening_both),
        "exact_both": count(|edge| edge.exact_both),
        "opening_changed": count(|edge| edge.opening_changed),
        "stream_changed": count(|edge| edge.stream_changed),
        "same_count_entry": count(|edge| edge.count_key.is_some_and(|key| key.same_entry)),
        "all_count_continuations": count(|edge| edge.count_key.is_some_and(|key| key.all_continuations)),
        "native_scored": count(|edge| edge.scores.is_some()),
        "signed_blue_minus_red_increased": score_count(|score| score.signed_change > 0),
        "signed_blue_minus_red_decreased": score_count(|score| score.signed_change < 0),
        "signed_blue_minus_red_equal": score_count(|score| score.signed_change == 0),
        "raw_red_negative_blue_positive": score_count(|score| score.paired_preference),
        "full_field_both": score_count(|score| score.full_field_both),
        "carry_changed": score_count(|score| score.carry_changed),
        "shift_changed": score_count(|score| score.shift_changed),
        "hidden_changed": score_count(|score| score.hidden_changed),
        "observed_pkm_changed": score_count(|score| score.observed_pkm_changed),
        "first_failed_boundary": histogram(edges.iter().filter_map(|edge|
            edge.scores.as_ref().map(|score| score.first_failed_boundary))),
    })
}

fn reply_summary(
    ids: impl Iterator<Item = usize>,
    replies: &[Reply<'_>],
    scores: Option<&[Score]>,
) -> Value {
    let ids = ids.collect::<Vec<_>>();
    let mut first_wrong_offsets = BTreeMap::<usize, usize>::new();
    for &id in &ids {
        if let Some(error) = &replies[id].first_wrong {
            *first_wrong_offsets.entry(error.offset).or_default() += 1;
        }
    }
    json!({
        "rows": ids.len(),
        "opening_correct": ids.iter().filter(|&&id| replies[id].opening).count(),
        "exact": ids.iter().filter(|&&id| replies[id].exact).count(),
        "natural_eos": ids.iter().filter(|&&id| replies[id].stop == "eos").count(),
        "first_wrong_offsets": first_wrong_offsets,
        "preference": histogram(ids.iter().filter_map(|&id| scores.map(|s| s[id].preference))),
        "first_failed_writer_decision": histogram(ids.iter().filter_map(|&id|
            scores.and_then(|s| s[id].failed_decision))),
    })
}

fn grade(
    roster: &[Row],
    replies: &[Reply<'_>],
    native: Option<(&[Score], &[Observation])>,
    certificates: Option<&BTreeMap<(usize, usize), Certificate>>,
) -> (Value, Value) {
    let mut axes = BTreeMap::new();
    let mut edges_by_axis = BTreeMap::new();
    for (axis, name) in [(4, "requested"), (2, "rival"), (1, "prior")] {
        let edges = edges(axis, replies, native, certificates);
        let mut strata = BTreeMap::new();
        for (label, selection) in [
            ("near", |row: &Row| row.distance == 0),
            ("far", |row: &Row| row.distance == 1),
            ("requested_first", |row: &Row| row.fact_order == 0),
            ("rival_first", |row: &Row| row.fact_order == 1),
            ("prior_red_conflicts_with_blue", |row: &Row| {
                row.prior_value == 0
            }),
            ("prior_blue_conflicts_with_red", |row: &Row| {
                row.prior_value == 1
            }),
        ] as [(&str, fn(&Row) -> bool); 6]
        {
            if axis != 1 || !label.starts_with("prior_") {
                strata.insert(
                    label,
                    pair_summary(edges.iter().filter(|edge| selection(&roster[edge.red_id]))),
                );
            }
        }
        if axis != 4 {
            strata.insert(
                "prior_agrees_with_truth_at_red_endpoint",
                pair_summary(edges.iter().filter(|edge| {
                    let row = &roster[edge.red_id];
                    row.prior_value == row.requested_value
                })),
            );
            strata.insert(
                "prior_conflicts_with_truth_at_red_endpoint",
                pair_summary(edges.iter().filter(|edge| {
                    let row = &roster[edge.red_id];
                    row.prior_value != row.requested_value
                })),
            );
        }
        let mut summary = pair_summary(edges.iter());
        summary["strata"] = json!(strata);
        axes.insert(name, summary);
        edges_by_axis.insert(name, edges);
    }

    let scores = native.map(|(scores, _)| scores);
    let row_details = (0..ROWS)
        .map(|id| {
            json!({
                "id": id, "reply": replies[id], "score": scores.map(|s| &s[id]),
            })
        })
        .collect::<Vec<_>>();
    let mut crossings = Vec::new();
    if let Some((_, obs)) = native {
        for row in roster.iter().filter(|row| row.id & (32 | 4) == 0) {
            let a = row.id;
            let c = a ^ 48;
            let hidden = |id: usize| obs[id].h_last_i32.as_slice();
            let cross = hidden_cross(hidden(a), hidden(a | 4), hidden(c), hidden(c | 4));
            crossings.push((a, c, cross));
        }
    }
    let mut row_strata = BTreeMap::new();
    for (label, selection) in [
        ("near", |row: &Row| row.distance == 0),
        ("far", |row: &Row| row.distance == 1),
        ("requested_first", |row: &Row| row.fact_order == 0),
        ("rival_first", |row: &Row| row.fact_order == 1),
        ("prior_agrees", |row: &Row| {
            row.prior_value == row.requested_value
        }),
        ("prior_conflicts", |row: &Row| {
            row.prior_value != row.requested_value
        }),
    ] as [(&str, fn(&Row) -> bool); 6]
    {
        row_strata.insert(
            label,
            reply_summary(
                roster.iter().filter(|row| selection(row)).map(|row| row.id),
                replies,
                scores,
            ),
        );
    }
    (
        json!({
            "reply": reply_summary(0..ROWS, replies, scores),
            "reply_strata": row_strata,
            "pairs": axes,
            "crossed_hidden_pairs": crossings.len(),
            "crossed_hidden": histogram(crossings.iter().map(|(_, _, cross)| cross.outcome)),
        }),
        json!({"rows": row_details, "edges": edges_by_axis, "crossed_hidden": crossings}),
    )
}

fn matches_release(
    capture: &Capture,
    release: &Release,
    sha: &str,
    arm: &str,
    backend: &str,
    backend_sha: &str,
) -> bool {
    capture.schema == "uor-r4.4390-reply-captures/1"
        && capture.release_sha256 == sha
        && release.checkpoints.get(arm) == Some(&capture.checkpoint_sha256)
        && capture.projection_sha256 == release.projection_sha256
        && capture.backend == backend
        && capture.backend_sha256 == backend_sha
        && capture.rows.len() == ROWS
}

fn check_observer(input: &Observer, release: &Release, sha: &str, arm: &str) -> Result<()> {
    require(
        input.schema == "uor-r4.4396-physical-capture/1"
            && input.go_sha256 == sha
            && release.checkpoints.get(arm) == Some(&input.checkpoint_sha256)
            && input.projection_sha256 == release.projection_sha256
            && input.candidate_ids_sha256 == release.candidate_ids_sha256
            && input.observer_driver_sha256 == release.observer_driver_sha256
            && input.cubins.canonical == release.cubin_sha256
            && input.cubins.observer == release.observer_sha256
            && input.gpu_uuid == release.gpu_uuid
            && input.cap == CAP
            && input.vocab_perm.len() == 4096
            && input
                .vocab_perm
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .eq(0..4096)
            && input.rows.len() == ROWS,
        "observer provenance mismatch",
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [roster_path, go, go_sha, ordinary_root, physical_root, observer_root, count_path, output] =
        args.as_slice()
    else {
        return Err("usage: v4-frozen-fact-grade ROSTER GO GO_SHA ORDINARY_ROOT PHYSICAL_ROOT OBSERVER_ROOT COUNT_RESULT NEW_OUT".into());
    };
    let roster = load_roster(Path::new(roster_path))?;
    let release_bytes = fs::read(go)?;
    require(digest(&release_bytes) == *go_sha, "GO SHA-256 mismatch")?;
    let release: Release = serde_json::from_slice(&release_bytes)?;
    require(
        release.schema == "uor-r4.4396-eval/1" && release.checkpoints.len() == 3,
        "wrong release",
    )?;
    let out = Path::new(output);
    require(!out.exists(), "grade output already exists")?;
    let mut summaries = BTreeMap::new();
    let mut details = BTreeMap::new();
    for arm in ["frozen", "true", "exchanged"] {
        let location = |root: &str| Path::new(root).join(arm).join("capture.json");
        let ordinary: Capture = read(&location(ordinary_root))?;
        let physical: Capture = read(&location(physical_root))?;
        require(
            matches_release(
                &ordinary,
                &release,
                go_sha,
                arm,
                "ordinary-uor-chat",
                &release.chat_sha256,
            ) && matches_release(
                &physical,
                &release,
                go_sha,
                arm,
                "physical-sm89",
                &release.client_sha256,
            ) && ordinary.rows == physical.rows,
            &format!("{arm}: ordinary/canonical replay disagreement"),
        )?;
        let invalid_bos = ordinary
            .rows
            .iter()
            .filter(|row| row.stop == "invalid_bos")
            .count();
        let mut scores = Vec::with_capacity(ROWS);
        let mut replies = Vec::with_capacity(ROWS);
        for (row, free) in roster.iter().zip(&ordinary.rows) {
            require(
                free.id == row.id
                    && free.prefix_u16le_sha256 == prefix_sha(row)
                    && matches!(free.stop.as_str(), "eos" | "cap" | "invalid_bos")
                    && validate_trace(&free.emitted, &free.stop),
                "invalid raw native replay row",
            )?;
            replies.push(grade_reply(&row.expected, &free.emitted, &free.stop));
        }
        // A first-proposal BOS makes the observer refuse the opening election.
        // A later BOS preserves valid opening scores but fails the exact-reply gate.
        let first_proposal_bos = ordinary
            .rows
            .iter()
            .filter(|row| row.emitted.first() == Some(&0))
            .count();
        let observer = if first_proposal_bos == 0 {
            let observer: Observer = read(&location(observer_root))?;
            check_observer(&observer, &release, go_sha, arm)?;
            for ((row, free), obs) in roster.iter().zip(&ordinary.rows).zip(&observer.rows) {
                validate_observation(row, free, obs, &observer.vocab_perm)
                    .map_err(|error| format!("{arm} row {}: {error}", row.id))?;
                scores.push(score(row, obs, &observer.vocab_perm)?);
            }
            Some(observer)
        } else {
            None
        };
        let native = observer
            .as_ref()
            .map(|observer| (scores.as_slice(), observer.rows.as_slice()));
        let (mut summary, tape) = grade(&roster, &replies, native, None);
        summary["physical_client_parity"] = json!({
            "rows": ROWS,
            "proposals": ordinary.rows.iter().map(|row| row.emitted.len()).sum::<usize>(),
            "carry_shift_boundaries": ordinary.rows.iter().map(|row| row.state_boundaries.len()).sum::<usize>(),
            "invalid_bos": invalid_bos,
            "first_proposal_bos": first_proposal_bos,
            "observer_opening_and_state_rows": scores.len(),
        });
        summaries.insert(arm, summary);
        details.insert(arm, tape);
    }

    let count: Count = read(Path::new(count_path))?;
    require(
        count.release_sha256 == *go_sha && count.bytes == 20661285 && count.rows.len() == ROWS,
        "count arm provenance or bytes differ",
    )?;
    let mut certificates = BTreeMap::new();
    for item in count.certificates {
        require(
            item.a < item.b
                && item.b < ROWS
                && certificates.insert((item.a, item.b), item).is_none(),
            "duplicate or invalid count certificate keys",
        )?;
    }
    require(
        certificates.len() == ROWS * (ROWS - 1) / 2,
        "incomplete count certificates",
    )?;
    let mut replies = Vec::with_capacity(ROWS);
    for (row, counted) in roster.iter().zip(&count.rows) {
        require(
            row.id == counted.id
                && prefix_sha(row) == counted.prefix_sha256
                && validate_trace(&counted.trace.emitted_ids, &counted.trace.stop),
            "count replay or prefix identity differs",
        )?;
        replies.push(grade_reply(
            &row.expected,
            &counted.trace.emitted_ids,
            &counted.trace.stop,
        ));
    }
    for certificate in certificates.values().filter(|item| item.all_continuations) {
        let a = &replies[certificate.a];
        let b = &replies[certificate.b];
        require(
            a.emitted == b.emitted && a.stop == b.stop,
            "count key certificate contradicts emitted replay",
        )?;
    }
    let (mut summary, tape) = grade(&roster, &replies, None, Some(&certificates));
    summary["deployment_bytes"] = json!(count.bytes);
    summaries.insert("count", summary);
    details.insert("count", tape);
    fs::create_dir(out)?;
    fs::write(
        out.join("summary.json"),
        serde_json::to_vec_pretty(&json!({
            "schema": "uor-r4.4396-grade/1",
            "release_sha256": go_sha,
            "roster_sha256": ROSTER,
            "cap": CAP,
            "arms": summaries,
        }))?,
    )?;
    for (arm, tape) in details {
        fs::write(
            out.join(format!("{arm}.json")),
            serde_json::to_vec_pretty(&tape)?,
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn planted_fact_swap_passes_opening_eos_and_strict_preference() {
        let red = grade_reply(&[677, 1], &[677, 1], "eos");
        let blue = grade_reply(&[924, 1], &[924, 1], "eos");
        assert!(red.opening && blue.opening && red.exact && blue.exact);
        assert_ne!(red.emitted, blue.emitted);
        assert!(current_pair_preference(-7, 9));
        assert_eq!(
            hidden_cross(&[0, 10], &[3, 15], &[10, 20], &[13, 25]).outcome,
            "matched"
        );
    }

    #[test]
    fn planted_source_replays_pass_join_hierarchy_and_pair_gate() {
        let permutation: Vec<_> = (0..4096).collect();
        let mut scored = Vec::new();
        let mut observed = Vec::new();
        for (value, id) in IDS.into_iter().enumerate() {
            let row: Row = serde_json::from_value(json!({
                "id": value * 4, "prefix": [0,id,677,677], "requested_side": 0, "fact_order": 0,
                "distance": 0, "requested_value": value, "rival_value": 0, "prior_value": 0,
                "value_ids": IDS, "expected": [id,1],
                "requested_position": 1, "rival_position": 2, "prior_position": 3
            }))
            .unwrap();
            let observed_source = row.prefix[row.requested_position];
            let winner_cell = usize::from(observed_source) / 64;
            let sha = "a".repeat(64);
            let boundaries = [4, 5].map(|tokens_seen| json!({
                "tokens_seen": tokens_seen, "carry_i32le_sha256": sha, "shift_hist_i32le_sha256": sha
            }));
            let free: FreeRow = serde_json::from_value(json!({
                "id": row.id, "prefix_u16le_sha256": prefix_sha(&row), "emitted": [observed_source,1],
                "stop": "eos", "state_boundaries": boundaries, "response_bytes": []
            })).unwrap();
            let mut hidden = vec![0; 512];
            hidden[0] = i32::from(observed_source);
            let mut coarse = vec![0; 64];
            coarse[winner_cell] = 20;
            let fine: BTreeMap<_, _> = IDS
                .into_iter()
                .flat_map(|id| {
                    let start = id / 64 * 64;
                    start..start + 64
                })
                .map(|id| (id, i32::from(id == observed_source)))
                .collect();
            let obs: Observation = serde_json::from_value(json!({
                "id": row.id, "prefix_u16le_sha256": prefix_sha(&row), "winner": observed_source,
                "carry_i32le_sha256": sha, "shift_hist_i32le_sha256": sha, "h_last_i32": hidden,
                "coarse_q15": coarse, "fine_q15_by_original_id": fine, "elected_cell": winner_cell,
                "elected_fine_slot": observed_source % 64, "emitted": [observed_source,1], "stop": "eos",
                "state_boundaries": boundaries, "pkm_cells_and_weights_q15": [0, 1]
            })).unwrap();
            validate_observation(&row, &free, &obs, &permutation).unwrap();
            assert!(grade_reply(&row.expected, &free.emitted, &free.stop).exact);
            scored.push(score(&row, &obs, &permutation).unwrap());
            observed.push(obs);
        }
        let edge = edge_score(&scored[0], &scored[1], &observed[0], &observed[1], true);
        assert_eq!(edge.signed_change, 40);
        assert!(edge.paired_preference && edge.full_field_both && edge.hidden_changed);
        assert_eq!(edge.first_failed_boundary, "none");
    }

    #[test]
    fn abstention_tie_and_missed_eos_remain_failures() {
        let abstention = grade_reply(&[677, 1], &[], "no_match");
        assert_eq!(
            abstention.first_wrong,
            Some(ErrorToken {
                offset: 0,
                got: None,
                expected: Some(677)
            })
        );
        assert!(!abstention.opening && !abstention.exact);
        let late = grade_reply(&[677, 1], &[677, 924, 1], "eos");
        assert_eq!(
            late.first_wrong,
            Some(ErrorToken {
                offset: 1,
                got: Some(924),
                expected: Some(1)
            })
        );
        assert!(late.opening && !late.exact);
        assert!(!current_pair_preference(0, 9));
        assert_eq!(preference(0, 0), "tie");
        assert_eq!(
            rank([(0, 5), (1, 5), (2, 0)].into_iter(), 1, 5),
            Rank {
                score: 5,
                competition: 1,
                ordered: 2,
                ties_including_self: 2,
                eligible: 3
            }
        );
        assert_eq!(hidden_cross(&[0], &[0], &[8], &[9]).outcome, "tie");
    }

    #[test]
    fn nuisance_switch_and_reversed_directions_do_not_recover_the_fact() {
        let target = [677, 1];
        let red = grade_reply(&target, &[677, 1], "eos");
        let blue = grade_reply(&target, &[924, 1], "eos");
        assert_ne!(red.emitted, blue.emitted);
        assert!(red.exact && !blue.exact);
        assert!(!current_pair_preference(9, -7));
        assert_eq!(hidden_cross(&[0], &[4], &[10], &[6]).outcome, "reversed");
    }

    #[test]
    fn corrupted_prefix_identity_refuses_join() {
        let row: Row = serde_json::from_value(json!({
            "id": 0, "prefix": [0,677,677,677], "requested_side": 0, "fact_order": 0,
            "distance": 0, "requested_value": 0, "rival_value": 0, "prior_value": 0,
            "value_ids": IDS, "expected": [677,1],
            "requested_position": 1, "rival_position": 2, "prior_position": 3
        }))
        .unwrap();
        let free: FreeRow = serde_json::from_value(json!({
            "id": 0, "prefix_u16le_sha256": prefix_sha(&row), "emitted": [677,1],
            "stop": "eos", "state_boundaries": [], "response_bytes": []
        }))
        .unwrap();
        let obs: Observation = serde_json::from_value(json!({
            "id": 0, "prefix_u16le_sha256": "wrong", "winner": 677,
            "carry_i32le_sha256": "", "shift_hist_i32le_sha256": "", "h_last_i32": [],
            "coarse_q15": [], "fine_q15_by_original_id": {}, "elected_cell": 0,
            "elected_fine_slot": 0, "emitted": [677,1], "stop": "eos",
            "state_boundaries": [], "pkm_cells_and_weights_q15": []
        }))
        .unwrap();
        let error = validate_observation(&row, &free, &obs, &[]).unwrap_err();
        assert!(error.to_string().contains("row identity"));
    }
}
