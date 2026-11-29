const RECONCILE: &str = "6b33890c45fa8beef0c9c22a9e9eb67e83a1ebb591965c0cdf5b23938ec0eee6";
const CANDIDATES: &str = "971820aa634ca3bb97858ecdd39ec10881e51dc7a9704f2952cb9951fd4a0cbd";
const RELEASED: &str = "b64ccfdf68a2440b86908b7f6de7fa2218f953a5a5f61a1f1669fb59f80254a0";
const RELEASED_PROJECTION: &str =
    "3755e47496c5eb59d092c19b4e2cba9950772adef53626673ccdc36a2f74e6d5";
const PICKS: [&str; 2] = [
    "12c00d390693a1f41215a3c8995cf057fdc446ebe04cd1d32f3a8a65027bc9ba",
    "0971efa554486337e5d61f4a45d8bb161ce017df22f907a94cbb660ce0ff4196",
];

#[derive(Deserialize)]
struct Candidate {
    group: SourceGroup,
    original_ids_per_prompt: usize,
    target_ids_including_eos: usize,
    source_positions_in_original_prompt: [Vec<usize>; 2],
}

#[derive(Deserialize)]
struct Approval {
    accepted_pairs: usize,
    accepted_edit_directions: usize,
    accepted: Vec<ApprovedPair>,
}

#[derive(Deserialize)]
struct ApprovedPair {
    pair_id: String,
    original_ids_per_prompt: usize,
    source_widths: [usize; 2],
    source_start_gap: usize,
    answer_ids_including_eos: usize,
    span_entirely_before_final_64: [bool; 2],
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Eq)]
struct Timing {
    source_kv_t: [Vec<usize>; 2],
    target_token_t: Vec<usize>,
    next_id_input_t: Vec<usize>,
    eos_token_t: usize,
    eos_input_t: usize,
    eos_mask: Vec<u8>,
}

#[derive(Serialize)]
struct FrozenRow {
    id: usize,
    pair_id: String,
    edition: usize,
    question_slot: usize,
    question_source_id: String,
    prompt: Prompt,
    input_ids: Vec<u16>,
    target_ids: Vec<u16>,
    response_mask: Vec<u8>,
    timing: Timing,
    prefix_u16le_sha256: String,
    final_64_u16le_sha256: String,
    question_swap_row_id: usize,
    same_question_edition_row_ids: [usize; 3],
}

#[derive(Serialize)]
struct LaneRef {
    row_id: usize,
    asked_source_slot: usize,
    rival_source_slot: usize,
}

#[derive(Serialize)]
struct EditBlock {
    pair_id: String,
    edited_source_slot: usize,
    lanes: [LaneRef; 4],
}

fn time_inputs(
    prefix: &[u16],
    input: &[u16],
    mask: &[u8],
    target: &[u16],
    sites: [Vec<usize>; 2],
) -> Result<Timing> {
    let n = prefix.len();
    need(
        n > 64 && !target.is_empty() && input.len() == n + target.len(),
        "invalid time shape",
    )?;
    need(
        input.starts_with(prefix) && input[n..] == *target,
        "prefix or target identity mismatch",
    )?;
    need(
        input.last() == Some(&1) && !input[..input.len() - 1].contains(&1),
        "exactly one terminal natural EOS required",
    )?;
    need(
        mask.len() == input.len() && mask.iter().enumerate().all(|(i, &m)| m == u8::from(i >= n)),
        "response mask does not supervise exactly the target including EOS",
    )?;
    need(
        sites.iter().all(|s| {
            s.len() == 4 && s.windows(2).all(|p| p[0] + 1 == p[1]) && s[0] > 0 && s[3] < n - 64
        }) && sites[0][3] < sites[1][0],
        "source sites overlap, are noncontiguous, or enter final 64",
    )?;
    let eos_token_t = input.len() - 1;
    Ok(Timing {
        source_kv_t: sites,
        target_token_t: (n..input.len()).collect(),
        next_id_input_t: (n - 1..eos_token_t).collect(),
        eos_token_t,
        eos_input_t: eos_token_t - 1,
        eos_mask: (0..input.len())
            .map(|t| u8::from(t == eos_token_t))
            .collect(),
    })
}

fn verify_time(actual: &Timing, expected: &Timing) -> Result<()> {
    need(
        actual.source_kv_t == expected.source_kv_t,
        "wrong source K/V positions",
    )?;
    need(actual == expected, "wrong absolute next-ID or EOS times")
}

fn finite_controls() -> Result<()> {
    let prefix = [2; 84];
    let input = [prefix.as_slice(), &[9, 1]].concat();
    let mask = [[0; 84].as_slice(), &[1, 1]].concat();
    let sites = [vec![1, 2, 3, 4], vec![10, 11, 12, 13]];
    let good = time_inputs(&prefix, &input, &mask, &[9, 1], sites.clone())?;
    verify_time(&good, &good)?;
    need(
        good.next_id_input_t == [83, 84] && good.eos_token_t == 85,
        "fixture time premise",
    )?;
    let mut wrong = good.clone();
    wrong.source_kv_t[0].iter_mut().for_each(|p| *p += 1);
    need(
        verify_time(&wrong, &good).is_err(),
        "wrong-position fixture accepted",
    )?;
    let mut wrong = good.clone();
    wrong.next_id_input_t[0] += 1;
    need(
        verify_time(&wrong, &good).is_err(),
        "wrong-time fixture accepted",
    )?;
    need(
        time_inputs(&prefix, &input[..85], &mask[..85], &[9], sites.clone()).is_err(),
        "missing-EOS fixture accepted",
    )?;
    let mut unsupervised_eos = mask.clone();
    unsupervised_eos[85] = 0;
    need(
        time_inputs(&prefix, &input, &unsupervised_eos, &[9, 1], sites).is_err(),
        "unsupervised-EOS fixture accepted",
    )
}

fn question_window(
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    text: &str,
    passage: &str,
) -> Result<Range<usize>> {
    let (encoded, user) = encoder.encode_assistant_prefix_with_user_range(&[Message {
        role: "user",
        content: text,
    }]);
    let user = user.ok_or("missing ordinary user range")?;
    let separator = 1 + passage.len();
    let mut byte = 0;
    let mut start = None;
    for i in user.clone() {
        if byte == separator {
            start = Some(i);
        }
        byte += tok.decode_bytes(&[encoded.tokens[i]]).len();
    }
    need(byte == 1 + text.len(), "ordinary user byte extent differs")?;
    Ok(start.ok_or("token straddles passage/question boundary")?..user.end)
}

fn verify_edit(group: &SourceGroup) -> Result<()> {
    group.validate()?;
    let q = &group.questions[group.edited_slot];
    let before = q.answer.as_bytes();
    let after = q.edited_answer.as_bytes();
    need(
        before.len() == 4
            && after.len() == 4
            && before.iter().chain(after).all(u8::is_ascii_digit)
            && before[..3] == after[..3]
            && before[3].abs_diff(after[3]) == 1
            && group.passage.len() == group.edited_passage.len()
            && group
                .passage
                .bytes()
                .zip(group.edited_passage.bytes())
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(i, _)| i)
                .eq([q.start + 3]),
        "edition does not change exactly the nominated final date digit",
    )
}

fn positions(
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    text: &str,
    prefix: &[u16],
    group: &SourceGroup,
) -> Result<[Vec<usize>; 2]> {
    let byte_spans = group.questions.each_ref().map(|q| q.start..q.end);
    Ok(
        fact_distances(tok, encoder, text, prefix, byte_spans)?.map(|s| {
            s.into_iter()
                .map(|distance| prefix.len() - 1 - distance)
                .collect()
        }),
    )
}

fn cook_pair(
    approved: &ApprovedPair,
    candidates: &[Candidate],
    tok: &ByteBpeTokenizer,
    encoder: &DialogueEncoder<'_>,
    rows: &mut Vec<FrozenRow>,
    blocks: &mut Vec<EditBlock>,
    prior: &[SourceGroup],
    prior_prefixes: &BTreeSet<String>,
    seen: &mut [BTreeSet<String>; 4],
) -> Result<serde_json::Value> {
    let reference = candidates
        .iter()
        .find(|c| c.group.id == approved.pair_id)
        .ok_or("approved pair absent in sealed census")?;
    let mut records: Vec<_> = candidates
        .iter()
        .filter(|c| {
            c.group.questions.each_ref().map(|q| &q.id)
                == reference.group.questions.each_ref().map(|q| &q.id)
        })
        .collect();
    records.sort_by_key(|c| c.group.edited_slot);
    let [early, late] = records.as_slice() else {
        return Err("missing edit direction".into());
    };
    let (a, b) = (&early.group, &late.group);
    verify_edit(a)?;
    verify_edit(b)?;
    need(
        a.edited_slot == 0
            && b.edited_slot == 1
            && a.article == b.article
            && a.paragraph_index == b.paragraph_index
            && a.passage == b.passage
            && a.questions.iter().zip(&b.questions).all(|(l, r)| {
                l.id == r.id
                    && l.question == r.question
                    && l.answer == r.answer
                    && l.start == r.start
                    && l.end == r.end
                    && l.start == l.edited_start
                    && l.end == l.edited_end
                    && r.start == r.edited_start
                    && r.end == r.edited_end
            }),
        "edit directions do not share one authenticated two-question original",
    )?;
    need(
        early.original_ids_per_prompt == approved.original_ids_per_prompt
            && late.original_ids_per_prompt == approved.original_ids_per_prompt
            && early.target_ids_including_eos == approved.answer_ids_including_eos
            && late.target_ids_including_eos == approved.answer_ids_including_eos
            && approved.source_widths == [4, 4]
            && approved.span_entirely_before_final_64 == [true, true]
            && early.source_positions_in_original_prompt
                == late.source_positions_in_original_prompt,
        "census and reconciled geometry disagree",
    )?;
    need(
        prior.iter().any(|g| g.article == a.article) && seen[0].insert(normalize(&a.article)),
        "article absent from released whitelist or duplicated in fixture",
    )?;
    for q in &a.questions {
        need(
            seen[2].insert(q.id.clone())
                && seen[3].insert(normalize(&q.question))
                && prior
                    .iter()
                    .flat_map(|g| &g.questions)
                    .all(|p| p.id != q.id && normalize(&p.question) != normalize(&q.question)),
            "question overlaps a released or selected fixture question",
        )?;
    }
    let base = rows.len();
    let mut windows = Vec::new();
    for (edition, (group, passage)) in [
        (a, &a.passage),
        (a, &a.edited_passage),
        (b, &b.edited_passage),
    ]
    .into_iter()
    .enumerate()
    {
        need(
            seen[1].insert(normalize(passage))
                && prior.iter().all(|p| {
                    normalize(&p.passage) != normalize(passage)
                        && normalize(&p.edited_passage) != normalize(passage)
                }),
            "passage overlaps a released or selected fixture passage",
        )?;
        for (slot, q) in group.questions.iter().enumerate() {
            let text = message(passage, &q.question);
            let prefix = boundary(encoder, &text)?;
            let id = rows.len();
            let answer = if edition == 0 {
                &q.answer
            } else {
                &q.edited_answer
            };
            let (lane, target) = full(tok, encoder, id, &text, &prefix, answer)?;
            let sites = positions(tok, encoder, &text, &prefix, group)?;
            need(
                prefix.len() == approved.original_ids_per_prompt
                    && target.len() == approved.answer_ids_including_eos
                    && sites == early.source_positions_in_original_prompt
                    && sites[1][0] - sites[0][0] == approved.source_start_gap,
                "ordinary original IDs disagree with certified source geometry",
            )?;
            let timing = time_inputs(
                &prefix,
                &lane.input_ids,
                &lane.response_mask,
                &target,
                sites,
            )?;
            let prefix_u16le_sha256 = ids_sha(&prefix);
            need(
                !prior_prefixes.contains(&prefix_u16le_sha256),
                "prompt overlaps released TRAIN",
            )?;
            let final_64_u16le_sha256 = ids_sha(&prefix[prefix.len() - 64..]);
            windows.push(question_window(tok, encoder, &text, passage)?);
            rows.push(FrozenRow {
                id,
                pair_id: approved.pair_id.clone(),
                edition,
                question_slot: slot,
                question_source_id: q.id.clone(),
                prefix_u16le_sha256,
                final_64_u16le_sha256,
                prompt: Prompt {
                    id,
                    prefix,
                    messages: [Turn {
                        role: "user".into(),
                        content: text,
                    }],
                },
                input_ids: lane.input_ids,
                target_ids: target,
                response_mask: lane.response_mask,
                timing,
                question_swap_row_id: base + 2 * edition + (slot ^ 1),
                same_question_edition_row_ids: [base + slot, base + 2 + slot, base + 4 + slot],
            });
        }
    }
    let pair = &rows[base..];
    let window = &windows[0];
    need(
        windows.iter().all(|w| w == window),
        "question window drifts across fixture",
    )?;
    for edition in 0..3 {
        let [l, r] = [&pair[2 * edition], &pair[2 * edition + 1]];
        need(
            l.prompt.prefix[..window.start] == r.prompt.prefix[..window.start]
                && l.prompt.prefix[window.end..] == r.prompt.prefix[window.end..]
                && l.prompt.prefix[window.clone()] != r.prompt.prefix[window.clone()]
                && l.target_ids != r.target_ids
                && l.timing == r.timing,
            "question swap changed passage/framing/time or collapsed alternatives",
        )?;
    }
    for edited_slot in 0..2 {
        let edited_base = 2 * (edited_slot + 1);
        for slot in 0..2 {
            let (before, after) = (&pair[slot], &pair[edited_base + slot]);
            let different: Vec<_> = before
                .prompt
                .prefix
                .iter()
                .zip(&after.prompt.prefix)
                .enumerate()
                .filter_map(|(i, (l, r))| (l != r).then_some(i))
                .collect();
            let n = before.prompt.prefix.len();
            need(
                !different.is_empty()
                    && different
                        .iter()
                        .all(|t| before.timing.source_kv_t[edited_slot].contains(t))
                    && before.prompt.prefix[n - 64..] == after.prompt.prefix[n - 64..]
                    && (before.target_ids != after.target_ids) == (slot == edited_slot)
                    && before.timing == after.timing,
                "edition changes another region, answer, final 64, or supervision schedule",
            )?;
        }
        let lanes = std::array::from_fn(|idx| {
            let slot = idx % 2;
            let row = idx / 2 * edited_base + slot;
            LaneRef {
                row_id: pair[row].id,
                asked_source_slot: slot,
                rival_source_slot: slot ^ 1,
            }
        });
        let exposure = |asked: bool| {
            let mut sites_by_time = Vec::new();
            for lane in &lanes {
                let row = &rows[lane.row_id];
                let slot = if asked {
                    lane.asked_source_slot
                } else {
                    lane.rival_source_slot
                };
                for &site in &row.timing.source_kv_t[slot] {
                    for &t in &row.timing.next_id_input_t {
                        sites_by_time.push((row.edition, site, t));
                    }
                }
            }
            sites_by_time.sort_unstable();
            sites_by_time
        };
        need(
            exposure(true) == exposure(false),
            "requested/rival treatment position-time exposure differs",
        )?;
        blocks.push(EditBlock {
            pair_id: approved.pair_id.clone(),
            edited_source_slot: edited_slot,
            lanes,
        });
    }
    Ok(
        val!({"pair_id": approved.pair_id, "unique_rows": pair.len(),
        "prompt_ids": approved.original_ids_per_prompt, "question_ids": window.len(),
        "target_ids_including_eos": approved.answer_ids_including_eos,
        "source_kv_t": pair[0].timing.source_kv_t, "source_start_gap": approved.source_start_gap,
        "next_id_input_t": pair[0].timing.next_id_input_t, "eos_token_t": pair[0].timing.eos_token_t,
        "eos_input_t": pair[0].timing.eos_input_t, "same_question_final_64_equalities": 4}),
    )
}

pub fn freeze() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [token, reconcile, candidates, released, released_projection, out] = &args[..] else {
        return Err("usage: freeze TOKENIZER RECONCILE CANDIDATES RELEASED_TRAIN RELEASED_PROJECTION NEW_PACKET".into());
    };
    finite_controls()?;
    let tok = tokenizer(token)?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    let approved: Approval = read(&pinned(Path::new(reconcile), RECONCILE)?)?;
    let candidates: Vec<Candidate> = lines(&pinned(Path::new(candidates), CANDIDATES)?)?;
    let prior: Vec<SourceGroup> = lines(&pinned(Path::new(released), RELEASED)?)?;
    let prior_prompts: Projection = read(&pinned(
        Path::new(released_projection),
        RELEASED_PROJECTION,
    )?)?;
    need(
        approved.accepted_pairs == 2
            && approved.accepted_edit_directions == 4
            && approved
                .accepted
                .iter()
                .map(|a| a.pair_id.as_str())
                .eq(PICKS)
            && candidates.len() == 14
            && prior.len() == 24
            && prior_prompts.rows.len() == 96
            && prior_prompts.tokenizer_sha256 == TOKENIZER,
        "sealed fixture input scope differs",
    )?;
    let prior_prefixes = prior_prompts
        .rows
        .iter()
        .map(|p| ids_sha(&p.prefix))
        .collect();
    let mut rows = Vec::new();
    let mut blocks = Vec::new();
    let mut seen = std::array::from_fn(|_| BTreeSet::new());
    let mut pairs = Vec::new();
    for pick in &approved.accepted {
        pairs.push(cook_pair(
            pick,
            &candidates,
            &tok,
            &encoder,
            &mut rows,
            &mut blocks,
            &prior,
            &prior_prefixes,
            &mut seen,
        )?);
    }
    need(
        rows.len() == 12
            && blocks.len() == 4
            && rows
                .iter()
                .map(|r| &r.prefix_u16le_sha256)
                .collect::<BTreeSet<_>>()
                .len()
                == 12
            && rows
                .iter()
                .map(|r| (r.pair_id.as_str(), r.edition, r.question_slot))
                .collect::<BTreeSet<_>>()
                .len()
                == 12,
        "duplicate or missing unique history",
    )?;
    let unique = jsonl(&rows)?;
    let treatment = json(
        &val!({"schema":"uor-r4.4411-natural-credit-treatment-projection/1",
        "ordinary_histories":12,"edition_blocks":4,"lane_references":16,"blocks":blocks}),
    )?;
    let receipt = json(&val!({"schema":"uor-r4.4411-natural-credit-packet/1",
        "literal_role_protocol":protocol.identity()?,
        "inputs":{"reconcile_sha256":RECONCILE,"candidates_sha256":CANDIDATES,
            "released_train_sha256":RELEASED,"released_projection_sha256":RELEASED_PROJECTION,
            "tokenizer_sha256":TOKENIZER},
        "unique_ordinary_histories":rows.len(),"treatment_blocks":blocks.len(),"treatment_lane_references":16,
        "unique_eos":rows.len(),"unique_supervised_ids":rows.iter().map(|r| r.target_ids.len()).sum::<usize>(),
        "treatment_supervised_ids":96, "treatment_eos":16, "exact_position_time_opportunities_per_arm":384,
        "source_passage_or_question_or_prompt_overlap_with_released_train":0,
        "synthetic_controls":{"wrong_source_position_refused":true,"wrong_loss_input_time_refused":true,
            "missing_eos_refused":true,"unmasked_eos_refused":true},
        "pairs":pairs,"unique_histories_sha256":sha(&unique),"treatment_projection_sha256":sha(&treatment)}))?;
    let out = Path::new(out);
    fs::create_dir(out)?;
    let mut manifest = String::new();
    for (name, bytes) in [
        ("unique-histories.jsonl", unique),
        ("treatment-projection.json", treatment),
        ("receipt.json", receipt),
    ] {
        create(&out.join(name), &bytes)?;
        manifest.push_str(&format!("{}  {name}\n", sha(&bytes)));
    }
    create(&out.join("members.sha256"), manifest.as_bytes())?;
    create(
        &out.join("SEALED"),
        format!("{}  members.sha256\n", sha(manifest.as_bytes())).as_bytes(),
    )
}
