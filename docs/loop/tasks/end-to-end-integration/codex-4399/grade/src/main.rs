#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{cmp::Ordering, collections::BTreeMap, env, fs, io::Write, path::Path};

const ROWS: usize = 64;
const CELLS: usize = 64;
const VOCAB: usize = CELLS * CELLS;
const ARMS: [&str; 3] = ["frozen", "true", "exchanged"];
const SEALS: &str = include_str!("../../../codex-4398/evidence/measurements.sha256");
const RELEASE: &str = include_str!("../../../codex-4398/evidence/eval-go.json");
const PRIOR_GRADE: &str = include_str!("../../../codex-4398/evidence/grade.json");
const PLAN: &str = include_str!("../../../codex-4398/evidence/plan.json");

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
struct Release {
    truth_sha256: String,
    projection_sha256: String,
    checkpoints: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Truth {
    id: usize,
    pair: usize,
    split: String,
    domain: String,
    expected: Vec<usize>,
}

#[derive(Deserialize)]
struct ScoreCapture {
    condition: String,
    checkpoint_sha256: String,
    projection_sha256: String,
    vocab_perm: Vec<usize>,
    rows: Vec<ScoreRow>,
}

#[derive(Deserialize)]
struct ScoreRow {
    id: usize,
    prefix_u16le_sha256: String,
    winner: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    coarse_q15: Vec<i32>,
    fine_q15_by_slot: Vec<i32>,
    mass_q48_by_original_id: Vec<u64>,
}

#[derive(Deserialize)]
struct OrdinaryCapture {
    rows: Vec<OrdinaryRow>,
}

#[derive(Deserialize)]
struct OrdinaryRow {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<usize>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    InvalidBos,
}

#[derive(Deserialize)]
struct Boundary {
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

fn require(valid: bool, reason: &str) -> Result<()> {
    if !valid {
        return Err(reason.into());
    }
    Ok(())
}

fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(path: &Path, sha: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        digest(&bytes) == sha,
        &format!("wrong digest for {}", path.display()),
    )?;
    Ok(bytes)
}

fn validate_truth(truth: &[Truth]) -> Result<()> {
    require(truth.len() == ROWS, "wrong grading row count")?;
    for (i, row) in truth.iter().enumerate() {
        require(
            row.id == i
                && row.pair == i / 2
                && row.split == if i < ROWS / 2 { "fit" } else { "development" }
                && row.domain
                    == if row.pair % 2 == 0 {
                        "synthetic"
                    } else {
                        "squad_train"
                    }
                && (2..=8).contains(&row.expected.len())
                && row.expected.last() == Some(&1)
                && row.expected[..row.expected.len() - 1]
                    .iter()
                    .all(|id| (2..VOCAB).contains(id)),
            "invalid grading row",
        )?;
    }
    require(
        truth
            .chunks_exact(2)
            .all(|pair| pair[0].expected[0] != pair[1].expected[0]),
        "same opening ID on both questions",
    )
}

fn validate_perm(perm: &[usize]) -> Result<()> {
    let mut seen = [false; VOCAB];
    require(perm.len() == VOCAB, "wrong permutation length")?;
    for slot in perm {
        let Some(bit) = seen.get_mut(*slot) else {
            return Err("permutation slot out of range".into());
        };
        require(!*bit, "permutation slot repeated")?;
        *bit = true;
    }
    Ok(())
}

#[derive(Clone, Copy, Serialize)]
struct NativeScore {
    cell: usize,
    slot: usize,
    coarse: i32,
    fine: i32,
}

impl NativeScore {
    fn order(self, other: Self) -> Ordering {
        self.coarse
            .cmp(&other.coarse)
            .then(other.cell.cmp(&self.cell))
            .then(self.fine.cmp(&other.fine))
            .then(other.slot.cmp(&self.slot))
    }

    fn raw_margin(self, other: Self) -> i64 {
        let (a, b) = if self.cell == other.cell {
            (self.fine, other.fine)
        } else {
            (self.coarse, other.coarse)
        };
        i64::from(a) - i64::from(b)
    }

    fn margin(self, other: Self) -> Value {
        json!({
            "stage": if self.cell == other.cell { "fine" } else { "coarse" },
            "raw_q15": self.raw_margin(other),
            "coarse_q15": i64::from(self.coarse) - i64::from(other.coarse),
            "fine_q15_same_cell": (self.cell == other.cell).then(|| i64::from(self.fine) - i64::from(other.fine)),
        })
    }
}

#[derive(Clone, Copy, Serialize)]
struct Candidate {
    id: usize,
    native: NativeScore,
    mass_q48: u64,
}

impl Candidate {
    fn mass_order(self, other: Self) -> Ordering {
        self.mass_q48
            .cmp(&other.mass_q48)
            .then(other.native.slot.cmp(&self.native.slot))
    }

    fn mass_margin(self, other: Self) -> i64 {
        self.mass_q48 as i64 - other.mass_q48 as i64
    }
}

struct GradeRow {
    details: Value,
    native_opening: bool,
    exact: bool,
    first_wrong: Option<usize>,
    native_margin: i64,
    mass_margin: i64,
    native_opening_unique: bool,
}

fn grade_row(
    label: &Truth,
    partner: &Truth,
    scores: &ScoreRow,
    ordinary: &OrdinaryRow,
    perm: &[usize],
) -> Result<GradeRow> {
    let boundary = ordinary
        .state_boundaries
        .first()
        .ok_or("missing first ordinary boundary")?;
    require(
        scores.id == label.id
            && ordinary.id == label.id
            && scores.prefix_u16le_sha256 == ordinary.prefix_u16le_sha256
            && scores.carry_i32le_sha256 == boundary.carry_i32le_sha256
            && scores.shift_hist_i32le_sha256 == boundary.shift_hist_i32le_sha256,
        "native/ordinary first boundary mismatch",
    )?;
    require(
        scores.coarse_q15.len() == CELLS
            && scores.fine_q15_by_slot.len() == VOCAB
            && scores.mass_q48_by_original_id.len() == VOCAB
            && scores
                .mass_q48_by_original_id
                .iter()
                .all(|&mass| mass <= 1 << 48)
            && scores.mass_q48_by_original_id[0] == 0,
        "invalid all-vocabulary score shape or mass",
    )?;

    let candidate = |id| {
        let slot: usize = perm[id];
        let cell = slot / CELLS;
        Candidate {
            id,
            native: NativeScore {
                slot,
                cell,
                coarse: scores.coarse_q15[cell],
                fine: scores.fine_q15_by_slot[slot],
            },
            mass_q48: scores.mass_q48_by_original_id[id],
        }
    };
    let expected = candidate(label.expected[0]);
    let swapped = candidate(partner.expected[0]);
    let candidates = || (1..VOCAB).map(candidate);
    let thirds = || candidates().filter(|c| c.id != expected.id && c.id != swapped.id);
    let winner = candidates()
        .max_by(|a, b| a.native.order(b.native))
        .ok_or("missing candidates")?;
    require(
        scores.winner == winner.id && ordinary.emitted.first() == Some(&winner.id),
        "stored, recomputed and ordinary winners disagree",
    )?;
    let native_third = thirds()
        .max_by(|a, b| a.native.order(b.native))
        .ok_or("missing native competitor")?;
    let cell_competition = |reference: Candidate| {
        let rival = thirds()
            .filter(|c| c.native.cell == reference.native.cell)
            .max_by(|a, b| a.native.order(b.native));
        rival.map(|other| {
            json!({
                "candidate": other,
                "reference_minus_rival": reference.native.margin(other.native),
                "blocks_reference": other.native.order(reference.native).is_gt(),
            })
        })
    };
    let mass_winner = candidates()
        .max_by(|a, b| a.mass_order(*b))
        .ok_or("missing mass candidates")?;
    let mass_third = thirds()
        .max_by(|a, b| a.mass_order(*b))
        .ok_or("missing mass competitor")?;
    let native_top_ties = candidates()
        .filter(|c| winner.native.raw_margin(c.native) == 0)
        .count();
    let mass_top_ties = candidates()
        .filter(|c| mass_winner.mass_q48 == c.mass_q48)
        .count();
    let native_margin = expected.native.raw_margin(swapped.native);
    let mass_margin = expected.mass_margin(swapped);
    let exact = matches!(ordinary.stop, Stop::Eos) && ordinary.emitted == label.expected;
    let first_wrong = (0..ordinary.emitted.len().max(label.expected.len()))
        .find(|&i| ordinary.emitted.get(i) != label.expected.get(i));
    let native_opening = winner.id == expected.id;
    let native_opening_unique = native_opening && native_top_ties == 1;
    Ok(GradeRow {
        native_opening,
        exact,
        first_wrong,
        native_margin,
        mass_margin,
        native_opening_unique,
        details: json!({
            "id": label.id, "pair": label.pair, "split": label.split, "domain": label.domain,
            "prefix_u16le_sha256": scores.prefix_u16le_sha256,
            "first_boundary_exact": true,
            "winner_exact": true,
            "emitted": ordinary.emitted, "stop": ordinary.stop,
            "expected": expected, "partner": swapped,
            "native": {
                "winner": winner, "strongest_nonpair": native_third,
                "raw_top_ties": native_top_ties,
                "expected_rank": 1 + candidates().filter(|c| c.native.order(expected.native).is_gt()).count(),
                "partner_rank": 1 + candidates().filter(|c| c.native.order(swapped.native).is_gt()).count(),
                "expected_minus_partner": expected.native.margin(swapped.native),
                "expected_minus_nonpair": expected.native.margin(native_third.native),
                "partner_minus_nonpair": swapped.native.margin(native_third.native),
                "expected_cell_competition": cell_competition(expected),
                "partner_cell_competition": cell_competition(swapped),
                "expected_failure_stage": if native_opening { None } else if winner.native.cell == expected.native.cell { Some("fine") } else { Some("coarse") },
            },
            "mass_q48": {
                "winner": mass_winner, "strongest_nonpair": mass_third,
                "top_ties": mass_top_ties,
                "expected_rank": 1 + candidates().filter(|c| c.mass_order(expected).is_gt()).count(),
                "partner_rank": 1 + candidates().filter(|c| c.mass_order(swapped).is_gt()).count(),
                "expected_minus_partner": mass_margin,
                "expected_minus_nonpair": expected.mass_margin(mass_third),
                "partner_minus_nonpair": swapped.mass_margin(mass_third),
            },
            "native_exact_natural_eos": exact,
            "first_wrong": first_wrong.map(|i| json!({
                "offset": i, "expected": label.expected.get(i), "got": ordinary.emitted.get(i)
            })),
        }),
    })
}

#[derive(Default, Serialize)]
struct Paired {
    both_correct: usize,
    both_swapped: usize,
    neither: usize,
    any_tie: usize,
    both_tied: usize,
    same_answer_preferred: usize,
}

impl Paired {
    fn add(&mut self, a: i64, b: i64) {
        self.both_correct += usize::from(a > 0 && b > 0);
        self.both_swapped += usize::from(a < 0 && b < 0);
        self.neither += usize::from(orientation(a, b) == "neither");
        self.any_tie += usize::from(a == 0 || b == 0);
        self.both_tied += usize::from(a == 0 && b == 0);
        self.same_answer_preferred += usize::from((a > 0 && b < 0) || (a < 0 && b > 0));
    }
}

fn orientation(a: i64, b: i64) -> &'static str {
    match (a.signum(), b.signum()) {
        (1, 1) => "original",
        (-1, -1) => "exchanged",
        _ => "neither",
    }
}

#[derive(Default, Serialize)]
struct Counts {
    rows: usize,
    pairs: usize,
    native_opening: usize,
    both_native_openings: usize,
    both_unique_native_openings: usize,
    native_exact_natural_eos: usize,
    both_native_exact_natural_eos: usize,
    exact_first_boundary: usize,
    exact_ordinary_winner: usize,
    native_pairwise: Paired,
    mass_pairwise: Paired,
    first_wrong_offsets: BTreeMap<usize, usize>,
}

impl Counts {
    fn add(&mut self, a: &GradeRow, b: &GradeRow) {
        self.rows += 2;
        self.pairs += 1;
        self.exact_first_boundary += 2;
        self.exact_ordinary_winner += 2;
        self.native_pairwise.add(a.native_margin, b.native_margin);
        self.mass_pairwise.add(a.mass_margin, b.mass_margin);
        self.both_native_openings += usize::from(a.native_opening && b.native_opening);
        self.both_unique_native_openings +=
            usize::from(a.native_opening_unique && b.native_opening_unique);
        self.both_native_exact_natural_eos += usize::from(a.exact && b.exact);
        for row in [a, b] {
            self.native_opening += usize::from(row.native_opening);
            self.native_exact_natural_eos += usize::from(row.exact);
            if let Some(offset) = row.first_wrong {
                *self.first_wrong_offsets.entry(offset).or_default() += 1;
            }
        }
    }
}

fn grade_arm(truth: &[Truth], scores: &ScoreCapture, ordinary: &OrdinaryCapture) -> Result<Value> {
    require(
        scores.rows.len() == ROWS && ordinary.rows.len() == ROWS,
        "wrong capture row count",
    )?;
    let mut summary: BTreeMap<String, Counts> = BTreeMap::new();
    let mut overall = Counts::default();
    let mut rows = Vec::new();
    let mut pairs = Vec::new();
    for pair in (0..ROWS).step_by(2) {
        let grade = |i| {
            grade_row(
                &truth[i],
                &truth[i ^ 1],
                &scores.rows[i],
                &ordinary.rows[i],
                &scores.vocab_perm,
            )
        };
        let a = grade(pair).map_err(|err| format!("row {pair}: {err}"))?;
        let b = grade(pair + 1).map_err(|err| format!("row {}: {err}", pair + 1))?;
        let label = &truth[pair];
        summary
            .entry(format!("{}-{}", label.split, label.domain))
            .or_default()
            .add(&a, &b);
        overall.add(&a, &b);
        pairs.push(json!({
            "pair": label.pair, "split": label.split, "domain": label.domain,
            "native_orientation": orientation(a.native_margin, b.native_margin),
            "mass_orientation": orientation(a.mass_margin, b.mass_margin),
            "native_margins": [a.native_margin, b.native_margin],
            "both_native_openings": a.native_opening && b.native_opening,
        }));
        rows.extend([a.details, b.details]);
    }
    Ok(json!({"groups": summary, "overall": overall, "rows": rows, "pairs": pairs}))
}

fn check_prior(grade: &Value, prior: &Value, truth: &[Truth], arm: &str) -> Result<()> {
    for label in truth {
        let old = &prior["rows"][arm][label.id];
        let new = &grade["rows"][label.id];
        require(
            old["id"] == new["id"]
                && old["target"] == json!(label.expected)
                && old["emitted"] == new["emitted"]
                && old["stop"] == new["stop"]
                && old["wrong"] == new["first_wrong"],
            &format!("{arm} row {} differs from sealed 4398 grade", label.id),
        )?;
    }
    for (group, new) in grade["groups"].as_object().ok_or("missing group counts")? {
        let old = &prior["summary"][arm][group];
        for (previous, current) in [
            ("rows", "rows"),
            ("exact", "native_exact_natural_eos"),
            ("both_exact", "both_native_exact_natural_eos"),
            ("correct_opening", "native_opening"),
            ("both_opening", "both_native_openings"),
            ("first_wrong_offsets", "first_wrong_offsets"),
        ] {
            require(
                old[previous] == new[current],
                &format!("{arm} group {group} disagrees on {previous}"),
            )?;
        }
    }
    Ok(())
}

fn compare_pairs(arms: &BTreeMap<&str, Value>, control: &str) -> Result<Value> {
    let pairs = |arm| {
        arms[arm]["grade"]["pairs"]
            .as_array()
            .ok_or("missing paired rows")
    };
    let mut groups: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    let mut pair_deltas = Vec::new();
    for (fitted, baseline) in pairs("true")?.iter().zip(pairs(control)?) {
        let from = baseline["native_orientation"]
            .as_str()
            .ok_or("missing control orientation")?;
        let to = fitted["native_orientation"]
            .as_str()
            .ok_or("missing fitted orientation")?;
        let group = format!(
            "{}-{}",
            fitted["split"].as_str().ok_or("missing split")?,
            fitted["domain"].as_str().ok_or("missing domain")?
        );
        for group in ["overall".to_owned(), group] {
            *groups
                .entry(group)
                .or_default()
                .entry(format!("{from}_to_{to}"))
                .or_default() += 1;
        }
        let mut rows = Vec::new();
        for i in 0..2 {
            let id = 2 * pair_deltas.len() + i;
            let row = |arm| &arms[arm]["grade"]["rows"][id]["native"]["expected_minus_partner"];
            let a = row(control);
            let b = row("true");
            let before = a["raw_q15"].as_i64().ok_or("missing control margin")?;
            let after = b["raw_q15"].as_i64().ok_or("missing fitted margin")?;
            require(
                a["stage"] == b["stage"],
                "margin stage changed across conditions",
            )?;
            rows.push(json!({"id":id,"stage":a["stage"],"control_margin_q15":before,"true_margin_q15":after,
                "delta_q15":after-before,"strict_preference_reversal":before.signum() * after.signum() == -1}));
        }
        pair_deltas.push(
            json!({"pair":fitted["pair"],"split":fitted["split"],"domain":fitted["domain"],
            "control_orientation":from,"true_orientation":to,"rows":rows}),
        );
    }
    Ok(json!({"orientation_overlap":groups,"pairs":pair_deltas}))
}

fn run(truth_path: &Path, ordinary_root: &Path, score_root: &Path, output: &Path) -> Result<()> {
    let release: Release = serde_json::from_str(RELEASE)?;
    let prior: Value = serde_json::from_str(PRIOR_GRADE)?;
    let plan: Value = serde_json::from_str(PLAN)?;
    let truth_bytes = pinned(truth_path, &release.truth_sha256)?;
    let truth = std::str::from_utf8(&truth_bytes)?
        .lines()
        .map(serde_json::from_str::<Truth>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    validate_truth(&truth)?;

    let mut arms = BTreeMap::new();
    let mut first_perm = None;
    for arm in ARMS {
        let capture_file = format!("{arm}/capture.json");
        let ordinary_sha256 = SEALS
            .lines()
            .filter_map(|line| line.split_once("  "))
            .find_map(|(digest, name)| {
                (name == format!("ordinary/{capture_file}")).then_some(digest)
            })
            .ok_or("missing ordinary capture digest")?;
        let ordinary: OrdinaryCapture =
            serde_json::from_slice(&pinned(&ordinary_root.join(capture_file), ordinary_sha256)?)?;
        let score_bytes = fs::read(score_root.join(format!("{arm}.json")))?;
        let scores: ScoreCapture = serde_json::from_slice(&score_bytes)?;
        require(
            scores.condition == arm
                && release.checkpoints.get(arm) == Some(&scores.checkpoint_sha256)
                && release.projection_sha256 == scores.projection_sha256,
            &format!("{arm} score capture identity mismatch"),
        )?;
        validate_perm(&scores.vocab_perm)?;
        let perm_bytes: Vec<_> = scores
            .vocab_perm
            .iter()
            .flat_map(|&slot| (slot as u16).to_le_bytes())
            .collect();
        require(
            plan["plan"]["permutation_u16le_sha256"] == digest(&perm_bytes),
            "permutation differs from sealed 4398 parent plan",
        )?;
        let perm = first_perm.get_or_insert_with(|| scores.vocab_perm.clone());
        require(
            *perm == scores.vocab_perm,
            "permutation changes between conditions",
        )?;
        let grade = grade_arm(&truth, &scores, &ordinary).map_err(|err| format!("{arm}: {err}"))?;
        check_prior(&grade, &prior, &truth, arm)?;
        arms.insert(
            arm,
            json!({
                "checkpoint_sha256": scores.checkpoint_sha256,
                "ordinary_sha256": ordinary_sha256,
                "scores_sha256": digest(&score_bytes),
                "grade": grade,
            }),
        );
    }
    let mut bytes = serde_json::to_vec(&json!({
        "schema": "uor-r4.4399-paired-opening-grade/1",
        "truth_sha256": release.truth_sha256,
        "projection_sha256": release.projection_sha256,
        "prior_grade_sha256": digest(PRIOR_GRADE.as_bytes()),
        "true_vs_frozen": compare_pairs(&arms, "frozen")?,
        "true_vs_exchanged": compare_pairs(&arms, "exchanged")?,
        "arms": arms,
    }))?;
    bytes.push(b'\n');
    fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?
        .write_all(&bytes)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [truth, ordinary, scores, out] = args.as_slice() else {
        return Err(
            "usage: v4-paired-opening-grade TRUTH_JSONL ORDINARY_ROOT SCORE_ROOT NEW_OUTPUT".into(),
        );
    };
    run(
        Path::new(truth),
        Path::new(ordinary),
        Path::new(scores),
        Path::new(out),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const A: usize = 4;
    const B: usize = 68;
    const C: usize = 130;

    fn fixture(id: usize, favored: usize, third_wins: bool) -> (Truth, ScoreRow, OrdinaryRow) {
        let mut coarse = vec![0; CELLS];
        let mut fine = vec![0; VOCAB];
        let mut mass = vec![1; VOCAB];
        mass[0] = 0;
        coarse[favored / CELLS] = 12;
        coarse[C / CELLS] = if third_wins { 20 } else { 5 };
        fine[favored] = 31;
        fine[C] = 20;
        mass[favored] = 9;
        mass[C] = 20;
        let winner = if third_wins { C } else { favored };
        let boundary = Boundary {
            carry_i32le_sha256: "carry".into(),
            shift_hist_i32le_sha256: "shift".into(),
        };
        (
            Truth {
                id,
                pair: 0,
                split: "fit".into(),
                domain: "synthetic".into(),
                expected: vec![if id == 0 { A } else { B }, 1],
            },
            ScoreRow {
                id,
                prefix_u16le_sha256: "prefix".into(),
                winner,
                carry_i32le_sha256: boundary.carry_i32le_sha256.clone(),
                shift_hist_i32le_sha256: boundary.shift_hist_i32le_sha256.clone(),
                coarse_q15: coarse,
                fine_q15_by_slot: fine,
                mass_q48_by_original_id: mass,
            },
            OrdinaryRow {
                id,
                prefix_u16le_sha256: "prefix".into(),
                emitted: vec![winner, 1],
                stop: Stop::Eos,
                state_boundaries: vec![boundary],
            },
        )
    }

    #[test]
    fn correct_switch_can_win_or_lose_overall() {
        let perm: Vec<_> = (0..VOCAB).collect();
        for third_wins in [false, true] {
            let (a, sa, oa) = fixture(0, A, third_wins);
            let (b, sb, ob) = fixture(1, B, third_wins);
            let ra = grade_row(&a, &b, &sa, &oa, &perm).unwrap();
            let rb = grade_row(&b, &a, &sb, &ob, &perm).unwrap();
            let mut counts = Counts::default();
            counts.add(&ra, &rb);
            assert_eq!(counts.native_pairwise.both_correct, 1);
            assert_eq!(counts.mass_pairwise.both_correct, 1);
            assert_eq!(counts.both_native_openings, usize::from(!third_wins));
            assert_eq!(
                counts.native_exact_natural_eos,
                2 * usize::from(!third_wins)
            );
            assert_eq!(ra.first_wrong, third_wins.then_some(0));
            assert_eq!(
                ra.details["native"]["strongest_nonpair"]["id"],
                if third_wins { C } else { 1 }
            );
            assert_eq!(ra.details["mass_q48"]["winner"]["id"], C);
        }
    }

    #[test]
    fn swapped_tied_and_wrong_capture_are_distinct() {
        let perm: Vec<_> = (0..VOCAB).collect();
        let (a, mut sa, mut oa) = fixture(0, B, false);
        let (b, sb, ob) = fixture(1, A, false);
        let ra = grade_row(&a, &b, &sa, &oa, &perm).unwrap();
        let rb = grade_row(&b, &a, &sb, &ob, &perm).unwrap();
        let mut counts = Counts::default();
        counts.add(&ra, &rb);
        assert_eq!(counts.native_pairwise.both_swapped, 1);
        sa.coarse_q15[A / CELLS] = sa.coarse_q15[B / CELLS];
        sa.fine_q15_by_slot[A] = 1;
        sa.winner = A;
        assert!(grade_row(&a, &b, &sa, &oa, &perm).is_err());
        oa.emitted[0] = A;
        let tie = grade_row(&a, &b, &sa, &oa, &perm).unwrap();
        assert!(tie.native_opening && !tie.native_opening_unique);
        assert_eq!(tie.native_margin, 0);
        counts.add(&tie, &rb);
        assert_eq!(counts.native_pairwise.any_tie, 1);
        oa.state_boundaries[0].carry_i32le_sha256 = "wrong".into();
        assert!(grade_row(&a, &b, &sa, &oa, &perm).is_err());
    }

    #[test]
    fn same_cell_blocker_and_inadmissible_bos() {
        let perm: Vec<_> = (0..VOCAB).collect();
        let (a, mut sa, mut oa) = fixture(0, A, false);
        let (b, _, _) = fixture(1, B, false);
        sa.fine_q15_by_slot[0] = i32::MAX;
        sa.fine_q15_by_slot[A + 1] = 32;
        sa.winner = A + 1;
        oa.emitted[0] = A + 1;
        let grade = grade_row(&a, &b, &sa, &oa, &perm).unwrap();
        let native = &grade.details["native"];
        assert_eq!(native["expected_failure_stage"], "fine");
        assert_eq!(
            native["expected_cell_competition"]["candidate"]["id"],
            A + 1
        );
        assert_eq!(
            native["expected_cell_competition"]["reference_minus_rival"]["raw_q15"],
            -1
        );
        assert_eq!(
            native["expected_cell_competition"]["blocks_reference"],
            true
        );
        oa.prefix_u16le_sha256 = "wrong source row".into();
        assert!(grade_row(&a, &b, &sa, &oa, &perm).is_err());
    }

    #[test]
    fn same_cell_tie_uses_permuted_slot() {
        let mut perm: Vec<_> = (0..VOCAB).collect();
        perm.swap(A, A + 1);
        let (a, mut sa, mut oa) = fixture(0, A, false);
        let (mut b, _, _) = fixture(1, B, false);
        b.expected[0] = A + 1;
        sa.fine_q15_by_slot[A + 1] = 31;
        sa.winner = A + 1;
        oa.emitted[0] = A + 1;
        let grade = grade_row(&a, &b, &sa, &oa, &perm).unwrap();
        assert_eq!(grade.native_margin, 0);
        assert!(!grade.native_opening);
        assert_eq!(grade.details["native"]["raw_top_ties"], 2);
        assert_eq!(
            grade.details["native"]["expected_minus_partner"]["stage"],
            "fine"
        );
    }
}
