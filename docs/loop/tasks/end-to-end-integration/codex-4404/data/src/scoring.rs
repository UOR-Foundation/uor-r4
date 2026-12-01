use super::*;
use std::io::{BufRead, BufReader};

const CAP: usize = 32;
const CELLS: usize = 64;

#[derive(Deserialize)]
struct Observation {
    id: usize,
    winner: u16,
    prefix_u16le_sha256: String,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    coarse_q15: Vec<i64>,
    fine_q15_by_original_id: Vec<i64>,
    rank_by_original_id: Vec<usize>,
}

#[derive(Deserialize)]
struct Observed {
    schema: String,
    projection_sha256: String,
    condition: String,
    checkpoint_sha256: String,
    vocab_perm: Vec<usize>,
    rows: Vec<Observation>,
}

#[derive(Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<State>,
    response_bytes: Vec<u8>,
}

#[derive(Deserialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
}

#[derive(Deserialize)]
struct State {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Debug, Serialize, Eq, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Preference {
    Own,
    Rival,
    Tie,
}

#[derive(Serialize)]
struct Score {
    id: u16,
    cell: usize,
    coarse: i64,
    fine: i64,
    rank: usize,
}

impl Score {
    fn preference(&self, other: &Score) -> Preference {
        let order = if self.cell == other.cell {
            self.fine.cmp(&other.fine)
        } else {
            self.coarse.cmp(&other.coarse)
        };
        match order {
            Ordering::Greater => Preference::Own,
            Ordering::Less => Preference::Rival,
            Ordering::Equal => Preference::Tie,
        }
    }

    fn margin(&self, other: &Score) -> i128 {
        if self.cell == other.cell {
            i128::from(self.fine) - i128::from(other.fine)
        } else {
            i128::from(self.coarse) - i128::from(other.coarse)
        }
    }
}

impl Observation {
    fn score(&self, id: u16, perm: &[usize]) -> Score {
        let index = usize::from(id);
        let cell = perm[index] / CELLS;
        Score {
            id,
            cell,
            coarse: self.coarse_q15[cell],
            fine: self.fine_q15_by_original_id[index],
            rank: self.rank_by_original_id[index],
        }
    }

    fn validate(&self, perm: &[usize]) -> Result<Vec<u16>> {
        require(
            self.coarse_q15.len() == CELLS
                && self.fine_q15_by_original_id.len() == VOCAB
                && self.rank_by_original_id.len() == VOCAB,
            "invalid observer vocabulary shape",
        )?;
        let mut ordered: Vec<_> = (1..VOCAB as u16).collect();
        ordered.sort_unstable_by_key(|&id| {
            let score = self.score(id, perm);
            (
                std::cmp::Reverse(score.coarse),
                score.cell,
                std::cmp::Reverse(score.fine),
                perm[usize::from(id)] % CELLS,
            )
        });
        require(
            self.winner == ordered[0]
                && self.rank_by_original_id[0] == 0
                && ordered
                    .iter()
                    .enumerate()
                    .all(|(rank, &id)| self.rank_by_original_id[usize::from(id)] == rank + 1),
            "observer election/rank does not match recorded scores and permutation",
        )?;
        Ok(ordered)
    }
}

#[derive(Serialize)]
struct Natural {
    exact: bool,
    first_error: Option<usize>,
    first_expected: Option<u16>,
    first_emitted: Option<u16>,
    eos: bool,
    early_eos: bool,
    eos_after_error: bool,
}

fn natural(capture: &Capture, target: &[u16]) -> Natural {
    let offset = first_divergent(&capture.emitted, target);
    let exact = capture.emitted == target && capture.stop == Stop::Eos;
    let first_expected = target.get(offset).copied();
    let first_emitted = capture.emitted.get(offset).copied();
    let eos = capture.stop == Stop::Eos;
    let early_eos = first_emitted == Some(EOS) && first_expected.is_some_and(lexical);
    Natural {
        exact,
        first_error: (!exact).then_some(offset),
        first_expected,
        first_emitted,
        eos,
        early_eos,
        eos_after_error: eos && !exact && !early_eos,
    }
}

fn unique<'a, T>(
    rows: impl Iterator<Item = (usize, &'a T)>,
    expected: usize,
) -> Result<BTreeMap<usize, &'a T>> {
    let rows: BTreeMap<_, _> = rows.collect();
    require(rows.len() == expected, "duplicate row IDs")?;
    Ok(rows)
}

fn validate_capture(
    capture: &Capture,
    prompt: &Prompt,
    tokenizer: &ByteBpeTokenizer,
) -> Result<()> {
    let lexical_ids = match (capture.emitted.split_last(), &capture.stop) {
        (Some((&EOS, prefix)), Stop::Eos) if capture.emitted.len() <= CAP => prefix,
        (Some(_), Stop::Cap) if capture.emitted.len() == CAP => capture.emitted.as_slice(),
        _ => return Err("invalid ordinary EOS or cap".into()),
    };
    require(
        capture.prefix_u16le_sha256 == ids_sha(&prompt.prefix)
            && lexical_ids.iter().all(|&id| lexical(id))
            && capture.state_boundaries.len() == lexical_ids.len() + 1
            && capture
                .state_boundaries
                .iter()
                .enumerate()
                .all(|(i, state)| state.tokens_seen == prompt.prefix.len() + i)
            && capture.response_bytes
                == tokenizer.decode_bytes(
                    &lexical_ids
                        .iter()
                        .copied()
                        .map(u32::from)
                        .collect::<Vec<_>>(),
                ),
        "ordinary response bytes or state boundaries do not match captured IDs",
    )
}

#[derive(Serialize)]
struct ProbeGrade {
    winner: u16,
    own: Score,
    rival: Score,
    space: Score,
    strongest_other: Score,
    preference: Preference,
    own_over_space: Preference,
    own_over_strongest_other: Preference,
    own_rival_margin: i128,
    own_space_margin: i128,
    own_strongest_other_margin: i128,
    ordinary_boundary_matched: bool,
}

fn grade_probe(
    probe: &Probe,
    obs: &Observation,
    perm: &[usize],
    space_id: u16,
    ordinary_boundary_matched: bool,
) -> Result<ProbeGrade> {
    require(
        (1..VOCAB as u16).contains(&probe.own)
            && (1..VOCAB as u16).contains(&probe.rival)
            && obs.prefix_u16le_sha256 == probe.prefix_u16le_sha256,
        "observer prefix mismatch or missing target ID",
    )?;
    let ordered = obs.validate(perm)?;
    let strongest = *ordered
        .iter()
        .find(|&&id| id != probe.own && id != probe.rival)
        .ok_or("missing strongest other token")?;
    let own = obs.score(probe.own, perm);
    let rival = obs.score(probe.rival, perm);
    let space = obs.score(space_id, perm);
    let other = obs.score(strongest, perm);
    Ok(ProbeGrade {
        winner: obs.winner,
        preference: own.preference(&rival),
        own_over_space: own.preference(&space),
        own_over_strongest_other: own.preference(&other),
        own_rival_margin: own.margin(&rival),
        own_space_margin: own.margin(&space),
        own_strongest_other_margin: own.margin(&other),
        own,
        rival,
        space,
        strongest_other: other,
        ordinary_boundary_matched,
    })
}

#[derive(Default, Serialize)]
struct ProbeSummary {
    pairs: usize,
    same_target_pairs: usize,
    original_strict_both: usize,
    exchanged_strict_both: usize,
    original_rank_both: usize,
    exchanged_rank_both: usize,
    own_winner_both: usize,
    own_strongest_other_strict_both: usize,
    own_space_strict_both: usize,
    winner_changed: usize,
    any_target_score_tie: usize,
    eos_vs_content_pairs: usize,
    ordinary_boundaries_matched: usize,
}

impl ProbeSummary {
    fn observe(&mut self, a: &ProbeGrade, b: &ProbeGrade) {
        self.pairs += 1;
        self.same_target_pairs += usize::from(a.own.id == a.rival.id);
        self.original_strict_both +=
            usize::from(a.preference == Preference::Own && b.preference == Preference::Own);
        self.exchanged_strict_both +=
            usize::from(a.preference == Preference::Rival && b.preference == Preference::Rival);
        self.original_rank_both +=
            usize::from(a.own.rank < a.rival.rank && b.own.rank < b.rival.rank);
        self.exchanged_rank_both +=
            usize::from(a.own.rank > a.rival.rank && b.own.rank > b.rival.rank);
        self.own_winner_both += usize::from(a.winner == a.own.id && b.winner == b.own.id);
        self.own_strongest_other_strict_both += usize::from(
            a.own_over_strongest_other == Preference::Own
                && b.own_over_strongest_other == Preference::Own,
        );
        self.own_space_strict_both +=
            usize::from(a.own_over_space == Preference::Own && b.own_over_space == Preference::Own);
        self.winner_changed += usize::from(a.winner != b.winner);
        self.any_target_score_tie +=
            usize::from(a.preference == Preference::Tie || b.preference == Preference::Tie);
        self.eos_vs_content_pairs += usize::from((a.own.id == EOS) != (a.rival.id == EOS));
        self.ordinary_boundaries_matched +=
            usize::from(a.ordinary_boundary_matched) + usize::from(b.ordinary_boundary_matched);
    }
}

#[derive(Default, Serialize)]
struct NaturalSummary {
    histories: usize,
    exact: usize,
    exact_pairs: usize,
    eos: usize,
    eos_first_error: usize,
    eos_after_error: usize,
    first_errors: BTreeMap<usize, usize>,
}

impl NaturalSummary {
    fn observe(&mut self, left: &Natural, right: &Natural) {
        self.exact_pairs += usize::from(left.exact && right.exact);
        for row in [left, right] {
            self.histories += 1;
            self.exact += usize::from(row.exact);
            self.eos += usize::from(row.eos);
            self.eos_first_error += usize::from(row.early_eos);
            self.eos_after_error += usize::from(row.eos_after_error);
            if let Some(offset) = row.first_error {
                *self.first_errors.entry(offset).or_default() += 1;
            }
        }
    }
}

fn validate_blind_projection(observer_pin: &str, blind_projection: &[u8]) -> Result<()> {
    require(
        observer_pin == sha(blind_projection),
        "observer blind boundary projection does not match pinned truth and plan",
    )
}

pub(super) fn grade(args: &[String]) -> Result<()> {
    let [tok, projection_file, truth_file, plan_file, plan_sha, observer_file, ordinary_file] =
        args
    else {
        return Err(
            "grade TOKENIZER PROJECTION TRUTH PROBES PROBES_SHA OBSERVER_JSON ORDINARY_JSONL"
                .into(),
        );
    };
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tok, TOKENIZER_SHA)?)
        .ok_or("invalid tokenizer")?;
    let plan: Plan = serde_json::from_slice(&pinned(plan_file, plan_sha)?)?;
    let projection: Document<Prompt> =
        serde_json::from_slice(&pinned(projection_file, &plan.projection_sha256)?)?;
    let truth: Document<Reference> =
        serde_json::from_slice(&pinned(truth_file, &plan.truth_sha256)?)?;
    let observer_bytes = fs::read(observer_file)?;
    let ordinary_bytes = fs::read(ordinary_file)?;
    let observed: Observed = serde_json::from_slice(&observer_bytes)?;
    let captures: Vec<Capture> = BufReader::new(ordinary_bytes.as_slice())
        .lines()
        .map(|line| Ok(serde_json::from_str(&line?)?))
        .collect::<Result<_>>()?;
    require(
        plan.schema == "uor-r4.4404-question-probes/1"
            && observed.schema == "uor-r4.4404-first-boundary-capture/2"
            && tokenizer.encode(" ") == [u32::from(plan.space)]
            && observed
                .vocab_perm
                .iter()
                .copied()
                .collect::<BTreeSet<_>>()
                .into_iter()
                .eq(0..VOCAB)
            && observed.vocab_perm.len() == VOCAB,
        "invalid plan or vocabulary permutation",
    )?;
    let refs = unique(truth.rows.iter().map(|r| (r.id, r)), truth.rows.len())?;
    let prompts = unique(
        projection.rows.iter().map(|r| (r.id, r)),
        projection.rows.len(),
    )?;
    let captures = unique(captures.iter().map(|r| (r.id, r)), captures.len())?;
    let obs = unique(observed.rows.iter().map(|r| (r.id, r)), observed.rows.len())?;
    let probes = unique(plan.rows.iter().map(|r| (r.id, r)), plan.rows.len())?;
    require(
        refs.keys().eq(captures.keys())
            && refs.keys().eq(prompts.keys())
            && probes.keys().eq(obs.keys())
            && probes.len() == 2 * refs.len(),
        "incomplete observer or ordinary roster",
    )?;
    let mut blind = Vec::new();
    let mut probe_rows = BTreeMap::new();
    let mut probe_summaries: BTreeMap<_, ProbeSummary> = BTreeMap::new();
    let mut report_rows = Vec::new();
    for (&id, probe) in &probes {
        let capture = captures
            .get(&probe.history_id)
            .ok_or("missing ordinary history")?;
        let reference = refs.get(&probe.history_id).ok_or("missing reference")?;
        let prompt = prompts.get(&probe.history_id).ok_or("missing prompt")?;
        let offset = match probe.site {
            Site::Opening => 0,
            Site::Divergence => first_divergent(&reference.original, &reference.exchanged),
        };
        require(
            probe.offset == offset
                && reference.original.get(offset) == Some(&probe.own)
                && reference.exchanged.get(offset) == Some(&probe.rival)
                && probe.partner_id == reference.partner_id
                && probe.pair == reference.pair
                && probe.domain == reference.domain
                && probe.cohort == reference.cohort,
            "probe metadata does not match pinned truth",
        )?;
        let mut prefix = prompt.prefix.clone();
        prefix.extend_from_slice(&reference.original[..offset]);
        require(
            ids_sha(&prefix) == probe.prefix_u16le_sha256,
            "probe plan prefix mismatch",
        )?;
        serde_json::to_writer(&mut blind, &json!({"id":id, "prefix":prefix}))?;
        writeln!(&mut blind)?;
        let agrees = capture.emitted.get(..probe.offset) == reference.original.get(..probe.offset)
            && capture.state_boundaries.get(probe.offset).is_some();
        if agrees {
            let state = &capture.state_boundaries[probe.offset];
            require(
                obs[&id].carry_i32le_sha256 == state.carry_i32le_sha256
                    && obs[&id].shift_hist_i32le_sha256 == state.shift_hist_i32le_sha256
                    && capture
                        .emitted
                        .get(probe.offset)
                        .is_none_or(|&next| next == obs[&id].winner),
                "ordinary and observer disagree on matching boundary",
            )?;
        }
        let result = grade_probe(probe, obs[&id], &observed.vocab_perm, plan.space, agrees)?;
        report_rows.push(json!({"probe":probe, "observation":&result}));
        require(
            probe_rows
                .insert((probe.history_id, probe.site), result)
                .is_none(),
            "duplicate probe history/site",
        )?;
    }
    validate_blind_projection(&observed.projection_sha256, &blind)?;
    for probe in probes.values() {
        if probe.history_id < probe.partner_id {
            let own = &probe_rows[&(probe.history_id, probe.site)];
            let partner = probe_rows
                .get(&(probe.partner_id, probe.site))
                .ok_or("missing paired probe")?;
            require(
                own.own.id == partner.rival.id && own.rival.id == partner.own.id,
                "paired probe targets do not swap",
            )?;
            probe_summaries
                .entry(format!("{}/{}/{:?}", probe.domain, probe.cohort, probe.site).to_lowercase())
                .or_default()
                .observe(own, partner);
        }
    }

    let mut ordinary = BTreeMap::new();
    let mut ordinary_summaries: BTreeMap<_, NaturalSummary> = BTreeMap::new();
    for (&id, capture) in &captures {
        let reference = refs[&id];
        validate_capture(capture, prompts[&id], &tokenizer)?;
        ordinary.insert(
            id,
            [
                natural(capture, &reference.original),
                natural(capture, &reference.exchanged),
            ],
        );
    }
    for reference in refs.values().filter(|row| row.id < row.partner_id) {
        for (index, assignment) in ["original", "exchanged"].into_iter().enumerate() {
            ordinary_summaries
                .entry(format!(
                    "{}/{}/{assignment}",
                    reference.domain, reference.cohort
                ))
                .or_default()
                .observe(
                    &ordinary[&reference.id][index],
                    &ordinary[&reference.partner_id][index],
                );
        }
    }
    let output = json!({
        "schema":"uor-r4.4404-question-grade/1",
        "probes_sha256":plan_sha,
        "observer_sha256":sha(&observer_bytes),
        "ordinary_sha256":sha(&ordinary_bytes),
        "checkpoint_sha256":observed.checkpoint_sha256,
        "condition":observed.condition,
        "probe_summaries":probe_summaries,
        "ordinary_summaries":ordinary_summaries,
        "probes":report_rows,
        "ordinary_original_then_exchanged":ordinary,
    });
    serde_json::to_writer_pretty(std::io::stdout().lock(), &output)?;
    println!();
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn planted(winner: u16, fine: Vec<i64>, perm: &[usize]) -> Observation {
        let mut ranked: Vec<_> = (1..VOCAB).collect();
        ranked.sort_unstable_by_key(|&id| {
            (
                perm[id] / CELLS,
                std::cmp::Reverse(fine[id]),
                perm[id] % CELLS,
            )
        });
        let mut ranks = vec![0; VOCAB];
        for (rank, id) in ranked.into_iter().enumerate() {
            ranks[id] = rank + 1;
        }
        Observation {
            id: 0,
            winner,
            prefix_u16le_sha256: ids_sha(&[0, 25]),
            carry_i32le_sha256: String::new(),
            shift_hist_i32le_sha256: String::new(),
            coarse_q15: vec![0; CELLS],
            fine_q15_by_original_id: fine,
            rank_by_original_id: ranks,
        }
    }

    fn row(own: u16, rival: u16, own_score: i64, rival_score: i64) -> Result<ProbeGrade> {
        // Place EOS and the content rival in the same cell with a nonidentity permutation.
        let mut perm: Vec<_> = (0..VOCAB).collect();
        perm.swap(1, 12);
        let mut fine = vec![0; VOCAB];
        fine[usize::from(own)] = own_score;
        fine[usize::from(rival)] = rival_score;
        let winner = if (own_score, std::cmp::Reverse(perm[usize::from(own)]))
            > (rival_score, std::cmp::Reverse(perm[usize::from(rival)]))
        {
            own
        } else {
            rival
        };
        let obs = planted(winner, fine, &perm);
        let probe = Probe {
            id: 0,
            history_id: 0,
            pair: 0,
            partner_id: 1,
            cohort: "control".to_owned(),
            domain: "planted".to_owned(),
            site: Site::Divergence,
            offset: 1,
            prefix_u16le_sha256: ids_sha(&[0, 25]),
            own,
            rival,
        };
        grade_probe(&probe, &obs, &perm, 2, false)
    }

    #[test]
    fn planted_positive_exchanged_and_ties_are_distinct() -> Result<()> {
        let mut summary = ProbeSummary::default();
        summary.observe(&row(1, 8, 3, 1)?, &row(8, 1, 3, 1)?);
        summary.observe(&row(1, 8, 1, 3)?, &row(8, 1, 1, 3)?);
        summary.observe(&row(1, 8, 2, 2)?, &row(8, 1, 2, 2)?);
        assert_eq!(summary.pairs, 3);
        assert_eq!(summary.eos_vs_content_pairs, 3);
        assert_eq!(summary.original_strict_both, 1);
        assert_eq!(summary.exchanged_strict_both, 1);
        assert_eq!(summary.any_target_score_tie, 1);
        assert_eq!(summary.own_winner_both, 1);
        assert_eq!(summary.own_space_strict_both, 3);
        Ok(())
    }

    #[test]
    fn cross_cell_coarse_tie_stays_a_tie_with_different_fine_scores() {
        let first = Score {
            id: 8,
            cell: 0,
            coarse: 17,
            fine: 200,
            rank: 3,
        };
        let second = Score {
            id: 80,
            cell: 1,
            coarse: 17,
            fine: 10,
            rank: 70,
        };
        assert_eq!(first.preference(&second), Preference::Tie);
        assert_eq!(first.margin(&second), 0);
        assert!(first.rank < second.rank);
    }

    #[test]
    fn blind_projection_pin_rejects_role_projection_and_changed_prefix() -> Result<()> {
        let blind = b"{\"id\":0,\"prefix\":[0,25]}\n";
        let role_projection = b"{\"rows\":[{\"id\":0,\"prefix\":[0,25]}]}";
        let substituted = b"{\"id\":0,\"prefix\":[0,26]}\n";
        validate_blind_projection(&sha(blind), blind)?;
        assert!(validate_blind_projection(&sha(role_projection), blind).is_err());
        assert!(validate_blind_projection(&sha(substituted), blind).is_err());
        Ok(())
    }

    #[test]
    fn first_divergence_retains_eos_against_content() {
        let a = [23, 25, EOS];
        let b = [23, 25, 36, EOS];
        let pos = first_divergent(&a, &b);
        assert_eq!(pos, 2);
        assert_eq!((a[pos], b[pos]), (EOS, 36));
        assert_eq!(a[..pos], b[..pos]);
    }

    #[test]
    fn natural_eos_categorization_distinguishes_prior_error() {
        let capture = Capture {
            id: 0,
            prefix_u16le_sha256: String::new(),
            emitted: vec![23, EOS],
            stop: Stop::Eos,
            state_boundaries: Vec::new(),
            response_bytes: Vec::new(),
        };
        let exact = natural(&capture, &[23, EOS]);
        assert!(exact.exact);
        let early = natural(&capture, &[23, 25, EOS]);
        assert!(early.early_eos && !early.eos_after_error);
        assert_eq!(early.first_error, Some(1));
        let wrong = natural(&capture, &[17, EOS]);
        assert!(!wrong.early_eos && wrong.eos_after_error);
        assert_eq!(wrong.first_error, Some(0));
    }
}
