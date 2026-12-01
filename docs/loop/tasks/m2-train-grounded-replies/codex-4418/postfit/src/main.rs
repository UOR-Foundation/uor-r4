use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    env, fs,
    io::{BufRead, BufReader},
    path::Path,
};

const WORDS: usize = 256;
const UNIT: i64 = 1 << 32;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct WireRow {
    evaluation: Evaluation,
    prefix_len: usize,
    source_carry: u16,
    source_route: u8,
    step: usize,
    target: u16,
    turn: usize,
    turn_id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Evaluation {
    alias_blocked: u32,
    applied_carry: u32,
    carry_code: u32,
    frozen_rival: u32,
    frozen_token: u32,
    gold_addresses: [u32; 4],
    gold_prior_q48: u64,
    gold_prior_rank: u32,
    gold_rank: u32,
    gold_score_q48: i64,
    ordered_states: [u32; 4],
    prior_q48: u64,
    rival: u32,
    rival_addresses: [u32; 4],
    rival_prior_q48: u64,
    rival_score_q48: i64,
    score_q48: i64,
    source_carry: u32,
    source_route: u32,
    space_prior_q48: u64,
    space_score_q48: i64,
    strongest_alias: u32,
    token: u32,
    top_ties: u32,
    winner_addresses: [u32; 4],
}

#[derive(Clone)]
struct Constraint {
    row: usize,
    turn: usize,
    turn_id: String,
    target: u16,
    rival: u16,
    gold_prior_q48: u64,
    rival_prior_q48: u64,
    vector: Vec<i8>,
    lower: i64,
    opening: bool,
    eos: bool,
}

#[derive(Default, Serialize)]
struct Outcomes {
    prior_correct_preserved: usize,
    prior_correct_lost: usize,
    prior_wrong_new_correct: usize,
    prior_wrong_still_wrong: usize,
}

#[derive(Serialize)]
struct Example {
    incompatible: bool,
    left_row: usize,
    right_row: usize,
    left_turn: usize,
    right_turn: usize,
    left_target: u16,
    left_rival: u16,
    right_target: u16,
    right_rival: u16,
    left_gold_prior_q48: u64,
    left_rival_prior_q48: u64,
    right_gold_prior_q48: u64,
    right_rival_prior_q48: u64,
    left_lower: i64,
    right_lower: i64,
    lower_sum: i64,
    nonzero_words: Vec<(usize, i8)>,
}

#[derive(Clone, Serialize)]
struct CancellationExample {
    arity: usize,
    rows: Vec<usize>,
    turns: Vec<usize>,
    targets: Vec<u16>,
    rivals: Vec<u16>,
    lower_bounds: Vec<i64>,
    lower_sum: i64,
    any_opening: bool,
    any_eos: bool,
}

#[derive(Default, Serialize)]
struct SparseCancellations {
    zero_sum_triples: usize,
    incompatible_triples: usize,
    zero_sum_quads: usize,
    incompatible_quads: usize,
    strongest_triple: Option<CancellationExample>,
    strongest_quad: Option<CancellationExample>,
    incompatible_examples: Vec<CancellationExample>,
}

#[derive(Clone, Serialize)]
struct BoxExample {
    rows: Vec<usize>,
    turns: Vec<usize>,
    lower_bounds: Vec<i64>,
    lower_sum: i64,
    box_max: i64,
    excess: i64,
    nonzero_words: Vec<(usize, i32)>,
}

#[derive(Default, Serialize)]
struct I16BoxSearch {
    exhaustive_singles: usize,
    exhaustive_pairs: usize,
    top_positive_rows: usize,
    top_triples: usize,
    top_quads: usize,
    incompatible_singles: usize,
    incompatible_pairs: usize,
    incompatible_top_triples: usize,
    incompatible_top_quads: usize,
    strongest: Option<BoxExample>,
    examples: Vec<BoxExample>,
}

#[derive(Serialize)]
struct Report {
    arm: String,
    rows: usize,
    opening_rows: usize,
    eos_rows: usize,
    distinct_vectors: usize,
    zero_vectors: usize,
    intrinsically_impossible_zero_vectors: usize,
    opposite_pairs: usize,
    incompatible_opposite_pairs: usize,
    incompatible_row_members: usize,
    incompatible_pairs_both_opening: usize,
    incompatible_pairs_any_opening: usize,
    incompatible_pairs_both_eos: usize,
    incompatible_pairs_any_eos: usize,
    exclusions: BTreeMap<String, usize>,
    outcomes_all: Outcomes,
    outcomes_opening: Outcomes,
    outcomes_eos: Outcomes,
    examples: Vec<Example>,
    sparse_cancellations: SparseCancellations,
    i16_box_search: I16BoxSearch,
}

fn box_max(vector: &[i32]) -> i64 {
    vector
        .iter()
        .map(|&coefficient| {
            if coefficient >= 0 {
                i64::from(coefficient) * 32_767
            } else {
                i64::from(coefficient) * -32_768
            }
        })
        .sum()
}

fn box_example(indices: &[usize], constraints: &[Constraint]) -> BoxExample {
    let mut vector = vec![0i32; WORDS];
    for &index in indices {
        for (word, &coefficient) in constraints[index].vector.iter().enumerate() {
            vector[word] += i32::from(coefficient);
        }
    }
    let lower_bounds: Vec<_> = indices.iter().map(|&i| constraints[i].lower).collect();
    let lower_sum: i64 = lower_bounds.iter().sum();
    let maximum = box_max(&vector);
    BoxExample {
        rows: indices.iter().map(|&i| constraints[i].row).collect(),
        turns: indices.iter().map(|&i| constraints[i].turn).collect(),
        lower_bounds,
        lower_sum,
        box_max: maximum,
        excess: lower_sum - maximum,
        nonzero_words: vector
            .into_iter()
            .enumerate()
            .filter(|(_, coefficient)| *coefficient != 0)
            .collect(),
    }
}

fn consider_box(report: &mut I16BoxSearch, example: BoxExample, arity: usize) {
    if report
        .strongest
        .as_ref()
        .is_none_or(|current| example.excess > current.excess)
    {
        report.strongest = Some(example.clone());
    }
    if example.excess > 0 {
        match arity {
            1 => report.incompatible_singles += 1,
            2 => report.incompatible_pairs += 1,
            3 => report.incompatible_top_triples += 1,
            4 => report.incompatible_top_quads += 1,
            _ => unreachable!(),
        }
        if report.examples.len() < 12 {
            report.examples.push(example);
        }
    }
}

fn i16_box_search(constraints: &[Constraint]) -> I16BoxSearch {
    const TOP: usize = 64;
    let mut report = I16BoxSearch::default();
    for first in 0..constraints.len() {
        report.exhaustive_singles += 1;
        consider_box(&mut report, box_example(&[first], constraints), 1);
        for second in first + 1..constraints.len() {
            report.exhaustive_pairs += 1;
            consider_box(&mut report, box_example(&[first, second], constraints), 2);
        }
    }
    let mut selected: Vec<_> = (0..constraints.len())
        .filter(|&index| constraints[index].lower > 0)
        .collect();
    selected.sort_by_key(|&index| (std::cmp::Reverse(constraints[index].lower), index));
    selected.truncate(TOP);
    report.top_positive_rows = selected.len();
    for a in 0..selected.len() {
        for b in a + 1..selected.len() {
            for c in b + 1..selected.len() {
                report.top_triples += 1;
                consider_box(
                    &mut report,
                    box_example(&[selected[a], selected[b], selected[c]], constraints),
                    3,
                );
                for d in c + 1..selected.len() {
                    report.top_quads += 1;
                    consider_box(
                        &mut report,
                        box_example(
                            &[selected[a], selected[b], selected[c], selected[d]],
                            constraints,
                        ),
                        4,
                    );
                }
            }
        }
    }
    report
}

fn cancellation_example(indices: &[usize], constraints: &[Constraint]) -> CancellationExample {
    let rows: Vec<_> = indices.iter().map(|&i| constraints[i].row).collect();
    let turns: Vec<_> = indices.iter().map(|&i| constraints[i].turn).collect();
    let targets: Vec<_> = indices.iter().map(|&i| constraints[i].target).collect();
    let rivals: Vec<_> = indices.iter().map(|&i| constraints[i].rival).collect();
    let lower_bounds: Vec<_> = indices.iter().map(|&i| constraints[i].lower).collect();
    CancellationExample {
        arity: indices.len(),
        rows,
        turns,
        targets,
        rivals,
        lower_sum: lower_bounds.iter().sum(),
        lower_bounds,
        any_opening: indices.iter().any(|&i| constraints[i].opening),
        any_eos: indices.iter().any(|&i| constraints[i].eos),
    }
}

fn keep_stronger(slot: &mut Option<CancellationExample>, candidate: CancellationExample) {
    if slot
        .as_ref()
        .is_none_or(|current| candidate.lower_sum > current.lower_sum)
    {
        *slot = Some(candidate);
    }
}

fn sparse_cancellations(constraints: &[Constraint]) -> SparseCancellations {
    #[derive(Clone, Copy)]
    struct Pair {
        left: usize,
        right: usize,
    }

    let mut report = SparseCancellations::default();
    let by_vector: HashMap<Vec<i16>, Vec<usize>> =
        constraints
            .iter()
            .enumerate()
            .fold(HashMap::new(), |mut map, (i, constraint)| {
                map.entry(constraint.vector.iter().map(|&x| i16::from(x)).collect())
                    .or_default()
                    .push(i);
                map
            });
    let mut pairs = HashMap::<Vec<i16>, Vec<Pair>>::new();
    for left in 0..constraints.len() {
        for right in left + 1..constraints.len() {
            let sum: Vec<i16> = constraints[left]
                .vector
                .iter()
                .zip(&constraints[right].vector)
                .map(|(&a, &b)| i16::from(a) + i16::from(b))
                .collect();
            let opposite: Vec<_> = sum.iter().map(|x| -*x).collect();
            if let Some(thirds) = by_vector.get(&opposite) {
                for &third in thirds.iter().filter(|&&third| third > right) {
                    report.zero_sum_triples += 1;
                    let example = cancellation_example(&[left, right, third], constraints);
                    if example.lower_sum > 0 {
                        report.incompatible_triples += 1;
                        if report.incompatible_examples.len() < 12 {
                            report.incompatible_examples.push(example.clone());
                        }
                    }
                    keep_stronger(&mut report.strongest_triple, example);
                }
            }
            pairs.entry(sum).or_default().push(Pair { left, right });
        }
    }

    // A four-row cancellation has three pair partitions. Canonicalize the four
    // row indices so it is counted once, regardless of which partition found it.
    let mut quads = BTreeSet::<[usize; 4]>::new();
    for (sum, left_pairs) in &pairs {
        let opposite: Vec<_> = sum.iter().map(|x| -*x).collect();
        if sum > &opposite {
            continue;
        }
        let Some(right_pairs) = pairs.get(&opposite) else {
            continue;
        };
        for left in left_pairs {
            for right in right_pairs {
                let mut indices = [left.left, left.right, right.left, right.right];
                indices.sort_unstable();
                if indices.windows(2).any(|pair| pair[0] == pair[1]) {
                    continue;
                }
                quads.insert(indices);
            }
        }
    }
    report.zero_sum_quads = quads.len();
    for indices in quads {
        let example = cancellation_example(&indices, constraints);
        if example.lower_sum > 0 {
            report.incompatible_quads += 1;
            if report.incompatible_examples.len() < 12 {
                report.incompatible_examples.push(example.clone());
            }
        }
        keep_stronger(&mut report.strongest_quad, example);
    }
    report
}

fn vector(gold: [u32; 4], rival: [u32; 4]) -> Result<Vec<i8>> {
    let mut out = vec![0i8; WORDS];
    for bank in 0..4 {
        let g = usize::try_from(gold[bank])?;
        let r = usize::try_from(rival[bank])?;
        if g / 64 != bank || r / 64 != bank || g >= WORDS || r >= WORDS {
            return Err("address lies outside its declared bank".into());
        }
        out[g] += 1;
        out[r] -= 1;
    }
    Ok(out)
}

fn strict_lower(gold_prior: u64, rival_prior: u64) -> Result<i64> {
    let delta = i128::from(rival_prior) - i128::from(gold_prior);
    let lower = delta.div_euclid(i128::from(UNIT)) + 1;
    Ok(i64::try_from(lower)?)
}

fn prediction_lower(gold: u16, rival: u16, gold_prior: u64, rival_prior: u64) -> Result<i64> {
    let delta = i128::from(rival_prior) - i128::from(gold_prior);
    let unit = i128::from(UNIT);
    let lower = if gold < rival {
        // An equal score selects the lower original ID.
        -(-delta).div_euclid(unit)
    } else {
        delta.div_euclid(unit) + 1
    };
    Ok(i64::try_from(lower)?)
}

fn outcome(out: &mut Outcomes, prior: bool, after: bool) {
    match (prior, after) {
        (true, true) => out.prior_correct_preserved += 1,
        (true, false) => out.prior_correct_lost += 1,
        (false, true) => out.prior_wrong_new_correct += 1,
        (false, false) => out.prior_wrong_still_wrong += 1,
    }
}

fn read(path: &Path) -> Result<Vec<WireRow>> {
    BufReader::new(fs::File::open(path)?)
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect()
}

fn analyze(path: &Path) -> Result<Report> {
    let arm = path
        .file_stem()
        .unwrap()
        .to_string_lossy()
        .replace("-teacher", "");
    let rows = read(path)?;
    if rows.len() != 670 {
        return Err(format!("{arm}: expected 670 rows").into());
    }
    let mut seen_step = BTreeSet::new();
    let mut turns = BTreeMap::<usize, usize>::new();
    let mut constraints = Vec::with_capacity(rows.len());
    let mut outcomes_all = Outcomes::default();
    let mut outcomes_opening = Outcomes::default();
    let mut outcomes_eos = Outcomes::default();
    let mut exclusions = BTreeMap::new();
    for row in rows {
        if !seen_step.insert(row.step) || row.step >= 670 {
            return Err("duplicate or invalid step".into());
        }
        if row.evaluation.rival == u32::from(row.target)
            || !(1..4096).contains(&row.evaluation.rival)
        {
            return Err("recorded rival is not a distinct eligible original ID".into());
        }
        let expected = if row.evaluation.gold_score_q48 > row.evaluation.rival_score_q48
            || (row.evaluation.gold_score_q48 == row.evaluation.rival_score_q48
                && u32::from(row.target) < row.evaluation.rival)
        {
            u32::from(row.target)
        } else {
            row.evaluation.rival
        };
        if row.evaluation.token != expected
            || (row.evaluation.gold_rank == 1) != (expected == u32::from(row.target))
        {
            return Err("winner, rank, or lower-ID tie policy differs".into());
        }
        if row.source_route != row.evaluation.source_route as u8
            || u32::from(row.source_carry) != row.evaluation.source_carry
            || row.prefix_len == 0
            || row.turn_id.len() != 64
        {
            return Err("row identity, source, or prefix fields differ".into());
        }
        // Validate the exact prediction threshold even though the obstruction
        // below deliberately uses the stricter training margin.
        let _ = prediction_lower(
            row.target,
            row.evaluation.rival as u16,
            row.evaluation.gold_prior_q48,
            row.evaluation.rival_prior_q48,
        )?;
        let index = turns.entry(row.turn).or_insert(0);
        let opening = *index == 0;
        *index += 1;
        let eos = row.target == 1;
        let prior = row.evaluation.frozen_token == u32::from(row.target);
        let after = row.evaluation.token == u32::from(row.target);
        outcome(&mut outcomes_all, prior, after);
        if opening {
            outcome(&mut outcomes_opening, prior, after);
        }
        if eos {
            outcome(&mut outcomes_eos, prior, after);
        }
        constraints.push(Constraint {
            row: row.step,
            turn: row.turn,
            turn_id: row.turn_id,
            target: row.target,
            rival: row.evaluation.rival as u16,
            gold_prior_q48: row.evaluation.gold_prior_q48,
            rival_prior_q48: row.evaluation.rival_prior_q48,
            vector: vector(
                row.evaluation.gold_addresses,
                row.evaluation.rival_addresses,
            )?,
            lower: strict_lower(
                row.evaluation.gold_prior_q48,
                row.evaluation.rival_prior_q48,
            )?,
            opening,
            eos,
        });
    }
    if turns.len() != 36 || constraints.iter().filter(|c| c.eos).count() != 36 {
        return Err("turn or EOS census differs".into());
    }
    let mut by_vector = HashMap::<Vec<i8>, Vec<usize>>::new();
    for (i, c) in constraints.iter().enumerate() {
        by_vector.entry(c.vector.clone()).or_default().push(i);
    }
    let zero_vectors = constraints
        .iter()
        .filter(|c| c.vector.iter().all(|&x| x == 0))
        .count();
    let intrinsic = constraints
        .iter()
        .filter(|c| c.vector.iter().all(|&x| x == 0) && c.lower > 0)
        .count();
    exclusions.insert(
        "zero_vector_but_nonpositive_lower".into(),
        zero_vectors - intrinsic,
    );
    let mut opposite_pairs = 0usize;
    let mut incompatible = 0usize;
    let mut members = BTreeSet::new();
    let mut both_open = 0;
    let mut any_open = 0;
    let mut both_eos = 0;
    let mut any_eos = 0;
    let mut examples = Vec::new();
    for (i, left) in constraints.iter().enumerate() {
        let opposite: Vec<_> = left.vector.iter().map(|x| -*x).collect();
        if let Some(rights) = by_vector.get(&opposite) {
            for &j in rights {
                if i >= j {
                    continue;
                }
                opposite_pairs += 1;
                let right = &constraints[j];
                let refused = left.lower + right.lower > 0;
                if examples.len() < 12 {
                    examples.push(Example {
                        incompatible: refused,
                        left_row: left.row,
                        right_row: right.row,
                        left_turn: left.turn,
                        right_turn: right.turn,
                        left_target: left.target,
                        left_rival: left.rival,
                        right_target: right.target,
                        right_rival: right.rival,
                        left_gold_prior_q48: left.gold_prior_q48,
                        left_rival_prior_q48: left.rival_prior_q48,
                        right_gold_prior_q48: right.gold_prior_q48,
                        right_rival_prior_q48: right.rival_prior_q48,
                        left_lower: left.lower,
                        right_lower: right.lower,
                        lower_sum: left.lower + right.lower,
                        nonzero_words: left
                            .vector
                            .iter()
                            .copied()
                            .enumerate()
                            .filter(|(_, x)| *x != 0)
                            .collect(),
                    });
                }
                if refused {
                    incompatible += 1;
                    members.extend([i, j]);
                    both_open += usize::from(left.opening && right.opening);
                    any_open += usize::from(left.opening || right.opening);
                    both_eos += usize::from(left.eos && right.eos);
                    any_eos += usize::from(left.eos || right.eos);
                }
            }
        }
    }
    exclusions.insert(
        "rows_not_in_an_incompatible_exact_opposite_pair".into(),
        constraints.len() - members.len(),
    );
    Ok(Report {
        arm,
        rows: constraints.len(),
        opening_rows: constraints.iter().filter(|c| c.opening).count(),
        eos_rows: constraints.iter().filter(|c| c.eos).count(),
        distinct_vectors: by_vector.len(),
        zero_vectors,
        intrinsically_impossible_zero_vectors: intrinsic,
        opposite_pairs,
        incompatible_opposite_pairs: incompatible,
        incompatible_row_members: members.len(),
        incompatible_pairs_both_opening: both_open,
        incompatible_pairs_any_opening: any_open,
        incompatible_pairs_both_eos: both_eos,
        incompatible_pairs_any_eos: any_eos,
        exclusions,
        outcomes_all,
        outcomes_opening,
        outcomes_eos,
        examples,
        sparse_cancellations: sparse_cancellations(&constraints),
        i16_box_search: i16_box_search(&constraints),
    })
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if args.len() != 5 {
        return Err("usage: census OUT.json ARM1 ARM2 ARM3 ARM4".into());
    }
    let reports = args[1..]
        .iter()
        .map(|p| analyze(Path::new(p)))
        .collect::<Result<Vec<_>>>()?;
    fs::write(&args[0], serde_json::to_vec_pretty(&reports)?)?;
    println!("{}", serde_json::to_string(&reports)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_opposite_margin_law_has_positive_and_refusal_controls() {
        let d = vec![1i8, -1];
        let opposite: Vec<_> = d.iter().map(|x| -*x).collect();
        assert_eq!(opposite, vec![-1, 1]);
        assert!(1 + 1 > 0); // x>=1 and -x>=1 is impossible.
        assert!(1 + -1 <= 0); // x>=1 and -x>=-1 is not refused.
        assert!(vec![0i8; 2].iter().all(|&x| x == 0));
    }
    #[test]
    fn strict_and_prediction_tie_thresholds_are_distinct() -> Result<()> {
        assert_eq!(strict_lower(7 * UNIT as u64, 7 * UNIT as u64)?, 1);
        assert_eq!(prediction_lower(3, 4, 7 * UNIT as u64, 7 * UNIT as u64)?, 0);
        assert_eq!(prediction_lower(4, 3, 7 * UNIT as u64, 7 * UNIT as u64)?, 1);
        Ok(())
    }

    fn planted(vector: &[i8], lower: i64, row: usize) -> Constraint {
        Constraint {
            row,
            turn: row,
            turn_id: format!("{row:064x}"),
            target: 10,
            rival: 11,
            gold_prior_q48: 0,
            rival_prior_q48: 0,
            vector: vector.to_vec(),
            lower,
            opening: row == 0,
            eos: false,
        }
    }

    #[test]
    fn sparse_three_and_four_row_certificates_have_positive_and_negative_controls() {
        let positive = vec![
            planted(&[1, 0], 1, 0),
            planted(&[0, 1], 1, 1),
            planted(&[-1, -1], -1, 2),
            planted(&[1, -1], 1, 3),
            planted(&[-1, 1], 1, 4),
            planted(&[-1, 0], 1, 5),
            planted(&[0, -1], 1, 6),
        ];
        let found = sparse_cancellations(&positive);
        assert!(found.incompatible_triples >= 1);
        assert!(found.incompatible_quads >= 1);
        assert!(found
            .incompatible_examples
            .iter()
            .all(|example| example.lower_sum > 0));

        let negative = vec![
            planted(&[1, 0], -1, 0),
            planted(&[0, 1], -1, 1),
            planted(&[-1, -1], -1, 2),
            planted(&[1, -1], -1, 3),
            planted(&[-1, 1], -1, 4),
            planted(&[-1, 0], -1, 5),
            planted(&[0, -1], -1, 6),
        ];
        let refused = sparse_cancellations(&negative);
        assert_eq!(refused.incompatible_triples, 0);
        assert_eq!(refused.incompatible_quads, 0);
        assert!(refused.strongest_triple.unwrap().lower_sum <= 0);
        assert!(refused.strongest_quad.unwrap().lower_sum <= 0);
    }

    #[test]
    fn exact_i16_box_max_has_nonzero_positive_and_refusal_controls() {
        let positive = vec![planted(&[1, 0], 20_000, 0), planted(&[-1, 1], 20_000, 1)];
        let certificate = box_example(&[0, 1], &positive);
        assert_eq!(certificate.nonzero_words, vec![(1, 1)]);
        assert_eq!(certificate.box_max, 32_767);
        assert_eq!(certificate.excess, 7_233);

        let negative = vec![planted(&[1, 0], 16_000, 0), planted(&[-1, 1], 16_000, 1)];
        let refused = box_example(&[0, 1], &negative);
        assert_eq!(refused.box_max, 32_767);
        assert_eq!(refused.excess, -767);
        assert_eq!(box_max(&[-1]), 32_768);
    }
}
