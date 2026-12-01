use super::*;

fn source(position: usize, original_id: u16, same_id_ordinal: usize) -> Route {
    Route::Source {
        position,
        original_id,
        same_id_ordinal,
    }
}

#[test]
fn duplicate_id_sites_are_distinct_addresses() {
    let ids = vec![0, 8, 6, 8, 9, 11];
    let input = Input {
        id: String::new(),
        messages: Vec::new(),
        prefix_sha256: prefix_digest(&ids),
        prefix_ids: ids,
        user_bounds: [1, 5],
    };
    assert!(check_address(source(1, 8, 0), &input).is_ok());
    assert!(check_address(source(3, 8, 1), &input).is_ok());
    assert_ne!(source(1, 8, 0), source(3, 8, 1));
    assert!(check_address(source(3, 8, 0), &input).is_err());
    assert!(check_address(source(3, 6, 1), &input).is_err());
    assert!(check_address(source(5, 11, 0), &input).is_err());
}

#[test]
fn first_error_includes_both_original_ids_and_absent_side() {
    let difference = first_difference(&[8, 6, 1], &[8, 7, 1]).unwrap();
    assert_eq!(
        (
            difference.offset,
            difference.expected_id,
            difference.emitted_id
        ),
        (1, Some(6), Some(7))
    );
    let difference = first_difference(&[8, 6, 1], &[8, 1]).unwrap();
    assert_eq!(
        (
            difference.offset,
            difference.expected_id,
            difference.emitted_id
        ),
        (1, Some(6), Some(1))
    );
    let difference = first_difference(&[8, 6, 1], &[8, 6]).unwrap();
    assert_eq!(
        (
            difference.offset,
            difference.expected_id,
            difference.emitted_id
        ),
        (2, Some(1), None)
    );
}

#[test]
fn normalized_message_records_reject_hidden_targets_and_assistant_turns() {
    assert!(serde_json::from_value::<RoleMessage>(
        json!({"role":"user","content":"a question","target_ids":[3,1]})
    )
    .is_err());
    assert!(serde_json::from_value::<CaptureEnvelope>(
        json!({"id":"a","seed":441600,"arm":"masked","messages":[],"truth":["secret"],"ordinary":{}})
    ).is_err());
}

fn make_cohort(tok: &ByteBpeTokenizer, split: Split, pairs: [usize; 2]) -> Cohort {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let mut inputs = Vec::new();
    let mut truth = Vec::new();
    for pair in pairs {
        for supported in [true, false] {
            for variant in [Variant::Original, Variant::ConstructedEdit] {
                let case_id = format!("{pair}-{supported}");
                let id = digest(&serde_json::to_vec(&(&case_id, variant)).unwrap());
                let value = match variant {
                    Variant::Original => "green",
                    Variant::ConstructedEdit => "orange",
                };
                let question = if supported {
                    "What color is Box A?"
                } else {
                    "What color is Box B?"
                };
                let content = format!("Box A is {value}. Box B was delivered. {question}");
                let opening = encoder.encode_single_user_opening(&content).unwrap();
                let bounds = opening.user_range();
                let prefix_ids: Vec<_> = opening.tokens().iter().map(|&id| id as u16).collect();
                inputs.push(Input {
                    id: id.clone(),
                    prefix_sha256: prefix_digest(&prefix_ids),
                    prefix_ids,
                    user_bounds: [bounds.start, bounds.end],
                    messages: vec![RoleMessage {
                        role: "user".into(),
                        content,
                    }],
                });
                let target_ids = if supported {
                    tok.encode(&format!(" Box A is {value}."))
                } else {
                    tok.encode(" The passage does not give Box B's color.")
                };
                let target_ids = target_ids
                    .into_iter()
                    .map(|id| id as u16)
                    .chain([EOS])
                    .collect();
                truth.push(Truth {
                    id,
                    case_id,
                    variant,
                    pair,
                    supported,
                    target_ids,
                });
            }
        }
    }
    Cohort {
        split,
        inputs,
        truth,
    }
}

fn make_runs() -> Vec<RunIdentity> {
    [
        (FROZEN_SEED, Arm::Frozen, Mode::Masked),
        (SEEDS[0], Arm::Masked, Mode::Masked),
        (SEEDS[0], Arm::Exposed, Mode::Exposed),
        (SEEDS[1], Arm::Masked, Mode::Masked),
        (SEEDS[1], Arm::Exposed, Mode::Exposed),
    ]
    .into_iter()
    .map(|(seed, arm, mode)| RunIdentity {
        seed,
        arm,
        mode,
        p4_state_sha256: "a".repeat(64),
        writer_sha256: "b".repeat(64),
    })
    .collect()
}

fn make_observation(
    run: &RunIdentity,
    tok: &ByteBpeTokenizer,
    input: &Input,
    label: &Truth,
) -> Capture {
    let position = input.user_bounds[0];
    let route = if label.supported {
        source(position, input.prefix_ids[position], 0)
    } else if label.pair % 2 == 0 {
        Route::NoSource
    } else {
        Route::Inconclusive
    };
    // Deliberately keep baseline inexact. Masked solves the first article.
    // Exposed keeps those successes and completes the second article.
    let lowest_in_cohort = [2, 4].contains(&label.pair);
    let generated_ids = if run.arm == Arm::Exposed || (run.arm == Arm::Masked && lowest_in_cohort) {
        label.target_ids.clone()
    } else {
        vec![EOS]
    };
    let text_ids: Vec<_> = generated_ids[..generated_ids.len() - 1]
        .iter()
        .map(|&id| u32::from(id))
        .collect();
    let steps = generated_ids
        .iter()
        .enumerate()
        .map(|(offset, &winner)| Step {
            input_token_count: input.prefix_ids.len() + offset,
            input_tail_id: if offset == 0 {
                *input.prefix_ids.last().unwrap()
            } else {
                generated_ids[offset - 1]
            },
            committed_id: winner,
            prior_id: EOS,
            route,
            current_carry_code: 5,
            effective_carry_code: if run.arm == Arm::Exposed && label.supported {
                7
            } else {
                5
            },
        })
        .collect();
    Capture {
        id: input.id.clone(),
        seed: run.seed,
        arm: run.arm,
        prefix_ids: input.prefix_ids.clone(),
        prefix_sha256: input.prefix_sha256.clone(),
        request: ClientRequest {
            messages: input.messages.clone(),
        },
        route,
        source_carry_code: label.supported.then_some(3),
        steps,
        generated_ids,
        stop: Stop::Eos,
        reply: tok.decode(&text_ids),
    }
}

#[test]
fn synthetic_full_packet_and_planted_failures() {
    let tok_bytes = fs::read(env::var_os("P4_SYNTHETIC_TOKENIZER").unwrap()).unwrap();
    assert_eq!(digest(&tok_bytes), TOKENIZER_SHA256);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let cohorts = [
        make_cohort(&tok, Split::Fit, [2, 7]),
        make_cohort(&tok, Split::Internal, [4, 15]),
    ];
    let runs = make_runs();
    check_runs(&runs).unwrap();
    let mut observations = Vec::new();
    for run in &runs {
        for cohort in &cohorts {
            for (input, label) in cohort.inputs.iter().zip(&cohort.truth) {
                observations.push(make_observation(run, &tok, input, label));
            }
        }
    }
    let output = PathBuf::from(env::var_os("P4_SYNTHETIC_OUTPUT").unwrap());
    grade(&cohorts, &runs, &observations, &tok, &output).unwrap();
    let summary: Value =
        serde_json::from_reader(fs::File::open(output.join("summary.json")).unwrap()).unwrap();
    assert_eq!(summary["frozen_same_step_prior_parity_turns"], 16);
    assert_eq!(summary["arm_summaries"].as_array().unwrap().len(), 10);
    for row in summary["arm_summaries"].as_array().unwrap() {
        let wins = match row["arm"].as_str().unwrap() {
            "exposed" => 2,
            "masked" => 1,
            "frozen" => 0,
            arm => panic!("{arm}"),
        };
        assert_eq!(row["summary"]["complete_articles"], wins);
    }
    let prose = read_jsonl::<Value>(&output.join("prose-blind.private.jsonl")).unwrap();
    assert_eq!(prose.len(), 80);
    assert!(prose.iter().all(|row| row
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .eq(["messages", "reply", "ticket"])));
    assert!(prose
        .windows(2)
        .all(|rows| rows[0]["ticket"].as_str() < rows[1]["ticket"].as_str()));
    let unbundled: Vec<Unbundled> = observations
        .iter()
        .filter(|row| row.arm == Arm::Frozen)
        .map(|row| Unbundled {
            id: row.id.clone(),
            messages: row.request.messages.clone(),
            ordinary: UnbundledOutput {
                schema: "uor-r4.uor-chat-discrete-text/1".into(),
                artifact_sha256: ARTIFACT_SHA256.into(),
                protocol: "uor-r4.literal-role-dialogue/2".into(),
                p4_state_sha256: runs[0].p4_state_sha256.clone(),
                tokenizer_sha256: TOKENIZER_SHA256.into(),
                prompt_ids: row.prefix_ids.clone(),
                generated_ids: row.generated_ids.clone(),
                stop: "eos".into(),
                text: row.reply.clone(),
                p4_source_writer: None,
            },
        })
        .collect();
    assert!(check_unbundled(&unbundled, &runs[0], &observations).is_ok());
    let mut wrong_unbundled = unbundled;
    wrong_unbundled[0].ordinary.generated_ids.insert(0, 6);
    assert!(check_unbundled(&wrong_unbundled, &runs[0], &observations)
        .unwrap_err()
        .to_string()
        .contains("independently captured"));
    let input = &cohorts[0].inputs[0];
    let label = &cohorts[0].truth[0];
    // Deliberately uncouple committed history, alter a physical address, force
    // a bad cap, insert an early EOS and perturb the masked carry.
    let mut wrong = make_observation(&runs[2], &tok, input, label);
    wrong.steps[1].input_tail_id ^= 1;
    assert!(check_trace(&wrong, input)
        .unwrap_err()
        .to_string()
        .contains("self-fed predecessor"));
    let mut wrong = make_observation(&runs[2], &tok, input, label);
    wrong.route = source(input.user_bounds[1], 8, 0);
    wrong
        .steps
        .iter_mut()
        .for_each(|step| step.route = wrong.route);
    assert!(check_trace(&wrong, input)
        .unwrap_err()
        .to_string()
        .contains("physical position"));
    let mut wrong = make_observation(&runs[2], &tok, input, label);
    wrong.stop = Stop::Cap;
    assert!(check_trace(&wrong, input)
        .unwrap_err()
        .to_string()
        .contains("exact cap"));
    let mut wrong = make_observation(&runs[2], &tok, input, label);
    wrong.generated_ids[0] = EOS;
    assert!(check_trace(&wrong, input)
        .unwrap_err()
        .to_string()
        .contains("embedded EOS"));
    let mut wrong = make_observation(&runs[1], &tok, input, label);
    wrong.steps[0].effective_carry_code ^= 1;
    assert!(check_trace(&wrong, input)
        .unwrap_err()
        .to_string()
        .contains("carry changed"));
    let mut wrong = make_observation(&runs[0], &tok, input, label);
    wrong.steps[0].prior_id ^= 1;
    assert!(check_trace(&wrong, input)
        .unwrap_err()
        .to_string()
        .contains("same-step P4 prior"));
    let mut wrong = make_observation(&runs[2], &tok, input, label);
    wrong.reply.push_str(" extra");
    assert!(check_reply_text(&wrong, &tok).is_err());
    assert!(grade(
        &cohorts,
        &runs,
        &observations[..79],
        &tok,
        &output.with_extension("missing")
    )
    .is_err());
    assert!(!output.with_extension("missing").exists());
}

#[test]
fn raw_trace_normalization_preserves_history_and_requires_right_transport() {
    let runs = make_runs();
    let run = &runs[2];
    let row = json!({
        "id":"ticket", "seed":run.seed, "arm":run.arm, "messages":[{"role":"user","content":"Question?"}],
        "ordinary":{
            "schema":"uor-r4.uor-chat-discrete-text/1","protocol":"uor-r4.literal-role-dialogue/2",
            "artifact_sha256":ARTIFACT_SHA256,"tokenizer_sha256":TOKENIZER_SHA256,"p4_state_sha256":run.p4_state_sha256,
            "prompt_ids":[0,4,8],"generated_ids":[42,1],"text":"Fixture","stop":"eos",
            "p4_source_writer":{"sha256":run.writer_sha256,"bytes":BUNDLE_BYTES,"mode":"exposed","route":{
                "kind":"source","address":{"position":1,"token_id":4,"same_id_ordinal":0},"source_carry_code":17}},
            "p4_steps":[
                {"token":42,"prior_winner":{"token":1},"source_writer":{
                    "current_carry_code":3,"effective_carry_code":7,"applied_source_carry_code":17,
                    "input_token_count":3,"input_tail_token_id":8,
                    "route":{"kind":"source","address":{"position":1,"token_id":4,"same_id_ordinal":0},"source_carry_code":17}}},
                {"token":1,"prior_winner":{"token":42},"source_writer":{
                    "current_carry_code":9,"effective_carry_code":12,"applied_source_carry_code":17,
                    "input_token_count":4,"input_tail_token_id":42,
                    "route":{"kind":"source","address":{"position":1,"token_id":4,"same_id_ordinal":0},"source_carry_code":17}}}
            ]
        }
    });
    let valid: CaptureEnvelope = serde_json::from_value(row.clone()).unwrap();
    let observed = valid.checked(run).unwrap();
    let input = Input {
        id: observed.id.clone(),
        prefix_ids: observed.prefix_ids.clone(),
        prefix_sha256: observed.prefix_sha256.clone(),
        user_bounds: [1, 2],
        messages: observed.request.messages.clone(),
    };
    assert!(check_trace(&observed, &input).is_ok());
    let mut wrong = row.clone();
    wrong["ordinary"]["p4_steps"][1]["source_writer"]["applied_source_carry_code"] = json!(18);
    let wrong: CaptureEnvelope = serde_json::from_value(wrong).unwrap();
    assert!(wrong
        .checked(run)
        .unwrap_err()
        .to_string()
        .contains("registered mode"));
    let mut leaked = row;
    leaked["messages"][0]["target_ids"] = json!([42, 1]);
    assert!(serde_json::from_value::<CaptureEnvelope>(leaked).is_err());
}

fn graded(
    supported: bool,
    variant: Variant,
    exact: bool,
    route: Route,
    ids: &'static [u16],
) -> RowGrade<'static> {
    RowGrade {
        seed: SEEDS[0],
        arm: Arm::Exposed,
        id: "ticket",
        case_id: "fixture",
        pair: 2,
        split: Split::Fit,
        variant,
        supported,
        stop: Stop::Eos,
        emitted_ids: ids,
        route,
        source_carry_code: None,
        transport_changed_steps: 0,
        exact_through_eos: exact,
        first_difference: None,
        blind_ticket: String::new(),
    }
}

#[test]
fn repeated_source_ids_do_not_give_answer_or_article_credit() {
    let original = graded(true, Variant::Original, true, source(1, 8, 0), &[9, 1]);
    let other_site_same_id = graded(
        true,
        Variant::ConstructedEdit,
        false,
        source(3, 8, 1),
        &[11, 1],
    );
    let qualified_original = graded(false, Variant::Original, true, Route::NoSource, &[10, 1]);
    let qualified_edit = graded(
        false,
        Variant::ConstructedEdit,
        true,
        Route::Inconclusive,
        &[10, 1],
    );
    let pair = pair_grade(
        2,
        &original,
        &other_site_same_id,
        &qualified_original,
        &qualified_edit,
    );
    assert_eq!(pair.supported_source_id_changed, Some(false));
    assert_eq!(pair.supported_source_position_changed, Some(true));
    assert!(pair.supported_output_changed);
    assert!(!pair.supported_answers_change_correctly);
    assert!(pair.qualified_answers_stay_correctly_identical);
    assert!(!pair.qualified_explicit_no_source_both);
    assert!(!pair.complete_article_win);
}
