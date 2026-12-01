use super::*;

fn trace(route: &str, carry: u16, token: u16) -> Value {
    json!({
        "route":{"kind":route},
        "election":{"best_score":200,"best_index":3,"top_ties":1},
        "emitted":[token,EOS],
        "stop":"eos",
        "steps":[
            {"prefix_sha256":"same opening","current_carry":30,"effective_carry":carry,
                "prior":{"token":42},"writer":{"token":token,"score_q48":4,"addresses":[carry,80,140,230]}},
            {"prefix_sha256":format!("{token}"),"current_carry":31,"effective_carry":31,
                "prior":{"token":42},"writer":{"token":EOS,"score_q48":3,"addresses":[30,80,140,230]}}
        ]
    })
}

#[test]
fn planted_effect_uses_only_decisions_with_the_same_history() -> Result<()> {
    let masked = trace("source", 30, 42);
    let exposed = trace("source", 31, 43);
    let report = decision_contrast(&masked, &exposed, true)?;
    assert_eq!(report["common_history_decisions"], 1);
    assert_eq!(report["first_effective_carry_change"]["offset"], 0);
    assert_eq!(report["first_winner_slots_change"]["offset"], 0);
    assert!(report["first_same_winner_slots_change"].is_null());
    assert_eq!(report["first_winner_change"]["exposed"]["token"], 43);
    Ok(())
}

#[test]
fn no_address_runtime_preserves_all_decisions_and_scores() -> Result<()> {
    for kind in ["no_source", "inconclusive"] {
        let start = trace(kind, 30, 42);
        let report = decision_contrast(&start, &start, true)?;
        assert_eq!(report["common_history_decisions"], 2);
        assert_eq!(report["stream_changed"], false);
        let mut corrupt = start.clone();
        corrupt["steps"][1]["writer"]["score_q48"] = json!(5);
        assert!(decision_contrast(&start, &corrupt, true).is_err());
        assert!(decision_contrast(&start, &trace(kind, 31, 43), true).is_err());
    }
    Ok(())
}

fn bundle(mode: Side, word: u8) -> Result<Vec<u8>> {
    let mut bytes = vec![0; BUNDLE_BYTES];
    bytes[..8].copy_from_slice(b"UORPW001");
    bytes[8..40].copy_from_slice(&hex::decode(P4_STATE)?);
    bytes[40..72].copy_from_slice(&hex::decode(TOKENIZER_SHA256)?);
    bytes[MODE_OFFSET] = mode.code();
    bytes[WEIGHTS_START] = word;
    let hash = Sha256::digest(&bytes[..PAYLOAD_END]);
    bytes[PAYLOAD_END..].copy_from_slice(&hash);
    Ok(bytes)
}

#[test]
fn valid_but_wrong_crossed_assignment_is_refused() -> Result<()> {
    let cell = Cell {
        seed: SEEDS[0],
        train_arm: Side::Masked,
        serve_mode: Side::Exposed,
    };
    let parent = bundle(Side::Masked, 5)?;
    let crossed = bundle(Side::Exposed, 5)?;
    check_bundle_pair(&parent, &crossed, cell)?;
    let other = bundle(Side::Exposed, 8)?;
    check_bundle(&other, Side::Exposed)?;
    assert!(check_bundle_pair(&parent, &other, cell).is_err());
    assert!(check_bundle_pair(&parent, &parent, cell).is_err());
    Ok(())
}
