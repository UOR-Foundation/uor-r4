use super::*;
use uor_r4_native_vector::{butterfly_rotor::LossKind, butterfly_rotor_v3::ButterflyV3Config};

fn tokenizer() -> ByteBpeTokenizer {
    ByteBpeTokenizer::from_tokenizer_json_bytes(
        r#"{
            "pre_tokenizer":{"type":"ByteLevel","add_prefix_space":false},
            "added_tokens":[{"id":0,"content":"<|bos|>"},{"id":1,"content":"<|eos|>"},{"id":2,"content":"<|unk|>"}],
            "model":{"type":"BPE","merges":[],"vocab":{
                "<|bos|>":0,"<|eos|>":1,"<|unk|>":2,"U":3,"s":4,"e":5,"r":6,
                ":":7,"Ġ":8,"h":9,"?":10,"!":11,"Ċ":12,"A":13,"i":14,"t":15,"a":16,"n":17
            }}
        }"#
        .as_bytes(),
    )
    .unwrap()
}

fn case(id: &str, content: &str) -> CaseInput {
    CaseInput {
        case_id: id.to_owned(),
        messages: vec![Message {
            role: "user".to_owned(),
            content: content.to_owned(),
        }],
    }
}

#[test]
fn candidate_range_covers_all_content_and_keeps_distinct_equal_token_occurrences() -> Result<()> {
    let tok = tokenizer();
    let prompt = map_prompt(case("case_a", "hh?"), &tok)?;
    assert_eq!(
        prompt.prefix,
        [0, 3, 4, 5, 6, 7, 8, 9, 9, 10, 12, 13, 4, 4, 14, 4, 15, 16, 17, 15, 7]
    );
    assert_eq!(prompt.candidate_prefix_range, [6, 10]);
    assert_eq!(prompt.query_position(), 20);
    assert_eq!(prompt.prefix[7], prompt.prefix[8]);
    assert_eq!(tok.decode(&[u32::from(prompt.prefix[9])]), "?");
    assert_eq!(tok.decode(&[u32::from(prompt.prefix[20])]), ":");
    Ok(())
}

#[test]
fn ordinary_tape_rejects_references_duplicate_cases_and_non_user_messages() {
    let tok = tokenizer();
    for tape in [
        r#"{"case_id":"x","messages":[{"role":"user","content":"hh?"}],"expected":[9]}"#,
        r#"{"case_id":"x","messages":[{"role":"user","content":"hh?","answer":"h"}]}"#,
        r#"{"case_id":"x","messages":[{"role":"assistant","content":"hh?"}]}"#,
        concat!(
            r#"{"case_id":"x","messages":[{"role":"user","content":"hh?"}]}"#,
            "\n",
            r#"{"case_id":"x","messages":[{"role":"user","content":"hh!"}]}"#
        ),
    ] {
        assert!(load_maps(tape.as_bytes(), &tok).is_err(), "{tape}");
    }
}

#[test]
fn planted_v3_carries_match_ordinary_steps_after_each_commit_and_exclude_future_question(
) -> Result<()> {
    let tok = tokenizer();
    let a = map_prompt(case("case_a", "hh?"), &tok)?;
    let b = map_prompt(case("case_b", "hh!"), &tok)?;
    let model = ButterflyV3Model::new(ButterflyV3Config {
        vocab: tok.vocab_size(),
        dim: RELEASE_WIDTH,
        layers: 2,
        ffn_branches: 1,
        pkm_sub_keys: 4,
        pkm_key_dim: 8,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 32 },
        seed: 4383,
    })?;
    let got_a = capture_portable(&a, &model)?;
    let got_b = capture_portable(&b, &model)?;
    let mut ordinary = model.new_session();
    let mut observed = got_a.candidates.iter().chain([&got_a.query]).peekable();
    for (position, &token) in a.prefix.iter().enumerate() {
        let output = model.step(token, &mut ordinary)?;
        if observed.peek().is_some_and(|row| row.position == position) {
            let row = observed.next().unwrap();
            assert_eq!(row.carry_q15, ordinary.carry[1]);
            assert_ne!(row.carry_q15, ordinary.carry[0]);
            assert_ne!(row.carry_q15, output.hidden_q15);
            assert_eq!(row.token_id, token);
            assert_eq!(row.tokens_seen, position as u64 + 1);
            assert_eq!(
                row.carry_i32le_sha256,
                digest(
                    &ordinary.carry[1]
                        .iter()
                        .flat_map(|word| word.to_le_bytes())
                        .collect::<Vec<_>>()
                )
            );
        }
    }
    assert!(observed.next().is_none());
    for (a, b) in got_a.candidates.iter().zip(&got_b.candidates).take(3) {
        assert_eq!(a.carry_q15, b.carry_q15);
        assert_eq!(a.state_sha256, b.state_sha256);
    }
    assert_ne!(got_a.candidates[3].carry_q15, got_b.candidates[3].carry_q15);
    assert_ne!(got_a.query.carry_q15, got_b.query.carry_q15);
    let json = serde_json::to_value(&got_a)?;
    assert_eq!(json["case_id"], "case_a");
    assert_eq!(json["convention"], CONVENTION);
    assert_eq!(json["candidates"][0]["role"], "user_source_content");
    assert_eq!(json["query"]["role"], "assistant_marker");
    Ok(())
}
