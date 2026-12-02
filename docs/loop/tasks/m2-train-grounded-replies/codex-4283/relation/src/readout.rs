use crate::{
    packet::{self, word, write_word, Label, Point, Row, Span},
    require, write_json, Result, DIMENSIONS,
};
use serde::Serialize;
use serde_json::{json, Value};
use std::{
    cmp::Ordering,
    collections::BTreeMap,
    fs::{self, File},
    io::{BufRead, BufReader, BufWriter, Read, Write},
    path::Path,
};

#[derive(Serialize)]
struct Minimum {
    ordinal: usize,
    addresses: [Span; 3],
    cost: u32,
    count: usize,
}

#[derive(Serialize)]
struct Outcome {
    gold_cost: u32,
    exchange_cost: u32,
    gold_terms: [u32; 3],
    exchange_terms: [u32; 3],
    exchange_minus_gold: i32,
    binary: &'static str,
    gold_rank: usize,
    gold_ties: usize,
    unrestricted_winner: Minimum,
    third: Option<Minimum>,
    third_same_heading: Option<Minimum>,
    third_changed_heading: Option<Minimum>,
    third_strictly_below_both: bool,
    third_tied_at_binary_minimum: bool,
}

impl Outcome {
    fn binary_win(&self) -> bool {
        self.binary == "win"
    }
    fn strict_gold(&self) -> bool {
        self.gold_rank == 1 && self.gold_ties == 1
    }
}

fn minimum(row: &Row, costs: &[u32], mut include: impl FnMut(usize) -> bool) -> Option<Minimum> {
    let (ordinal, &cost) = costs
        .iter()
        .enumerate()
        .filter(|(i, _)| include(*i))
        .min_by_key(|(_, cost)| *cost)?;
    let count = costs
        .iter()
        .enumerate()
        .filter(|&(i, &score)| include(i) && score == cost)
        .count();
    Some(Minimum {
        ordinal,
        addresses: row.addresses(ordinal),
        cost,
        count,
    })
}

fn score(row: &Row, label: &Label, input: &mut impl Read) -> Result<Outcome> {
    require(
        word(input)? as usize == row.points.len(),
        "physical point count differs from proposal",
    )?;
    let mut terms = Vec::with_capacity(row.points.len());
    for _ in &row.points {
        terms.push([word(input)?, word(input)?, word(input)?]);
    }
    require(
        word(input)? as usize == row.tuples.len(),
        "physical tuple count differs from proposal",
    )?;
    let mut costs = Vec::with_capacity(row.tuples.len());
    let components = |i: usize| {
        let [a, e, r] = row.tuples[i].map(|i| i as usize);
        [terms[a][0], terms[e][1], terms[r][2]]
    };
    for i in 0..row.tuples.len() {
        let raw = word(input)?;
        require(
            components(i).iter().all(|&v| v <= (48 * DIMENSIONS) as u32)
                && components(i).iter().sum::<u32>() == raw,
            "inconsistent physical bank and tuple costs",
        )?;
        costs.push(raw);
    }
    let gold_cost = costs[label.gold];
    let exchange_cost = costs[label.exchange];
    let binary = match gold_cost.cmp(&exchange_cost) {
        Ordering::Less => "win",
        Ordering::Equal => "tie",
        Ordering::Greater => "loss",
    };
    let binary_minimum = gold_cost.min(exchange_cost);
    let is_third = |i: usize| i != label.gold && i != label.exchange;
    let is_same_heading = |i: usize| row.tuples[i][2] == row.tuples[label.gold][2];
    let third = minimum(row, &costs, is_third);
    Ok(Outcome {
        gold_cost,
        exchange_cost,
        binary,
        gold_terms: components(label.gold),
        exchange_terms: components(label.exchange),
        exchange_minus_gold: exchange_cost as i32 - gold_cost as i32,
        gold_rank: 1 + costs.iter().filter(|&&score| score < gold_cost).count(),
        gold_ties: costs.iter().filter(|&&score| score == gold_cost).count(),
        unrestricted_winner: minimum(row, &costs, |_| true).ok_or("empty proposer")?,
        third_same_heading: minimum(row, &costs, |i| is_third(i) && is_same_heading(i)),
        third_changed_heading: minimum(row, &costs, |i| is_third(i) && !is_same_heading(i)),
        third_strictly_below_both: third.as_ref().is_some_and(|m| m.cost < binary_minimum),
        third_tied_at_binary_minimum: third.as_ref().is_some_and(|m| m.cost == binary_minimum),
        third,
    })
}

#[derive(Serialize)]
struct Detail {
    #[serde(flatten)]
    label: Label,
    proposal_count: usize,
    exchange_point_alias: bool,
    gold_ordered_third_aliases: usize,
    baseline: Outcome,
    candidate: Outcome,
}

#[derive(Serialize)]
struct Pair<'a> {
    id: &'a str,
    family: &'a str,
    endpoints: [&'a str; 2],
    identical_canonical_geometry_reversed_gold: bool,
    structurally_possible_both: bool,
    baseline_both_binary: bool,
    candidate_both_binary: bool,
    baseline_both_unrestricted: bool,
    candidate_both_unrestricted: bool,
}

fn canonical(row: &Row, label: &Label) -> ([Point; 3], bool) {
    let [a, e, _] = label.authored_bytes;
    let a_first = a < e;
    let ordinal = if a_first { label.gold } else { label.exchange };
    (row.geometry(ordinal), a_first)
}

fn view(rows: &[&Detail], pairs: &[&Pair<'_>]) -> Value {
    let arm = |field: fn(&Detail) -> &Outcome| {
        let m: Vec<_> = rows.iter().map(|detail| (detail, field(detail))).collect();
        let count = |condition: fn(&Detail, &Outcome) -> bool| {
            m.iter().filter(|(d, x)| condition(d, x)).count()
        };
        let mut gaps: Vec<_> = m.iter().map(|(_, x)| x.exchange_minus_gold).collect();
        gaps.sort_unstable();
        json!({
            "binary_strict_gold": count(|_, x| x.binary_win()),
            "binary_equal_exact_point_alias": count(|d, x| d.exchange_point_alias && x.binary == "tie"),
            "binary_equal_distinct_geometry": count(|d, x| !d.exchange_point_alias && x.binary == "tie"),
            "binary_loss": count(|_, x| x.binary == "loss"),
            "unrestricted_strict_gold": count(|_, x| x.strict_gold()),
            "third_strictly_below_both": count(|_, x| x.third_strictly_below_both),
            "same_heading_third_strictly_below_both": count(|_, x|
                x.third_same_heading.as_ref().is_some_and(|m| m.cost < x.gold_cost.min(x.exchange_cost))),
            "changed_heading_third_strictly_below_both": count(|_, x|
                x.third_changed_heading.as_ref().is_some_and(|m| m.cost < x.gold_cost.min(x.exchange_cost))),
            "third_minimum_tied_at_binary_minimum": count(|_, x| x.third_tied_at_binary_minimum),
            "binary_win_and_third_strictly_below_both": count(|_, x| x.binary_win() && x.third_strictly_below_both),
            "binary_win_and_same_heading_third_strictly_below_both": count(|_, x| x.binary_win()
                && x.third_same_heading.as_ref().is_some_and(|m| m.cost < x.gold_cost)),
            "binary_win_and_changed_heading_third_strictly_below_both": count(|_, x| x.binary_win()
                && x.third_changed_heading.as_ref().is_some_and(|m| m.cost < x.gold_cost)),
            "binary_win_and_third_minimum_tied": count(|_, x| x.binary_win() && x.third_tied_at_binary_minimum),
            "binary_win_minus_unrestricted_strict_gold": count(|_, x| x.binary_win() && !x.strict_gold()),
            "exchange_minus_gold": {
                "min": gaps.first(), "lower_median": gaps.get(gaps.len().saturating_sub(1) / 2),
                "upper_median": gaps.get(gaps.len() / 2), "max": gaps.last(),
            }
        })
    };
    let mut transitions = BTreeMap::new();
    for detail in rows {
        let key = format!("{} to {}", detail.baseline.binary, detail.candidate.binary);
        *transitions.entry(key).or_insert(0usize) += 1;
    }
    let pair_count = |f: fn(&Pair<'_>) -> bool| pairs.iter().filter(|p| f(p)).count();
    json!({
        "endpoints":rows.len(), "paired":pairs.len(),
        "oracle_supplied_contender_locations":rows.len(),
        "exact_exchange_alias_endpoints":rows.iter().filter(|d| d.exchange_point_alias).count(),
        "gold_ordered_third_alias_endpoints":rows.iter().filter(|d| d.gold_ordered_third_aliases != 0).count(),
        "strict_binary_geometry_only_endpoint_upper_bound":rows.iter().filter(|d| !d.exchange_point_alias).count(),
        "canonical_evidence_conflict_pairs":pair_count(|p| p.identical_canonical_geometry_reversed_gold),
        "strict_binary_geometry_only_both_upper_bound":pair_count(|p| p.structurally_possible_both),
        "baseline":arm(|d| &d.baseline), "candidate":arm(|d| &d.candidate),
        "baseline_both_binary":pair_count(|p| p.baseline_both_binary),
        "candidate_both_binary":pair_count(|p| p.candidate_both_binary),
        "baseline_both_unrestricted":pair_count(|p| p.baseline_both_unrestricted),
        "candidate_both_unrestricted":pair_count(|p| p.candidate_both_unrestricted),
        "baseline_both_binary_minus_both_unrestricted":pair_count(|p| p.baseline_both_binary && !p.baseline_both_unrestricted),
        "candidate_both_binary_minus_both_unrestricted":pair_count(|p| p.candidate_both_binary && !p.candidate_both_unrestricted),
        "binary_transitions":transitions
    })
}

pub fn report(prepared: &Path, baseline: &str, candidate: &str, out: &Path) -> Result<()> {
    let records = packet::load(prepared)?;
    let mut baseline = BufReader::new(File::open(baseline)?);
    let mut candidate = BufReader::new(File::open(candidate)?);
    for input in [&mut baseline, &mut candidate] {
        require(
            word(input)? == 1 && word(input)? as usize == records.len(),
            "physical row count or ABI mismatch",
        )?;
    }
    let mut details = Vec::with_capacity(records.len());
    let mut pair_rows = BTreeMap::<&str, Vec<usize>>::new();
    for (i, (row, label)) in records.iter().enumerate() {
        let [a, e, r] = row.geometry(label.gold);
        let exchange_point_alias = a == e;
        let gold_ordered_third_aliases = (0..row.tuples.len())
            .filter(|&t| t != label.gold && t != label.exchange && row.geometry(t) == [a, e, r])
            .count();
        let b = score(row, label, &mut baseline)?;
        let c = score(row, label, &mut candidate)?;
        require(
            !exchange_point_alias || (b.binary == "tie" && c.binary == "tie"),
            "equal physical points returned unequal exchange costs",
        )?;
        pair_rows.entry(&label.pair).or_default().push(i);
        details.push(Detail {
            label: label.clone(),
            proposal_count: row.tuples.len(),
            exchange_point_alias,
            gold_ordered_third_aliases,
            baseline: b,
            candidate: c,
        });
    }
    packet::finish(&mut baseline)?;
    packet::finish(&mut candidate)?;
    let mut pairs = Vec::with_capacity(pair_rows.len());
    for (id, indices) in pair_rows {
        let [i, j] = indices.as_slice() else {
            return Err(format!("incomplete opposed pair {id}").into());
        };
        let (a, b) = (&details[*i], &details[*j]);
        require(
            a.label.take != b.label.take && a.label.family == b.label.family,
            "same polarity or changed family in paired labels",
        )?;
        let (geometry_a, first_a) = canonical(&records[*i].0, &a.label);
        let (geometry_b, first_b) = canonical(&records[*j].0, &b.label);
        let conflict = geometry_a == geometry_b && first_a != first_b;
        let structurally_possible_both =
            !conflict && !a.exchange_point_alias && !b.exchange_point_alias;
        let baseline_both_binary = a.baseline.binary_win() && b.baseline.binary_win();
        let candidate_both_binary = a.candidate.binary_win() && b.candidate.binary_win();
        require(
            structurally_possible_both || !(baseline_both_binary || candidate_both_binary),
            "physical strict gains exceed the exact geometry-only bound",
        )?;
        pairs.push(Pair {
            id,
            family: &a.label.family,
            endpoints: [&a.label.id, &b.label.id],
            identical_canonical_geometry_reversed_gold: conflict,
            structurally_possible_both,
            baseline_both_binary,
            candidate_both_binary,
            baseline_both_unrestricted: a.baseline.strict_gold() && b.baseline.strict_gold(),
            candidate_both_unrestricted: a.candidate.strict_gold() && b.candidate.strict_gold(),
        });
    }
    let mut families = BTreeMap::<&str, Vec<&Detail>>::new();
    for detail in &details {
        families
            .entry(&detail.label.family)
            .or_default()
            .push(detail);
    }
    let by_family: BTreeMap<_, _> = families
        .iter()
        .map(|(family, endpoints)| {
            let family_pairs = pairs
                .iter()
                .filter(|p| p.family == *family)
                .collect::<Vec<_>>();
            (*family, view(endpoints, &family_pairs))
        })
        .collect();
    let reference_rows = details.iter().collect::<Vec<_>>();
    let summary = json!({
        "all": view(&reference_rows, &pairs.iter().collect::<Vec<_>>()),
        "by_family": by_family,
    });
    fs::create_dir(out)?;
    let mut endpoints = BufWriter::new(File::create_new(out.join("endpoints.jsonl"))?);
    for detail in &details {
        serde_json::to_writer(&mut endpoints, detail)?;
        endpoints.write_all(b"\n")?;
    }
    endpoints.flush()?;
    write_json(out.join("pairs.json"), &pairs)?;
    write_json(out.join("summary.json"), &summary)
}

pub fn write_fixture(out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let scalar = |value: i16| {
        let mut point = [0; DIMENSIONS];
        point[0] = value;
        point
    };
    let mut model = BufWriter::new(File::create_new(out.join("model.words"))?);
    write_word(&mut model, 1)?;
    for _ in 0..9 {
        for center in [0, 8, 2, 0, 0, 0, 0] {
            write_word(&mut model, 1)?;
            write_word(&mut model, 0)?;
            for coordinate in scalar(center) {
                model.write_all(&coordinate.to_le_bytes())?;
            }
        }
    }
    model.flush()?;
    let addresses: Vec<_> = (0..5)
        .map(|i| Span {
            start: i * 2,
            end: i * 2 + 1,
        })
        .collect();
    let trials = [
        // Exact G wins 4 vs 12, but a third same-heading score of 0 beats both.
        ([2, 6, 2, 0, 8], [0, 1, 2], [3, 4, 2]),
        // Reversed gold, identical canonical features. All other proposals lose.
        ([2, 6, 2, 9, 10], [1, 0, 2], [3, 4, 2]),
        // Distinct addresses with identical governing points, plus a lower changed-heading third.
        ([3, 3, 6, 7, 2], [0, 1, 2], [0, 3, 4]),
        // Distinct geometry and equal observed totals: G/X=16, third=16.
        ([9, 15, 2, 0, 24], [1, 0, 2], [3, 4, 2]),
    ];
    let mut rows = Vec::new();
    for (i, (points, gold, third)) in trials.into_iter().enumerate() {
        let swapped = [gold[1], gold[0], gold[2]];
        let addr = gold.map(|p| addresses[p as usize]);
        rows.push((
            Row {
                addresses: addresses.clone(),
                points: points.into_iter().map(scalar).collect(),
                tuples: vec![gold, swapped, third],
            },
            Label {
                id: format!("finite/{i}"),
                pair: format!("finite/{}", i / 2),
                family: "finite".into(),
                take: i % 2 == 0,
                gold: 0,
                exchange: 1,
                authored_bytes: addr,
                exact_tokens: addr,
            },
        ));
    }
    packet::save(&out.join("prepared"), &rows)
}

pub fn check_fixture(out: &Path) -> Result<()> {
    let summary: Value = crate::read_json(out.join("report/summary.json"))?;
    let view = &summary["all"];
    let baseline = &view["baseline"];
    require(
        view["endpoints"] == 4
            && view["paired"] == 2
            && view["baseline"] == view["candidate"]
            && view["exact_exchange_alias_endpoints"] == 1
            && view["canonical_evidence_conflict_pairs"] == 1
            && view["strict_binary_geometry_only_both_upper_bound"] == 0
            && baseline["binary_strict_gold"] == 1
            && baseline["binary_loss"] == 1
            && baseline["binary_equal_exact_point_alias"] == 1
            && baseline["binary_equal_distinct_geometry"] == 1
            && baseline["third_strictly_below_both"] == 2
            && baseline["binary_win_and_third_strictly_below_both"] == 1
            && baseline["binary_win_and_same_heading_third_strictly_below_both"] == 1
            && baseline["changed_heading_third_strictly_below_both"] == 1
            && baseline["third_minimum_tied_at_binary_minimum"] == 1
            && baseline["unrestricted_strict_gold"] == 0,
        "diagnostic finite outcomes differ from hand-computed expectations",
    )?;
    let details = BufReader::new(File::open(out.join("report/endpoints.jsonl"))?).lines();
    let expected = [(4, 12, 0), (12, 4, 11), (12, 12, 4), (16, 16, 16)];
    let observed = details
        .map(|line| -> Result<Value> { Ok(serde_json::from_str(&line?)?) })
        .collect::<Result<Vec<_>>>()?;
    require(
        observed.len() == expected.len(),
        "bad number of finite rows",
    )?;
    for (row, (gold, exchange, third)) in observed.iter().zip(expected) {
        let row = &row["baseline"];
        require(
            row["gold_cost"] == gold
                && row["exchange_cost"] == exchange
                && row["third"]["cost"] == third,
            "incorrect finite raw integer cost",
        )?;
    }
    Ok(())
}
