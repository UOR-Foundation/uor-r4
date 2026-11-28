use super::*;
use serde_json::{json, Value};
use std::cmp::{Ordering, Reverse};

type CaseKey = (Arm, String);
const MAX_DISTANCE: u64 = 1 << 41; // 512 rotated lanes × two signed magnitudes of 2^31.
const SCOPES: [&str; 9] = [
    "all",
    "matched_schedule_pairs",
    "both_questions_scheduled",
    "contains_unscheduled_question",
    "one_unscheduled_question",
    "both_questions_unscheduled",
    "same_opening_id",
    "same_opening_id_in_matched_schedule",
    "same_opening_id_with_unscheduled_question",
];

pub struct Inputs {
    pub inputs: Vec<Input>,
    pub truth: Vec<Truth>,
    pub pairs: Vec<Pair>,
    pub schedule: Vec<Schedule>,
    pub predictions: Vec<Prediction>,
    pub ranks: Vec<RankRow>,
}

#[derive(Clone, Copy, Serialize)]
struct Rank {
    distance: u64,
    native_rank: usize,
    strict_rank: usize,
    equal_distance_sites: usize,
}

struct Ordered {
    by_index: BTreeMap<usize, Rank>,
    order: Vec<usize>,
    top: usize,
    distance_groups: usize,
    tied_groups: usize,
    sites_in_tied_groups: usize,
}

fn checked_ranking(input: &Input, predicted: &Prediction, sites: &[RankSite]) -> Result<Ordered> {
    require(
        predicted.case_id == input.case_id
            && predicted.prefix_u16le_sha256 == input.prefix_u16le_sha256
            && predicted.query_prefix_index.checked_add(1) == Some(input.prefix.len())
            && predicted.candidate_count == input.candidates.len()
            && sites.len() == input.candidates.len()
            && !sites.is_empty(),
        format!(
            "incomplete rank domain or wrong prefix for {}",
            input.case_id
        ),
    )?;
    for (j, (site, expected)) in sites.iter().zip(&input.candidates).enumerate() {
        require(
            site.ordinal == j + 1
                && (site.prefix_index, site.token_id, &site.role)
                    == (expected.absolute, expected.id, &expected.role)
                && site.distance <= MAX_DISTANCE,
            format!(
                "rank candidate differs from original coordinate, ordinal or distance bound for {}",
                input.case_id
            ),
        )?;
    }
    let mut sorted: Vec<_> = sites.iter().collect();
    sorted.sort_by_key(|site| (site.distance, Reverse(site.prefix_index)));
    let first = sorted[0];
    require(
        predicted.pick == first.ordinal
            && predicted.selected
                == (Selection {
                    kind: "source".into(),
                    role: first.role.clone(),
                    prefix_index: first.prefix_index,
                    token_id: first.token_id,
                }),
        format!(
            "ranked top disagrees with latest-position native winner for {}",
            input.case_id
        ),
    )?;
    let mut offset = 0;
    let mut by_index = BTreeMap::new();
    let mut distance_groups = 0;
    let mut tied_groups = 0;
    let mut sites_in_tied_groups = 0;
    for group in sorted.chunk_by(|a, b| a.distance == b.distance) {
        distance_groups += 1;
        if group.len() > 1 {
            tied_groups += 1;
            sites_in_tied_groups += group.len();
        }
        for (ties_before, site) in group.iter().enumerate() {
            by_index.insert(
                site.prefix_index,
                Rank {
                    distance: site.distance,
                    native_rank: offset + ties_before + 1,
                    strict_rank: offset + 1,
                    equal_distance_sites: group.len(),
                },
            );
        }
        offset += group.len();
    }
    Ok(Ordered {
        by_index,
        order: sorted.iter().map(|site| site.prefix_index).collect(),
        top: first.prefix_index,
        distance_groups,
        tied_groups,
        sites_in_tied_groups,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Preference {
    Own,
    Partner,
    Tie,
}

fn two_site_class(sides: [Preference; 2]) -> &'static str {
    use Preference::{Own, Partner, Tie};
    match sides {
        [Own, Own] => "both_own",
        [Partner, Partner] => "both_partner",
        [Own, Partner] => "static_at_a_start",
        [Partner, Own] => "static_at_b_start",
        [Own, Tie] | [Tie, Own] => "one_own_one_tie",
        [Partner, Tie] | [Tie, Partner] => "one_partner_one_tie",
        [Tie, Tie] => "both_tied",
    }
}

fn prefer(order: Ordering) -> Preference {
    match order {
        Ordering::Less => Preference::Own,
        Ordering::Greater => Preference::Partner,
        Ordering::Equal => Preference::Tie,
    }
}

#[derive(Serialize)]
struct Third {
    prefix_index: usize,
    token_id: u16,
    region: &'static str,
    relative_to_both_starts: &'static str,
    rank: Rank,
}

#[derive(Serialize)]
struct Side {
    own_prefix_index: usize,
    partner_prefix_index: usize,
    own: Rank,
    partner: Rank,
    strict: Preference,
    native: Preference,
    global_prefix_index: usize,
    global: &'static str,
    global_top_tied: bool,
    strongest_third: Option<Third>,
}

fn side(input: &Input, ranked: &Ordered, own_site: &Source, partner_site: &Source) -> Result<Side> {
    let own_index = own_site.copy_tokens.start;
    let partner_index = partner_site.copy_tokens.start;
    let own = *ranked.by_index.get(&own_index).ok_or("missing own rank")?;
    let partner = *ranked
        .by_index
        .get(&partner_index)
        .ok_or("missing partner rank")?;
    let third = ranked
        .order
        .iter()
        .copied()
        .find(|&site| site != own_index && site != partner_index);
    let strongest_third = third
        .map(|position| -> Result<_> {
            let site = input
                .candidates
                .iter()
                .find(|site| site.absolute == position)
                .ok_or("missing third site")?;
            let region = if site.touches_passage {
                "passage"
            } else if site.original_bytes.end > input.passage_bytes.end + 1 {
                "question"
            } else {
                "spacing"
            };
            let relative_to_both_starts = if position < own_index.min(partner_index) {
                "before_both"
            } else if position > own_index.max(partner_index) {
                "after_both"
            } else {
                "between"
            };
            Ok(Third {
                prefix_index: position,
                token_id: site.id,
                region,
                relative_to_both_starts,
                rank: ranked.by_index[&position],
            })
        })
        .transpose()?;
    Ok(Side {
        own_prefix_index: own_index,
        partner_prefix_index: partner_index,
        own,
        partner,
        strict: prefer(own.distance.cmp(&partner.distance)),
        native: prefer(own.native_rank.cmp(&partner.native_rank)),
        global_prefix_index: ranked.top,
        global: if ranked.top == own_index {
            "own"
        } else if ranked.top == partner_index {
            "partner"
        } else {
            "third"
        },
        global_top_tied: ranked.by_index[&ranked.top].equal_distance_sites > 1,
        strongest_third,
    })
}

#[derive(Serialize)]
pub struct PairRank {
    pair_id: String,
    case_ids: [String; 2],
    arm: Arm,
    component: String,
    passage_sha256: String,
    same_opening_id: bool,
    in_matched_schedule: bool,
    scheduled_questions: usize,
    strict_two_site: &'static str,
    native_two_site: &'static str,
    sides: [Side; 2],
}

impl PairRank {
    fn in_scope(&self, scope: &str) -> bool {
        match scope {
            "all" => true,
            "matched_schedule_pairs" => self.in_matched_schedule,
            "both_questions_scheduled" => self.scheduled_questions == 2,
            "contains_unscheduled_question" => self.scheduled_questions < 2,
            "one_unscheduled_question" => self.scheduled_questions == 1,
            "both_questions_unscheduled" => self.scheduled_questions == 0,
            "same_opening_id" => self.same_opening_id,
            "same_opening_id_in_matched_schedule" => {
                self.same_opening_id && self.in_matched_schedule
            }
            "same_opening_id_with_unscheduled_question" => {
                self.same_opening_id && self.scheduled_questions < 2
            }
            _ => false,
        }
    }

    fn strict_own(&self) -> bool {
        self.sides.iter().all(|side| side.strict == Preference::Own)
    }

    fn native_own(&self) -> bool {
        self.sides.iter().all(|side| side.native == Preference::Own)
    }

    fn global_own(&self) -> bool {
        self.sides.iter().all(|side| side.global == "own")
    }
}

fn median_twice(mut numbers: Vec<usize>) -> Option<usize> {
    if numbers.is_empty() {
        return None;
    }
    numbers.sort_unstable();
    let n = numbers.len();
    Some(numbers[(n - 1) / 2] + numbers[n / 2])
}

#[derive(Default, Serialize)]
struct TwoSiteCounts {
    both_own: usize,
    both_partner: usize,
    swapping_addresses: usize,
    static_at_a_start: usize,
    static_at_b_start: usize,
    one_sided_own: usize,
    one_sided_partner: usize,
    zero_tied_sides: usize,
    one_tied_side: usize,
    two_tied_sides: usize,
}

impl TwoSiteCounts {
    fn add(&mut self, sides: [Preference; 2]) {
        use Preference::*;
        self.both_own += usize::from(sides == [Own, Own]);
        self.both_partner += usize::from(sides == [Partner, Partner]);
        self.swapping_addresses += usize::from(matches!(sides, [Own, Own] | [Partner, Partner]));
        self.static_at_a_start += usize::from(sides == [Own, Partner]);
        self.static_at_b_start += usize::from(sides == [Partner, Own]);
        self.one_sided_own += usize::from(sides.iter().filter(|&&x| x == Own).count() == 1);
        self.one_sided_partner += usize::from(sides.iter().filter(|&&x| x == Partner).count() == 1);
        match sides.iter().filter(|&&x| x == Tie).count() {
            0 => self.zero_tied_sides += 1,
            1 => self.one_tied_side += 1,
            _ => self.two_tied_sides += 1,
        }
    }
}

type Counts = BTreeMap<&'static str, usize>;

fn count(counts: &mut Counts, key: &'static str) {
    *counts.entry(key).or_default() += 1;
}

fn aggregate(rows: &[&PairRank]) -> Value {
    let mut strict = TwoSiteCounts::default();
    let mut native = TwoSiteCounts::default();
    let mut global = Counts::from([
        ("both_own", 0),
        ("both_partner", 0),
        ("both_wrong", 0),
        ("one_correct", 0),
        ("static", 0),
        ("changes_address", 0),
        ("pairs_with_top_ties", 0),
    ]);
    let mut third_regions = Counts::new();
    let mut third_relative = Counts::new();
    let mut winning_third_regions = Counts::new();
    let mut strict_own_escapes = [0; 3];
    let mut strict_own_escape_regions = Counts::new();
    let mut strict_own_escape_distance = Counts::new();
    let mut owned = Vec::new();
    let mut partner = Vec::new();
    let mut owned_strict = Vec::new();
    let mut partner_strict = Vec::new();
    for row in rows {
        let sides = &row.sides;
        strict.add([sides[0].strict, sides[1].strict]);
        native.add([sides[0].native, sides[1].native]);
        match sides.iter().filter(|side| side.global == "own").count() {
            0 => count(&mut global, "both_wrong"),
            1 => count(&mut global, "one_correct"),
            _ => count(&mut global, "both_own"),
        }
        if sides.iter().all(|side| side.global == "partner") {
            count(&mut global, "both_partner");
        }
        count(
            &mut global,
            if sides[0].global_prefix_index == sides[1].global_prefix_index {
                "static"
            } else {
                "changes_address"
            },
        );
        if sides.iter().any(|side| side.global_top_tied) {
            count(&mut global, "pairs_with_top_ties");
        }
        if row.strict_own() {
            let escapes = sides.iter().filter(|side| side.global == "third").count();
            strict_own_escapes[escapes] += 1;
        }
        for side in sides {
            owned.push(side.own.native_rank);
            partner.push(side.partner.native_rank);
            owned_strict.push(side.own.strict_rank);
            partner_strict.push(side.partner.strict_rank);
            if let Some(third) = &side.strongest_third {
                count(&mut third_regions, third.region);
                count(&mut third_relative, third.relative_to_both_starts);
                if side.global == "third" {
                    count(&mut winning_third_regions, third.region);
                    if row.strict_own() {
                        count(&mut strict_own_escape_regions, third.region);
                        count(
                            &mut strict_own_escape_distance,
                            if third.rank.distance < side.own.distance {
                                "strictly_closer"
                            } else {
                                "equal_distance_later"
                            },
                        );
                    }
                }
            }
        }
    }
    json!({
        "pairs": rows.len(),
        "pair_sides": rows.len() * 2,
        "passages": rows.iter().map(|row| &row.passage_sha256).collect::<BTreeSet<_>>().len(),
        "components": rows.iter().map(|row| &row.component).collect::<BTreeSet<_>>().len(),
        "strict_two_site": strict,
        "native_two_site": native,
        "global": global,
        "third_site": {
            "strongest_region": third_regions,
            "strongest_relative_to_both_starts": third_relative,
            "globally_winning_region": winning_third_regions,
            "given_strict_both_own": {
                "pairs": strict_own_escapes.iter().sum::<usize>(),
                "zero_escapes": strict_own_escapes[0],
                "one_escape": strict_own_escapes[1],
                "two_escapes": strict_own_escapes[2],
                "winning_escape_region": strict_own_escape_regions,
                "winning_escape_by_distance": strict_own_escape_distance,
            },
        },
        "pair_side_median_rank_twice": {
            "own_native": median_twice(owned),
            "partner_native": median_twice(partner),
            "own_strict": median_twice(owned_strict),
            "partner_strict": median_twice(partner_strict),
        },
    })
}

fn compare(
    rows: &BTreeMap<Arm, Vec<&PairRank>>,
    scope: &str,
    test: impl Fn(&PairRank) -> bool,
) -> Value {
    let winning = |arm| -> BTreeSet<&str> {
        rows[&arm]
            .iter()
            .copied()
            .filter(|row| row.in_scope(scope) && test(row))
            .map(|row| row.pair_id.as_str())
            .collect()
    };
    let aligned = winning(Arm::Aligned);
    let frozen = winning(Arm::Frozen);
    let exchanged = winning(Arm::Exchanged);
    let changes = |control: &BTreeSet<&str>| -> Value {
        json!({
            "recovered": aligned.difference(control).count(),
            "lost": control.difference(&aligned).count(),
            "retained": control.intersection(&aligned).count(),
        })
    };
    json!({
        "aligned_vs_frozen": changes(&frozen),
        "aligned_vs_exchanged": changes(&exchanged),
        "aligned_recovers_vs_both": aligned.iter().filter(|id| !frozen.contains(*id) && !exchanged.contains(*id)).count(),
        "aligned_loses_vs_both": frozen.intersection(&exchanged).filter(|id| !aligned.contains(*id)).count(),
        "controls_overlap": frozen.intersection(&exchanged).count(),
    })
}

fn unique_question_summary<'a>(
    qs: impl Iterator<Item = &'a String>,
    truth: &BTreeMap<String, Truth>,
    arm: Arm,
    ranks: &BTreeMap<CaseKey, Ordered>,
) -> Value {
    let mut correct = 0;
    let mut top_ties = 0;
    let mut count = 0;
    let mut distance_groups = 0;
    let mut tied_groups = 0;
    let mut sites_in_tied_groups = 0;
    let mut own_native = Vec::new();
    let mut own_strict = Vec::new();
    for id in qs {
        let own_site = truth[id]
            .source
            .as_ref()
            .map(|source| source.copy_tokens.start);
        if let Some(own) = own_site {
            let r = &ranks[&(arm, id.clone())];
            count += 1;
            correct += usize::from(own == r.top);
            top_ties += usize::from(r.by_index[&r.top].equal_distance_sites > 1);
            distance_groups += r.distance_groups;
            tied_groups += r.tied_groups;
            sites_in_tied_groups += r.sites_in_tied_groups;
            own_native.push(r.by_index[&own].native_rank);
            own_strict.push(r.by_index[&own].strict_rank);
        }
    }
    json!({
        "questions": count, "globally_correct": correct, "global_top_ties": top_ties,
        "distance_groups": distance_groups, "tied_groups": tied_groups,
        "sites_in_tied_groups": sites_in_tied_groups,
        "median_own_native_rank_twice": median_twice(own_native),
        "median_own_strict_rank_twice": median_twice(own_strict),
    })
}

pub fn run(
    data: Inputs,
    fit: &FitManifest,
    expected: Denominators,
) -> Result<(Value, Vec<PairRank>)> {
    let inputs = index(data.inputs, |x| x.case_id.clone())?;
    let truth = index(data.truth, |x| x.case_id.clone())?;
    let pairs = index(data.pairs, |x| x.pair_id.clone())?;
    let schedule_rows = index(data.schedule, |x| x.pair_id.clone())?;
    let wanted: BTreeSet<_> = pairs
        .values()
        .flat_map(|row| row.case_ids.iter().cloned())
        .collect();
    for id in &wanted {
        let input = inputs.get(id).ok_or("missing original input")?;
        let truth = truth.get(id).ok_or("missing reference row")?;
        check_origin(input, truth)?;
        check_source(
            input,
            truth.source.as_ref().ok_or("missing positive source")?,
        )?;
    }
    let mut scheduled = BTreeSet::new();
    for (pair_id, schedule) in &schedule_rows {
        let pair = pairs
            .get(pair_id)
            .ok_or("fit schedule contains an outside pair")?;
        for (known, actual) in pair.case_ids.iter().zip([&schedule.a, &schedule.b]) {
            let source = truth[known]
                .source
                .as_ref()
                .ok_or("missing scheduled source")?;
            require(
                actual.case_id == *known
                    && scheduled.insert(known.clone())
                    && actual.source.prefix_index == source.copy_tokens.start
                    && actual.source.token_id == source.first_id,
                "schedule changes labels, pair orientation or reuses a question",
            )?;
        }
    }
    let mut published = BTreeMap::new();
    for prediction in data.predictions {
        let key = (prediction.arm, prediction.case_id.clone());
        require(
            wanted.contains(&key.1)
                && prediction.model_sha256 == fit.model_sha256
                && fit.gates.get(&key.0) == Some(&prediction.read_sha256)
                && published.insert(key, prediction).is_none(),
            "unexpected or duplicate published prediction",
        )?;
    }
    let mut ranks = BTreeMap::new();
    let mut ranked_candidates = 0;
    for row in data.ranks {
        let (predict, sites) = row.into_parts();
        let key = (predict.arm, predict.case_id.clone());
        require(
            published.get(&key) == Some(&predict),
            format!(
                "rank prediction differs from independent stock score for {} ({:?})",
                key.1, key.0
            ),
        )?;
        let ordered = checked_ranking(&inputs[&key.1], &predict, &sites)?;
        ranked_candidates += sites.len();
        require(ranks.insert(key, ordered).is_none(), "duplicate rank row")?;
    }
    require(
        published.len() == wanted.len() * fit.gates.len() && published.keys().eq(ranks.keys()),
        "prior top-pick denominator did not reproduce",
    )?;

    let mut details = Vec::new();
    for pair in pairs.values() {
        let [a, b] = &pair.case_ids;
        let a_input = &inputs[a];
        let b_input = &inputs[b];
        let a_truth = truth[a].source.as_ref().ok_or("missing first answer")?;
        let b_truth = truth[b].source.as_ref().ok_or("missing second answer")?;
        require(
            a < b
                && pair.accepted
                && [a_input, b_input].iter().all(|input| {
                    input.component == pair.component && input.passage_sha256 == pair.passage_sha256
                })
                && a_truth.copy_tokens.start != b_truth.copy_tokens.start
                && pair.same_opening_id == (a_truth.first_id == b_truth.first_id),
            "pair crosses article/passage identity or does not select two distinct original starts",
        )?;
        let end = a_truth.copy_tokens.end.max(b_truth.copy_tokens.end);
        require(
            a_input.prefix.get(..end) == b_input.prefix.get(..end),
            "paired source histories disagree",
        )?;
        check_source(a_input, b_truth)?;
        check_source(b_input, a_truth)?;
        for &arm in fit.gates.keys() {
            let sides = [
                side(a_input, &ranks[&(arm, a.clone())], a_truth, b_truth)?,
                side(b_input, &ranks[&(arm, b.clone())], b_truth, a_truth)?,
            ];
            details.push(PairRank {
                arm,
                pair_id: pair.pair_id.clone(),
                case_ids: pair.case_ids.clone(),
                component: pair.component.clone(),
                passage_sha256: pair.passage_sha256.clone(),
                same_opening_id: pair.same_opening_id,
                in_matched_schedule: schedule_rows.contains_key(&pair.pair_id),
                scheduled_questions: usize::from(scheduled.contains(a))
                    + usize::from(scheduled.contains(b)),
                strict_two_site: two_site_class(sides.each_ref().map(|side| side.strict)),
                native_two_site: two_site_class(sides.each_ref().map(|side| side.native)),
                sides,
            });
        }
    }
    let measured = Denominators {
        questions: wanted.len(),
        pairs: pairs.len(),
        passages: pairs
            .values()
            .map(|pair| &pair.passage_sha256)
            .collect::<BTreeSet<_>>()
            .len(),
        components: pairs
            .values()
            .map(|pair| &pair.component)
            .collect::<BTreeSet<_>>()
            .len(),
        matched_pairs: schedule_rows.len(),
        scheduled_questions: scheduled.len(),
        unscheduled_questions: wanted.difference(&scheduled).count(),
        same_opening_id_pairs: pairs.values().filter(|pair| pair.same_opening_id).count(),
        prior_top_choices: published.len(),
        original_candidates: wanted.iter().map(|id| inputs[id].candidates.len()).sum(),
        ranked_candidates,
    };
    require(
        measured == expected,
        format!("rank roster mismatch: expected {expected:?}, measured {measured:?}"),
    )?;
    let by_arm: BTreeMap<_, _> = fit
        .gates
        .keys()
        .copied()
        .map(|arm| {
            (
                arm,
                details
                    .iter()
                    .filter(|row| row.arm == arm)
                    .collect::<Vec<_>>(),
            )
        })
        .collect();
    let arms: BTreeMap<_, _> = by_arm.iter().map(|(&arm, rows)| {
        let scopes: BTreeMap<_, _> = SCOPES.into_iter().map(|scope| {
            (scope, aggregate(&rows.iter().copied().filter(|row| row.in_scope(scope)).collect::<Vec<_>>()))
        }).collect();
        (arm, json!({
            "model_sha256": fit.model_sha256, "read_sha256": fit.gates[&arm],
            "per_pair": scopes,
            "unique_questions": {
                "all": unique_question_summary(wanted.iter(), &truth, arm, &ranks),
                "scheduled": unique_question_summary(scheduled.iter(), &truth, arm, &ranks),
                "unscheduled": unique_question_summary(wanted.difference(&scheduled), &truth, arm, &ranks),
            },
        }))
    }).collect();
    let mut cross_arm: BTreeMap<_, _> = SCOPES
        .into_iter()
        .map(|scope| {
            (
                scope,
                json!({
                    "strict_both_own": compare(&by_arm, scope, PairRank::strict_own),
                    "native_both_own": compare(&by_arm, scope, PairRank::native_own),
                    "global_both_own": compare(&by_arm, scope, PairRank::global_own),
                }),
            )
        })
        .collect();
    if by_arm.contains_key(&Arm::PartnerAligned) {
        for scope in SCOPES {
            let changes = |test: fn(&PairRank) -> bool| comparisons(&by_arm, scope, test);
            cross_arm.get_mut(scope).ok_or("missing comparison scope")?["factorial"] = json!({
                "strict_both_own": changes(PairRank::strict_own),
                "strict_both_partner": changes(|row| row.strict_two_site == "both_partner"),
                "strict_static": changes(|row| row.strict_two_site.starts_with("static_at_")),
                "native_both_own": changes(PairRank::native_own),
                "global_both_own": changes(PairRank::global_own),
            });
        }
    }
    Ok((
        json!({"measured": measured, "arms": arms, "cross_arm": cross_arm}),
        details,
    ))
}

fn comparisons(
    rows: &BTreeMap<Arm, Vec<&PairRank>>,
    scope: &str,
    test: fn(&PairRank) -> bool,
) -> Value {
    let winners = |arm| {
        rows[&arm]
            .iter()
            .copied()
            .filter(|row| row.in_scope(scope) && test(row))
            .map(|row| row.pair_id.as_str())
            .collect::<BTreeSet<_>>()
    };
    #[derive(Serialize)]
    struct Change {
        recovered: usize,
        lost: usize,
        retained: usize,
    }
    impl Change {
        fn net(&self) -> i64 {
            self.recovered as i64 - self.lost as i64
        }
    }
    let changes = |treatment, control| {
        let after = winners(treatment);
        let before = winners(control);
        Change {
            recovered: after.difference(&before).count(),
            lost: before.difference(&after).count(),
            retained: before.intersection(&after).count(),
        }
    };
    use Arm::*;
    let policy_aligned = changes(PartnerAligned, Aligned);
    let policy_exchanged = changes(PartnerExchanged, Exchanged);
    json!({
        "label_by_policy_interaction_pairs": policy_aligned.net() - policy_exchanged.net(),
        "partner_aligned_vs_stock_aligned": policy_aligned,
        "partner_exchanged_vs_stock_exchanged": policy_exchanged,
        "partner_aligned_vs_partner_exchanged": changes(PartnerAligned, PartnerExchanged),
        "stock_aligned_vs_stock_exchanged": changes(Aligned, Exchanged),
        "partner_aligned_vs_frozen": changes(PartnerAligned, Frozen),
        "partner_exchanged_vs_frozen": changes(PartnerExchanged, Frozen),
    })
}

pub fn paired_transitions(rows: &[PairRank], mut output: impl Write) -> Result<()> {
    let mut by_pair = BTreeMap::<&str, BTreeMap<Arm, &PairRank>>::new();
    for row in rows {
        by_pair
            .entry(&row.pair_id)
            .or_default()
            .insert(row.arm, row);
    }
    let state = |after, before| match (after, before) {
        (true, true) => "retained",
        (true, false) => "recovered",
        (false, true) => "lost",
        (false, false) => "neither",
    };
    for (pair_id, arms) in by_pair {
        let change = |treatment, control| -> Result<Value> {
            let treatment: &PairRank = arms.get(&treatment).ok_or("missing treatment pair")?;
            let control: &PairRank = arms.get(&control).ok_or("missing control pair")?;
            Ok(json!({
                "strict_before": control.strict_two_site,
                "strict_after": treatment.strict_two_site,
                "strict_both_own": state(treatment.strict_own(), control.strict_own()),
                "native_both_own": state(treatment.native_own(), control.native_own()),
                "global_both_own": state(treatment.global_own(), control.global_own()),
            }))
        };
        use Arm::*;
        serde_json::to_writer(
            &mut output,
            &json!({
                "pair_id": pair_id,
                "partner_aligned_vs_stock_aligned": change(PartnerAligned, Aligned)?,
                "partner_exchanged_vs_stock_exchanged": change(PartnerExchanged, Exchanged)?,
                "partner_aligned_vs_partner_exchanged": change(PartnerAligned, PartnerExchanged)?,
                "partner_aligned_vs_frozen": change(PartnerAligned, Frozen)?,
                "partner_exchanged_vs_frozen": change(PartnerExchanged, Frozen)?,
            }),
        )?;
        output.write_all(b"\n")?;
    }
    output.flush()?;
    Ok(())
}
