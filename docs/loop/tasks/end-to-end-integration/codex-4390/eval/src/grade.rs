use super::*;
use uor_r4_native_vector::{
    butterfly_rotor::clamp_act,
    butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Prepared},
};

const CELLS: usize = 64;
const FINE: usize = 64;
const SPACE: u16 = 223;

#[derive(Deserialize)]
struct TapeAnswer {
    id: usize,
    pair: usize,
    side: String,
    prefix: Vec<u16>,
    expected: Vec<u16>,
}

#[derive(Deserialize)]
struct RoleAnswer {
    id: usize,
    pair: usize,
    side: String,
    role_messages: Vec<Turn>,
    original_target: String,
}

#[derive(Serialize)]
struct Rank {
    index: usize,
    score: i32,
    strictly_above: usize,
    other_ties: usize,
    native_rank: usize,
    strongest_other: usize,
    strongest_other_score: i32,
}

impl Rank {
    fn strict_first(&self) -> bool {
        self.strictly_above == 0 && self.other_ties == 0
    }
}

fn ordered(scores: &[Option<i32>]) -> Vec<(usize, i32)> {
    let mut entries: Vec<_> = scores
        .iter()
        .enumerate()
        .filter_map(|(index, score)| score.map(|score| (index, score)))
        .collect();
    entries.sort_unstable_by(|(a_i, a), (b_i, b)| b.cmp(a).then_with(|| a_i.cmp(b_i)));
    entries
}

fn rank(scores: &[Option<i32>], target: usize) -> Result<Rank> {
    let score = scores
        .get(target)
        .copied()
        .flatten()
        .ok_or("target not eligible")?;
    let entries = ordered(scores);
    let native_rank = entries
        .iter()
        .position(|&(index, _)| index == target)
        .ok_or("target rank missing")?
        + 1;
    let (strongest_other, strongest_other_score) = entries
        .iter()
        .copied()
        .find(|&(index, _)| index != target)
        .ok_or("no eligible rival")?;
    Ok(Rank {
        index: target,
        score,
        strictly_above: entries.iter().filter(|&&(_, value)| value > score).count(),
        other_ties: entries.iter().filter(|&&(_, value)| value == score).count() - 1,
        native_rank,
        strongest_other,
        strongest_other_score,
    })
}

fn dot(hidden: &[i32], row: &[i16]) -> i32 {
    let acc: i64 = hidden
        .iter()
        .zip(row)
        .map(|(&x, &w)| i64::from(x) * i64::from(w))
        .sum();
    let shift = ButterflyV4Model::head_dot_shift(hidden.len());
    clamp_act(((acc + (1i64 << (shift - 1))) >> shift) as i32)
}

struct Heads<'a> {
    model: &'a ButterflyV4Model,
    fine_hidden: &'a [i32],
    coarse: Vec<Option<i32>>,
    fine: BTreeMap<usize, Vec<Option<i32>>>,
}

impl<'a> Heads<'a> {
    fn new(model: &'a ButterflyV4Model, session: &'a ButterflyV4FastSession) -> Self {
        let coarse = (0..CELLS)
            .map(|cell| {
                let fst = cell * FINE;
                let eligible = model.vocab_inv[fst..fst + FINE]
                    .iter()
                    .any(|&id| id > 0 && usize::from(id) < model.cfg.vocab);
                eligible.then(|| {
                    let dim = model.cfg.dim;
                    dot(
                        session.last_hidden_coarse_q15(),
                        &model.coarse_centroids[cell * dim..(cell + 1) * dim],
                    )
                })
            })
            .collect();
        Self {
            model,
            fine_hidden: session.last_hidden_fine_q15(),
            coarse,
            fine: BTreeMap::new(),
        }
    }

    fn fine(&mut self, cell: usize) -> &[Option<i32>] {
        let dim = self.model.cfg.dim;
        self.fine.entry(cell).or_insert_with(|| {
            (cell * FINE..(cell + 1) * FINE)
                .map(|slot| {
                    let id = self.model.vocab_inv[slot];
                    (id > 0 && usize::from(id) < self.model.cfg.vocab).then(|| {
                        dot(
                            self.fine_hidden,
                            &self.model.readout_emb[slot * dim..(slot + 1) * dim],
                        )
                    })
                })
                .collect()
        })
    }

    fn winner(&mut self) -> Result<u16> {
        let cell = ordered(&self.coarse)
            .first()
            .ok_or("no eligible coarse cell")?
            .0;
        let fine = ordered(self.fine(cell))
            .first()
            .ok_or("no eligible fine entry")?
            .0;
        Ok(self.model.vocab_inv[cell * FINE + fine])
    }

    fn token(&mut self, id: u16) -> Result<TokenRank> {
        require(
            id != 0 && usize::from(id) < self.model.cfg.vocab,
            "invalid target ID",
        )?;
        let slot = usize::from(self.model.vocab_perm[usize::from(id)]);
        let cell = slot / FINE;
        let coarse = rank(&self.coarse, cell)?;
        let fine = rank(self.fine(cell), slot % FINE)?;
        let fine_rival_id = self.model.vocab_inv[cell * FINE + fine.strongest_other];
        Ok(TokenRank {
            id,
            coarse,
            fine,
            fine_rival_id,
        })
    }
}

#[derive(Serialize)]
struct TokenRank {
    id: u16,
    coarse: Rank,
    fine: Rank,
    fine_rival_id: u16,
}

impl TokenRank {
    fn strict_first(&self) -> bool {
        self.coarse.strict_first() && self.fine.strict_first()
    }
}

#[derive(Serialize)]
struct Readout {
    native_winner: u16,
    coarse_scores: Vec<Option<i32>>,
    fine_scores_by_cell: BTreeMap<usize, Vec<Option<i32>>>,
    own: Option<TokenRank>,
    partner: Option<TokenRank>,
    own_minus_partner_coarse: Option<i64>,
    own_minus_partner_fine_same_cell: Option<i64>,
}

fn readout(
    model: &ButterflyV4Model,
    session: &ButterflyV4FastSession,
    expected_winner: u16,
    own: Option<u16>,
    partner: Option<u16>,
) -> Result<Readout> {
    let mut heads = Heads::new(model, session);
    require(
        heads.winner()? == expected_winner,
        "independent eligible-rank winner differs from prepared greedy",
    )?;
    let own = own.map(|id| heads.token(id)).transpose()?;
    let partner = partner.map(|id| heads.token(id)).transpose()?;
    let comparator = own.as_ref().zip(partner.as_ref());
    let own_minus_partner_coarse =
        comparator.map(|(a, b)| i64::from(a.coarse.score) - i64::from(b.coarse.score));
    let own_minus_partner_fine_same_cell = comparator
        .filter(|(a, b)| a.coarse.index == b.coarse.index)
        .map(|(a, b)| i64::from(a.fine.score) - i64::from(b.fine.score));
    Ok(Readout {
        native_winner: expected_winner,
        coarse_scores: heads.coarse,
        fine_scores_by_cell: heads.fine,
        own,
        partner,
        own_minus_partner_coarse,
        own_minus_partner_fine_same_cell,
    })
}

#[derive(Serialize)]
struct FirstWrong {
    offset: usize,
    actual: Option<u16>,
    reference: Option<u16>,
}

#[derive(Serialize)]
struct ReferenceGrade {
    first_id_correct: bool,
    first_content_id_correct: bool,
    exact_ids_through_eos: bool,
    exact_bytes_through_eos: bool,
    first_wrong: Option<FirstWrong>,
}

fn first_wrong(actual: &[u16], reference: &[u16]) -> Option<FirstWrong> {
    (0..actual.len().max(reference.len())).find_map(|offset| {
        let actual = actual.get(offset).copied();
        let reference = reference.get(offset).copied();
        (actual != reference).then_some(FirstWrong {
            offset,
            actual,
            reference,
        })
    })
}

fn grade_reference(
    output: &Output,
    expected: &[u16],
    tokenizer: &ByteBpeTokenizer,
) -> ReferenceGrade {
    let reference_bytes = tokenizer.decode_bytes(
        &expected[..expected.len() - 1]
            .iter()
            .copied()
            .map(u32::from)
            .collect::<Vec<_>>(),
    );
    let content = |ids: &[u16]| ids.iter().copied().find(|&id| id > 1 && id != SPACE);
    ReferenceGrade {
        first_id_correct: output.emitted[0] == expected[0],
        first_content_id_correct: content(&output.emitted) == content(expected),
        exact_ids_through_eos: output.stop == Stop::Eos && output.emitted == expected,
        exact_bytes_through_eos: output.stop == Stop::Eos
            && output.response_bytes == reference_bytes,
        first_wrong: first_wrong(&output.emitted, expected),
    }
}

fn bound_state(session: &ButterflyV4FastSession, expected: &Boundary) -> bool {
    session.tokens_seen as usize == expected.tokens_seen
        && digest_words(
            session
                .carry
                .iter()
                .flatten()
                .map(|word| word.to_le_bytes()),
        ) == expected.carry_i32le_sha256
        && digest_words(
            session
                .shift_hist
                .iter()
                .flatten()
                .map(|word| word.to_le_bytes()),
        ) == expected.shift_hist_i32le_sha256
}

fn reference_after_space(expected: &[u16]) -> Option<u16> {
    (expected[0] == SPACE).then(|| expected[1])
}

#[derive(Serialize)]
struct SpaceRead {
    actual_prefix: bool,
    own_reference_has_space: bool,
    partner_reference_has_space: bool,
    scores: Readout,
}

#[derive(Serialize)]
struct SideGrade {
    id: usize,
    opening: Readout,
    after_reference_space: Option<SpaceRead>,
    own: ReferenceGrade,
    partner: ReferenceGrade,
}

fn side_grade(
    row: &Prefix,
    own: &[u16],
    partner: &[u16],
    output: &Output,
    raw: &ButterflyV4Model,
    prepared: &ButterflyV4Prepared,
    tokenizer: &ByteBpeTokenizer,
) -> Result<SideGrade> {
    let mut session = prepared.new_session();
    let mut next = 0;
    for &id in &row.prefix {
        next = prepared.step_greedy(id, &mut session)?;
    }
    require(
        next == output.emitted[0] && bound_state(&session, &output.state_boundaries[0]),
        "rank opener does not match ordinary and physical trace",
    )?;
    let opening = readout(raw, &session, next, Some(own[0]), Some(partner[0]))?;
    let own_after = reference_after_space(own);
    let partner_after = reference_after_space(partner);
    let actual_prefix = output.emitted.first() == Some(&SPACE);
    let after_reference_space = if actual_prefix || own_after.is_some() || partner_after.is_some() {
        let after = prepared.step_greedy(SPACE, &mut session)?;
        if actual_prefix {
            require(
                output.emitted.get(1) == Some(&after)
                    && bound_state(&session, &output.state_boundaries[1]),
                "rank after ordinary space does not match ordinary and physical trace",
            )?;
        }
        Some(SpaceRead {
            actual_prefix,
            own_reference_has_space: own_after.is_some(),
            partner_reference_has_space: partner_after.is_some(),
            scores: readout(
                raw,
                &session,
                after,
                own_after.or_else(|| actual_prefix.then_some(own[0])),
                partner_after.or_else(|| actual_prefix.then_some(partner[0])),
            )?,
        })
    } else {
        None
    };
    Ok(SideGrade {
        id: row.id,
        opening,
        after_reference_space,
        own: grade_reference(output, own, tokenizer),
        partner: grade_reference(output, partner, tokenizer),
    })
}

#[derive(Default, Serialize)]
struct Counts {
    pairs: usize,
    both_own_strict: usize,
    both_exchanged_strict: usize,
    both_own_first: usize,
    both_exchanged_first: usize,
    both_own_content: usize,
    both_exchanged_content: usize,
    both_own_exact_ids: usize,
    both_exchanged_exact_ids: usize,
    both_own_exact_bytes: usize,
    both_exchanged_exact_bytes: usize,
    own_first: usize,
    exchanged_first: usize,
    own_content: usize,
    exchanged_content: usize,
    own_exact_ids: usize,
    exchanged_exact_ids: usize,
    own_exact_bytes: usize,
    exchanged_exact_bytes: usize,
    natural_eos: usize,
    capped: usize,
    own_first_wrong_offsets: BTreeMap<usize, usize>,
    exchanged_first_wrong_offsets: BTreeMap<usize, usize>,
}

impl Counts {
    fn record(&mut self, a: &SideGrade, b: &SideGrade, output_a: &Output, output_b: &Output) {
        self.pairs += 1;
        self.both_own_strict += usize::from(
            a.opening.own.as_ref().is_some_and(TokenRank::strict_first)
                && b.opening.own.as_ref().is_some_and(TokenRank::strict_first),
        );
        self.both_exchanged_strict += usize::from(
            a.opening
                .partner
                .as_ref()
                .is_some_and(TokenRank::strict_first)
                && b.opening
                    .partner
                    .as_ref()
                    .is_some_and(TokenRank::strict_first),
        );
        self.both_own_first += usize::from(a.own.first_id_correct && b.own.first_id_correct);
        self.both_exchanged_first +=
            usize::from(a.partner.first_id_correct && b.partner.first_id_correct);
        self.both_own_content +=
            usize::from(a.own.first_content_id_correct && b.own.first_content_id_correct);
        self.both_exchanged_content +=
            usize::from(a.partner.first_content_id_correct && b.partner.first_content_id_correct);
        self.both_own_exact_ids +=
            usize::from(a.own.exact_ids_through_eos && b.own.exact_ids_through_eos);
        self.both_exchanged_exact_ids +=
            usize::from(a.partner.exact_ids_through_eos && b.partner.exact_ids_through_eos);
        self.both_own_exact_bytes +=
            usize::from(a.own.exact_bytes_through_eos && b.own.exact_bytes_through_eos);
        self.both_exchanged_exact_bytes +=
            usize::from(a.partner.exact_bytes_through_eos && b.partner.exact_bytes_through_eos);
        for (row, output) in [(a, output_a), (b, output_b)] {
            self.own_first += usize::from(row.own.first_id_correct);
            self.exchanged_first += usize::from(row.partner.first_id_correct);
            self.own_content += usize::from(row.own.first_content_id_correct);
            self.exchanged_content += usize::from(row.partner.first_content_id_correct);
            self.own_exact_ids += usize::from(row.own.exact_ids_through_eos);
            self.exchanged_exact_ids += usize::from(row.partner.exact_ids_through_eos);
            self.own_exact_bytes += usize::from(row.own.exact_bytes_through_eos);
            self.exchanged_exact_bytes += usize::from(row.partner.exact_bytes_through_eos);
            self.natural_eos += usize::from(output.stop == Stop::Eos);
            self.capped += usize::from(output.stop == Stop::Cap);
            if let Some(error) = &row.own.first_wrong {
                *self
                    .own_first_wrong_offsets
                    .entry(error.offset)
                    .or_default() += 1;
            }
            if let Some(error) = &row.partner.first_wrong {
                *self
                    .exchanged_first_wrong_offsets
                    .entry(error.offset)
                    .or_default() += 1;
            }
        }
    }
}

struct Answers {
    targets: Vec<TapeAnswer>,
    pairs: BTreeMap<usize, Vec<usize>>,
    prior_verbatim: BTreeSet<usize>,
}

fn answers(
    tape_path: &str,
    roles_path: &str,
    projection: &Projection,
    tokenizer: &ByteBpeTokenizer,
) -> Result<Answers> {
    let tape: Vec<TapeAnswer> = rows(tape_path, TAPE)?;
    let roles: Vec<RoleAnswer> = rows(roles_path, ROLES)?;
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let mut pairs = BTreeMap::<usize, Vec<usize>>::new();
    let mut prior_verbatim = BTreeSet::new();
    for (index, ((row, history), projected)) in
        tape.iter().zip(&roles).zip(&projection.rows).enumerate()
    {
        require(
            row.id == projected.id
                && row.id == history.id
                && row.pair == history.pair
                && row.side == history.side
                && row.prefix == projected.prefix
                && row.expected.len() >= 2
                && row.expected.last() == Some(&1)
                && row.expected[..row.expected.len() - 1]
                    .iter()
                    .all(|&id| id > 1 && usize::from(id) < VOCAB),
            "missing annotation identity or malformed answer",
        )?;
        let mut messages: Vec<_> = history
            .role_messages
            .iter()
            .map(|turn| Message {
                role: &turn.role,
                content: &turn.content,
            })
            .collect();
        messages.push(Message {
            role: "assistant",
            content: &history.original_target,
        });
        let completed = encoder.encode_document(&messages);
        require(
            completed.emitted_turns == messages.len()
                && completed.special_token_occurrences == 0
                && completed.tokens.into_iter().eq(row
                    .prefix
                    .iter()
                    .chain(&row.expected)
                    .copied()
                    .map(u32::from)),
            "human gold does not reproduce exact answer IDs",
        )?;
        pairs.entry(row.pair).or_default().push(index);
        if history
            .role_messages
            .iter()
            .any(|turn| turn.role == "assistant" && turn.content == history.original_target)
        {
            prior_verbatim.insert(row.pair);
        }
    }
    require(
        pairs.len() == ROWS / 2 && prior_verbatim.len() == 1,
        "pair/carryover census mismatch",
    )?;
    for pairs in pairs.values_mut() {
        pairs.sort_by(|&x, &y| tape[x].side.cmp(&tape[y].side));
        require(
            pairs.len() == 2
                && tape[pairs[0]].side == "A"
                && tape[pairs[1]].side == "B"
                && tape[pairs[0]].expected[0] != tape[pairs[1]].expected[0],
            "cohort has invalid pair or same opening ID",
        )?;
    }
    Ok(Answers {
        targets: tape,
        pairs,
        prior_verbatim,
    })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn grade(
    go: &str,
    pin: &str,
    tokenizer_path: &str,
    tape: &str,
    roles: &str,
    projection_path: &str,
    checkpoint_root: &str,
    ordinary_root: &str,
    physical_root: &str,
    result: &str,
) -> Result<()> {
    let release = release(go, pin)?;
    let projection = projection(projection_path, &release.projection_sha256)?;
    let tokenizer = tokenizer(tokenizer_path)?;
    require(
        tokenizer.decode_bytes(&[u32::from(SPACE)]) == b" ",
        "wrong standalone space ID",
    )?;
    let mut ordinary = BTreeMap::new();
    let mut parity = BTreeMap::new();
    for arm in ARMS {
        let bind = |path: &Path, backend: (&str, &str)| {
            read_capture(
                path,
                pin,
                &release.checkpoints[arm],
                &projection,
                &release.projection_sha256,
                backend,
                &tokenizer,
            )
        };
        let ordinary_path = arm_file(ordinary_root, arm, "capture.json");
        let device_path = arm_file(physical_root, arm, "capture.json");
        let left = bind(&ordinary_path, (ORDINARY, &release.chat_sha256))?;
        let right = bind(&device_path, (PHYSICAL, &release.physical_sha256))?;
        require(
            left.rows == right.rows,
            "ordinary and physical disagree; no grades run",
        )?;
        let boundaries: usize = left.rows.iter().map(|row| row.state_boundaries.len()).sum();
        parity.insert(
            arm,
            serde_json::json!({
                "rows": left.rows.len(), "boundaries": boundaries,
                "ordinary_sha256": digest(&fs::read(&ordinary_path)?),
                "physical_sha256": digest(&fs::read(&device_path)?),
            }),
        );
        ordinary.insert(arm, left);
    }
    let answers = answers(tape, roles, &projection, &tokenizer)?;
    let dir = Path::new(result);
    fs::create_dir(dir)?;
    let mut summary = BTreeMap::new();
    let mut frozen_identity = None;
    for arm in ARMS {
        let path = arm_file(checkpoint_root, arm, "model.uorbfy04");
        let model = model(
            path.to_str().ok_or("non-UTF8 model path")?,
            &release.checkpoints[arm],
        )?;
        match &frozen_identity {
            None => {
                frozen_identity =
                    Some((model.cfg, model.vocab_perm.clone(), model.vocab_inv.clone()))
            }
            Some((cfg, perm, inv)) => require(
                model.cfg == *cfg && &model.vocab_perm == perm && &model.vocab_inv == inv,
                "trained checkpoint changed configuration or permutation",
            )?,
        }
        let prepared = ButterflyV4Prepared::from_model(&model)?;
        let mut count_all = Counts::default();
        let mut count_clean = Counts::default();
        let captures = &ordinary[arm].rows;
        let mut pair_rows = BTreeMap::new();
        for (&pair, rows) in &answers.pairs {
            let (a, b) = (rows[0], rows[1]);
            let own_a = &answers.targets[a].expected;
            let own_b = &answers.targets[b].expected;
            let left = side_grade(
                &projection.rows[a],
                own_a,
                own_b,
                &captures[a],
                &model,
                &prepared,
                &tokenizer,
            )?;
            let right = side_grade(
                &projection.rows[b],
                own_b,
                own_a,
                &captures[b],
                &model,
                &prepared,
                &tokenizer,
            )?;
            count_all.record(&left, &right, &captures[a], &captures[b]);
            let prior_verbatim = answers.prior_verbatim.contains(&pair);
            if !prior_verbatim {
                count_clean.record(&left, &right, &captures[a], &captures[b]);
            }
            pair_rows.insert(
                pair,
                serde_json::json!({
                    "prior_verbatim": prior_verbatim, "a": left, "b": right,
                }),
            );
        }
        write_json(&dir.join(format!("{arm}.pairs.json")), &pair_rows)?;
        summary.insert(
            arm,
            serde_json::json!({
                "all": count_all, "without_prior_verbatim": count_clean,
                "checkpoint_sha256": release.checkpoints[arm], "checkpoint_step": model.step,
            }),
        );
    }
    write_json(
        &dir.join("summary.json"),
        &serde_json::json!({
            "schema": "uor-r4.4390-grade/1",
            "release_sha256": pin,
            "projection_sha256": release.projection_sha256,
            "parity": parity,
            "by_arm": summary,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tie_uses_native_ordinal_but_is_not_strict() {
        let scores = [Some(99), None, Some(99), Some(39)];
        let first = rank(&scores, 0).unwrap();
        assert_eq!(
            (first.strictly_above, first.other_ties, first.native_rank),
            (0, 1, 1)
        );
        assert!(!first.strict_first());
        let other = rank(&scores, 2).unwrap();
        assert_eq!(other.strongest_other, 0);
        assert_eq!(other.native_rank, 2);
        assert!(rank(&scores, 1).is_err());
    }

    #[test]
    fn strongest_third_site_blocks_partner_only_win() {
        let scores = [Some(110), Some(120), Some(130)];
        let target = rank(&scores, 1).unwrap();
        assert_eq!(target.strongest_other, 2);
        assert_eq!(target.native_rank, 2);
        assert!(!target.strict_first());
    }

    #[test]
    fn first_wrong_preserves_space_and_unemitted_eos() {
        let space = first_wrong(&[SPACE, 12, 1], &[12, 1]).unwrap();
        assert_eq!(
            (space.offset, space.actual, space.reference),
            (0, Some(SPACE), Some(12))
        );
        let truncated = first_wrong(&[12], &[12, 1]).unwrap();
        assert_eq!(
            (truncated.offset, truncated.actual, truncated.reference),
            (1, None, Some(1))
        );
        assert!(first_wrong(&[12, 1], &[12, 1]).is_none());
    }

    #[test]
    fn assisted_space_requires_the_reference_space_and_preserves_eos() {
        assert_eq!(reference_after_space(&[SPACE, 1]), Some(1));
        assert_eq!(reference_after_space(&[73, SPACE, 1]), None);
    }
}
