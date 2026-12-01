#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::{env, fs};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Words = [i16; 32];
type Span = [usize; 2];
type Counts = [usize; 3];

const GRADE_SHA256: &str = "4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8";
const ROLE_NAMES: [&str; 3] = ["requested", "excluded", "incidental"];

#[derive(Clone, Copy, Debug, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    Requested,
    Excluded,
    Incidental,
    Ambiguous,
}

impl Role {
    fn swap(self) -> Self {
        match self {
            Self::Requested => Self::Excluded,
            Self::Excluded => Self::Requested,
            _ => self,
        }
    }
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Category {
    Factorial,
    Ambiguous,
    Conflict,
    Corrective,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
#[serde(rename_all = "snake_case")]
enum Assertion {
    Direct,
    Denied,
    UnendorsedQuote,
    Missing,
    Corrected,
}

#[derive(Clone, Copy, Deserialize, Eq, Ord, PartialEq, PartialOrd, Serialize)]
struct Variant {
    name_order: usize,
    value_order: usize,
    fact_order: usize,
    mention_order: usize,
}

#[derive(Deserialize)]
struct Fact {
    entity: String,
    value: String,
    assertion: Assertion,
}

#[derive(Deserialize)]
struct Mention {
    entity: String,
    role: Role,
    tokens: Span,
}

#[derive(Deserialize)]
struct Grade {
    group: String,
    family: String,
    category: Category,
    variant: Variant,
    focal_entity: String,
    rival_entity: String,
    prefix: Vec<u32>,
    mentions: [Mention; 2],
    facts: Vec<Fact>,
}

#[derive(Clone, Deserialize)]
struct Candidate {
    span: Span,
    positional: Words,
    identity: Words,
}

#[derive(Clone, Deserialize)]
struct Projected {
    index: usize,
    prefix: Vec<u32>,
    content: Span,
    candidates: Vec<Candidate>,
}

struct Endpoint<'a> {
    mention: &'a Mention,
    candidate: &'a Candidate,
}

struct Row<'a> {
    index: usize,
    grade: &'a Grade,
    focal: Endpoint<'a>,
    rival: Endpoint<'a>,
    fact_signature: Vec<(&'a str, &'a str, Assertion)>,
}

#[derive(Clone, Copy)]
enum Arm {
    Positional,
    Identity,
    Gold,
    Constant,
}

#[derive(Clone, Copy)]
struct Site {
    index: usize,
    span: Span,
    role: Role,
    words: Words,
}

impl Site {
    fn describe(self, rows: &[Row<'_>]) -> Value {
        let row = &rows[self.index];
        json!({
            "row_index": self.index, "span": self.span, "role": self.role,
            "group": row.grade.group, "variant": row.grade.variant, "category": row.grade.category,
            "facts": row.fact_signature,
            "entity": if self.span == row.focal.mention.tokens {
                &row.focal.mention.entity
            } else {
                &row.rival.mention.entity
            }
        })
    }
}

fn check(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.into());
    }
    Ok(())
}

fn join<'a>(grades: &'a [Grade], projected: &'a [Projected]) -> Result<Vec<Row<'a>>> {
    check(
        grades.len() == projected.len(),
        "projection row count mismatch",
    )?;
    let mut seen_prefixes = BTreeSet::new();
    grades
        .iter()
        .zip(projected)
        .enumerate()
        .map(|(index, (grade, row))| {
            check(row.index == index, "projection row index mismatch")?;
            check(row.prefix == grade.prefix, "projection prefix mismatch")?;
            check(seen_prefixes.insert(&row.prefix), "duplicate native prefix")?;
            let [start, end] = row.content;
            check(
                start < end && end <= row.prefix.len(),
                "invalid content range",
            )?;
            let mut candidates = BTreeMap::new();
            for candidate in &row.candidates {
                let [lo, hi] = candidate.span;
                check(
                    start <= lo && lo < hi && hi <= end,
                    "candidate outside content",
                )?;
                check(
                    candidates.insert(candidate.span, candidate).is_none(),
                    "duplicate candidate span",
                )?;
            }
            let endpoint = |entity: &str| -> Result<Endpoint<'a>> {
                let mention = grade
                    .mentions
                    .iter()
                    .find(|mention| mention.entity == entity)
                    .ok_or("graded entity has no mention")?;
                let candidate = candidates.get(&mention.tokens).ok_or_else(|| {
                    format!(
                        "graded endpoint missing at row {index}, span {:?}",
                        mention.tokens
                    )
                })?;
                Ok(Endpoint { mention, candidate })
            };
            let focal = endpoint(&grade.focal_entity)?;
            let rival = endpoint(&grade.rival_entity)?;
            check(
                focal.mention.tokens != rival.mention.tokens,
                "duplicate graded endpoint",
            )?;
            let role_pair = (focal.mention.role, rival.mention.role);
            let valid_roles = match grade.category {
                Category::Ambiguous => role_pair == (Role::Ambiguous, Role::Ambiguous),
                Category::Factorial => {
                    role_pair.0 != Role::Ambiguous && role_pair.1 == Role::Excluded
                }
                Category::Conflict | Category::Corrective => {
                    role_pair == (Role::Requested, Role::Excluded)
                }
            };
            check(valid_roles, "category and gold roles disagree")?;
            let variant = grade.variant;
            check(
                [
                    variant.name_order,
                    variant.value_order,
                    variant.fact_order,
                    variant.mention_order,
                ]
                .into_iter()
                .all(|bit| bit == 0 || bit == 1),
                "variant is not binary",
            )?;
            check(
                usize::from(focal.mention.tokens[0] > rival.mention.tokens[0])
                    == variant.mention_order,
                "mention order does not match original endpoints",
            )?;
            let fact_signature = grade
                .facts
                .iter()
                .map(|fact| (fact.entity.as_str(), fact.value.as_str(), fact.assertion))
                .collect();
            Ok(Row {
                index,
                grade,
                focal,
                rival,
                fact_signature,
            })
        })
        .collect()
}

fn sites(row: &Row<'_>, arm: Arm, swapped: bool) -> [Site; 2] {
    [&row.focal, &row.rival].map(|endpoint| {
        let role = endpoint.mention.role;
        let words = match arm {
            Arm::Positional => endpoint.candidate.positional,
            Arm::Identity => endpoint.candidate.identity,
            Arm::Gold => {
                let mut gold = [0; 32];
                gold[role as usize] = 1;
                gold
            }
            Arm::Constant => [0; 32],
        };
        Site {
            index: row.index,
            span: endpoint.mention.tokens,
            role: if swapped { role.swap() } else { role },
            words,
        }
    })
}

#[derive(Default)]
struct Bucket {
    count: Counts,
    example: [Option<Site>; 3],
    ambiguous: usize,
}

impl Bucket {
    fn winners(&self) -> Vec<usize> {
        let highest = self.count.into_iter().max().unwrap_or_default();
        (0..3)
            .filter(|&role| highest > 0 && self.count[role] == highest)
            .collect()
    }
}

fn lattice(rows: &[Row<'_>], arm: Arm, swapped: bool) -> (Value, BTreeMap<Words, Bucket>) {
    let mut buckets = BTreeMap::<Words, Bucket>::new();
    for row in rows {
        for site in sites(row, arm, swapped) {
            let bucket = buckets.entry(site.words).or_default();
            if site.role == Role::Ambiguous {
                bucket.ambiguous += 1;
            } else {
                let role = site.role as usize;
                bucket.count[role] += 1;
                bucket.example[role].get_or_insert(site);
            }
        }
    }

    let mut total = [0; 3];
    let mut forced = [0; 3];
    let mut tie_dependent = [0; 3];
    let mut mixed_sites = 0;
    let mut mixed_keys = 0;
    let mut tied_keys = 0;
    let mut correct = 0;
    let mut sites_in_mixed_keys = [0; 3];
    let mut unambiguous_keys = 0;
    let mut ambiguous_sites = 0;
    let mut ambiguous_sharing_three_role_words = 0;
    let mut ambiguous_only_keys = 0;
    let mut witness = None;
    for (words, bucket) in &buckets {
        ambiguous_sites += bucket.ambiguous;
        let winners = bucket.winners();
        if winners.is_empty() {
            ambiguous_only_keys += 1;
            continue;
        }
        unambiguous_keys += 1;
        ambiguous_sharing_three_role_words += bucket.ambiguous;
        correct += bucket.count[winners[0]];
        if winners.len() > 1 {
            tied_keys += 1;
        }
        let mixed = bucket.count.into_iter().filter(|&count| count > 0).count() > 1;
        if mixed {
            mixed_keys += 1;
            mixed_sites += bucket.count.into_iter().sum::<usize>();
            let examples: Vec<_> = bucket
                .example
                .into_iter()
                .flatten()
                .map(|site| site.describe(rows))
                .collect();
            witness.get_or_insert_with(
                || json!({"words": words, "examples": examples, "counts": bucket.count}),
            );
        }
        for role in 0..3 {
            total[role] += bucket.count[role];
            if mixed {
                sites_in_mixed_keys[role] += bucket.count[role];
            }
            if !winners.contains(&role) {
                forced[role] += bucket.count[role];
            } else if winners.len() > 1 {
                tie_dependent[role] += bucket.count[role];
            }
        }
    }
    let by_role: BTreeMap<_, _> = ROLE_NAMES
        .into_iter()
        .enumerate()
        .map(|(i, name)| {
            (
                name,
                json!({
                    "sites": total[i], "in_mixed_keys": sites_in_mixed_keys[i],
                    "forced_misses_at_mention_optimum": forced[i],
                    "tie_dependent_misses_at_mention_optimum": tie_dependent[i],
                    "min_misses_at_mention_optimum": forced[i],
                    "max_misses_at_mention_optimum": forced[i] + tie_dependent[i]
                }),
            )
        })
        .collect();
    let denominator = total.into_iter().sum::<usize>();
    let stats = json!({
        "three_role_mentions": denominator, "keys_with_three_role_gold": unambiguous_keys,
        "mixed_keys": mixed_keys, "three_role_mentions_in_mixed_keys": mixed_sites,
        "tied_modal_keys": tied_keys, "max_exact_mentions": correct,
        "minimum_misses": denominator - correct,
        "by_role": by_role, "collision_witness": witness,
        "ambiguous": {
            "mentions": ambiguous_sites, "keys": buckets.values().filter(|b| b.ambiguous > 0).count(),
            "ambiguous_only_keys": ambiguous_only_keys,
            "mentions_sharing_a_three_role_key": ambiguous_sharing_three_role_words
        }
    });
    (stats, buckets)
}

type SwapKey<'a> = (&'a str, Variant, Vec<(&'a str, &'a str, Assertion)>);
type OrderKey<'a> = (
    &'a str,
    Category,
    Role,
    Variant,
    Vec<(&'a str, &'a str, Assertion)>,
);

fn matched_swaps<'a>(rows: &'a [Row<'a>]) -> Result<Vec<[&'a Row<'a>; 3]>> {
    let mut groups: BTreeMap<SwapKey<'a>, [Option<&'a Row<'a>>; 3]> = BTreeMap::new();
    for row in rows
        .iter()
        .filter(|row| row.grade.category == Category::Factorial)
    {
        let key = (
            row.grade.group.as_str(),
            row.grade.variant,
            row.fact_signature.clone(),
        );
        let entries = groups.entry(key).or_default();
        let role = row.focal.mention.role as usize;
        check(
            entries[role].replace(row).is_none(),
            "duplicate strict role-swap member",
        )?;
    }
    groups
        .into_values()
        .map(|members| {
            if let [Some(a), Some(b), Some(c)] = members {
                check(
                    a.grade.family == b.grade.family
                        && a.grade.family == c.grade.family
                        && a.grade.focal_entity == b.grade.focal_entity
                        && a.grade.focal_entity == c.grade.focal_entity
                        && a.grade.rival_entity == b.grade.rival_entity
                        && a.grade.rival_entity == c.grade.rival_entity,
                    "role-swap controls did not hold the actors and family fixed",
                )?;
                Ok([a, b, c])
            } else {
                Err("incomplete strict role-swap trio".into())
            }
        })
        .collect()
}

#[derive(Default)]
struct PairStats {
    total: usize,
    local: usize,
    local_at_mention_optimum: usize,
    demands: BTreeMap<Words, BTreeSet<Role>>,
    optimum_demands: BTreeMap<Words, BTreeSet<Role>>,
    feasible_pairs: Vec<BTreeMap<Words, Role>>,
    optimum_pairs: Vec<BTreeMap<Words, Role>>,
}

fn max_simultaneous(
    pairs: &[BTreeMap<Words, Role>],
    demands: &BTreeMap<Words, BTreeSet<Role>>,
) -> usize {
    // Satisfy every uncontested key. Only keys demanded with multiple roles
    // can affect the optimum. Enumerate their exact finite label assignments.
    let keys: Vec<_> = demands
        .iter()
        .filter(|(_, roles)| roles.len() > 1)
        .collect();
    let requirements: Vec<Vec<_>> = pairs
        .iter()
        .map(|pair| {
            keys.iter()
                .enumerate()
                .filter_map(|(index, (words, _))| pair.get(*words).map(|&role| (index, role)))
                .collect()
        })
        .collect();

    fn search(
        remaining: &[(&Words, &BTreeSet<Role>)],
        assignment: &mut Vec<Role>,
        requirements: &[Vec<(usize, Role)>],
    ) -> usize {
        let Some(((_, roles), rest)) = remaining.split_first() else {
            return requirements
                .iter()
                .filter(|pair| pair.iter().all(|&(key, role)| assignment[key] == role))
                .count();
        };
        let mut best = 0;
        for &role in *roles {
            assignment.push(role);
            best = best.max(search(rest, assignment, requirements));
            assignment.pop();
        }
        best
    }

    search(&keys, &mut Vec::with_capacity(keys.len()), &requirements)
}

impl PairStats {
    fn add(&mut self, sites: &[Site], buckets: &BTreeMap<Words, Bucket>) -> bool {
        self.total += 1;
        let mut pair = BTreeMap::new();
        for site in sites {
            if let Some(previous) = pair.insert(site.words, site.role) {
                if previous != site.role {
                    return false;
                }
            }
        }
        self.local += 1;
        let at_optimum = pair.iter().all(|(words, role)| {
            buckets
                .get(words)
                .is_some_and(|bucket| bucket.winners().contains(&(*role as usize)))
        });
        self.local_at_mention_optimum += usize::from(at_optimum);
        for (&words, &role) in &pair {
            self.demands.entry(words).or_default().insert(role);
            if at_optimum {
                self.optimum_demands.entry(words).or_default().insert(role);
            }
        }
        if at_optimum {
            self.optimum_pairs.push(pair.clone());
        }
        self.feasible_pairs.push(pair);
        true
    }

    fn summarize(&self) -> Value {
        let conflicts = |demands: &BTreeMap<Words, BTreeSet<Role>>| {
            demands.values().filter(|roles| roles.len() > 1).count()
        };
        let conflict_keys = conflicts(&self.demands);
        let optimum_conflict_keys = conflicts(&self.optimum_demands);
        json!({
            "pairs": self.total,
            "individually_feasible": self.local,
            "individually_impossible": self.total - self.local,
            "conflicting_keys_across_individually_feasible_pairs": conflict_keys,
            "all_individually_feasible_pairs_simultaneous": conflict_keys == 0,
            "all_pairs_simultaneous": conflict_keys == 0 && self.local == self.total,
            "max_simultaneous_pairs": max_simultaneous(&self.feasible_pairs, &self.demands),
            "individually_feasible_at_mention_optimum": self.local_at_mention_optimum,
            "conflicting_keys_across_individually_optimal_pairs": optimum_conflict_keys,
            "max_simultaneous_pairs_at_mention_optimum": max_simultaneous(&self.optimum_pairs, &self.optimum_demands),
            "all_individually_optimal_pairs_simultaneous_at_mention_optimum": optimum_conflict_keys == 0
        })
    }
}

fn pair_stats(
    rows: &[Row<'_>],
    swaps: &[[&Row<'_>; 3]],
    arm: Arm,
    swapped: bool,
    buckets: &BTreeMap<Words, Bucket>,
) -> Value {
    let mut focal_all = PairStats::default();
    let mut prompt_all = PairStats::default();
    let mut panels = BTreeMap::new();
    let mut focal_witness = None;
    let mut prompt_witness = None;
    for (left, right) in [(0, 1), (0, 2), (1, 2)] {
        let mut focal = PairStats::default();
        let mut prompt = PairStats::default();
        let mut by_family = BTreeMap::<&str, PairStats>::new();
        for trio in swaps {
            let [left_focal, left_rival] = sites(trio[left], arm, swapped);
            let [right_focal, right_rival] = sites(trio[right], arm, swapped);
            let focal_sites = [left_focal, right_focal];
            let prompt_sites = [left_focal, left_rival, right_focal, right_rival];
            if !focal.add(&focal_sites, buckets) && focal_witness.is_none() {
                focal_witness = Some(json!({
                    "words": left_focal.words,
                    "examples": focal_sites.map(|site| site.describe(rows))
                }));
            }
            if !prompt.add(&prompt_sites, buckets) && prompt_witness.is_none() {
                prompt_witness = Some(
                    prompt_sites
                        .map(|site| json!({"site": site.describe(rows), "words": site.words})),
                );
            }
            focal_all.add(&focal_sites, buckets);
            prompt_all.add(&prompt_sites, buckets);
            by_family
                .entry(&trio[left].grade.family)
                .or_default()
                .add(&prompt_sites, buckets);
        }
        let by_family: BTreeMap<_, _> = by_family
            .into_iter()
            .map(|(family, stats)| (family, stats.summarize()))
            .collect();
        panels.insert(
            format!("{}_{}", ROLE_NAMES[left], ROLE_NAMES[right]),
            json!({
                "focal": focal.summarize(), "both_mentions_in_both_prompts": prompt.summarize(),
                "both_mentions_in_both_prompts_by_family": by_family
            }),
        );
    }
    json!({
        "matched_trios": swaps.len(), "by_original_contrast": panels,
        "focal_all_contrasts": focal_all.summarize(),
        "both_mentions_in_both_prompts_all_contrasts": prompt_all.summarize(),
        "focal_impossibility_witness": focal_witness, "both_prompt_impossibility_witness": prompt_witness
    })
}

#[derive(Default)]
struct OrderStats {
    pairs: usize,
    focal_same: usize,
    rival_same: usize,
    both_same: usize,
}

impl OrderStats {
    fn add(&mut self, a: [Site; 2], b: [Site; 2]) {
        let focal_same = a[0].words == b[0].words;
        let rival_same = a[1].words == b[1].words;
        self.pairs += 1;
        self.focal_same += usize::from(focal_same);
        self.rival_same += usize::from(rival_same);
        self.both_same += usize::from(focal_same && rival_same);
    }

    fn summarize(&self) -> Value {
        json!({
            "pairs": self.pairs,
            "focal_same": self.focal_same, "focal_changed": self.pairs - self.focal_same,
            "rival_same": self.rival_same, "rival_changed": self.pairs - self.rival_same,
            "both_same": self.both_same, "either_changed": self.pairs - self.both_same
        })
    }
}

#[derive(Clone, Copy)]
enum Order {
    Fact,
    Mention,
}

fn order_controls<'a>(rows: &'a [Row<'a>], arm: Arm, order: Order) -> Result<Value> {
    let mut groups: BTreeMap<OrderKey<'a>, [Option<&'a Row<'a>>; 2]> = BTreeMap::new();
    for row in rows {
        let mut variant = row.grade.variant;
        let mut facts = row.fact_signature.clone();
        let bit = match order {
            Order::Fact => {
                facts.sort_unstable();
                std::mem::take(&mut variant.fact_order)
            }
            Order::Mention => std::mem::take(&mut variant.mention_order),
        };
        let key = (
            row.grade.group.as_str(),
            row.grade.category,
            row.focal.mention.role,
            variant,
            facts,
        );
        let entries = groups.entry(key).or_default();
        check(
            entries[bit].replace(row).is_none(),
            "duplicate order control member",
        )?;
    }

    let mut by_category = BTreeMap::<Category, OrderStats>::new();
    let mut factorial_by_focal_role = BTreeMap::<Role, OrderStats>::new();
    let mut overall = OrderStats::default();
    for members in groups.into_values() {
        let [Some(a), Some(b)] = members else {
            return Err("incomplete order control pair".into());
        };
        check(
            a.grade.family == b.grade.family
                && a.grade.focal_entity == b.grade.focal_entity
                && a.grade.rival_entity == b.grade.rival_entity
                && a.rival.mention.role == b.rival.mention.role,
            "order control changed actors, family or rival role",
        )?;
        let aa = sites(a, arm, false);
        let bb = sites(b, arm, false);
        by_category.entry(a.grade.category).or_default().add(aa, bb);
        if a.grade.category == Category::Factorial {
            factorial_by_focal_role
                .entry(a.focal.mention.role)
                .or_default()
                .add(aa, bb);
        }
        if a.grade.category != Category::Ambiguous {
            overall.add(aa, bb);
        }
    }
    let by_category: BTreeMap<_, _> = by_category
        .into_iter()
        .map(|(category, stats)| (category, stats.summarize()))
        .collect();
    let factorial_by_focal_role: BTreeMap<_, _> = factorial_by_focal_role
        .into_iter()
        .map(|(role, stats)| (role, stats.summarize()))
        .collect();
    Ok(json!({
        "three_role_overall": overall.summarize(),
        "by_category": by_category, "factorial_by_focal_role": factorial_by_focal_role
    }))
}

fn arm_stats(rows: &[Row<'_>], swaps: &[[&Row<'_>; 3]], arm: Arm) -> Result<Value> {
    let (mentions, buckets) = lattice(rows, arm, false);
    let (swapped_mentions, swapped_buckets) = lattice(rows, arm, true);
    let swapped_pairs = pair_stats(rows, swaps, arm, true, &swapped_buckets);
    let paired = pair_stats(rows, swaps, arm, false, &buckets);
    for field in [
        "max_exact_mentions",
        "minimum_misses",
        "mixed_keys",
        "tied_modal_keys",
    ] {
        check(
            mentions[field] == swapped_mentions[field],
            "swapped labels changed invariant collision count",
        )?;
    }
    for role in [Role::Requested, Role::Excluded, Role::Incidental] {
        let before = ROLE_NAMES[role as usize];
        let after = ROLE_NAMES[role.swap() as usize];
        check(
            mentions["by_role"][before] == swapped_mentions["by_role"][after],
            "swapped labels failed to exchange role counts",
        )?;
    }
    check(
        paired["by_original_contrast"] == swapped_pairs["by_original_contrast"]
            && paired["focal_all_contrasts"] == swapped_pairs["focal_all_contrasts"]
            && paired["both_mentions_in_both_prompts_all_contrasts"]
                == swapped_pairs["both_mentions_in_both_prompts_all_contrasts"],
        "swapped labels changed pair feasibility",
    )?;
    Ok(json!({
        "mentions": mentions, "swaps": paired,
        "fact_order_only": order_controls(rows, arm, Order::Fact)?,
        "mention_order_only": order_controls(rows, arm, Order::Mention)?,
        "swapped_label_control": {
            "status": "matches_invariants_and_exchanges_requested_excluded_counts",
            "max_exact_mentions": swapped_mentions["max_exact_mentions"],
            "by_role": swapped_mentions["by_role"]
        }
    }))
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn run() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [projection_file, grade_file] = args.as_slice() else {
        return Err("usage: audit-role-projection-collisions FEATURES_JSONL GRADE_JSON".into());
    };
    let grade_bytes = fs::read(grade_file)?;
    check(
        sha(&grade_bytes) == GRADE_SHA256,
        "detached grade SHA-256 changed",
    )?;
    let projection_bytes = fs::read(projection_file)?;
    let grades: Vec<Grade> = serde_json::from_slice(&grade_bytes)?;
    let projected: Vec<Projected> = std::str::from_utf8(&projection_bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let rows = join(&grades, &projected)?;
    check(rows.len() == 3648, "wrong TRAIN roster size")?;
    let swaps = matched_swaps(&rows)?;
    check(swaps.len() == 1024, "wrong strict role-swap trio count")?;
    let positional = arm_stats(&rows, &swaps, Arm::Positional)?;
    let identity = arm_stats(&rows, &swaps, Arm::Identity)?;
    let (positive, positive_buckets) = lattice(&rows, Arm::Gold, false);
    let (constant, constant_buckets) = lattice(&rows, Arm::Constant, false);
    let positive_pair = pair_stats(&rows, &swaps, Arm::Gold, false, &positive_buckets);
    let constant_pair = pair_stats(&rows, &swaps, Arm::Constant, false, &constant_buckets);
    check(
        positive["max_exact_mentions"] == 7168
            && positive_pair["both_mentions_in_both_prompts_all_contrasts"]
                ["all_pairs_simultaneous"]
                == true,
        "gold-key positive control failed",
    )?;
    check(
        constant["max_exact_mentions"] == 4608
            && constant["mixed_keys"] == 1
            && constant_pair["focal_all_contrasts"]["individually_feasible"] == 0,
        "constant-key negative control failed",
    )?;
    let summary = json!({
        "schema": "uor-r4.4393-role-projection-collisions/1", "split": "train",
        "grade_sha256": GRADE_SHA256, "projection_sha256": sha(&projection_bytes),
        "rows": rows.len(), "graded_endpoints_matched": 2 * rows.len(),
        "positional": positional, "identity": identity,
        "controls": {
            "gold_key_positive": {
                "max_exact_mentions": positive["max_exact_mentions"],
                "both_mentions_in_both_prompts": positive_pair["both_mentions_in_both_prompts_all_contrasts"]
            },
            "constant_key_negative": {
                "max_exact_mentions": constant["max_exact_mentions"], "mixed_keys": constant["mixed_keys"],
                "focal_pairs": constant_pair["focal_all_contrasts"]
            }
        }
    });
    println!("{}", serde_json::to_string_pretty(&summary)?);
    Ok(())
}

fn main() -> Result<()> {
    run()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture() -> (Vec<Grade>, Vec<Projected>) {
        let grades = serde_json::from_value(json!([{
            "group": "near-0", "family": "near", "category": "factorial",
            "variant": {"name_order":0,"value_order":0,"fact_order":0,"mention_order":0},
            "focal_entity": "Alice", "rival_entity": "Chris", "prefix": [1, 2, 3, 4],
            "mentions": [
                {"entity":"Alice","role":"requested","tokens":[1,2]},
                {"entity":"Chris","role":"excluded","tokens":[2,3]}
            ],
            "facts": [
                {"entity":"Alice","assertion":"direct","value":"blue cups"},
                {"entity":"Chris","assertion":"direct","value":"small cup"}
            ]
        }]))
        .expect("fixture grade");
        let projected = vec![Projected {
            index: 0,
            prefix: vec![1, 2, 3, 4],
            content: [1, 3],
            candidates: vec![
                Candidate {
                    span: [1, 2],
                    positional: [1; 32],
                    identity: [1; 32],
                },
                Candidate {
                    span: [2, 3],
                    positional: [2; 32],
                    identity: [1; 32],
                },
            ],
        }];
        (grades, projected)
    }

    #[test]
    fn fail_closed_on_corrupt_joins() {
        let (grade, clean) = fixture();
        assert!(join(&grade, &clean).is_ok());
        let mut wrong = clean.clone();
        wrong[0].prefix[1] += 1;
        assert!(join(&grade, &wrong).is_err());
        let mut wrong = clean.clone();
        wrong[0].index += 1;
        assert!(join(&grade, &wrong).is_err());
        let mut wrong = clean.clone();
        wrong[0].candidates.remove(0);
        assert!(join(&grade, &wrong).is_err());
        let mut wrong = clean.clone();
        let duplicate = wrong[0].candidates[0].clone();
        wrong[0].candidates.push(duplicate);
        assert!(join(&grade, &wrong).is_err());
        let mut wrong = clean;
        wrong[0].candidates[0].span = [0, 2];
        assert!(join(&grade, &wrong).is_err());
    }

    #[test]
    fn swapped_labels_exchange_forced_misses_and_keep_ties() {
        let (grade, projected) = fixture();
        let rows = join(&grade, &projected).expect("finite join");
        let (normal, _) = lattice(&rows, Arm::Identity, false);
        let (swapped, _) = lattice(&rows, Arm::Identity, true);
        assert_eq!(normal["max_exact_mentions"], 1);
        assert_eq!(normal["tied_modal_keys"], 1);
        assert_eq!(
            normal["by_role"]["requested"]["min_misses_at_mention_optimum"],
            0
        );
        assert_eq!(
            normal["by_role"]["requested"]["max_misses_at_mention_optimum"],
            1
        );
        assert_eq!(
            normal["by_role"]["requested"],
            swapped["by_role"]["excluded"]
        );
        let (positive, _) = lattice(&rows, Arm::Positional, false);
        assert_eq!(positive["max_exact_mentions"], 2);
        assert_eq!(positive["mixed_keys"], 0);
    }

    #[test]
    fn two_individually_feasible_pairs_can_conflict() {
        let site = |words, role| Site {
            index: 0,
            span: [1, 2],
            words: [words; 32],
            role,
        };
        let mut stats = PairStats::default();
        let buckets = BTreeMap::from([
            (
                [1; 32],
                Bucket {
                    count: [1, 1, 0],
                    ..Default::default()
                },
            ),
            (
                [2; 32],
                Bucket {
                    count: [0, 1, 0],
                    ..Default::default()
                },
            ),
            (
                [3; 32],
                Bucket {
                    count: [0, 0, 1],
                    ..Default::default()
                },
            ),
        ]);
        assert!(stats.add(
            &[site(1, Role::Requested), site(2, Role::Excluded)],
            &buckets
        ));
        assert!(stats.add(
            &[site(1, Role::Excluded), site(3, Role::Incidental)],
            &buckets
        ));
        assert!(!stats.add(
            &[site(1, Role::Requested), site(1, Role::Excluded)],
            &buckets
        ));
        let summary = stats.summarize();
        assert_eq!(summary["individually_feasible"], 2);
        assert_eq!(summary["individually_feasible_at_mention_optimum"], 2);
        assert_eq!(summary["max_simultaneous_pairs"], 1);
        assert_eq!(summary["max_simultaneous_pairs_at_mention_optimum"], 1);
        assert_eq!(
            summary["all_individually_feasible_pairs_simultaneous"],
            false
        );
        assert_eq!(
            summary["conflicting_keys_across_individually_feasible_pairs"],
            1
        );
    }

    #[test]
    fn joint_pair_optimum_matches_independent_assignment_enumeration() {
        let cases = [
            [Role::Requested, Role::Excluded],
            [Role::Requested, Role::Excluded],
            [Role::Excluded, Role::Requested],
            [Role::Excluded, Role::Requested],
            [Role::Excluded, Role::Requested],
            [Role::Requested, Role::Requested],
        ];
        let mut stats = PairStats::default();
        let buckets = BTreeMap::from([
            (
                [1; 32],
                Bucket {
                    count: [5, 4, 0],
                    ..Default::default()
                },
            ),
            (
                [2; 32],
                Bucket {
                    count: [3, 3, 0],
                    ..Default::default()
                },
            ),
        ]);
        for roles in cases {
            let pair = std::array::from_fn::<_, 2, _>(|key| Site {
                index: 0,
                span: [1, 2],
                words: [key as i16 + 1; 32],
                role: roles[key],
            });
            assert!(stats.add(&pair, &buckets));
        }
        let literal_assignments = [
            [Role::Requested, Role::Requested],
            [Role::Requested, Role::Excluded],
            [Role::Excluded, Role::Requested],
            [Role::Excluded, Role::Excluded],
        ];
        let wins =
            |&assignment: &[Role; 2]| cases.iter().filter(|&&case| case == assignment).count();
        let summary = stats.summarize();
        assert_eq!(
            summary["max_simultaneous_pairs"],
            literal_assignments
                .iter()
                .map(wins)
                .max()
                .expect("four assignments")
        );
        assert_eq!(
            summary["max_simultaneous_pairs_at_mention_optimum"],
            literal_assignments[..2]
                .iter()
                .map(wins)
                .max()
                .expect("two modal assignments")
        );
    }
}
