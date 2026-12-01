use super::*;
use serde_json::{json, Value};

fn digest_for(arm: Arm) -> String {
    match arm {
        Arm::Frozen => "a",
        Arm::Aligned => "b",
        Arm::Exchanged => "c",
        Arm::PartnerAligned => "d",
        Arm::PartnerExchanged => "e",
    }
    .repeat(64)
}

fn prediction(row: &Prediction) -> Value {
    json!({
        "case_id": row.case_id, "arm": row.arm, "model_sha256": row.model_sha256,
        "read_sha256": row.read_sha256, "prefix_u16le_sha256": row.prefix_u16le_sha256,
        "query_prefix_index": row.query_prefix_index, "candidate_count": row.candidate_count,
        "pick": row.pick, "selected": row.selected,
    })
}

fn fixture() -> (grade::Inputs, FitManifest, Denominators) {
    let mut inputs = Vec::new();
    let mut truth = Vec::new();
    let pairs = serde_json::from_value(json!([
        {"pair_id":"p","case_ids":["a","b"],"component":"c","passage_sha256":"p",
         "accepted":true,"same_opening_id":true},
        {"pair_id":"q","case_ids":["c","d"],"component":"c","passage_sha256":"q",
         "accepted":true,"same_opening_id":false}
    ]))
    .unwrap();
    let schedule = serde_json::from_value(json!([{
        "pair_id":"p","a":{"case_id":"a","source":{"prefix_index":1,"token_id":7}},
        "b":{"case_id":"b","source":{"prefix_index":3,"token_id":7}},
    }]))
    .unwrap();
    let mut predictions = Vec::new();
    let mut ranks = Vec::new();
    for (index, id) in ["a", "b", "c", "d"].into_iter().enumerate() {
        let same = index < 2;
        let right_id = if same { 7 } else { 8 };
        let prefix = vec![0u16, 7, 9, right_id, 60 + index as u16, 15];
        let pin = sha(&prefix
            .iter()
            .flat_map(|x| x.to_le_bytes())
            .collect::<Vec<_>>());
        let sites = prefix[1..5]
            .iter()
            .enumerate()
            .map(|(i, &tok)| {
                json!({
                    "absolute":i+1,"id":tok,"role":"user","turn":0,
                    "original_bytes":{"start":i+usize::from(i==3),"end":i+1+usize::from(i==3)},
                    "touches_passage":i<3,
                })
            })
            .collect::<Vec<_>>();
        inputs.push(
            serde_json::from_value(json!({
                "case_id":id,"partition":"fit","component":"c",
                "passage_sha256":if same {"p"} else {"q"},
                "passage_bytes":{"start":0,"end":3},
                "prefix_u16le_sha256":pin,"prefix":prefix,"candidates":sites,
            }))
            .unwrap(),
        );
        let own = if index % 2 == 0 { 1 } else { 3 };
        truth.push(
            serde_json::from_value(json!({
                "case_id":id,"component":"c","passage_sha256":if same {"p"} else {"q"},
                "prefix_u16le_sha256":pin,"reasons":[],"published_impossible":false,
                "source":{"copy_tokens":{"start":own,"end":own+1},"first_id":prefix[own],
                          "response_ids":[prefix[own]]},
            }))
            .unwrap(),
        );
        for arm in ARMS {
            // Independently prescribed native winners check the rank ordering and ties.
            let (distances, winner) = match (arm, id) {
                (Arm::Aligned, "a") => ([2, 0, 8, 9], 2),
                (Arm::Aligned, "b") => ([8, 9, 2, 2], 4),
                (Arm::Aligned, "c") => ([0, 6, 7, 8], 1),
                (Arm::Aligned, "d") => ([6, 9, 0, 8], 3),
                (Arm::Exchanged, "a" | "c") => ([9, 7, 2, 8], 3),
                (Arm::Exchanged, "b" | "d") => ([2, 7, 9, 8], 1),
                (Arm::Frozen, "a" | "b") => ([5, 9, 5, 8], 3),
                (Arm::Frozen, "c") => ([0, 6, 7, 8], 1),
                (Arm::Frozen, "d") => ([6, 0, 2, 8], 2),
                _ => unreachable!(),
            };
            let expected = Prediction {
                case_id: id.into(),
                arm,
                model_sha256: MODEL_SHA256.into(),
                read_sha256: digest_for(arm),
                prefix_u16le_sha256: pin.clone(),
                query_prefix_index: 5,
                candidate_count: 4,
                pick: winner,
                selected: Selection {
                    kind: "source".into(),
                    role: "user".into(),
                    prefix_index: winner,
                    token_id: prefix[winner],
                },
            };
            let mut record = prediction(&expected);
            record["candidates"] = json!(distances.into_iter().enumerate().map(|(i,distance)| json!({
                "ordinal":i+1,"prefix_index":i+1,"token_id":prefix[i+1],"role":"user","distance":distance,
            })).collect::<Vec<_>>());
            ranks.push(serde_json::from_value(record).unwrap());
            predictions.push(expected);
        }
    }
    (
        grade::Inputs {
            inputs,
            truth,
            pairs,
            schedule,
            predictions,
            ranks,
        },
        FitManifest {
            schema: "uor-r4.v3-occurrence-fit/1".into(),
            model_sha256: MODEL_SHA256.into(),
            capture_sha256: CAPTURE_SHA256.into(),
            label_sha256: SCHEDULE_SHA256.into(),
            candidate_policy: "all-ordinary-user-content/v1".into(),
            pairs: 1,
            updates_per_arm: 4,
            gates: ARMS.into_iter().map(|arm| (arm, digest_for(arm))).collect(),
        },
        Denominators {
            questions: 4,
            pairs: 2,
            passages: 2,
            components: 1,
            matched_pairs: 1,
            scheduled_questions: 2,
            unscheduled_questions: 2,
            same_opening_id_pairs: 1,
            prior_top_choices: 12,
            original_candidates: 16,
            ranked_candidates: 48,
        },
    )
}

#[test]
fn adjudicates_own_and_reverse_swaps_third_candidates_and_latest_ties() -> Result<()> {
    let (data, fit, expected) = fixture();
    let (summary, grades) = grade::run(data, &fit, expected)?;
    let arms = &summary["arms"];
    let aligned = &arms["aligned"]["per_pair"]["all"];
    assert_eq!(aligned["strict_two_site"]["both_own"], 2);
    assert_eq!(aligned["global"]["both_own"], 1);
    assert_eq!(
        aligned["third_site"]["given_strict_both_own"]["zero_escapes"],
        1
    );
    assert_eq!(
        aligned["third_site"]["given_strict_both_own"]["two_escapes"],
        1
    );
    assert_eq!(
        aligned["third_site"]["given_strict_both_own"]["winning_escape_by_distance"]
            ["strictly_closer"],
        1
    );
    assert_eq!(
        aligned["third_site"]["given_strict_both_own"]["winning_escape_by_distance"]
            ["equal_distance_later"],
        1
    );
    assert_eq!(
        aligned["third_site"]["given_strict_both_own"]["winning_escape_region"]["passage"],
        1
    );
    assert_eq!(
        aligned["third_site"]["given_strict_both_own"]["winning_escape_region"]["question"],
        1
    );
    assert_eq!(
        arms["frozen"]["per_pair"]["all"]["strict_two_site"]["two_tied_sides"],
        1
    );
    assert_eq!(
        arms["frozen"]["per_pair"]["all"]["native_two_site"]["static_at_b_start"],
        1
    );
    assert_eq!(
        arms["frozen"]["per_pair"]["all"]["third_site"]["given_strict_both_own"]["one_escape"],
        1
    );
    assert_eq!(
        arms["exchanged"]["per_pair"]["all"]["strict_two_site"]["both_partner"],
        2
    );
    assert_eq!(
        arms["exchanged"]["per_pair"]["all"]["global"]["both_wrong"],
        2
    );
    assert_eq!(
        arms["aligned"]["unique_questions"]["scheduled"]["globally_correct"],
        0
    );
    assert_eq!(
        arms["aligned"]["unique_questions"]["unscheduled"]["globally_correct"],
        2
    );
    assert_eq!(
        summary["cross_arm"]["all"]["strict_both_own"]["aligned_recovers_vs_both"],
        1
    );
    assert_eq!(
        summary["cross_arm"]["all"]["global_both_own"]["aligned_recovers_vs_both"],
        1
    );
    let rows = serde_json::to_value(grades)?;
    let b = &rows[1]["sides"][1];
    assert_eq!(b["own"]["strict_rank"], 1);
    assert_eq!(b["own"]["native_rank"], 2);
    assert_eq!(b["own"]["equal_distance_sites"], 2);
    assert_eq!(b["global_prefix_index"], 4);
    assert_eq!(b["strongest_third"]["region"], "question");
    Ok(())
}

#[test]
fn rejects_corrupted_coordinate_prefix_and_native_top_even_for_same_id() {
    let (mut data, fit, expected) = fixture();
    data.ranks[0].candidates.swap(0, 2);
    assert_eq!(data.ranks[0].candidates[0].token_id, 7);
    assert!(grade::run(data, &fit, expected).is_err());
    let (mut data, fit, expected) = fixture();
    data.ranks[0].prefix_u16le_sha256 = "e".repeat(64);
    assert!(grade::run(data, &fit, expected).is_err());
    let (mut data, fit, expected) = fixture();
    data.ranks[0].candidates[0].distance = 4;
    assert!(grade::run(data, &fit, expected).is_err());
}

#[test]
fn refuses_missing_duplicate_outside_head_schedule_and_frozen_pair_rows() {
    let (mut data, fit, expected) = fixture();
    data.ranks.pop();
    assert!(grade::run(data, &fit, expected).is_err());
    let (mut data, fit, expected) = fixture();
    data.predictions.push(data.predictions[0].clone());
    assert!(grade::run(data, &fit, expected).is_err());
    let (data, mut fit, expected) = fixture();
    fit.gates.insert(Arm::Aligned, "e".repeat(64));
    assert!(grade::run(data, &fit, expected).is_err());
    let (mut data, fit, expected) = fixture();
    data.schedule[0].a.source.prefix_index = 3;
    assert!(grade::run(data, &fit, expected).is_err());
    let (mut data, fit, expected) = fixture();
    data.pairs[0].same_opening_id = false;
    assert!(grade::run(data, &fit, expected).is_err());
}

#[test]
fn custody_paths_normalize_one_dot_prefix_and_refuse_duplicate_members() -> Result<()> {
    let hash = "a".repeat(64);
    assert_eq!(
        digest_manifest(format!("{hash}  ./a/b.json\n").as_bytes())?["a/b.json"],
        hash
    );
    assert!(digest_manifest(format!("{hash}  ./a\n{hash}  a\n").as_bytes()).is_err());
    Ok(())
}

#[test]
fn compares_five_arms_against_independent_predictions() -> Result<()> {
    let combined = || {
        let (mut data, mut fit, mut expected) = fixture();
        // Exchange the fixture shapes for the two partner arms so the
        // policy and label interaction has nonzero signed mass.
        for (shape, arm) in [
            (Arm::Exchanged, Arm::PartnerAligned),
            (Arm::Aligned, Arm::PartnerExchanged),
        ] {
            let pin = digest_for(arm);
            let picks = data
                .predictions
                .iter()
                .filter(|row| row.arm == shape)
                .cloned()
                .map(|mut row| {
                    row.arm = arm;
                    row.read_sha256 = pin.clone();
                    row
                })
                .collect::<Vec<_>>();
            let ranks = data
                .ranks
                .iter()
                .filter(|row| row.arm == shape)
                .cloned()
                .map(|mut row| {
                    row.arm = arm;
                    row.read_sha256 = pin.clone();
                    row
                })
                .collect::<Vec<_>>();
            expected.prior_top_choices += picks.len();
            expected.ranked_candidates +=
                ranks.iter().map(|row| row.candidates.len()).sum::<usize>();
            data.predictions.extend(picks);
            data.ranks.extend(ranks);
            fit.gates.insert(arm, pin);
        }
        (data, fit, expected)
    };
    let (data, fit, expected) = combined();
    let (summary, rows) = grade::run(data, &fit, expected)?;
    assert_eq!(rows.len(), 10);
    let mut proof = Vec::new();
    grade::paired_transitions(&rows, &mut proof)?;
    let proof = lines::<Value>(&proof)?;
    assert_eq!(proof.len(), 2);
    assert_eq!(proof[0]["pair_id"], "p");
    assert_eq!(
        proof[0]["partner_aligned_vs_stock_aligned"]["strict_both_own"],
        "lost"
    );
    assert_eq!(
        proof[0]["partner_exchanged_vs_stock_exchanged"]["strict_both_own"],
        "recovered"
    );
    let factorial = &summary["cross_arm"]["all"]["factorial"];
    assert_eq!(
        factorial["strict_both_own"]["label_by_policy_interaction_pairs"],
        -4
    );
    assert_eq!(
        factorial["strict_both_own"]["partner_aligned_vs_stock_aligned"]["lost"],
        2
    );
    assert_eq!(
        factorial["strict_both_own"]["partner_exchanged_vs_stock_exchanged"]["recovered"],
        2
    );
    assert_eq!(
        factorial["strict_both_partner"]["partner_aligned_vs_stock_aligned"]["recovered"],
        2
    );
    let (mut data, fit, expected) = combined();
    let control = data
        .predictions
        .iter()
        .find(|row| row.case_id == "a" && row.arm == Arm::Aligned)
        .unwrap()
        .clone();
    let changed = data
        .predictions
        .iter_mut()
        .find(|row| row.case_id == "a" && row.arm == Arm::PartnerAligned)
        .unwrap();
    changed.pick = control.pick;
    changed.selected = control.selected;
    assert!(grade::run(data, &fit, expected).is_err());
    Ok(())
}
