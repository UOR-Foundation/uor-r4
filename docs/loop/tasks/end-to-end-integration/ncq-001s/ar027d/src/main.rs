//! AR-027: original native QK geometric transport, true NTP and reciprocal generation.
//! gradients vs coarse/fine credit, with original readout and native AdamW.
//! No source oracle or semantic-inference rule, no model promotion.
#![recursion_limit = "512"]
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared, KvAdamStateV4,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
#[path = "../../s49/src/roster.rs"]
mod roster;
use roster::*;
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ORDINARY16: [&str; 16] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
    "Evening shadows stretched across the quiet garden",
    "A silver train passed through the station",
    "Several clouds drifted beyond the ridge",
    "The small orchard bloomed after winter",
    "Warm sunlight reached the kitchen floor",
    "An old notebook rested on the desk",
    "The distant harbor welcomed the fishing boats",
    "Fresh snow covered the narrow village road",
    "A careful artist mixed colors beside the window",
    "Beneath the bridge a clear stream flowed",
    "A gentle breeze moved the tall grasses",
    "Many travelers crossed the stone courtyard",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn emit(v: Value) {
    println!("{}", v);
}
fn seq(tok: &ByteBpeTokenizer, text: &str) -> Vec<u16> {
    tok.encode(text)
        .iter()
        .map(|&id| u16::try_from(id).unwrap())
        .collect::<Vec<_>>()
}
fn native_target_grad(
    m: &ButterflyV4Model,
    prefix: &[u16],
    target: u16,
    g: &mut ButterflyV4Grad,
) -> u64 {
    let mut ids = prefix.to_vec();
    ids.push(target);
    let mut mask = vec![0u8; ids.len()];
    *mask.last_mut().unwrap() = 1;
    let (loss, n) = m.accumulate_sequence_grad(&ids, &mask, g).unwrap();
    assert_eq!(n, 1);
    loss
}
fn eval(
    m: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    prefix: &[u16],
    target: u16,
) -> (u16, u64, u64, u64, bool) {
    let mut slow = m.new_session();
    let mut fast = p.new_session();
    let mut predicted = 0u16;
    let mut coarse = 0u64;
    let mut fine = 0u64;
    let mut total = 0u64;
    let mut prev: Option<[i32; KV_KEY_DIM]> = None;
    for (i, &t) in prefix.iter().enumerate() {
        if i + 1 == prefix.len() {
            let mut cloned = slow.clone();
            let probe = m
                .research_native_target_loss_probe(t, target, &mut cloned)
                .unwrap();
            coarse = probe.coarse_loss;
            fine = probe.fine_loss;
            total = probe.loss;
            assert_eq!(total, coarse + fine);
        }
        let out = m.step(t, &mut slow).unwrap();
        predicted = p.step_greedy(t, &mut fast).unwrap();
        assert_eq!(out.greedy_token, predicted);
        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(slow.carry, fast.carry);
        assert_eq!(slow.kv_mem, fast.kv_mem);
        let cache = fast.kv_last.as_ref().unwrap();
        assert_eq!(slow.kv_mem.keys.len(), i);
        if i > 0 {
            assert_eq!(slow.kv_mem.keys.last().copied(), prev);
        }
        prev = Some(cache.c_out[..64].try_into().unwrap());
    }
    let last = fast.kv_last.as_ref().unwrap();
    let mem = &fast.kv_mem;
    let source_positive = last
        .picked
        .iter()
        .zip(&last.p)
        .any(|(&e, &weight)| weight > 0 && mem.tokens[e] == target);
    (predicted, total, coarse, fine, source_positive)
}
#[derive(Clone)]
struct Case {
    article: usize,
    reverse: bool,
    swap: bool,
    side: usize,
    ids: Vec<u16>,
    target: u16,
    source0_step: usize,
    source1_step: usize,
    txt: String,
}
fn cases(tok: &ByteBpeTokenizer, articles: &[usize]) -> Vec<Case> {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let mut rows = Vec::new();
    for &article in articles {
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in [0, 1] {
                    let txt = roster::text(article, side, reverse, swap);
                    let encoded = encoder.encode_assistant_prefix(&[Message {
                        role: "user",
                        content: &txt,
                    }]);
                    assert_eq!(encoded.special_token_occurrences, 0);
                    let ids = encoded
                        .tokens
                        .iter()
                        .map(|&i| u16::try_from(i).unwrap())
                        .collect::<Vec<_>>();
                    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
                    let vals = VALUES[2 * article + (side ^ usize::from(swap))];
                    let target = seq(tok, &format!(" {vals}"));
                    assert_eq!(target.len(), 1);
                    let v0 = seq(
                        tok,
                        &format!(" {}", VALUES[2 * article + usize::from(swap)]),
                    );
                    let v1 = seq(
                        tok,
                        &format!(" {}", VALUES[2 * article + (1 ^ usize::from(swap))]),
                    );
                    assert_eq!(v0.len(), 1);
                    assert_eq!(v1.len(), 1);
                    assert_ne!(v0, v1);
                    let find = |target: u16| {
                        let steps = ids
                            .iter()
                            .enumerate()
                            .filter_map(|(i, &x)| (x == target).then_some(i))
                            .collect::<Vec<_>>();
                        assert_eq!(steps.len(), 1, "source value must occur exactly once");
                        assert!(steps[0] >= 4);
                        steps[0]
                    };
                    let source0_step = find(v0[0]);
                    let source1_step = find(v1[0]);
                    rows.push(Case {
                        article,
                        reverse,
                        swap,
                        side,
                        ids,
                        target: target[0],
                        source0_step,
                        source1_step,
                        txt,
                    });
                }
            }
        }
    }
    rows
}
#[derive(Clone)]
struct Observation {
    arm: String,
    article: usize,
    reverse: bool,
    swap: bool,
    side: usize,
    score0: i32,
    score1: i32,
    margin: i64,
    correct: bool,
    greedy: u16,
    source0: [i32; KV_KEY_DIM],
    source1: [i32; KV_KEY_DIM],
    q: [i32; KV_KEY_DIM],
    native_loss: u64,
    ordinary_probe_valid: bool,
}
fn original_case_eval(
    m: &ButterflyV4Model,
    prepared: &ButterflyV4Prepared,
    c: &Case,
    arm: &str,
) -> Observation {
    let mut session = m.new_session();
    let mut fast = prepared.new_session();
    let mut prev: Option<[i32; KV_KEY_DIM]> = None;
    let mut greedy = 0u16;
    let mut last_probe = None;
    for (i, &token) in c.ids.iter().enumerate() {
        if i + 1 == c.ids.len() {
            let mut copy = session.clone();
            let p = m
                .research_native_target_loss_probe(token, c.target, &mut copy)
                .unwrap();
            assert_eq!(p.loss, p.coarse_loss + p.fine_loss);
            last_probe = Some((p.loss, p.coarse_loss, p.fine_loss));
        }
        let actual = m.step(token, &mut session).unwrap();
        greedy = prepared.step_greedy(token, &mut fast).unwrap();
        assert_eq!(actual.greedy_token, greedy);
        assert_eq!(actual.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(actual.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(session.carry, fast.carry);
        assert_eq!(session.kv_mem, fast.kv_mem);
        assert_eq!(session.kv_mem.keys.len(), i);
        if i > 0 {
            assert_eq!(session.kv_mem.keys[i - 1], prev.unwrap());
        }
        let last = fast.kv_last.as_ref().unwrap();
        prev = Some(last.c_out[..KV_KEY_DIM].try_into().unwrap());
    }
    let memory = &session.kv_mem;
    let locate = |index: usize| {
        let matches = (memory.start..memory.keys.len())
            .filter(|&e| memory.entry_step[e] == index)
            .collect::<Vec<_>>();
        assert_eq!(matches.len(), 1);
        assert_eq!(memory.tokens[matches[0]], c.ids[index]);
        matches[0]
    };
    let e0 = locate(c.source0_step);
    let e1 = locate(c.source1_step);
    let k0 = memory.keys[e0];
    let k1 = memory.keys[e1];
    let q: [i32; KV_KEY_DIM] = fast.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM]
        .try_into()
        .unwrap();
    let score0 = kv_score(&q, &k0);
    let score1 = kv_score(&q, &k1);
    let margin = i64::from(score0) - i64::from(score1);
    let (loss, coarse, fine) = last_probe.unwrap();
    let mut check = ButterflyV4Grad::zeros_for(m);
    assert_eq!(loss, native_target_grad(m, &c.ids, c.target, &mut check));
    emit(
        json!({"stage":"readout","arm":arm,"article":c.article,"reverse":c.reverse,"swap":c.swap,"side":c.side,
   "source_text":c.txt,"prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
   "original_next_BPE_target":c.target,"actual_original_greedy":greedy,"correct":greedy==c.target,
   "physical_actor0_step":c.source0_step,"physical_actor1_step":c.source1_step,
   "q64":q.to_vec(),"physical_actor0_k64":k0.to_vec(),"physical_actor1_k64":k1.to_vec(),
   "physical_score_actor0":score0,"physical_score_actor1":score1,"physical_margin_actor0_minus_actor1":margin,
   "coarse_loss":coarse,"fine_loss":fine,"original_native_masked_next_BPE_loss":loss,
   "native_prepared_reference_parity_exact":true,
   "physical_writer_lag_exact":true,"true_masked_NTP_equals_probe":true}),
    );
    Observation {
        arm: arm.to_string(),
        article: c.article,
        reverse: c.reverse,
        swap: c.swap,
        side: c.side,
        score0,
        score1,
        margin,
        correct: greedy == c.target,
        greedy,
        source0: k0,
        source1: k1,
        q,
        native_loss: loss,
        ordinary_probe_valid: true,
    }
}
/// AR027l: research-only TRUE native Q64/K64 vectors from the original
/// prepared KV read. Known actor source steps are grading metadata ONLY.
fn ar027l_vector_readout(model: &ButterflyV4Model, cases: &[Case], topology: &str) {
    assert_eq!(cases.len(), 24);
    let prepared = ButterflyV4Prepared::from_model(model).unwrap();
    for c in cases {
        let mut session = prepared.new_session();
        let mut prev: Option<[i32; KV_KEY_DIM]> = None;
        for (step, &token) in c.ids.iter().enumerate() {
            prepared.step_greedy(token, &mut session).unwrap();
            let last = session.kv_last.as_ref().unwrap();
            assert_eq!(session.kv_mem.keys.len(), step);
            if let Some(key) = prev {
                assert_eq!(
                    session.kv_mem.keys[step - 1],
                    key,
                    "original physical one-step key writer lag"
                );
            }
            prev = Some(last.c_out[..KV_KEY_DIM].try_into().unwrap());
        }
        let memory = &session.kv_mem;
        let head = session.kv_last.as_ref().unwrap();
        let q: [i32; KV_KEY_DIM] = head.q_out[..KV_KEY_DIM].try_into().unwrap();
        let locate = |source_step: usize| {
            let ids = (memory.start..memory.keys.len())
                .filter(|&i| memory.entry_step[i] == source_step)
                .collect::<Vec<_>>();
            assert_eq!(ids.len(), 1);
            let id = ids[0];
            assert_eq!(memory.tokens[id], c.ids[source_step]);
            assert!(source_step > 0);
            (id, memory.keys[id])
        };
        let (e0, k0) = locate(c.source0_step);
        let (e1, k1) = locate(c.source1_step);
        let (ep, kp) = locate(4); // Physical K written at protocol-prefix step 3.
        assert_eq!(memory.entry_step[ep], 4);
        let score0 = kv_score(&q, &k0);
        let score1 = kv_score(&q, &k1);
        let protocol_score = kv_score(&q, &kp);
        emit(json!({"stage":"AR027L_ORIGINAL_NATIVE_VECTOR",
            "topology":topology,"article":c.article,"reverse":c.reverse,
            "swap":c.swap,"side":c.side,
            "query_token_count":c.ids.len(),"query64":q.to_vec(),
            "actor_source_value_steps":[c.source0_step,c.source1_step],
            "actor_source_writer_steps":[c.source0_step-1,c.source1_step-1],
            "actor_source_absolute_memory_indices":[e0,e1],
            "actor0_key64":k0.to_vec(),"actor1_key64":k1.to_vec(),
            "protocol_key64":kp.to_vec(),"protocol_key_writer_step":3,
            "native_original_actor0_score":score0,"native_original_actor1_score":score1,
            "native_original_protocol_score":protocol_score,
            "native_original_actor0_minus_actor1":i64::from(score0)-i64::from(score1),
            "source_positions_posthoc_grading_only":true,
            "reference_prepared_native_forward":true,
            "frozen_original_native_inputs":true,
            "no_model_promotion":true}));
    }
}
/// AR027j: read-only original forward source ranking and score-rescale
/// counterfactual. Strict actor addresses are used *only for auditing*.
fn ar027j_actor_rank(
    model: &ButterflyV4Model,
    tok: &ByteBpeTokenizer,
    cases: &[Case],
    topology: &str,
) {
    use uor_r4_native_vector::butterfly_kvread::{kv_sparsemax, kv_top_k};
    assert_eq!(cases.len(),24);
    for c in cases {
        let prepared=ButterflyV4Prepared::from_model(model).unwrap();
        let mut session=prepared.new_session();
        for &id in &c.ids {
            prepared.step_greedy(id,&mut session).unwrap();
        }
        let memory=&session.kv_mem;
        let last=session.kv_last.as_ref().unwrap();
        let q:[i32;KV_KEY_DIM]=last.q_out[..KV_KEY_DIM].try_into().unwrap();
        let rows=(memory.start..memory.keys.len()).map(|e|{
            (e,memory.entry_step[e],kv_score(&q,&memory.keys[e]))
        }).collect::<Vec<_>>();
        assert_eq!(rows.len(),c.ids.len()-1);
        let mut ranked=rows.clone();
        ranked.sort_by(|a,b|b.2.cmp(&a.2).then(a.0.cmp(&b.0)));
        let source_grades=[c.source0_step,c.source1_step];
        let actual_target_source=source_grades[c.side];
        let raw_ranks=source_grades.map(|step|
            ranked.iter().position(|x|x.1==step).unwrap()+1);
        let top_writer_step=ranked[0].1.checked_sub(1).unwrap();
        let mut variations=Vec::new();
        for shift in [0u32,1,2] {
            let scaled=rows.iter().map(|x|x.2>>shift).collect::<Vec<_>>();
            let picked=kv_top_k(&scaled);
            let top_scores=picked.iter().map(|x|x.1).collect::<Vec<_>>();
            let (weights,k)=kv_sparsemax(&top_scores);
            let entries=picked.iter().map(|(idx,score)|json!({
                "writer_step":rows[*idx].1-1,
                "value_step":rows[*idx].1,
                "scaled_score":score,
                "weight_q15":weights[picked.iter().position(|x|x.0==*idx).unwrap()]
            })).collect::<Vec<_>>();
            let grad_pos=source_grades.map(|step|
                picked.iter().position(|x|rows[x.0].1==step));
            let actor_support=source_grades.map(|step|
                picked.iter().enumerate().any(|(i,x)|rows[x.0].1==step && weights[i]>0));
            variations.push(json!({
                "shift":shift,"positive_support":k,
                "winner_writer_step":rows[picked[0].0].1-1,
                "top8_writer_steps":entries,
                "actor_source_top8_zero_based":grad_pos,
                "actor_source_positive_support":actor_support,
                "target_source_in_positive_support":actor_support[c.side],
                "non_target_source_in_positive_support":actor_support[1-c.side],
                "original_scale_source_ranks":raw_ranks
            }));
        }
        emit(json!({"stage":"AR027J_FROZEN_ACTOR_RANK",
            "topology":topology,"article":c.article,"reverse":c.reverse,
            "swap":c.swap,"side":c.side,"prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
            "actor_source_steps":source_grades,"actor_source_raw_rank":raw_ranks,
            "native_original_top_writer_step":top_writer_step,
            "target_source_step":actual_target_source,
            "visible_count":rows.len(),
            "physical_all_visible_scores":rows.iter().map(|(absolute_index,value_step,score)|json!({
                "absolute_index":absolute_index,
                "value_step":value_step,
                "writer_step":value_step-1,
                "score":score
            })).collect::<Vec<_>>(),
            "score_variants":variations,
            "source_addresses_posthoc_grading_only":true,
            "native_model_forward_unchanged":true}));
    }
    let _=tok;
}
/// AR027s deterministic TRAIN-only cross-lexical actor/value source roster.
/// AR027s preregistered cheap first-gradient falsifier across original TRAIN
/// lexical pairs. Original next-BPE only, no source-address gradient or update.
/// AR027t full original TRAIN cross-lexical pairs, with only ORIGINAL masked
/// next-BPE gradients, and posthoc source-value assessment in original native
/// prepared forward. No gold physical source address enters model BPTT.
/// AR028a: true original masked next-BPE, frozen Q64 local SCORE-space
/// adjoint. Physical source writer identities are posthoc-only metadata.
fn ar028a_query_score_adjoint(model:&ButterflyV4Model,training:&[Case],topology:&str) {
    assert_eq!(training.len(),24);
    let prepared=ButterflyV4Prepared::from_model(model).unwrap();
    let mut count=0usize;
    for pair in training.chunks_exact(2) {
        assert_eq!(pair[0].side,0);
        assert_eq!(pair[1].side,1);
        for (index,c) in pair.iter().enumerate() {
            let mut sess=prepared.new_session();
            for &token in &c.ids {
                prepared.step_greedy(token,&mut sess).unwrap();
            }
            let mem=&sess.kv_mem;
            let final_cache=sess.kv_last.as_ref().unwrap();
            let query=final_cache.q_out[..KV_KEY_DIM].to_vec();
            let locate=|value_step:usize|{
                let matches=(mem.start..mem.keys.len())
                    .filter(|&e|mem.entry_step[e]==value_step).collect::<Vec<_>>();
                assert_eq!(matches.len(),1);
                matches[0]
            };
            let protocol=locate(4);
            let e0=locate(c.source0_step);
            let e1=locate(c.source1_step);
            assert_eq!(mem.entry_step[protocol]-1,3);
            assert_eq!(mem.tokens[e0],c.ids[c.source0_step]);
            assert_eq!(mem.tokens[e1],c.ids[c.source1_step]);
            let protocol_key=mem.key(0,protocol).to_vec();
            let source_keys=[mem.key(0,e0).to_vec(),mem.key(0,e1).to_vec()];
            let selected_writer_steps=final_cache.picked.iter()
                .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>();
            let selected_weights=final_cache.p.clone();
            let positive_support=selected_weights.iter().filter(|&&v|v>0).count();
            for wrong in [false,true] {
                let tgt=if wrong {pair[1-index].target} else {c.target};
                assert_ne!(c.target,pair[1-index].target);
                let mut ids=c.ids.clone();
                ids.push(tgt);
                let mut mask=vec![0u8;ids.len()];
                *mask.last_mut().unwrap()=1;
                let mut grad=ButterflyV4Grad::zeros_for(model);
                let (loss,n,trace)=model.research_original_gradient_support_trace(
                   &ids,&mask,&mut grad).unwrap();
                assert_eq!(n,1);
                let supervised=trace.iter().filter(|r|r.final_supervised)
                    .collect::<Vec<_>>();
                assert_eq!(supervised.len(),1);
                let t=supervised[0];
                assert_eq!(t.step,c.ids.len()-1);
                assert_eq!(t.a_supervised_query64,query);
                assert_eq!(t.a_supervised_dq_raw64.len(),KV_KEY_DIM);
                assert_eq!(t.a_supervised_dq_clamped64.len(),KV_KEY_DIM);
                let records=t.n_nonzero_writer_score_credit.iter()
                    .map(|rec|json!({
                        "read_step":rec.read_step,
                        "head":rec.head,
                        "writer_step":rec.writer_key_step,
                        "source_value_step":rec.source_value_step,
                        "positive_weight_q15":rec.positive_weight_q15,
                        "centered_dz":rec.centered_dz,
                        "physical_key64":rec.key64.to_vec(),
                        "original_query64":rec.query64.to_vec()
                    })).collect::<Vec<_>>();
                count+=1;
                emit(json!({"stage":"AR028A_ORIGINAL_NATIVE_QUERY_CREDIT",
                    "topology":topology,"article":c.article,
                    "reverse":c.reverse,"swap":c.swap,"side":c.side,
                    "wrong_target_control":wrong,
                    "original_true_BPE":c.target,
                    "original_wrong_BPE":pair[1-index].target,
                    "supervision_BPE":tgt,
                    "original_native_masked_BPE_loss":loss,
                    "prefix_sha256":sha(&c.ids.iter()
                        .flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                    "original_supervised_step":t.step,
                    "physical_protocol_writer_step":3,
                    "physical_actor0_writer_step":c.source0_step-1,
                    "physical_actor1_writer_step":c.source1_step-1,
                    "protocol_key64":protocol_key,
                    "actor0_key64":source_keys[0],
                    "actor1_key64":source_keys[1],
                    "original_query64":query,
                    "original_selected_writer_steps":selected_writer_steps,
                    "original_selected_weights_q15":selected_weights,
                    "native_positive_support":positive_support,
                    "native_original_dq_raw64":t.a_supervised_dq_raw64,
                    "native_original_dq_clamped64":t.a_supervised_dq_clamped64,
                    "native_original_dz_entries":t.dz_nonzero,
                    "original_nonzero_writer_score_credit":records,
                    "native_original_next_BPE_BPTT":true,
                    "posthoc_writer_identity_only":true,
                    "original_native_inference_unchanged":true}));
            }
        }
    }
    assert_eq!(count,48);
    emit(json!({"stage":"AR028A_ORIGINAL_NATIVE_QUERY_CREDIT_COMPLETE",
       "topology":topology,"original_train_prefixes":24,
       "correct_wrong_BPTT_calls":count,
       "original_checkpoint_unchanged":true,"source_labels_grade_only":true,
       "S21_TEST_unopened":true,"no_model_promotion":true}));
}
/// AR028a: true original masked next-BPE, frozen Q64 local SCORE-space
/// adjoint. Physical source writer identities are posthoc-only metadata.
fn ar028d_shift8_query_score_adjoint(model: &ButterflyV4Model, training: &[Case], topology: &str) {
    assert_eq!(training.len(), 24);
    let prepared = ButterflyV4Prepared::from_model(model).unwrap();
    let mut count = 0usize;
    for pair in training.chunks_exact(2) {
        assert_eq!(pair[0].side, 0);
        assert_eq!(pair[1].side, 1);
        for (index, c) in pair.iter().enumerate() {
            let mut sess = prepared.new_session();
            for &token in &c.ids {
                prepared.step_greedy(token, &mut sess).unwrap();
            }
            let mem = &sess.kv_mem;
            let final_cache = sess.kv_last.as_ref().unwrap();
            let query = final_cache.q_out[..KV_KEY_DIM].to_vec();
            let locate = |value_step: usize| {
                let matches = (mem.start..mem.keys.len())
                    .filter(|&e| mem.entry_step[e] == value_step)
                    .collect::<Vec<_>>();
                assert_eq!(matches.len(), 1);
                matches[0]
            };
            let protocol = locate(4);
            let e0 = locate(c.source0_step);
            let e1 = locate(c.source1_step);
            assert_eq!(mem.entry_step[protocol] - 1, 3);
            assert_eq!(mem.tokens[e0], c.ids[c.source0_step]);
            assert_eq!(mem.tokens[e1], c.ids[c.source1_step]);
            let protocol_key = mem.key(0, protocol).to_vec();
            let source_keys = [mem.key(0, e0).to_vec(), mem.key(0, e1).to_vec()];
            let selected_writer_steps = final_cache
                .picked
                .iter()
                .map(|&e| mem.entry_step[e] - 1)
                .collect::<Vec<_>>();
            let selected_weights = final_cache.p.clone();
            let positive_support = selected_weights.iter().filter(|&&v| v > 0).count();
            for wrong in [false, true] {
                let tgt = if wrong {
                    pair[1 - index].target
                } else {
                    c.target
                };
                assert_ne!(c.target, pair[1 - index].target);
                let mut ids = c.ids.clone();
                ids.push(tgt);
                let mut mask = vec![0u8; ids.len()];
                *mask.last_mut().unwrap() = 1;
                let mut grad = ButterflyV4Grad::zeros_for(model);
                let (loss, n, trace) = model
                    .research_original_gradient_support_trace(&ids, &mask, &mut grad)
                    .unwrap();
                assert_eq!(n, 1);
                let supervised = trace
                    .iter()
                    .filter(|r| r.final_supervised)
                    .collect::<Vec<_>>();
                assert_eq!(supervised.len(), 1);
                let t = supervised[0];
                assert_eq!(t.step, c.ids.len() - 1);
                assert_eq!(t.a_supervised_query64, query);
                assert_eq!(t.a_supervised_dq_raw64.len(), KV_KEY_DIM);
                assert_eq!(t.a_supervised_dq_clamped64.len(), KV_KEY_DIM);
                let records = t
                    .n_nonzero_writer_score_credit
                    .iter()
                    .map(|rec| {
                        json!({
                            "read_step":rec.read_step,
                            "head":rec.head,
                            "writer_step":rec.writer_key_step,
                            "source_value_step":rec.source_value_step,
                            "positive_weight_q15":rec.positive_weight_q15,
                            "centered_dz":rec.centered_dz,
                            "physical_key64":rec.key64.to_vec(),
                            "original_query64":rec.query64.to_vec()
                        })
                    })
                    .collect::<Vec<_>>();
                count += 1;
                emit(json!({"stage":"AR028D_SHIFT8_NATIVE_QUERY_CREDIT",
                    "topology":topology,"score_shift":8,"article":c.article,
                    "reverse":c.reverse,"swap":c.swap,"side":c.side,
                    "wrong_target_control":wrong,
                    "original_true_BPE":c.target,
                    "original_wrong_BPE":pair[1-index].target,
                    "supervision_BPE":tgt,
                    "original_native_masked_BPE_loss":loss,
                    "prefix_sha256":sha(&c.ids.iter()
                        .flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                    "original_supervised_step":t.step,
                    "physical_protocol_writer_step":3,
                    "physical_actor0_writer_step":c.source0_step-1,
                    "physical_actor1_writer_step":c.source1_step-1,
                    "protocol_key64":protocol_key,
                    "actor0_key64":source_keys[0],
                    "actor1_key64":source_keys[1],
                    "original_query64":query,
                    "original_selected_writer_steps":selected_writer_steps,
                    "original_selected_weights_q15":selected_weights,
                    "native_positive_support":positive_support,
                    "native_original_dq_raw64":t.a_supervised_dq_raw64,
                    "native_original_score_gradient_shift":26,
                    "native_original_dq_clamped64":t.a_supervised_dq_clamped64,
                    "native_original_dz_entries":t.dz_nonzero,
                    "original_nonzero_writer_score_credit":records,
                    "native_original_next_BPE_BPTT":true,
                    "posthoc_writer_identity_only":true,
                    "original_native_inference_unchanged":true}));
            }
        }
    }
    assert_eq!(count, 48);
    emit(json!({"stage":"AR028D_SHIFT8_NATIVE_QUERY_CREDIT_COMPLETE",
       "topology":topology,"score_shift":8,"original_train_prefixes":24,
       "correct_wrong_BPTT_calls":count,
       "original_checkpoint_unchanged":true,"source_labels_grade_only":true,
       "S21_TEST_unopened":true,"no_model_promotion":true}));
}
fn ar027t_full_original_lexical_credit(tok:&ByteBpeTokenizer,model:&ButterflyV4Model,
    topology:&str) {
    let protocol=DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder=protocol.bind(tok).unwrap();
    let prepared=ButterflyV4Prepared::from_model(model).unwrap();
    let mut roster_hash=Sha256::new();
    let mut input_count=0usize;
    let mut gradient_count=0usize;
    for ap in [0usize,2,3] {
      for vp in [0usize,2,3] {
        for flip_actor in [false,true] {
          for flip_value in [false,true] {
            for reverse in [false,true] {
              for swap in [false,true] {
                let actors=[ACTORS[ap*2+usize::from(flip_actor)],
                    ACTORS[ap*2+usize::from(!flip_actor)]];
                let values=[VALUES[vp*2+usize::from(flip_value)],
                    VALUES[vp*2+usize::from(!flip_value)]];
                assert_ne!(actors[0],actors[1]);
                assert_ne!(values[0],values[1]);
                let fact=|ix:usize|format!("{} carried the {}.",
                    actors[ix],values[ix^usize::from(swap)]);
                let passage=if reverse {
                    format!("{} {}",fact(1),fact(0))
                } else {
                    format!("{} {}",fact(0),fact(1))
                };
                for side in [0usize,1] {
                    let txt=format!("{} What did {} carry?",passage,actors[side]);
                    let encoded=encoder.encode_assistant_prefix(&[Message {
                        role:"user",content:&txt
                    }]);
                    assert_eq!(encoded.special_token_occurrences,0);
                    let ids=encoded.tokens.iter()
                        .map(|&x|u16::try_from(x).unwrap()).collect::<Vec<_>>();
                    assert_eq!(&ids[..4],&[0,55,2728,28]);
                    let targets=[seq(tok,&format!(" {}",values[usize::from(swap)])),
                        seq(tok,&format!(" {}",values[1^usize::from(swap)]))];
                    assert!(targets.iter().all(|t|t.len()==1));
                    assert_ne!(targets[0][0],targets[1][0]);
                    let mut source_steps=[0usize;2];
                    for j in 0..2 {
                      let positions=ids.iter().enumerate()
                          .filter_map(|(i,&x)|(x==targets[j][0]).then_some(i))
                          .collect::<Vec<_>>();
                      assert_eq!(positions.len(),1,"true source token unique");
                      source_steps[j]=positions[0];
                      assert!(source_steps[j]>=4);
                    }
                    roster_hash.update(txt.as_bytes());
                    roster_hash.update([0]);
                    let mut sess=prepared.new_session();
                    for &token in &ids {prepared.step_greedy(token,&mut sess).unwrap();}
                    let mem=&sess.kv_mem;
                    let last=sess.kv_last.as_ref().unwrap();
                    let query64:[i32;KV_KEY_DIM]=last.q_out[..KV_KEY_DIM]
                        .try_into().unwrap();
                    let mut actor_keys=[[0i32;KV_KEY_DIM];2];
                    let mut actor_values:Vec<Vec<i32>>=Vec::with_capacity(2);
                    for j in 0..2 {
                      let e=(mem.start..mem.keys.len())
                        .find(|&e|mem.entry_step[e]==source_steps[j]).unwrap();
                      assert_eq!(mem.tokens[e],targets[j][0]);
                      actor_keys[j]=mem.keys[e];
                      actor_values.push(mem.values[e].clone());
                      assert_eq!(actor_values[j].len(),model.cfg.dim);
                    }
                    let scored=[kv_score(&query64,&actor_keys[0]),
                        kv_score(&query64,&actor_keys[1])];
                    let selected_writers=last.picked.iter()
                        .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>();
                    assert_eq!(last.picked.len(),last.p.len());
                    let selected_weights=last.p.clone();
                    let positive_support=selected_weights.iter()
                        .filter(|&&p|p>0).count();
                    input_count+=1;
                    for wrong in [false,true] {
                        let actual_target=targets[side^usize::from(wrong)][0];
                        let mut grad=ButterflyV4Grad::zeros_for(model);
                        let mut tokens=ids.clone();
                        tokens.push(actual_target);
                        let mut mask=vec![0u8;tokens.len()];
                        *mask.last_mut().unwrap()=1;
                        let (loss,n,trace)=model.research_original_gradient_support_trace(
                            &tokens,&mask,&mut grad).unwrap();
                        assert_eq!(n,1);
                        let supervised=trace.iter()
                            .find(|t|t.final_supervised).unwrap();
                        let dr=&supervised.t_original_supervised_dr;
                        assert_eq!(dr.len(),model.cfg.dim);
                        let mut read_raw=[0i64;2];
                        for j in 0..2 {
                            for (&dx,&uv) in dr.iter().zip(&actor_values[j]) {
                                read_raw[j]+=i64::from(dx)*i64::from(uv);
                            }
                        }
                        gradient_count+=1;
                        emit(json!({"stage":"AR027T_FULL_NATIVE_BPE_CREDIT",
                            "topology":topology,
                            "actor_pair_article":ap,"value_pair_article":vp,
                            "actor_flip":flip_actor,"value_flip":flip_value,
                            "reverse":reverse,"swap":swap,"side":side,
                            "wrong_target":wrong,
                            "prompt_sha256":sha(txt.as_bytes()),
                            "prefix_sha256":sha(&ids.iter()
                                .flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                            "original_prefix_token_count":ids.len(),
                            "source_value_steps":source_steps,
                            "source_writer_steps":[source_steps[0]-1,source_steps[1]-1],
                            "true_target_BPE":targets[side][0],
                            "wrong_actor_BPE":targets[1-side][0],
                            "actual_target_BPE":actual_target,
                            "original_native_masked_BPE_loss":loss,
                            "original_supervised_step":supervised.step,
                            "original_dr1024":dr,
                            "original_physical_actor0_value":actor_values[0],
                            "original_physical_actor1_value":actor_values[1],
                            "original_query64":query64.to_vec(),
                            "original_actor0_key64":actor_keys[0].to_vec(),
                            "original_actor1_key64":actor_keys[1].to_vec(),
                            "original_actor_QK_scores":scored,
                            "native_selected_writer_steps":selected_writers,
                            "native_selected_weights_q15":selected_weights,
                            "native_positive_support":positive_support,
                            "native_nonzero_centered_dz":supervised.dz_nonzero,
                            "original_readout_dot_raw":read_raw,
                            "original_readout_dot_rounded":[
                                (read_raw[0]+(1<<14))>>15,
                                (read_raw[1]+(1<<14))>>15
                            ],
                            "posthoc_source_address_grade_only":true,
                            "no_native_forward_or_BPTT_changes":true}));
                    }
                }
              }
            }
          }
        }
      }
    }
    assert_eq!(input_count,288);
    assert_eq!(gradient_count,576);
    let rost=format!("{:x}",roster_hash.finalize());
    assert_eq!(rost,"c9e1909b1865877c0c3c535334fefa2e6f0343861e8ef5d71247fb77725155cc");
    emit(json!({"stage":"AR027T_FULL_COMPLETE","topology":topology,
        "inputs":input_count,"original_native_BPE_gradients":gradient_count,
        "roster_sha256":rost,
        "checkpoint_frozen_sha256":MODEL,
        "original_model_unchanged":true,
        "no_source_address_gradient":true,
        "S21_TEST_unopened":true,"no_model_promotion":true}));
}
fn ar027s_pilot_original_BPE(tok:&ByteBpeTokenizer,model:&ButterflyV4Model) {
    let protocol=DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder=protocol.bind(tok).unwrap();
    let mut examples=0usize;
    let mut gradients=0usize;
    for ap in [0usize,2,3] {
      for vp in [0usize,2,3] {
        for reverse in [false,true] {
          let swap=reverse;
          let actors=[ACTORS[ap*2],ACTORS[ap*2+1]];
          let values=[VALUES[vp*2],VALUES[vp*2+1]];
          let fact=|ix:usize|format!("{} carried the {}.",
              actors[ix],values[ix^usize::from(swap)]);
          let passage=if reverse {
              format!("{} {}",fact(1),fact(0))
          } else {
              format!("{} {}",fact(0),fact(1))
          };
          for side in [0usize,1] {
            let txt=format!("{} What did {} carry?",passage,actors[side]);
            let encoded=encoder.encode_assistant_prefix(&[Message {
                role:"user",content:&txt
            }]);
            assert_eq!(encoded.special_token_occurrences,0);
            let ids=encoded.tokens.iter().map(|&x|u16::try_from(x).unwrap())
                .collect::<Vec<_>>();
            let targets=[seq(tok,&format!(" {}",values[usize::from(swap)])),
                seq(tok,&format!(" {}",values[1^usize::from(swap)]))];
            assert!(targets.iter().all(|x|x.len()==1));
            assert_ne!(targets[0][0],targets[1][0]);
            let mut source_steps=[0usize;2];
            for j in 0..2 {
                let matches=ids.iter().enumerate()
                    .filter_map(|(i,&t)|(t==targets[j][0]).then_some(i))
                    .collect::<Vec<_>>();
                assert_eq!(matches.len(),1);
                source_steps[j]=matches[0];
                assert!(source_steps[j]>=4);
            }
            examples+=1;
            let base=ButterflyV4Prepared::from_model(model).unwrap();
            let mut session=base.new_session();
            for &token in &ids {base.step_greedy(token,&mut session).unwrap();}
            let q:[i32;KV_KEY_DIM]=session.kv_last.as_ref().unwrap()
                .q_out[..KV_KEY_DIM].try_into().unwrap();
            let mut scores=[0i32;2];
            for j in 0..2 {
                let mem=&session.kv_mem;
                let entry=(mem.start..mem.keys.len())
                    .find(|&e|mem.entry_step[e]==source_steps[j]).unwrap();
                scores[j]=kv_score(&q,&mem.keys[entry]);
            }
            for wrong in [false,true] {
                let target=targets[side^usize::from(wrong)][0];
                let mut grad=ButterflyV4Grad::zeros_for(model);
                let mut tokens=ids.clone();
                tokens.push(target);
                let mut mask=vec![0u8;tokens.len()];
                *mask.last_mut().unwrap()=1;
                let (loss,n,trace)=model.research_original_gradient_support_trace(
                    &tokens,&mask,&mut grad).unwrap();
                assert_eq!(n,1);
                let supervised=trace.iter().find(|t|t.final_supervised).unwrap();
                gradients+=1;
                emit(json!({"stage":"AR027S_PILOT_ORIGINAL_BPE",
                    "actor_pair_article":ap,"value_pair_article":vp,
                    "reverse":reverse,"swap":swap,"side":side,
                    "wrong_target":wrong,"original_target":targets[side][0],
                    "actual_target":target,
                    "prompt_sha256":sha(txt.as_bytes()),
                    "prefix_sha256":sha(&ids.iter()
                        .flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                    "source_value_steps":source_steps,
                    "source_writer_steps":[source_steps[0]-1,source_steps[1]-1],
                    "original_native_actor_QK_scores":scores,
                    "loss_original_masked_next_BPE":loss,
                    "supervised_read_step":supervised.step,
                    "original_dr_nonzero":supervised.dr_nonzero,
                    "native_positive_support":supervised.sparse_support,
                    "native_nonzero_dz":supervised.dz_nonzero,
                    "native_q_product_post_nonzero":supervised.q_product_post_nonzero,
                    "native_k_product_post_nonzero":supervised.k_product_post_nonzero,
                    "no_source_label_gradient":true}));
            }
          }
        }
      }
    }
    assert_eq!(examples,36);
    assert_eq!(gradients,72);
    emit(json!({"stage":"AR027S_PILOT_COMPLETE",
        "examples":examples,"original_BPE_gradients":gradients,
        "original_model_frozen":true,"source_labels_posthoc_only":true,
        "no_model_promotion":true,"S21_TEST_unopened":true}));
}
fn ar027s_validate_permutation_roster(tok:&ByteBpeTokenizer,model:&ButterflyV4Model,
    original_checkpoint_unchanged:bool) {
    let protocol=DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder=protocol.bind(tok).unwrap();
    let actor_pairs=[0usize,2,3];
    let value_pairs=[0usize,2,3];
    let mut total=0usize;
    let mut tokens_seen=std::collections::BTreeSet::new();
    let mut roster_hash=Sha256::new();
    let prepared=ButterflyV4Prepared::from_model(model).unwrap();
    for &ap in &actor_pairs {
      for &vp in &value_pairs {
        for flip_actor in [false,true] {
          for flip_value in [false,true] {
            for reverse in [false,true] {
              for swap in [false,true] {
                let actors=[ACTORS[ap*2+usize::from(flip_actor)],
                            ACTORS[ap*2+usize::from(!flip_actor)]];
                let values=[VALUES[vp*2+usize::from(flip_value)],
                            VALUES[vp*2+usize::from(!flip_value)]];
                assert_ne!(actors[0],actors[1]);
                assert_ne!(values[0],values[1]);
                for side in [0usize,1] {
                    let fact=|ix:usize|format!("{} carried the {}.",
                        actors[ix],values[ix^usize::from(swap)]);
                    let passage=if reverse {
                        format!("{} {}",fact(1),fact(0))
                    } else {
                        format!("{} {}",fact(0),fact(1))
                    };
                    let txt=format!("{} What did {} carry?",passage,actors[side]);
                    let encoded=encoder.encode_assistant_prefix(&[Message {
                        role:"user",content:&txt
                    }]);
                    assert_eq!(encoded.special_token_occurrences,0);
                    let ids=encoded.tokens.iter()
                        .map(|&x|u16::try_from(x).unwrap()).collect::<Vec<_>>();
                    assert_eq!(&ids[..4],&[0,55,2728,28]);
                    let targets=[seq(tok,&format!(" {}",values[usize::from(swap)])),
                        seq(tok,&format!(" {}",values[1^usize::from(swap)]))];
                    assert!(targets.iter().all(|t|t.len()==1));
                    assert_ne!(targets[0][0],targets[1][0]);
                    let mut source_steps=[0usize;2];
                    for j in 0..2 {
                      let positions=ids.iter().enumerate().filter_map(|(i,&x)|
                        (x==targets[j][0]).then_some(i)).collect::<Vec<_>>();
                      assert_eq!(positions.len(),1,
                        "Each value token appears exactly once in original TRAIN passage");
                      source_steps[j]=positions[0];
                      assert!(source_steps[j]>3);
                    }
                    let mut session=prepared.new_session();
                    for &token in &ids {prepared.step_greedy(token,&mut session).unwrap();}
                    let mem=&session.kv_mem;
                    let q:[i32;KV_KEY_DIM]=session.kv_last.as_ref().unwrap()
                        .q_out[..KV_KEY_DIM].try_into().unwrap();
                    let mut source_score=[0i32;2];
                    for j in 0..2 {
                      let e=(mem.start..mem.keys.len())
                        .find(|&e|mem.entry_step[e]==source_steps[j])
                        .expect("native original causal actor value key");
                      assert_eq!(mem.entry_step[e]-1,source_steps[j]-1);
                      source_score[j]=kv_score(&q,&mem.keys[e]);
                    }
                    roster_hash.update(txt.as_bytes());
                    roster_hash.update([0]);
                    tokens_seen.insert(targets[side][0]);
                    emit(json!({"stage":"AR027S_TRAIN_PERMUTATION_VALIDATE",
                        "actor_pair_article":ap,"value_pair_article":vp,
                        "actor_flip":flip_actor,"value_flip":flip_value,
                        "reverse":reverse,"swap":swap,"side":side,
                        "prompt_sha256":sha(txt.as_bytes()),
                        "prefix_sha256":sha(&ids.iter()
                            .flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                        "original_prefix_token_count":ids.len(),
                        "source_value_steps":source_steps,
                        "source_writer_steps":[source_steps[0]-1,source_steps[1]-1],
                        "actual_target_original_BPE":targets[side][0],
                        "wrong_target_original_BPE":targets[1-side][0],
                        "native_actor_QK_source_scores":source_score,
                        "source_labels_posthoc_only":true}));
                    total+=1;
                }
              }
            }
          }
        }
      }
    }
    assert_eq!(total,3*3*2*2*2*2*2);
    emit(json!({"stage":"AR027S_VALIDATE_COMPLETE",
        "rows":total,"actor_article_pairs":[0,2,3],
        "value_article_pairs":[0,2,3],
        "distinct_BPE_targets":tokens_seen.len(),
        "roster_sha256":format!("{:x}",roster_hash.finalize()),
        "checkpoint_unchanged":original_checkpoint_unchanged,
        "research_transport_unversioned_not_serialized":true,
        "source_labels_posthoc_only":true,
        "S21_TEST_unopened":true,"no_model_promotion":true}));
}
/// AR027u read-only original frozen input E, physical memory U and untied
/// original output head R and C. These are different learned spaces and their
/// cosine is NOT an original inference operator or evidence of source binding.
/// AR027v read-only original projected hierarchical coarse/fine and COPY heads.
/// Actual copied gate weights and scores come from the original model's own
/// native target-loss probe; this does NOT change inference or gradients.
/// AR028h: original source-memory VALUE removal and original hierarchical
/// copy-vote-only score intervention. Both are read-only and never promote.
/// AR028i original actual actor-to-actor VALUE swap (not a source teacher).
/// The same physically selected K64, causal writer steps and copied token IDs
/// remain unchanged. Original and explicitly copy-disabled model branches
/// are separated, and all original true/wrong hierarchical losses are native.
/// AR028j original native frozen combined-memory read and residual diagnostic.
/// Recreates ACTUAL native Q15 weighted 1024D source read from selected writers,
/// then tests a source-INDEPENDENT gain perturbation on a model clone. This
/// never chooses or rewards a correct source physical address in training.
fn ar028j_original_combined_read(tok:&ByteBpeTokenizer,
    model:&ButterflyV4Model,topology:&str) {
    use uor_r4_native_vector::butterfly_kvread::{kv_combine,kv_residual_add};
    assert!(matches!(topology,"ring1"|"ring7"));
    let roster=cases(tok,&[0,2,3]);
    assert_eq!(roster.len(),24);
    let kv=model.kv.as_ref().unwrap();
    assert_eq!(kv.o_gain_q12.len(),1024);
    let gain_nonzero=kv.o_gain_q12.iter().filter(|&&g|g!=0).count();
    assert_eq!(gain_nonzero,1024);
    let mut zero_gain=model.clone();
    zero_gain.kv.as_mut().unwrap().o_gain_q12.fill(0);
    let mut doubled_gain=model.clone();
    for g in &mut doubled_gain.kv.as_mut().unwrap().o_gain_q12 {
        *g=(2i32*i32::from(*g)).clamp(i32::from(i16::MIN),i32::from(i16::MAX)) as i16;
    }
    let configurations=[
        ("original",model),("zero_gain",&zero_gain),("doubled_gain",&doubled_gain)
    ];
    let mut completed=0usize;
    for pair in roster.chunks_exact(2) {
      for (idx,c) in pair.iter().enumerate() {
        let wrong=pair[1-idx].target;
        let last=*c.ids.last().unwrap();
        let source=if c.side==0{c.source0_step}else{c.source1_step};
        let other=if c.side==0{c.source1_step}else{c.source0_step};
        let mut variants=Vec::new();
        for (name,m) in configurations {
            let prepared=ButterflyV4Prepared::from_model(m).unwrap();
            let mut fast=prepared.new_session();
            for &token in &c.ids {prepared.step_greedy(token,&mut fast).unwrap();}
            let cache=fast.kv_last.as_ref().unwrap();
            let mem=&fast.kv_mem;
            assert_eq!(cache.r.len(),1024);
            let original_gain=&m.kv.as_ref().unwrap().o_gain_q12;
            let picked=cache.picked.clone();
            let weights=cache.p.clone();
            assert_eq!(picked.len(),weights.len());
            let mut read=vec![0i32;1024];
            if !picked.is_empty() {
                let selected=picked.iter().map(|&e|mem.values[e].as_slice()).collect::<Vec<_>>();
                kv_combine(&weights,&selected,&mut read);
                let mut tmp=vec![0i32;1024];
                for head in &cache.extra {
                    let values=head.picked.iter().map(|&e|mem.values[e].as_slice()).collect::<Vec<_>>();
                    kv_combine(&head.p,&values,&mut tmp);
                    for (r,&v) in read.iter_mut().zip(&tmp){
                        *r=(i64::from(*r)+i64::from(v)).clamp(-(1<<22),1<<22) as i32;
                    }
                }
            }
            assert_eq!(read,cache.r);
            let mut residual_native=cache.x_trunk.clone();
            if cache.residual && !picked.is_empty(){
                kv_residual_add(&mut residual_native,original_gain,&read);
            }
            let source_entries=(mem.start..mem.keys.len())
                .filter(|&e|mem.entry_step[e]==source).collect::<Vec<_>>();
            let other_entries=(mem.start..mem.keys.len())
                .filter(|&e|mem.entry_step[e]==other).collect::<Vec<_>>();
            assert_eq!(source_entries.len(),1);
            assert_eq!(other_entries.len(),1);
            let source_entry=source_entries[0];
            let other_entry=other_entries[0];
            let source_positive=picked.iter().zip(&weights)
                .any(|(&e,&w)|e==source_entry&&w>0);
            let other_positive=picked.iter().zip(&weights)
                .any(|(&e,&w)|e==other_entry&&w>0);
            let gain_l1=original_gain.iter().map(|&g|i64::from(g).abs()).sum::<i64>();
            let residual_l1=residual_native.iter().zip(&cache.x_trunk)
                .map(|(&a,&b)|i64::from(a-b).abs()).sum::<i64>();
            let read_l1=read.iter().map(|&x|i64::from(x).abs()).sum::<i64>();
            let selected_source_steps=picked.iter().map(|&e|mem.entry_step[e]).collect::<Vec<_>>();
            let selected_values=picked.iter().map(|&e|mem.values[e].clone()).collect::<Vec<_>>();
            let original_source_top1=picked.first().map(|&e|e==source_entry).unwrap_or(false);
            let mut causal=m.new_session();
            for &t in &c.ids[..c.ids.len()-1] {m.step(t,&mut causal).unwrap();}
            let baseline_causal=causal.clone();
            let probe_true=m.research_native_target_loss_probe(last,c.target,&mut causal).unwrap();
            let probe_wrong=m.research_native_target_loss_probe(last,wrong,&mut baseline_causal.clone()).unwrap();
            let mut greedy=m.new_session();
            let mut predicted=0u16;
            for &t in &c.ids {predicted=m.step(t,&mut greedy).unwrap().greedy_token;}
            assert_eq!(probe_true.v_original_projected_h_coarse,fast.last_hidden_coarse_q15());
            assert_eq!(probe_true.v_original_projected_h_fine,fast.last_hidden_fine_q15());
            assert_eq!(probe_true.loss,probe_true.coarse_loss+probe_true.fine_loss);
            assert_eq!(probe_wrong.loss,probe_wrong.coarse_loss+probe_wrong.fine_loss);
            variants.push(json!({
                "variant":name,
                "original_gain_L1":gain_l1,
                "original_gain_nonzero":original_gain.iter().filter(|&&x|x!=0).count(),
                "original_gain_q12":original_gain,
                "read_residual_enabled":cache.residual,
                "selected_value_entry_indices":picked,
                "selected_source_value_steps":selected_source_steps,
                "selected_weight_Q15":weights,
                "selected_actual_1024D_values":selected_values,
                "native_combined_read_1024D":read,
                "native_cache_combined_read_matches_reconstruction":true,
                "pre_residual_trunk_1024D":cache.x_trunk,
                "post_residual_trunk_1024D":residual_native,
                "combined_read_L1":read_l1,
                "weighted_residual_L1":residual_l1,
                "requested_actor_source_step":source,
                "other_actor_source_step":other,
                "requested_actor_source_positive":source_positive,
                "other_actor_source_positive":other_positive,
                "requested_actor_source_TOP1":original_source_top1,
                "original_greedy_BPE":predicted,
                "original_true_NTP_loss":probe_true.loss,
                "original_wrong_NTP_loss":probe_wrong.loss,
                "original_true_coarse_loss":probe_true.coarse_loss,
                "original_true_fine_loss":probe_true.fine_loss,
                "original_wrong_coarse_loss":probe_wrong.coarse_loss,
                "original_wrong_fine_loss":probe_wrong.fine_loss,
                "original_true_full_coarse_scores":probe_true.v_original_mixed_coarse_scores,
                "original_wrong_full_coarse_scores":probe_wrong.v_original_mixed_coarse_scores,
                "original_true_conditional_fine_scores":probe_true.v_original_mixed_fine_scores_for_target_cell,
                "original_wrong_conditional_fine_scores":probe_wrong.v_original_mixed_fine_scores_for_target_cell,
                "original_hidden_coarse_1024D":probe_true.v_original_projected_h_coarse,
                "original_hidden_fine_1024D":probe_true.v_original_projected_h_fine,
                "native_copy_coarse_gates":probe_true.v_copy_coarse_gates,
                "native_copy_fine_gates":probe_true.v_copy_fine_gates,
                "native_copy_slots":probe_true.v_copy_slots_by_head,
                "no_source_address_training_teacher":true
            }));
        }
        assert_eq!(variants.len(),3);
        let original=&variants[0];let disabled=&variants[1];let doubled=&variants[2];
        for branch in [disabled,doubled] {
            assert_eq!(original["selected_value_entry_indices"],branch["selected_value_entry_indices"]);
            assert_eq!(original["selected_weight_Q15"],branch["selected_weight_Q15"]);
            assert_eq!(original["selected_source_value_steps"],branch["selected_source_value_steps"]);
            assert_eq!(original["native_combined_read_1024D"],branch["native_combined_read_1024D"]);
            assert_eq!(original["native_copy_slots"],branch["native_copy_slots"]);
        }
        completed+=1;
        emit(json!({"stage":"AR028J_ORIGINAL_NATIVE_COMBINED_READ",
            "topology":topology,"article":c.article,
            "reverse":c.reverse,"swap":c.swap,"side":c.side,
            "true_BPE":c.target,"wrong_BPE":wrong,
            "prefix_sha256":sha(&c.ids.iter().flat_map(|&x|x.to_le_bytes()).collect::<Vec<_>>()),
            "actual_original_native_model_unchanged":true,
            "variants":variants
        }));
      }
    }
    assert_eq!(completed,24);
    emit(json!({"stage":"AR028J_NATIVE_COMBINED_READ_COMPLETE",
        "topology":topology,
        "TRAIN_24_original_questions":completed,
        "source_address_training_oracle":false,
        "no_original_BPTT_or_optimizer":true,
        "frozen_original_input_checkpoint_unchanged":true,
        "no_candidate_promotion":true,
        "S21_TEST_unopened":true
    }));
}
/// Original frozen native UORBFY04 source key geometry, source identity is
/// used ONLY after the original model has selected its memory entries.
fn ar028k_native_key_geometry(tok: &ByteBpeTokenizer, model: &ButterflyV4Model, topology: &str) {
    use uor_r4_native_vector::butterfly_kvread::{
        kv_score, kv_sparsemax, kv_top_k, research_native_candidate_geometry_score,
        research_set_native_key_geometry_mode, research_set_native_score_shift,
    };
    let train = cases(tok, &[0, 2, 3]);
    assert_eq!(train.len(), 24);
    assert!(matches!(topology, "ring1" | "ring7"));
    for mode in [0u32, 1, 2, 3] {
        research_set_native_score_shift(0);
        research_set_native_key_geometry_mode(mode);
        let prepared = ButterflyV4Prepared::from_model(model).unwrap();
        let mut paired = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        let mut generated = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        let mut tp = 0usize;
        let mut win = 0usize;
        let mut protocol_win = 0usize;
        let mut greedy_good = 0usize;
        let mut mass = [0i64; 4];
        let mut losses = [0u64; 2];
        for pair in train.chunks_exact(2) {
            assert_eq!(pair[0].side, 0);
            assert_eq!(pair[1].side, 1);
            for (ix, c) in pair.iter().enumerate() {
                let wrong = pair[1 - ix].target;
                assert_ne!(wrong, c.target);
                let mut fast = prepared.new_session();
                let mut predicted = 0u16;
                for &token in &c.ids {
                    predicted = prepared.step_greedy(token, &mut fast).unwrap();
                }
                let mut slow = model.new_session();
                for &token in &c.ids[..c.ids.len() - 1] {
                    model.step(token, &mut slow).unwrap();
                }
                let last = *c.ids.last().unwrap();
                let true_probe = model
                    .research_native_target_loss_probe(last, c.target, &mut slow.clone())
                    .unwrap();
                let wrong_probe = model
                    .research_native_target_loss_probe(last, wrong, &mut slow.clone())
                    .unwrap();
                let original_step = model.step(last, &mut slow).unwrap();
                assert_eq!(predicted, original_step.greedy_token);
                assert_eq!(
                    true_probe.loss,
                    true_probe.coarse_loss + true_probe.fine_loss
                );
                assert_eq!(
                    wrong_probe.loss,
                    wrong_probe.coarse_loss + wrong_probe.fine_loss
                );
                let cache = fast.kv_last.as_ref().unwrap();
                let mem = &fast.kv_mem;
                let asked = if c.side == 0 {
                    c.source0_step
                } else {
                    c.source1_step
                };
                let other = if c.side == 0 {
                    c.source1_step
                } else {
                    c.source0_step
                };
                let protocol_step = 4usize;
                let mut head_data = Vec::new();
                for head in 0..(1 + cache.extra.len()) {
                    let (pick, z, p) = if head == 0 {
                        (&cache.picked, &cache.z, &cache.p)
                    } else {
                        let c = &cache.extra[head - 1];
                        (&c.picked, &c.z, &c.p)
                    };
                    let q: [i32; 64] = cache.q_out[head * 64..(head + 1) * 64].try_into().unwrap();
                    let keys = if head == 0 {
                        &mem.keys
                    } else {
                        &mem.keys_x[head - 1]
                    };
                    let candidates = (mem.start..keys.len()).collect::<Vec<_>>();
                    let source_steps = candidates
                        .iter()
                        .map(|&e| mem.entry_step[e])
                        .collect::<Vec<_>>();
                    let source_keys = candidates
                        .iter()
                        .map(|&e| keys[e].to_vec())
                        .collect::<Vec<_>>();
                    let raw = candidates
                        .iter()
                        .map(|&e| kv_score(&q, &keys[e]))
                        .collect::<Vec<_>>();
                    let scores = candidates
                        .iter()
                        .map(|&e| {
                            research_native_candidate_geometry_score(
                                &q,
                                &keys[e],
                                if e > mem.start {
                                    Some(&keys[e - 1])
                                } else {
                                    None
                                },
                            )
                        })
                        .collect::<Vec<_>>();
                    let top = kv_top_k(&scores);
                    let actual_picked = top.iter().map(|&(i, _)| candidates[i]).collect::<Vec<_>>();
                    let actual_z = top.iter().map(|&(_, s)| s).collect::<Vec<_>>();
                    let (actual_p, _) = kv_sparsemax(&actual_z);
                    assert_eq!(&actual_picked, pick);
                    assert_eq!(&actual_z, z);
                    assert_eq!(&actual_p, p);
                    let picked_steps = pick.iter().map(|&e| mem.entry_step[e]).collect::<Vec<_>>();
                    let mut categories = [0i64; 4];
                    for (&e, &weight) in pick.iter().zip(p) {
                        if weight <= 0 {
                            continue;
                        }
                        let step = mem.entry_step[e];
                        let index = if step == asked {
                            0
                        } else if step == other {
                            1
                        } else if step == protocol_step {
                            2
                        } else {
                            3
                        };
                        categories[index] += i64::from(weight);
                    }
                    if head == 0 {
                        for j in 0..4 {
                            mass[j] += categories[j];
                        }
                    }
                    head_data.push(json!({
                        "head":head,"query64":q.to_vec(),
                        "candidate_entry_indices":candidates,
                        "candidate_entry_steps":source_steps,
                        "candidate_key64":source_keys,
                        "candidate_raw_q18_score":raw,
                        "candidate_competition_score":scores,
                        "selected_entry_indices":actual_picked,
                        "selected_entry_steps":picked_steps,
                        "selected_competition_scores":actual_z,
                        "selected_Q15_weight":actual_p,
                        "posthoc_category_mass_Q15":{
                            "asked":categories[0],"other_actor":categories[1],
                            "protocol":categories[2],"other_prefix":categories[3]
                        }
                    }));
                }
                let asked_win = cache
                    .picked
                    .first()
                    .map_or(false, |&e| mem.entry_step[e] == asked);
                let protocol_first = cache
                    .picked
                    .first()
                    .map_or(false, |&e| mem.entry_step[e] == protocol_step);
                let positive = cache
                    .picked
                    .iter()
                    .zip(&cache.p)
                    .any(|(&e, &w)| w > 0 && mem.entry_step[e] == asked);
                tp += usize::from(positive);
                win += usize::from(asked_win);
                protocol_win += usize::from(protocol_first);
                greedy_good += usize::from(predicted == c.target);
                losses[0] += true_probe.loss;
                losses[1] += wrong_probe.loss;
                let key = (c.article, c.reverse, c.swap);
                paired.entry(key).or_insert([false; 2])[c.side] = asked_win;
                generated.entry(key).or_insert([false; 2])[c.side] = predicted == c.target;
                assert_eq!(
                    true_probe.v_original_mixed_coarse_scores,
                    wrong_probe.v_original_mixed_coarse_scores
                );
                let true_slot = usize::from(model.vocab_perm[usize::from(c.target)]);
                let wrong_slot = usize::from(model.vocab_perm[usize::from(wrong)]);
                emit(json!({"stage":"AR028K_NATIVE_SOURCE_CASE",
                    "topology":topology,"mode":mode,"article":c.article,
                    "reverse":c.reverse,"swap":c.swap,"side":c.side,
                    "prefix_sha256":sha(&c.ids.iter().flat_map(|&v|v.to_le_bytes()).collect::<Vec<_>>()),
                    "true_BPE":c.target,"wrong_BPE":wrong,
                    "asked_source_entry_step":asked,"other_actor_entry_step":other,
                    "protocol_entry_step":protocol_step,
                    "native_greedy_BPE":predicted,
                    "true_original_NTP_loss":true_probe.loss,
                    "wrong_original_NTP_loss":wrong_probe.loss,
                    "true_original_coarse_loss":true_probe.coarse_loss,
                    "true_original_fine_loss":true_probe.fine_loss,
                    "wrong_original_coarse_loss":wrong_probe.coarse_loss,
                    "wrong_original_fine_loss":wrong_probe.fine_loss,
                    "true_target_slot":true_slot,
                    "wrong_target_slot":wrong_slot,
                    "mixed_coarse_scores":true_probe.v_original_mixed_coarse_scores,
                    "mixed_true_fine_scores":true_probe.v_original_mixed_fine_scores_for_target_cell,
                    "mixed_wrong_fine_scores":wrong_probe.v_original_mixed_fine_scores_for_target_cell,
                    "requested_actor_positive_Q15":positive,
                    "requested_actor_TOP1":asked_win,
                    "protocol_TOP1":protocol_first,
                    "native_heads":head_data,
                    "source_labels_posthoc_only":true
                }));
            }
        }
        let reciprocal = paired.values().filter(|b| b[0] && b[1]).count();
        let reciprocal_gen = generated.values().filter(|b| b[0] && b[1]).count();
        assert_eq!(paired.len(), 12);
        let mut ordinary4 = 0u64;
        let mut ordinary_correct = 0usize;
        for (i, text) in ORDINARY16[..4].iter().enumerate() {
            let ids = seq(tok, text);
            let target = *ids.last().unwrap();
            let (pred, loss, _, _, _) = eval(model, &prepared, &ids[..ids.len() - 1], target);
            ordinary4 += loss;
            ordinary_correct += usize::from(pred == target);
            emit(json!({"stage":"AR028K_NATIVE_ORDINARY4",
                "topology":topology,"mode":mode,"index":i,
                "target":target,"actual_greedy":pred,
                "native_true_BPE_loss":loss,"not_S21_TEST":true}));
        }
        emit(json!({"stage":"AR028K_NATIVE_MODE_SUMMARY",
            "topology":topology,"mode":mode,"cases":24,"reciprocal_pairs":12,
            "asked_positive":tp,"asked_TOP1":win,"protocol_TOP1":protocol_win,
            "Q15_mass_asked":mass[0],"Q15_mass_other_actor":mass[1],
            "Q15_mass_protocol":mass[2],"Q15_mass_other_prefix":mass[3],
            "reciprocal_asked_TOP1":reciprocal,
            "native_correct_greedy_BPE":greedy_good,
            "reciprocal_correct_greedy_BPE":reciprocal_gen,
            "native_true_NTP_sum":losses[0],
            "native_wrong_NTP_sum":losses[1],
            "ordinary4_loss":ordinary4,
            "ordinary4_correct":ordinary_correct,
            "zero_training_original_model":true}));
    }
    research_set_native_key_geometry_mode(0);
    research_set_native_score_shift(0);
    emit(json!({"stage":"AR028K_NATIVE_COMPLETE",
        "topology":topology,"mode_count":4,
        "native_actor_queries_per_mode":24,
        "research_modes_reset":true,
        "original_checkpoint_untouched":true,
        "S21_TEST_unopened":true,
        "no_training_or_promotion":true}));
}
fn ar028i_original_physical_value_swap(
    tok:&ByteBpeTokenizer, model:&ButterflyV4Model,topology:&str) {
    assert!(matches!(topology,"ring1"|"ring7"));
    let train=cases(tok,&[0,2,3]);
    assert_eq!(train.len(),24);
    let mut diagnostic=model.clone();
    let gate=diagnostic.kv.as_mut().unwrap().copy.as_mut().unwrap();
    gate.w.fill(0);
    gate.b_q14.fill(0);
    for h in &mut gate.extra {
        h.w.fill(0);
        h.b_q14.fill(0);
    }
    // The research-attached identity model carries an intentionally
    // unserializable transport. Only the untouched on-disk UORBFY04 model
    // can be compared by serialization. Native main validates that
    // frozen checkpoint BEFORE enabling this research attachment.
    let kvg=model.kv.as_ref().unwrap();
    let original_o_gain_nonzero=kvg.o_gain_q12.iter().filter(|&&g|g!=0).count();
    assert_eq!(original_o_gain_nonzero,1024);
    let mut cases=0usize;
    for pair in train.chunks_exact(2) {
      assert_eq!(pair[0].side,0);
      assert_eq!(pair[1].side,1);
      for (idx,c) in pair.iter().enumerate() {
        let wrong=pair[1-idx].target;
        assert_ne!(c.target,wrong);
        let s0=c.source0_step;
        let s1=c.source1_step;
        let source=if c.side==0{s0}else{s1};
        let other=if c.side==0{s1}else{s0};
        let mut controls=Vec::new();
        for (copy_disabled,m) in [(false,model),(true,&diagnostic)] {
            let mut ready=m.new_session();
            for &token in &c.ids[..c.ids.len()-1] {
                m.step(token,&mut ready).unwrap();
            }
            let entries=|step:usize|{
                let xs=(ready.kv_mem.start..ready.kv_mem.keys.len())
                    .filter(|&e|ready.kv_mem.entry_step[e]==step).collect::<Vec<_>>();
                assert_eq!(xs.len(),1);
                xs[0]
            };
            let entry0=entries(s0);
            let entry1=entries(s1);
            assert_ne!(entry0,entry1);
            let v0=ready.kv_mem.values[entry0].clone();
            let v1=ready.kv_mem.values[entry1].clone();
            assert_eq!(v0.len(),1024);assert_eq!(v1.len(),1024);
            let difference_l1=v0.iter().zip(&v1)
                .map(|(&a,&b)|i64::from(a-i64::from(b) as i32).abs()).sum::<i64>();
            let mut swapped=ready.clone();
            swapped.kv_mem.values[entry0]=v1.clone();
            swapped.kv_mem.values[entry1]=v0.clone();
            assert_eq!(swapped.kv_mem.keys,ready.kv_mem.keys);
            assert_eq!(swapped.kv_mem.tokens,ready.kv_mem.tokens);
            assert_eq!(swapped.kv_mem.entry_step,ready.kv_mem.entry_step);
            assert_eq!(swapped.kv_mem.start,ready.kv_mem.start);
            let finaltok=*c.ids.last().unwrap();
            let output_before=m.step(finaltok,&mut ready).unwrap();
            let output_after=m.step(finaltok,&mut swapped).unwrap();
            assert_eq!(ready.kv_mem.keys,swapped.kv_mem.keys);
            assert_eq!(ready.kv_mem.tokens,swapped.kv_mem.tokens);
            assert_eq!(ready.kv_mem.entry_step,swapped.kv_mem.entry_step);
            let native_for=|mut sess:uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Session,
                            target:u16|{
                m.research_native_target_loss_probe(finaltok,target,&mut sess).unwrap()
            };
            // Native loss probes need the unadvanced original prefix session.
            let mut original_prefix=m.new_session();
            for &token in &c.ids[..c.ids.len()-1]{
                m.step(token,&mut original_prefix).unwrap();
            }
            let mut swapped_prefix=original_prefix.clone();
            swapped_prefix.kv_mem.values[entry0]=v1.clone();
            swapped_prefix.kv_mem.values[entry1]=v0.clone();
            let true_before=native_for(original_prefix.clone(),c.target);
            let wrong_before=native_for(original_prefix,wrong);
            let true_after=native_for(swapped_prefix.clone(),c.target);
            let wrong_after=native_for(swapped_prefix,wrong);
            assert_eq!(true_before.loss,true_before.coarse_loss+true_before.fine_loss);
            assert_eq!(wrong_before.loss,wrong_before.coarse_loss+wrong_before.fine_loss);
            assert_eq!(true_after.loss,true_after.coarse_loss+true_after.fine_loss);
            assert_eq!(wrong_after.loss,wrong_after.coarse_loss+wrong_after.fine_loss);
            assert_eq!(true_before.v_original_projected_h_coarse,output_before.hidden_coarse_q15);
            assert_eq!(true_before.v_original_projected_h_fine,output_before.hidden_fine_q15);
            assert_eq!(true_after.v_original_projected_h_coarse,output_after.hidden_coarse_q15);
            assert_eq!(true_after.v_original_projected_h_fine,output_after.hidden_fine_q15);
            assert_eq!(true_before.v_copy_slots_by_head,true_after.v_copy_slots_by_head);
            assert_eq!(true_before.v_copy_coarse_gates,true_after.v_copy_coarse_gates);
            assert_eq!(true_before.v_copy_fine_gates,true_after.v_copy_fine_gates);
            let mut selection_ready=m.new_session();
            for &token in &c.ids[..c.ids.len()-1]{
                m.step(token,&mut selection_ready).unwrap();
            }
            let before_probe=selection_ready.clone();
            let mem_before=before_probe.kv_mem.clone();
            m.step(finaltok,&mut selection_ready).unwrap();
            let read=selection_ready.kv_mem;
            assert!(entry0<read.entry_step.len() && entry1<read.entry_step.len());
            let active_source=entry0<read.entry_step.len() && entry1<read.entry_step.len();
            let q=if copy_disabled{"copy_disabled"}else{"original_copy_enabled"};
            let original_copy_votes=true_before.v_copy_slots_by_head.clone();
            let physical_slot0=usize::from(model.vocab_perm[usize::from(mem_before.tokens[entry0])]);
            let physical_slot1=usize::from(model.vocab_perm[usize::from(mem_before.tokens[entry1])]);
            let copied0=original_copy_votes.iter().flat_map(|h|h.iter())
                .filter(|&&(slot,w)|slot==physical_slot0&&w>0).map(|&(_,w)|i64::from(w)).sum::<i64>();
            let copied1=original_copy_votes.iter().flat_map(|h|h.iter())
                .filter(|&&(slot,w)|slot==physical_slot1&&w>0).map(|&(_,w)|i64::from(w)).sum::<i64>();
            let hidden_delta=output_before.hidden_coarse_q15.iter().zip(&output_after.hidden_coarse_q15)
                .map(|(&a,&b)|i64::from(a).abs_diff(i64::from(b)) as u64).sum::<u64>();
            let hidden_fine_delta=output_before.hidden_fine_q15.iter().zip(&output_after.hidden_fine_q15)
                .map(|(&a,&b)|i64::from(a).abs_diff(i64::from(b)) as u64).sum::<u64>();
            let entry0unchanged=read.entry_step[entry0]==mem_before.entry_step[entry0]
                && read.entry_step[entry1]==mem_before.entry_step[entry1];
            assert!(entry0unchanged && active_source);
            assert_eq!(ready.kv_mem.keys,swapped.kv_mem.keys);
            assert_eq!(ready.kv_mem.tokens,swapped.kv_mem.tokens);
            assert_eq!(ready.kv_mem.entry_step,swapped.kv_mem.entry_step);
            controls.push(json!({
                "copy_mode":q,"copy_disabled":copy_disabled,
                "article":c.article,"reverse":c.reverse,"swap":c.swap,"side":c.side,
                "source_value_step":source,"other_value_step":other,
                "source_entry0":entry0,"source_entry1":entry1,
                "writer_step0":s0-1,"writer_step1":s1-1,
                "actor_value_L1_difference":difference_l1,
                "original_o_gain_nonzero":original_o_gain_nonzero,
                "source_slot0":physical_slot0,"source_slot1":physical_slot1,
                "source0_copy_q15":copied0,"source1_copy_q15":copied1,
                "coarse_hidden_L1_delta":hidden_delta,"fine_hidden_L1_delta":hidden_fine_delta,
                "original_true_loss":true_before.loss,"swapped_true_loss":true_after.loss,
                "original_wrong_loss":wrong_before.loss,"swapped_wrong_loss":wrong_after.loss,
                "original_true_coarse_loss":true_before.coarse_loss,
                "original_true_fine_loss":true_before.fine_loss,
                "swapped_true_coarse_loss":true_after.coarse_loss,
                "swapped_true_fine_loss":true_after.fine_loss,
                "original_wrong_coarse_loss":wrong_before.coarse_loss,
                "original_wrong_fine_loss":wrong_before.fine_loss,
                "swapped_wrong_coarse_loss":wrong_after.coarse_loss,
                "swapped_wrong_fine_loss":wrong_after.fine_loss,
                "original_greedy":output_before.greedy_token,
                "swapped_greedy":output_after.greedy_token,
                "original_true_coarse_scores":true_before.v_original_mixed_coarse_scores,
                "swapped_true_coarse_scores":true_after.v_original_mixed_coarse_scores,
                "original_true_fine_scores":true_before.v_original_mixed_fine_scores_for_target_cell,
                "swapped_true_fine_scores":true_after.v_original_mixed_fine_scores_for_target_cell,
                "original_wrong_fine_scores":wrong_before.v_original_mixed_fine_scores_for_target_cell,
                "swapped_wrong_fine_scores":wrong_after.v_original_mixed_fine_scores_for_target_cell,
                "original_hidden_coarse":output_before.hidden_coarse_q15,
                "swapped_hidden_coarse":output_after.hidden_coarse_q15,
                "original_hidden_fine":output_before.hidden_fine_q15,
                "swapped_hidden_fine":output_after.hidden_fine_q15,
                "original_copy_slots":original_copy_votes,
                "original_copy_coarse_gates":true_before.v_copy_coarse_gates,
                "original_copy_fine_gates":true_before.v_copy_fine_gates,
                "read_keys_unchanged":true,
                "read_source_tokens_unchanged":true,
                "read_copy_votes_unchanged":true,
                "posthoc_source_intervention_only":true
            }));
        }
        let original=&controls[0];let no_copy=&controls[1];
        assert_eq!(original["copy_disabled"],false);
        assert_eq!(no_copy["copy_disabled"],true);
        assert_eq!(original["source_value_step"],no_copy["source_value_step"]);
        cases+=1;
        emit(json!({"stage":"AR028I_ORIGINAL_NATIVE_VALUE_SWAP",
            "topology":topology,"case_index":cases,
            "article":c.article,"reverse":c.reverse,"swap":c.swap,"side":c.side,
            "prefix_sha256":sha(&c.ids.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
            "true_BPE":c.target,"wrong_BPE":wrong,
            "original":original,"copy_disabled":no_copy,
            "original_bpe_only_no_model_promotion":true}));
      }
    }
    assert_eq!(cases,24);
    emit(json!({"stage":"AR028I_ORIGINAL_NATIVE_SWAP_COMPLETE",
       "topology":topology,"original_train_questions":cases,
       "two_original_actor_value_branches_per_case":true,
       "native_original_copy_gate_disabled_diagnostic":true,
       "original_frozen_bytes_pinned_at_main_input":true,
       "no_BPTT_no_optimizer":true,"S21_TEST_unopened":true,
       "no_model_promotion":true}));
}
fn ar028h_native_value_and_copy_ablation(tok:&ByteBpeTokenizer,
    model:&ButterflyV4Model,topology:&str) {
    use uor_r4_native_vector::butterfly_rotor::loss_and_grad_64;
    use uor_r4_native_vector::butterfly_kvread::kv_mix_heads;
    let train=cases(tok,&[0,2,3]);
    assert_eq!(train.len(),24);
    assert_eq!(model.cfg.dim,1024);
    let kv=model.kv.as_ref().expect("original physical KV read");
    let gain_nonzero=kv.o_gain_q12.iter().filter(|&&x|x!=0).count();
    let gain_l1=kv.o_gain_q12.iter().map(|&x|i64::from(x).abs()).sum::<i64>();
    emit(json!({"stage":"AR028H_ORIGINAL_NATIVE_KV_VALUE_GAIN",
        "topology":topology,"original_o_gain_nonzero":gain_nonzero,
        "original_o_gain_L1":gain_l1,
        "full_dimension":kv.o_gain_q12.len(),"frozen_native_copy_present":kv.copy.is_some(),
        "original_source_writer_identity_grade_only":true}));
    let native_head=|hidden:&[i32],row:&[i16]|->i32{
        assert_eq!(hidden.len(),1024);assert_eq!(row.len(),1024);
        let acc=hidden.iter().zip(row).map(|(&a,&b)|i64::from(a)*i64::from(b))
            .sum::<i64>();
        let shift=ButterflyV4Model::head_dot_shift(1024);
        ((acc+(1i64<<(shift-1)))>>shift).clamp(-(1<<22),1<<22) as i32
    };
    let score_mix=|raw:&[i32],slots:&Vec<Vec<(usize,i32)>>,
        gates:&[i32],slot_pred:&dyn Fn(usize)->bool|->Vec<i32>{
        assert_eq!(slots.len(),gates.len());
        raw.iter().enumerate().map(|(index,&s)|{
            let terms=slots.iter().zip(gates).map(|(head,&gate)|{
                let votes=head.iter().filter(|&&(slot,_)|slot_pred(slot))
                    .map(|&(_,weight)|i64::from(weight)).sum::<i64>();
                (votes.clamp(0,i64::from(i32::MAX)) as i32,gate)
            }).collect::<Vec<_>>();
            // closure slot predicate captures the current score index.
            let _=index;
            if terms.len()==1 {
                let (v,g)=terms[0];
                let acc=(32768i64-i64::from(g))*i64::from(s)+i64::from(g)*i64::from(v);
                ((acc+(1i64<<14))>>15).clamp(i64::from(i32::MIN),i64::from(i32::MAX)) as i32
            }else{kv_mix_heads(s,&terms)}
        }).collect()
    };
    let _=score_mix;
    for pair in train.chunks_exact(2){
      for (ix,c) in pair.iter().enumerate(){
        let wrong=pair[1-ix].target;
        let mut original=model.new_session();
        for &t in &c.ids[..c.ids.len()-1] {
            model.step(t,&mut original).unwrap();
        }
        let mut removed=original.clone();
        let srcstep=if c.side==0{c.source0_step}else{c.source1_step};
        let otherstep=if c.side==0{c.source1_step}else{c.source0_step};
        let source_matches=(removed.kv_mem.start..removed.kv_mem.keys.len())
            .filter(|&e|removed.kv_mem.entry_step[e]==srcstep).collect::<Vec<_>>();
        assert_eq!(source_matches.len(),1);
        let source_entry=source_matches[0];
        let original_value=removed.kv_mem.values[source_entry].clone();
        assert_eq!(original_value.len(),1024);
        assert_eq!(removed.kv_mem.entry_step[source_entry]-1,srcstep-1);
        removed.kv_mem.values[source_entry].fill(0);
        let last=*c.ids.last().unwrap();
        let native_before=model.step(last,&mut original).unwrap();
        let native_value_removed=model.step(last,&mut removed).unwrap();
        // Same physical key, source-token and copy-slot identities, no rerouting.
        assert_eq!(original.kv_mem.keys,removed.kv_mem.keys);
        assert_eq!(original.kv_mem.tokens,removed.kv_mem.tokens);
        assert_eq!(original.kv_mem.entry_step,removed.kv_mem.entry_step);
        let source_value_nonzero=original_value.iter().filter(|&&v|v!=0).count();
        let source_value_L1=original_value.iter().map(|&x|i64::from(x).abs()).sum::<i64>();
        let mut true_before=model.new_session();
        let mut true_removed=model.new_session();
        for &t in &c.ids[..c.ids.len()-1] {
            model.step(t,&mut true_before).unwrap();
            model.step(t,&mut true_removed).unwrap();
        }
        true_removed.kv_mem.values[source_entry].fill(0);
        let true_probe=model.research_native_target_loss_probe(last,c.target,&mut true_before).unwrap();
        let wrong_probe=model.research_native_target_loss_probe(last,wrong,&mut true_before.clone()).err();
        let true_no_value=model.research_native_target_loss_probe(last,c.target,&mut true_removed).unwrap();
        let mut wrong_before=model.new_session();
        let mut wrong_removed=model.new_session();
        for &t in &c.ids[..c.ids.len()-1]{
            model.step(t,&mut wrong_before).unwrap();
            model.step(t,&mut wrong_removed).unwrap();
        }
        wrong_removed.kv_mem.values[source_entry].fill(0);
        let original_wrong=model.research_native_target_loss_probe(last,wrong,&mut wrong_before).unwrap();
        let removed_wrong=model.research_native_target_loss_probe(last,wrong,&mut wrong_removed).unwrap();
        let _=wrong_probe;
        let slot_true=usize::from(model.vocab_perm[usize::from(c.target)]);
        let slot_wrong=usize::from(model.vocab_perm[usize::from(wrong)]);
        let cell_t=slot_true/64;
        let cell_w=slot_wrong/64;
        let slot_t=slot_true%64;
        let slot_w=slot_wrong%64;
        let rawc=&true_probe.v_original_raw_coarse_scores;
        assert_eq!(rawc.len(),64);
        let copy_slots=&true_probe.v_copy_slots_by_head;
        let gc=&true_probe.v_copy_coarse_gates;
        let gf=&true_probe.v_copy_fine_gates;
        assert_eq!(copy_slots.len(),gc.len());
        assert_eq!(copy_slots.len(),gf.len());
        let score_mix_with=|raw:&[i32],cell:Option<usize>,
            remove_actor_votes:bool|->Vec<i32>{
            raw.iter().enumerate().map(|(index,&s)|{
                let terms=copy_slots.iter().enumerate().map(|(h,slots)|{
                    let val=slots.iter().filter(|&&(token_slot,_)|{
                        let isactor=token_slot==usize::from(model.vocab_perm[
                            usize::from(original.kv_mem.tokens[source_entry])]);
                        if remove_actor_votes && isactor{return false;}
                        cell.map_or(token_slot/64==index,|c|{
                            token_slot/64==c && token_slot%64==index
                        })
                    }).map(|&(_,v)|i64::from(v)).sum::<i64>()
                        .clamp(0,i64::from(i32::MAX)) as i32;
                    (val,if cell.is_some(){gf[h]}else{gc[h]})
                }).collect::<Vec<_>>();
                if terms.len()==1 {
                    let (vote,g)=terms[0];
                    let v=(32768i64-i64::from(g))*i64::from(s)
                        +i64::from(g)*i64::from(vote);
                    ((v+(1<<14))>>15).clamp(i64::from(i32::MIN),i64::from(i32::MAX)) as i32
                }else{kv_mix_heads(s,&terms)}
            }).collect()
        };
        let original_mixed_c=score_mix_with(rawc,None,false);
        assert_eq!(original_mixed_c,true_probe.v_original_mixed_coarse_scores);
        let actor_removed_c=score_mix_with(rawc,None,true);
        let tc_full=&true_probe.v_original_raw_fine_scores_for_target_cell;
        let wc_full=&original_wrong.v_original_raw_fine_scores_for_target_cell;
        let actor_removed_t=score_mix_with(tc_full,Some(cell_t),true);
        let actor_removed_w=score_mix_with(wc_full,Some(cell_w),true);
        let actual_mixed_t=score_mix_with(tc_full,Some(cell_t),false);
        let actual_mixed_w=score_mix_with(wc_full,Some(cell_w),false);
        assert_eq!(actual_mixed_t,true_probe.v_original_mixed_fine_scores_for_target_cell);
        assert_eq!(actual_mixed_w,original_wrong.v_original_mixed_fine_scores_for_target_cell);
        let vec64=|v:&Vec<i32>|->[i32;64]{v.clone().try_into().unwrap()};
        let lc=|scores:&Vec<i32>,target:usize|->u64{
            loss_and_grad_64(&vec64(scores),target,model.cfg.loss_kind).0
        };
        let actual_true_loss=lc(&original_mixed_c,cell_t)+lc(&actual_mixed_t,slot_t);
        let actual_wrong_loss=lc(&original_mixed_c,cell_w)+lc(&actual_mixed_w,slot_w);
        assert_eq!(actual_true_loss,true_probe.loss);
        assert_eq!(actual_wrong_loss,original_wrong.loss);
        let vote_removed_true_loss=lc(&actor_removed_c,cell_t)+lc(&actor_removed_t,slot_t);
        let vote_removed_wrong_loss=lc(&actor_removed_c,cell_w)+lc(&actor_removed_w,slot_w);
        let source_index=usize::from(model.vocab_perm[
            usize::from(original.kv_mem.tokens[source_entry])]);
        let actor_slot_vote_total=copy_slots.iter().flat_map(|v|v.iter())
            .filter(|&&(slot,weight)|slot==source_index&&weight>0)
            .map(|&(_,weight)|i64::from(weight)).sum::<i64>();
        let source_q15_selected=original.kv_mem.entry_step.iter().enumerate()
            .any(|(e,&step)|step==srcstep && e>=original.kv_mem.start);
        emit(json!({"stage":"AR028H_NATIVE_VALUE_AND_COPY_ABLATION",
            "topology":topology,"article":c.article,"reverse":c.reverse,
            "swap":c.swap,"side":c.side,
            "prefix_sha256":sha(&c.ids.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
            "true_target":c.target,"wrong_target":wrong,
            "source_value_step":srcstep,"other_value_step":otherstep,
            "source_writer_step":srcstep-1,"source_value_nonzero":source_value_nonzero,
            "source_value_L1":source_value_L1,
            "original_value_gain_nonzero":gain_nonzero,
            "source_entry_present":source_q15_selected,
            "source_copy_slot":source_index,
            "source_copy_vote_weight_q15":actor_slot_vote_total,
            "original_greedy_BPE":native_before.greedy_token,
            "value_removed_greedy_BPE":native_value_removed.greedy_token,
            "original_coarse_hidden":native_before.hidden_coarse_q15,
            "value_removed_coarse_hidden":native_value_removed.hidden_coarse_q15,
            "original_fine_hidden":native_before.hidden_fine_q15,
            "value_removed_fine_hidden":native_value_removed.hidden_fine_q15,
            "original_greedy_coarse":native_before.coarse_scores.to_vec(),
            "value_removed_greedy_coarse":native_value_removed.coarse_scores.to_vec(),
            "original_true_coarse_loss":true_probe.coarse_loss,
            "original_true_fine_loss":true_probe.fine_loss,
            "original_wrong_coarse_loss":original_wrong.coarse_loss,
            "original_wrong_fine_loss":original_wrong.fine_loss,
            "original_true_NTP_loss":actual_true_loss,
            "original_wrong_NTP_loss":actual_wrong_loss,
            "value_removed_true_NTP_loss":true_no_value.loss,
            "value_removed_wrong_NTP_loss":removed_wrong.loss,
            "source_copy_vote_removed_true_NTP_loss":vote_removed_true_loss,
            "source_copy_vote_removed_wrong_NTP_loss":vote_removed_wrong_loss,
            "original_full_coarse_mixed":original_mixed_c,
            "actor_copy_vote_removed_coarse":actor_removed_c,
            "original_fine_true_mixed":actual_mixed_t,
            "actor_copy_vote_removed_fine_true":actor_removed_t,
            "original_fine_wrong_mixed":actual_mixed_w,
            "actor_copy_vote_removed_fine_wrong":actor_removed_w,
            "copy_coarse_gate":gc,"copy_fine_gate":gf,
            "original_copy_slots_by_head":copy_slots,
            "source_labels_for_posthoc_ablation_only":true,
            "original_frozen_weights_and_source_keys":true}));
      }
    }
    emit(json!({"stage":"AR028H_NATIVE_COMPLETE","topology":topology,
       "train_queries":24,"source_value_memory_ablation":true,
       "copy_vote_score_only_ablation":true,
       "no_parameter_update":true,"no_model_promotion":true,
       "S21_TEST_unopened":true}));
}
fn ar027v_projected_head(tok:&ByteBpeTokenizer,model:&ButterflyV4Model,
    topology:&str) {
    let train=cases(tok,&[0,2,3]);
    assert_eq!(train.len(),24);
    let dim=model.cfg.dim;
    assert_eq!(dim,1024);
    let mut count=0usize;
    for pair in train.chunks_exact(2) {
      assert_eq!(pair[0].side,0);
      assert_eq!(pair[1].side,1);
      for (index,c) in pair.iter().enumerate() {
        let wrong=pair[1-index].target;
        assert_ne!(c.target,wrong);
        let mut sess=model.new_session();
        let mut final_output=None;
        let mut final_probe=None;
        for (step,&token) in c.ids.iter().enumerate() {
            if step+1==c.ids.len() {
                let true_probe=model.research_native_target_loss_probe(token,c.target,
                    &mut sess.clone()).unwrap();
                let wrong_probe=model.research_native_target_loss_probe(token,wrong,
                    &mut sess.clone()).unwrap();
                final_probe=Some((true_probe,wrong_probe));
            }
            let out=model.step(token,&mut sess).unwrap();
            if step+1==c.ids.len(){final_output=Some(out);}
        }
        let out=final_output.unwrap();
        let (true_probe,wrong_probe)=final_probe.unwrap();
        assert_eq!(true_probe.loss,true_probe.coarse_loss+true_probe.fine_loss);
        assert_eq!(wrong_probe.loss,wrong_probe.coarse_loss+wrong_probe.fine_loss);
        assert_eq!(true_probe.v_original_projected_h_coarse,out.hidden_coarse_q15);
        assert_eq!(true_probe.v_original_projected_h_fine,out.hidden_fine_q15);
        assert_eq!(true_probe.v_original_projected_h_coarse,
            wrong_probe.v_original_projected_h_coarse);
        assert_eq!(true_probe.v_original_projected_h_fine,
            wrong_probe.v_original_projected_h_fine);
        assert_eq!(true_probe.v_original_mixed_coarse_scores,
            wrong_probe.v_original_mixed_coarse_scores);
        assert_eq!(true_probe.v_copy_coarse_gates,wrong_probe.v_copy_coarse_gates);
        assert_eq!(true_probe.v_copy_fine_gates,wrong_probe.v_copy_fine_gates);
        assert_eq!(true_probe.v_copy_slots_by_head,wrong_probe.v_copy_slots_by_head);
        assert_eq!(true_probe.v_original_mixed_coarse_scores,
            out.coarse_scores.to_vec());
        let st=usize::from(model.vocab_perm[usize::from(c.target)]);
        let sw=usize::from(model.vocab_perm[usize::from(wrong)]);
        assert_eq!(model.vocab_inv[st],c.target);
        assert_eq!(model.vocab_inv[sw],wrong);
        let tc=st/64;
        let wc=sw/64;
        let tfi=st%64;
        let wfi=sw%64;
        assert_eq!(true_probe.v_original_loss_target_slot,st);
        assert_eq!(wrong_probe.v_original_loss_target_slot,sw);
        if tc==wc {
            assert_eq!(true_probe.v_original_mixed_fine_scores_for_target_cell,
                wrong_probe.v_original_mixed_fine_scores_for_target_cell);
        }
        // Original R4 full native target probe performs the actual original
        // projected 1024D coarse/fine score, copy mix and loss computation.
        // Both original coarse and target-specific original fine score vectors
        // are emitted for independent integer reconstruction.
        count+=1;
        emit(json!({"stage":"AR027V_ORIGINAL_PROJECTED",
            "topology":topology,"article":c.article,"reverse":c.reverse,
            "swap":c.swap,"side":c.side,
            "prefix_sha256":sha(&c.ids.iter()
                .flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
            "source_value_steps":[c.source0_step,c.source1_step],
            "source_writer_steps":[c.source0_step-1,c.source1_step-1],
            "true_target":c.target,"wrong_target":wrong,
            "true_slot":st,"wrong_slot":sw,
            "true_coarse_cell":tc,"wrong_coarse_cell":wc,
            "true_fine_slot":tfi,"wrong_fine_slot":wfi,
            "same_coarse_cell":tc==wc,
            "original_hidden_coarse":out.hidden_coarse_q15,
            "original_hidden_fine":out.hidden_fine_q15,
            "native_original_full_coarse_raw":true_probe.v_original_raw_coarse_scores,
            "native_original_full_coarse_mixed":true_probe.v_original_mixed_coarse_scores,
            "native_copy_present":true_probe.v_original_copy_present,
            "native_copy_coarse_gates_q15":true_probe.v_copy_coarse_gates,
            "native_copy_fine_gates_q15":true_probe.v_copy_fine_gates,
            "native_copy_slots_by_head":true_probe.v_copy_slots_by_head,
            "native_copy_coarse_by_head":true_probe.v_copy_coarse_by_head,
            "native_copy_true_cell_fine_by_head":true_probe.v_copy_fine_by_head,
            "native_copy_wrong_cell_fine_by_head":wrong_probe.v_copy_fine_by_head,
            "native_original_true_cell_fine_raw":true_probe.v_original_raw_fine_scores_for_target_cell,
            "native_original_wrong_cell_fine_raw":wrong_probe.v_original_raw_fine_scores_for_target_cell,
            "native_original_true_cell_fine_mixed":true_probe.v_original_mixed_fine_scores_for_target_cell,
            "native_original_wrong_cell_fine_mixed":wrong_probe.v_original_mixed_fine_scores_for_target_cell,
            "native_true_coarse_loss":true_probe.coarse_loss,
            "native_true_fine_loss":true_probe.fine_loss,
            "native_wrong_coarse_loss":wrong_probe.coarse_loss,
            "native_wrong_fine_loss":wrong_probe.fine_loss,
            "native_original_true_NTP_loss":true_probe.loss,
            "native_original_wrong_NTP_loss":wrong_probe.loss,
            "native_original_greedy_BPE":out.greedy_token,
            "native_original_greedy_coarse_cell":out.selected_coarse,
            "native_original_greedy_fine_scores":out.fine_scores.to_vec(),
            "source_labels_posthoc_only":true,
            "original_forward_and_BPTT_unchanged":true}));
      }
    }
    assert_eq!(count,24);
    emit(json!({"stage":"AR027V_COMPLETE","topology":topology,
        "real_original_24_TRAIN_cases":count,
        "frozen_checkpoint_unchanged":true,
        "no_model_promotion":true,"S21_TEST_unopened":true}));
}
fn ar027u_original_output_duality(tok:&ByteBpeTokenizer,model:&ButterflyV4Model,
    topology:&str) {
    let prepared=ButterflyV4Prepared::from_model(model).unwrap();
    let protocol=DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder=protocol.bind(tok).unwrap();
    let dim=model.cfg.dim;
    assert_eq!(dim,1024);
    let mut target_tokens=Vec::<u16>::new();
    let mut words=Vec::<String>::new();
    for a in [0usize,2,3] {
      for side in [0usize,1] {
        let word=VALUES[2*a+side];
        let encoded=seq(tok,&format!(" {}",word));
        assert_eq!(encoded.len(),1);
        assert!(!target_tokens.contains(&encoded[0]));
        target_tokens.push(encoded[0]);
        words.push(word.to_string());
      }
    }
    assert_eq!(target_tokens.len(),6);
    let mut physical_u=Vec::<Vec<i32>>::new();
    let mut physical_k=Vec::<Vec<i32>>::new();
    let mut physical_steps=Vec::<usize>::new();
    let mut input_rows=Vec::<Vec<i32>>::new();
    let mut fine_rows=Vec::<Vec<i32>>::new();
    let mut coarse_rows=Vec::<Vec<i32>>::new();
    let mut slots=Vec::<usize>::new();
    for (i,&target) in target_tokens.iter().enumerate() {
        let slot=usize::from(model.vocab_perm[usize::from(target)]);
        assert_eq!(model.vocab_inv[slot],target);
        let coarse=slot/64usize;
        let word=&words[i];
        let article=[0usize,0,2,2,3,3][i];
        let side=i%2;
        let txt=roster::text(article,side,false,false);
        let encoded=encoder.encode_assistant_prefix(&[Message {
            role:"user",content:&txt
        }]);
        assert_eq!(encoded.special_token_occurrences,0);
        let ids=encoded.tokens.iter()
            .map(|&x|u16::try_from(x).unwrap()).collect::<Vec<_>>();
        let step=ids.iter().enumerate().filter_map(|(i,&x)|
            (x==target).then_some(i)).collect::<Vec<_>>();
        assert_eq!(step.len(),1);
        let mut session=prepared.new_session();
        for &t in &ids {
            prepared.step_greedy(t,&mut session).unwrap();
        }
        let mem=&session.kv_mem;
        let entry=(mem.start..mem.keys.len()).find(|&e|
            mem.entry_step[e]==step[0]).unwrap();
        assert_eq!(mem.tokens[entry],target);
        assert_eq!(mem.entry_step[entry]-1,step[0]-1);
        let U=mem.values[entry].clone();
        assert_eq!(U.len(),dim);
        let K=mem.keys[entry].to_vec();
        let E=model.embeddings[slot*dim..(slot+1)*dim].iter()
            .map(|&v|i32::from(v)).collect::<Vec<_>>();
        let R=model.readout_emb[slot*dim..(slot+1)*dim].iter()
            .map(|&v|i32::from(v)).collect::<Vec<_>>();
        let C=model.coarse_centroids[coarse*dim..(coarse+1)*dim].iter()
            .map(|&v|i32::from(v)).collect::<Vec<_>>();
        slots.push(slot);
        physical_u.push(U.clone());
        physical_k.push(K.clone());
        physical_steps.push(step[0]);
        input_rows.push(E.clone());
        fine_rows.push(R.clone());
        coarse_rows.push(C.clone());
        emit(json!({"stage":"AR027U_FROZEN_NATIVE_EMBEDDING_ROW",
            "topology":topology,"value_word":word,"original_token":target,
            "true_vocab_slot":slot,"coarse_cell":coarse,
            "fine_slot":slot%64usize,"source_value_step":step[0],
            "source_writer_step":step[0]-1,
            "original_physical_value_U":U,
            "original_physical_key_K64":K,
            "original_input_embedding_E":E,
            "original_untied_fine_readout_R":R,
            "original_output_coarse_centroid_C":C,
            "input_and_output_untied":true,
            "source_grading_only":true,
            "native_inference_unchanged":true}));
    }
    // All SIX canonical source value tokens, cross-comparison included. Emit
    // original numerical diagnostic scores in exact i128 to avoid overflow.
    for i in 0..6 {
      let dot64=|a:&[i32],b:&[i32]|->i128{
          a.iter().zip(b).map(|(&x,&y)|i128::from(x)*i128::from(y)).sum()
      };
      for j in 0..6 {
        let U=&physical_u[i];
        let E=&input_rows[j];let R=&fine_rows[j];let C=&coarse_rows[j];
        let combined=R.iter().zip(C).map(|(&r,&c)|r+c)
            .collect::<Vec<_>>();
        emit(json!({"stage":"AR027U_FROZEN_DUALITY_PAIR",
           "topology":topology,"row":i,"output_candidate":j,
           "input_value_word":words[i],"output_candidate_word":words[j],
           "same_original_BPE_token":target_tokens[i]==target_tokens[j],
           "dot_U_input_E":dot64(U,E).to_string(),
           "dot_U_fine_R":dot64(U,R).to_string(),
           "dot_U_coarse_C":dot64(U,C).to_string(),
           "dot_U_exploratory_R_plus_C":dot64(U,&combined).to_string(),
           "native_inference_not_using_this_dot":true}));
      }
    }
    emit(json!({"stage":"AR027U_DUALITY_COMPLETE",
       "topology":topology,"original_value_tokens":target_tokens,
       "original_vocab_slots":slots,"original_source_value_steps":physical_steps,
       "frozen_checkpoint_sha256":MODEL,
       "S21_TEST_unopened":true,"no_model_promotion":true,
       "source_addresses_grading_only":true}));
}
fn angles(m: &ButterflyV4Model) -> Vec<i16> {
    m.kv.as_ref()
        .unwrap()
        .relation_transport
        .as_ref()
        .map(|t| t.half_angles_q15.to_vec())
        .unwrap_or_default()
}
fn conditioners(m:&ButterflyV4Model)->Vec<[i16;2]> {
    m.kv.as_ref().unwrap().relation_transport.as_ref().unwrap()
      .local_conditioner.as_ref().map(|v|v.to_vec()).unwrap_or_default()
}
/// AR027m existing native original next-BPE objective, but no upstream WQ/WK,
/// and strictly bounded LOCAL conditioner-only Q15 updates. This is a genuine
/// opt-in experimental optimizer, not a source-address or actor-identity teacher.
fn train_ar027m_conditioner_only(
    m:&mut ButterflyV4Model, training:&[Case],arm:&str, wrong:bool,
) {
    assert_eq!(training.len(),24);
    for epoch in 0..2 {
        let mut original_BPE_loss=0u64;
        let mut theta_nonzero=0usize;
        let mut nonzero_examples=0usize;
        let mut condition_grad=[[0i64;2];32];
        for pair in training.chunks_exact(2) {
            assert_eq!(pair[0].side,0);
            assert_eq!(pair[1].side,1);
            for (index,c) in pair.iter().enumerate() {
                let target=if wrong {pair[1-index].target} else {c.target};
                let mut grad=ButterflyV4Grad::zeros_for(m);
                original_BPE_loss+=native_target_grad(m,&c.ids,target,&mut grad);
                let g=grad.g_kv.as_ref().unwrap();
                theta_nonzero+=g.relation_theta.iter().filter(|&&x|x!=0).count();
                nonzero_examples+=usize::from(g.relation_conditioner.iter().flatten().any(|&x|x!=0));
                for (dst,src) in condition_grad.iter_mut().zip(g.relation_conditioner) {
                    for j in 0..2 {dst[j]=dst[j].checked_add(src[j]).unwrap();}
                }
            }
        }
        let mut changed=0usize;
        let t=m.kv.as_mut().unwrap().relation_transport.as_mut().unwrap();
        let original_angles=t.half_angles_q15;
        let weights=t.local_conditioner.as_mut().unwrap();
        for (w,g) in weights.iter_mut().zip(condition_grad) {
            for j in 0..2 {
                let old=i32::from(w[j]);
                let v=(old-128*(g[j].signum() as i32)).clamp(-8192,8192);
                changed+=usize::from(v!=old);
                w[j]=v as i16;
            }
        }
        assert_eq!(t.half_angles_q15,original_angles,
            "AR027m conditioner-only arm must not update global angles");
        emit(json!({"stage":"AR027M_CONDITIONER_STEP","arm":arm,
            "epoch":epoch,"intentionally_wrong_original_BPE_target":wrong,
            "original_next_BPE_loss":original_BPE_loss,
            "theta_nonzero_original_BPTT":theta_nonzero,
            "conditioner_nonzero_examples":nonzero_examples,
            "conditioner_changed_weights":changed,
            "conditioner_grad_32x2":condition_grad.to_vec(),
            "conditioner_after_32x2":weights.to_vec(),
            "original_WQ_WK_frozen":true,"original_base_angles_frozen":true,
            "original_BPE_only_no_source_oracle":true}));
    }
}
/// AR027p: paired original NTP gradients, true and swapped original BPE,
/// on the SAME frozen causal native model and unmodified input. The actor source
/// positions below are posthoc grading metadata, NEVER gradient targets.
fn ar027p_paired_original_credit(model: &ButterflyV4Model, training: &[Case], topology: &str) {
    assert_eq!(training.len(), 24);
    for pair in training.chunks_exact(2) {
        assert_eq!(pair[0].side, 0);
        assert_eq!(pair[1].side, 1);
        for (index, c) in pair.iter().enumerate() {
            for wrong in [false, true] {
                let target = if wrong {
                    pair[1 - index].target
                } else {
                    c.target
                };
                let mut grad = ButterflyV4Grad::zeros_for(model);
                let mut ids = c.ids.clone();
                ids.push(target);
                let mut mask = vec![0u8; ids.len()];
                *mask.last_mut().unwrap() = 1;
                let (loss, n, trace) = model
                    .research_original_gradient_support_trace(&ids, &mask, &mut grad)
                    .unwrap();
                assert_eq!(n, 1);
                let by_step = trace
                    .iter()
                    .map(|t| {
                        json!({
                            "read_step":t.step,
                            "final_supervised":t.final_supervised,
                            "original_dr_nonzero":t.dr_nonzero,
                            "original_read_copy_heads":t.o_copy_read_timing.iter().map(|h|json!({
                                "head":h.head,"read_step":h.read_step,
                                "selected_count":h.selected_count,
                                "positive_support":h.positive_support,
                                "writer_steps":h.writer_steps,
                                "selected_weights_q15":h.selected_weights_q15,
                                "copy_gate_q15":h.copy_gate_q15,
                                "copy_grad_present":h.copy_grad_present,
                                "copy_cursor_nonempty":h.copy_cursor_nonempty,
                                "dr_nonzero":h.dr_nonzero,
                                "read_dp":h.read_dp,"copy_dp":h.copy_dp,
                                "combined_dp":h.combined_dp,"centered_dz":h.centered_dz
                            })).collect::<Vec<_>>()
                        })
                    })
                    .collect::<Vec<_>>();
                emit(json!({"stage":"AR027P_PAIRED_ORIGINAL_BPE_CREDIT",
                    "topology":topology,"article":c.article,
                    "reverse":c.reverse,"swap":c.swap,"side":c.side,
                    "wrong_target_control":wrong,"target_original_BPE":target,
                    "correct_original_BPE":c.target,
                    "other_actor_original_BPE":pair[1-index].target,
                    "original_input_prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                    "source_actor0_value_step":c.source0_step,
                    "source_actor1_value_step":c.source1_step,
                    "source_actor0_writer_step":c.source0_step-1,
                    "source_actor1_writer_step":c.source1_step-1,
                    "original_BPE_NTP_loss":loss,
                    "native_original_BPTT_only":true,
                    "physical_source_addresses_posthoc_grade_only":true,
                    "steps":by_step}));
            }
        }
    }
}
/// AR027q: real native target-dependent dr probes on BOTH immutable actor
/// values, including those outside original sparsemax-positive support.
fn ar027q_paired_precenter(model: &ButterflyV4Model, training: &[Case], topology: &str) {
    use uor_r4_native_vector::butterfly_kvread::research_set_actor_probe_steps;
    assert_eq!(training.len(), 24);
    for pair in training.chunks_exact(2) {
        assert_eq!(pair[0].side, 0);
        assert_eq!(pair[1].side, 1);
        for (index, c) in pair.iter().enumerate() {
            for wrong in [false, true] {
                let target = if wrong {
                    pair[1 - index].target
                } else {
                    c.target
                };
                let mut grad = ButterflyV4Grad::zeros_for(model);
                let mut ids = c.ids.clone();
                ids.push(target);
                let mut mask = vec![0u8; ids.len()];
                *mask.last_mut().unwrap() = 1;
                research_set_actor_probe_steps(Some((c.source0_step, c.source1_step)));
                let result = model.research_original_gradient_support_trace(&ids, &mask, &mut grad);
                research_set_actor_probe_steps(None);
                let (loss, count, trace) = result.unwrap();
                assert_eq!(count, 1);
                let records = trace
                    .iter()
                    .flat_map(|t| t.q_precenter_actor_value_probe.iter())
                    .map(|r| {
                        json!({
                            "read_step":r.read_step,"head":r.head,"model_dim":r.model_dim,
                            "dr":r.dr,"query64":r.original_query64,
                            "positive_support":r.original_positive_support,
                            "selected_writer_steps":r.original_selected_writer_steps,
                            "selected_weights_q15":r.original_selected_weights_q15,
                            "actor0_value_step":r.actor0_value_step,
                            "actor1_value_step":r.actor1_value_step,
                            "actor0_writer_step":r.actor0_writer_step,
                            "actor1_writer_step":r.actor1_writer_step,
                            "actor0_key64":r.actor0_key64,"actor1_key64":r.actor1_key64,
                            "actor0_value":r.actor0_value,"actor1_value":r.actor1_value,
                            "actor0_raw_dr_dot_value":r.actor0_raw_dr_dot_value,
                            "actor1_raw_dr_dot_value":r.actor1_raw_dr_dot_value,
                            "actor0_rounded_read_dp":r.actor0_rounded_read_dp,
                            "actor1_rounded_read_dp":r.actor1_rounded_read_dp,
                            "actor0_qk_score":r.original_actor0_qk_score,
                            "actor1_qk_score":r.original_actor1_qk_score
                        })
                    })
                    .collect::<Vec<_>>();
                emit(json!({"stage":"AR027Q_ORIGINAL_PRECENTER",
                    "topology":topology,"article":c.article,"reverse":c.reverse,
                    "swap":c.swap,"side":c.side,"wrong_target_control":wrong,
                    "correct_original_BPE":c.target,"other_original_BPE":pair[1-index].target,
                    "actual_target_BPE":target,"original_BPE_NTP_loss":loss,
                    "prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
                    "source_addresses_posthoc_grading_only":true,
                    "original_gradients_not_modified":true,
                    "probes":records}));
            }
        }
    }
}
/// AR028b actual original next-BPE-only native WQ/WK experiment. Source
/// writer identity is used strictly to grade AFTER the native prediction.
fn ar028b_train_and_eval(
    model: &ButterflyV4Model,
    training: &[Case],
    tok: &ByteBpeTokenizer,
    topology: &str,
) {
    use uor_r4_native_vector::butterfly_kvread::research_set_native_score_shift;
    assert_eq!(training.len(), 24);
    assert!(matches!(topology, "ring1" | "ring7"));
    let measure = |m: &ButterflyV4Model, arm: &str, phase: &str, shift: u32| {
        let prepared = ButterflyV4Prepared::from_model(m).unwrap();
        let mut loss_total = 0u64;
        let mut correct = 0usize;
        let mut target_source_positive = 0usize;
        let mut support_singleton = 0usize;
        let mut later_presented_correct = 0usize;
        let mut source_pairs = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        let mut generated_pairs =
            std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        for c in training {
            let mut slow = m.new_session();
            let mut fast = prepared.new_session();
            let mut prediction = 0u16;
            let mut actual_loss = 0u64;
            for (step, &t) in c.ids.iter().enumerate() {
                if step + 1 == c.ids.len() {
                    let mut cloned = slow.clone();
                    let probe = m
                        .research_native_target_loss_probe(t, c.target, &mut cloned)
                        .unwrap();
                    assert_eq!(probe.loss, probe.coarse_loss + probe.fine_loss);
                    actual_loss = probe.loss;
                }
                let out = m.step(t, &mut slow).unwrap();
                prediction = prepared.step_greedy(t, &mut fast).unwrap();
                assert_eq!(prediction, out.greedy_token);
            }
            let mem = &fast.kv_mem;
            let last = fast.kv_last.as_ref().unwrap();
            let source_step = if c.side == 0 {
                c.source0_step
            } else {
                c.source1_step
            };
            let writer = source_step - 1;
            let source_present = last
                .picked
                .iter()
                .zip(&last.p)
                .any(|(&e, &weight)| weight > 0 && mem.entry_step[e] == source_step);
            let positive_support = last.p.iter().filter(|&&x| x > 0).count();
            assert!(positive_support >= 1 && positive_support <= 8);
            let actual_first_writer = mem.entry_step[last.picked[0]] - 1;
            let key = (c.article, c.reverse, c.swap);
            let matched = prediction == c.target;
            let later = source_step == c.source0_step.max(c.source1_step);
            source_pairs.entry(key).or_insert([false; 2])[c.side] = source_present;
            generated_pairs.entry(key).or_insert([false; 2])[c.side] = matched;
            loss_total = loss_total.checked_add(actual_loss).unwrap();
            correct += usize::from(matched);
            target_source_positive += usize::from(source_present);
            support_singleton += usize::from(positive_support == 1);
            later_presented_correct += usize::from(later && matched);
            emit(json!({"stage":"AR028B_ORIGINAL_NATIVE_EVAL_CASE",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"article":c.article,"reverse":c.reverse,
              "swap":c.swap,"side":c.side,
              "prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
              "original_correct_BPE":c.target,"original_actual_greedy":prediction,
              "actual_masked_original_BPE_loss":actual_loss,
              "source_writer_step":writer,"other_writer_step":
                 if c.side==0 {c.source1_step-1} else {c.source0_step-1},
              "native_first_selected_writer_step":actual_first_writer,
              "native_selected_writer_steps":last.picked.iter()
                  .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>(),
              "native_selected_weights_q15":last.p.clone(),
              "native_positive_support":positive_support,
              "asked_actor_source_positive":source_present,
              "later_presented_source":later,
              "source_grading_only":true,
              "actual_original_native_output":true}));
        }
        let reciprocal_source = source_pairs.values().filter(|b| b[0] && b[1]).count();
        let reciprocal_greedy = generated_pairs.values().filter(|b| b[0] && b[1]).count();
        assert_eq!(source_pairs.len(), 12);
        let mut ordinary_sum = 0u64;
        let mut ordinary_correct = 0usize;
        for (ix, text) in ORDINARY16[..4].iter().enumerate() {
            let ids = seq(tok, text);
            assert!(ids.len() > 2);
            let target = *ids.last().unwrap();
            let (greedy, loss, _, _, _) = eval(m, &prepared, &ids[..ids.len() - 1], target);
            ordinary_sum = ordinary_sum.checked_add(loss).unwrap();
            ordinary_correct += usize::from(greedy == target);
            emit(json!({"stage":"AR028B_ORIGINAL_NATIVE_ORDINARY4",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"ordinary_index":ix,
              "original_BPE_target":target,"actual_native_greedy":greedy,
              "original_masked_BPE_loss":loss,
              "control_is_not_sealed_S21":true}));
        }
        emit(json!({"stage":"AR028B_ORIGINAL_NATIVE_EVAL_SUMMARY",
            "topology":topology,"arm":arm,"phase":phase,"score_shift":shift,
            "actor_cases":24,"actual_original_BPE_loss_sum":loss_total,
            "correct_greedy_BPE":correct,
            "later_presented_correct_greedy_BPE":later_presented_correct,
            "actual_actor_source_positive":target_source_positive,
            "positive_support_singleton":support_singleton,
            "reciprocal_physical_actor_source_positive":reciprocal_source,
            "reciprocal_full_greedy_BPE_pairs":reciprocal_greedy,
            "ordinary4_masked_BPE_loss_sum":ordinary_sum,
            "ordinary4_correct_BPE":ordinary_correct,
            "original_NTP_and_source_labels_posthoc_only":true}));
    };
    for shift in [0u32, 8u32] {
        research_set_native_score_shift(shift);
        for wrong in [false, true] {
            let arm = format!(
                "shift{}_{}",
                shift,
                if wrong { "wrong_BPE" } else { "correct_BPE" }
            );
            let mut candidate = model.clone();
            measure(&candidate, &arm, "before", shift);
            let mut combined = ButterflyV4Grad::zeros_for(&candidate);
            let mut train_loss = 0u64;
            let mut bptt_count = 0usize;
            let mut active_final_score_grad = 0usize;
            let mut singleton = 0usize;
            for pair in training.chunks_exact(2) {
                assert_eq!(pair[0].side, 0);
                assert_eq!(pair[1].side, 1);
                for (index, c) in pair.iter().enumerate() {
                    let tgt = if wrong {
                        pair[1 - index].target
                    } else {
                        c.target
                    };
                    let mut tokens = c.ids.clone();
                    tokens.push(tgt);
                    let mut mask = vec![0u8; tokens.len()];
                    *mask.last_mut().unwrap() = 1;
                    let mut grad = ButterflyV4Grad::zeros_for(&candidate);
                    let (loss, n, trace) = candidate
                        .research_original_gradient_support_trace(&tokens, &mask, &mut grad)
                        .unwrap();
                    assert_eq!(n, 1);
                    let finalstep = trace.iter().find(|x| x.final_supervised).unwrap();
                    singleton += usize::from(finalstep.sparse_support == 1);
                    active_final_score_grad += usize::from(finalstep.dq_full_nonzero > 0);
                    train_loss = train_loss.checked_add(loss).unwrap();
                    bptt_count += 1;
                    let src = grad.g_kv.as_ref().unwrap();
                    let dst = combined.g_kv.as_mut().unwrap();
                    for (a, b) in [(&mut dst.wq, &src.wq), (&mut dst.wk, &src.wk)] {
                        for (out, inc) in [
                            (&mut a.b_in, &b.b_in),
                            (&mut a.diag_q12, &b.diag_q12),
                            (&mut a.b_out, &b.b_out),
                        ] {
                            assert_eq!(out.len(), inc.len());
                            for (x, y) in out.iter_mut().zip(inc) {
                                *x = x.checked_add(*y).unwrap();
                            }
                        }
                    }
                }
            }
            assert_eq!(bptt_count, 24);
            let before_q = candidate.kv.as_ref().unwrap().wq.clone();
            let before_k = candidate.kv.as_ref().unwrap().wk.clone();
            let mut moments = KvAdamStateV4::zeros(candidate.cfg.dim);
            candidate
                .apply_research_source_wq_wk_step(
                    combined.g_kv.as_ref().unwrap(),
                    &mut moments,
                    8192,
                    20,
                    16,
                    0,
                )
                .unwrap();
            let after = candidate.kv.as_ref().unwrap();
            let count_change =
                |a: &[i16], b: &[i16]| -> usize { a.iter().zip(b).filter(|(x, y)| x != y).count() };
            let wq_changed = count_change(&before_q.b_in.shears, &after.wq.b_in.shears)
                + count_change(&before_q.diag_q12, &after.wq.diag_q12)
                + count_change(&before_q.b_out.shears, &after.wq.b_out.shears);
            let wk_changed = count_change(&before_k.b_in.shears, &after.wk.b_in.shears)
                + count_change(&before_k.diag_q12, &after.wk.diag_q12)
                + count_change(&before_k.b_out.shears, &after.wk.b_out.shears);
            emit(json!({"stage":"AR028B_REAL_NATIVE_WQ_WK_UPDATE",
                "topology":topology,"arm":arm,"score_shift":shift,
                "wrong_BPE_control":wrong,
                "original_native_masked_NTP_BPTT_calls":bptt_count,
                "native_NTP_training_loss_sum":train_loss,
                "native_final_supervised_query_score_grad_active":active_final_score_grad,
                "native_final_supervised_singleton_support":singleton,
                "native_WQ_parameter_changes":wq_changed,
                "native_WK_parameter_changes":wk_changed,
                "actual_native_optimizer":"apply_research_source_wq_wk_step",
                "original_optimizer_lr_q8":8192,
                "original_optimizer_wd_shift":20,
                "original_optimizer_epsilon":16,
                "original_optimizer_step_seed":0,
                "original_BPE_loss_only_no_writer_teacher":true,
                "original_other_model_parameters_frozen":true}));
            measure(&candidate, &arm, "after", shift);
        }
    }
    research_set_native_score_shift(0);
    emit(json!({"stage":"AR028B_COMPLETE","topology":topology,
        "four_matched_original_BPE_learning_arms":4,
        "actual_native_BPTT_calls":96,
        "original_frozen_checkpoint_unchanged":true,
        "original_native_score_shift_reset":true,
        "original_heldout_S21_TEST_unopened":true,
        "no_model_promotion":true}));
}
/// AR028b actual original next-BPE-only native WQ/WK experiment. Source
/// writer identity is used strictly to grade AFTER the native prediction.
fn ar028e_lr_sweep(model:&ButterflyV4Model,training:&[Case],
    tok:&ByteBpeTokenizer,topology:&str) {
    use uor_r4_native_vector::butterfly_kvread::research_set_native_score_shift;
    assert_eq!(training.len(),24);
    assert!(matches!(topology,"ring1"|"ring7"));
    let measure=|m:&ButterflyV4Model,arm:&str,phase:&str,shift:u32| {
        let prepared=ButterflyV4Prepared::from_model(m).unwrap();
        let mut loss_total=0u64;
        let mut correct=0usize;
        let mut target_source_positive=0usize;
        let mut support_singleton=0usize;
        let mut later_presented_correct=0usize;
        let mut actual_actor_top1=0usize;
        let mut wrong_actor_top1=0usize;
        let mut actor_top1_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        let mut source_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        let mut generated_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        for c in training {
            let mut slow=m.new_session();
            let mut fast=prepared.new_session();
            let mut prediction=0u16;
            let mut actual_loss=0u64;
            for (step,&t) in c.ids.iter().enumerate() {
                if step+1==c.ids.len() {
                    let mut cloned=slow.clone();
                    let probe=m.research_native_target_loss_probe(t,c.target,&mut cloned).unwrap();
                    assert_eq!(probe.loss,probe.coarse_loss+probe.fine_loss);
                    actual_loss=probe.loss;
                }
                let out=m.step(t,&mut slow).unwrap();
                prediction=prepared.step_greedy(t,&mut fast).unwrap();
                assert_eq!(prediction,out.greedy_token);
            }
            let mem=&fast.kv_mem;
            let last=fast.kv_last.as_ref().unwrap();
            let source_step=if c.side==0 {c.source0_step} else {c.source1_step};
            let writer=source_step-1;
            let source_present=last.picked.iter().zip(&last.p)
                .any(|(&e,&weight)|weight>0 && mem.entry_step[e]==source_step);
            let positive_support=last.p.iter().filter(|&&x|x>0).count();
            assert!(positive_support>=1 && positive_support<=8);
            let actual_first_writer=mem.entry_step[last.picked[0]]-1;
            let q:[i32;KV_KEY_DIM]=last.q_out[..KV_KEY_DIM].try_into().unwrap();
            let source_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==source_step).unwrap();
            let other_step=if c.side==0 {c.source1_step} else {c.source0_step};
            let other_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==other_step).unwrap();
            let protocol_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==4).unwrap();
            let asked_raw_score=kv_score(&q,mem.key(0,source_entry));
            let other_raw_score=kv_score(&q,mem.key(0,other_entry));
            let protocol_raw_score=kv_score(&q,mem.key(0,protocol_entry));
            let score_at_shift8=|v:i32|->i32 {
                let out=(i64::from(v)+(1i64<<7))>>8;
                i32::try_from(out).unwrap()
            };
            let requested_competition_score=score_at_shift8(asked_raw_score);
            let alternative_competition_score=score_at_shift8(other_raw_score);
            let protocol_competition_score=score_at_shift8(protocol_raw_score);
            let top1_requested=actual_first_writer==writer;
            let top1_other=actual_first_writer==other_step-1;
            let key=(c.article,c.reverse,c.swap);
            let matched=prediction==c.target;
            let later=source_step==c.source0_step.max(c.source1_step);
            source_pairs.entry(key).or_insert([false;2])[c.side]=source_present;
            generated_pairs.entry(key).or_insert([false;2])[c.side]=matched;
            loss_total=loss_total.checked_add(actual_loss).unwrap();
            correct+=usize::from(matched);
            target_source_positive+=usize::from(source_present);
            actual_actor_top1+=usize::from(top1_requested);
            wrong_actor_top1+=usize::from(top1_other);
            actor_top1_pairs.entry(key).or_insert([false;2])[c.side]=top1_requested;
            support_singleton+=usize::from(positive_support==1);
            later_presented_correct+=usize::from(later && matched);
            emit(json!({"stage":"AR028E_ORIGINAL_NATIVE_EVAL_CASE",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"article":c.article,"reverse":c.reverse,
              "swap":c.swap,"side":c.side,
              "prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
              "original_correct_BPE":c.target,"original_actual_greedy":prediction,
              "actual_masked_original_BPE_loss":actual_loss,
              "source_writer_step":writer,"other_writer_step":
                 if c.side==0 {c.source1_step-1} else {c.source0_step-1},
              "native_first_selected_writer_step":actual_first_writer,
              "native_requested_actor_top1":top1_requested,
              "native_other_actor_top1":top1_other,
              "original_actor_minus_other_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(other_raw_score),
              "original_actor_minus_protocol_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(protocol_raw_score),
              "actual_actor_minus_other_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(alternative_competition_score),
              "actual_actor_minus_protocol_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(protocol_competition_score),
              "native_selected_writer_steps":last.picked.iter()
                  .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>(),
              "native_selected_weights_q15":last.p.clone(),
              "native_positive_support":positive_support,
              "asked_actor_source_positive":source_present,
              "later_presented_source":later,
              "source_grading_only":true,
              "actual_original_native_output":true}));
        }
        let reciprocal_source=source_pairs.values()
            .filter(|b|b[0] && b[1]).count();
        let reciprocal_greedy=generated_pairs.values()
            .filter(|b|b[0] && b[1]).count();
        assert_eq!(source_pairs.len(),12);
        assert_eq!(actor_top1_pairs.len(),12);
        let reciprocal_actor_top1=actor_top1_pairs.values()
            .filter(|p|p[0] && p[1]).count();
        let mut ordinary_sum=0u64;
        let mut ordinary_correct=0usize;
        for (ix,text) in ORDINARY16[..4].iter().enumerate() {
            let ids=seq(tok,text);
            assert!(ids.len()>2);
            let target=*ids.last().unwrap();
            let (greedy,loss,_,_,_)=eval(m,&prepared,&ids[..ids.len()-1],target);
            ordinary_sum=ordinary_sum.checked_add(loss).unwrap();
            ordinary_correct+=usize::from(greedy==target);
            emit(json!({"stage":"AR028E_ORIGINAL_NATIVE_ORDINARY4",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"ordinary_index":ix,
              "original_BPE_target":target,"actual_native_greedy":greedy,
              "original_masked_BPE_loss":loss,
              "control_is_not_sealed_S21":true}));
        }
        emit(json!({"stage":"AR028E_ORIGINAL_NATIVE_EVAL_SUMMARY",
            "topology":topology,"arm":arm,"phase":phase,"score_shift":shift,
            "actor_cases":24,"actual_original_BPE_loss_sum":loss_total,
            "correct_greedy_BPE":correct,
            "later_presented_correct_greedy_BPE":later_presented_correct,
            "actual_actor_source_positive":target_source_positive,
            "actual_actor_top1":actual_actor_top1,
            "actual_other_actor_top1":wrong_actor_top1,
            "reciprocal_actual_actor_top1":reciprocal_actor_top1,
            "positive_support_singleton":support_singleton,
            "reciprocal_physical_actor_source_positive":reciprocal_source,
            "reciprocal_full_greedy_BPE_pairs":reciprocal_greedy,
            "ordinary4_masked_BPE_loss_sum":ordinary_sum,
            "ordinary4_correct_BPE":ordinary_correct,
            "original_NTP_and_source_labels_posthoc_only":true}));
    };
    for shift in [8u32] {
        research_set_native_score_shift(shift);
        for lr_q8 in [512i32,2048,8192] {
          for wrong in [false,true] {
            let arm=format!("shift{}_lr{}_{}",shift,lr_q8,
                 if wrong {"wrong_BPE"} else {"correct_BPE"});
            let mut candidate=model.clone();
            measure(&candidate,&arm,"before",shift);
            let mut combined=ButterflyV4Grad::zeros_for(&candidate);
            let mut train_loss=0u64;
            let mut bptt_count=0usize;
            let mut active_final_score_grad=0usize;
            let mut singleton=0usize;
            for pair in training.chunks_exact(2) {
                assert_eq!(pair[0].side,0);
                assert_eq!(pair[1].side,1);
                for (index,c) in pair.iter().enumerate() {
                    let tgt=if wrong {pair[1-index].target} else {c.target};
                    let mut tokens=c.ids.clone();
                    tokens.push(tgt);
                    let mut mask=vec![0u8;tokens.len()];
                    *mask.last_mut().unwrap()=1;
                    let mut grad=ButterflyV4Grad::zeros_for(&candidate);
                    let (loss,n,trace)=candidate.research_original_gradient_support_trace(
                        &tokens,&mask,&mut grad).unwrap();
                    assert_eq!(n,1);
                    let finalstep=trace.iter().find(|x|x.final_supervised).unwrap();
                    singleton+=usize::from(finalstep.sparse_support==1);
                    active_final_score_grad+=usize::from(finalstep.dq_full_nonzero>0);
                    train_loss=train_loss.checked_add(loss).unwrap();
                    bptt_count+=1;
                    let src=grad.g_kv.as_ref().unwrap();
                    let dst=combined.g_kv.as_mut().unwrap();
                    for (a,b) in [(&mut dst.wq,&src.wq),(&mut dst.wk,&src.wk)] {
                        for (out,inc) in [(&mut a.b_in,&b.b_in),
                                          (&mut a.diag_q12,&b.diag_q12),
                                          (&mut a.b_out,&b.b_out)] {
                            assert_eq!(out.len(),inc.len());
                            for (x,y) in out.iter_mut().zip(inc){
                                *x=x.checked_add(*y).unwrap();
                            }
                        }
                    }
                }
            }
            assert_eq!(bptt_count,24);
            let before_q=candidate.kv.as_ref().unwrap().wq.clone();
            let before_k=candidate.kv.as_ref().unwrap().wk.clone();
            let mut moments=KvAdamStateV4::zeros(candidate.cfg.dim);
            candidate.apply_research_source_wq_wk_step(
                 combined.g_kv.as_ref().unwrap(),&mut moments,lr_q8,20,16,0).unwrap();
            let after=candidate.kv.as_ref().unwrap();
            let count_change=|a:&[i16],b:&[i16]|->usize{
                a.iter().zip(b).filter(|(x,y)|x!=y).count()
            };
            let wq_changed=count_change(&before_q.b_in.shears,&after.wq.b_in.shears)
              +count_change(&before_q.diag_q12,&after.wq.diag_q12)
              +count_change(&before_q.b_out.shears,&after.wq.b_out.shears);
            let wk_changed=count_change(&before_k.b_in.shears,&after.wk.b_in.shears)
              +count_change(&before_k.diag_q12,&after.wk.diag_q12)
              +count_change(&before_k.b_out.shears,&after.wk.b_out.shears);
            emit(json!({"stage":"AR028E_REAL_NATIVE_WQ_WK_UPDATE",
                "topology":topology,"arm":arm,"score_shift":shift,
                "wrong_BPE_control":wrong,
                "original_native_masked_NTP_BPTT_calls":bptt_count,
                "native_NTP_training_loss_sum":train_loss,
                "native_final_supervised_query_score_grad_active":active_final_score_grad,
                "native_final_supervised_singleton_support":singleton,
                "native_WQ_parameter_changes":wq_changed,
                "native_WK_parameter_changes":wk_changed,
                "actual_native_optimizer":"apply_research_source_wq_wk_step",
                "original_optimizer_lr_q8":lr_q8,
                "original_optimizer_wd_shift":20,
                "original_optimizer_epsilon":16,
                "original_optimizer_step_seed":0,
                "original_BPE_loss_only_no_writer_teacher":true,
                "original_other_model_parameters_frozen":true}));
            measure(&candidate,&arm,"after",shift);
          }
        }
    }
    research_set_native_score_shift(0);
    emit(json!({"stage":"AR028E_COMPLETE","topology":topology,
        "matched_original_BPE_learning_arms":6,
        "actual_native_BPTT_calls":144,
        "original_frozen_checkpoint_unchanged":true,
        "original_native_score_shift_reset":true,
        "original_heldout_S21_TEST_unopened":true,
        "no_model_promotion":true}));
}
fn ar028f_param_coupling(
    model: &ButterflyV4Model,
    training: &[Case],
    tok: &ByteBpeTokenizer,
    topology: &str,
) {
    use uor_r4_native_vector::butterfly_kvread::research_set_native_score_shift;
    assert_eq!(training.len(), 24);
    assert!(matches!(topology, "ring1" | "ring7"));
    let measure = |m: &ButterflyV4Model, arm: &str, phase: &str, shift: u32| {
        let prepared = ButterflyV4Prepared::from_model(m).unwrap();
        let mut loss_total = 0u64;
        let mut correct = 0usize;
        let mut source_margin_sum = 0i64;
        let mut target_source_positive = 0usize;
        let mut support_singleton = 0usize;
        let mut later_presented_correct = 0usize;
        let mut actual_actor_top1 = 0usize;
        let mut wrong_actor_top1 = 0usize;
        let mut actor_top1_pairs =
            std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        let mut source_pairs = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        let mut generated_pairs =
            std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        for c in training {
            let mut slow = m.new_session();
            let mut fast = prepared.new_session();
            let mut prediction = 0u16;
            let mut actual_loss = 0u64;
            for (step, &t) in c.ids.iter().enumerate() {
                if step + 1 == c.ids.len() {
                    let mut cloned = slow.clone();
                    let probe = m
                        .research_native_target_loss_probe(t, c.target, &mut cloned)
                        .unwrap();
                    assert_eq!(probe.loss, probe.coarse_loss + probe.fine_loss);
                    actual_loss = probe.loss;
                }
                let out = m.step(t, &mut slow).unwrap();
                prediction = prepared.step_greedy(t, &mut fast).unwrap();
                assert_eq!(prediction, out.greedy_token);
            }
            let mem = &fast.kv_mem;
            let last = fast.kv_last.as_ref().unwrap();
            let source_step = if c.side == 0 {
                c.source0_step
            } else {
                c.source1_step
            };
            let writer = source_step - 1;
            let source_present = last
                .picked
                .iter()
                .zip(&last.p)
                .any(|(&e, &weight)| weight > 0 && mem.entry_step[e] == source_step);
            let positive_support = last.p.iter().filter(|&&x| x > 0).count();
            assert!(positive_support >= 1 && positive_support <= 8);
            let actual_first_writer = mem.entry_step[last.picked[0]] - 1;
            let q: [i32; KV_KEY_DIM] = last.q_out[..KV_KEY_DIM].try_into().unwrap();
            let source_entry = (mem.start..mem.keys.len())
                .find(|&e| mem.entry_step[e] == source_step)
                .unwrap();
            let other_step = if c.side == 0 {
                c.source1_step
            } else {
                c.source0_step
            };
            let other_entry = (mem.start..mem.keys.len())
                .find(|&e| mem.entry_step[e] == other_step)
                .unwrap();
            let protocol_entry = (mem.start..mem.keys.len())
                .find(|&e| mem.entry_step[e] == 4)
                .unwrap();
            let asked_raw_score = kv_score(&q, mem.key(0, source_entry));
            let other_raw_score = kv_score(&q, mem.key(0, other_entry));
            let protocol_raw_score = kv_score(&q, mem.key(0, protocol_entry));
            let score_at_shift8 = |v: i32| -> i32 {
                let out = (i64::from(v) + (1i64 << 7)) >> 8;
                i32::try_from(out).unwrap()
            };
            let requested_competition_score = score_at_shift8(asked_raw_score);
            let alternative_competition_score = score_at_shift8(other_raw_score);
            let protocol_competition_score = score_at_shift8(protocol_raw_score);
            let top1_requested = actual_first_writer == writer;
            let top1_other = actual_first_writer == other_step - 1;
            let key = (c.article, c.reverse, c.swap);
            let matched = prediction == c.target;
            source_margin_sum +=
                i64::from(requested_competition_score) - i64::from(alternative_competition_score);
            let later = source_step == c.source0_step.max(c.source1_step);
            source_pairs.entry(key).or_insert([false; 2])[c.side] = source_present;
            generated_pairs.entry(key).or_insert([false; 2])[c.side] = matched;
            loss_total = loss_total.checked_add(actual_loss).unwrap();
            correct += usize::from(matched);
            target_source_positive += usize::from(source_present);
            actual_actor_top1 += usize::from(top1_requested);
            wrong_actor_top1 += usize::from(top1_other);
            actor_top1_pairs.entry(key).or_insert([false; 2])[c.side] = top1_requested;
            support_singleton += usize::from(positive_support == 1);
            later_presented_correct += usize::from(later && matched);
            emit(json!({"stage":"AR028F_ORIGINAL_NATIVE_EVAL_CASE",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"article":c.article,"reverse":c.reverse,
              "swap":c.swap,"side":c.side,
              "prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
              "original_correct_BPE":c.target,"original_actual_greedy":prediction,
              "actual_masked_original_BPE_loss":actual_loss,
              "source_writer_step":writer,"other_writer_step":
                 if c.side==0 {c.source1_step-1} else {c.source0_step-1},
              "native_first_selected_writer_step":actual_first_writer,
              "native_requested_actor_top1":top1_requested,
              "native_other_actor_top1":top1_other,
              "original_actor_minus_other_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(other_raw_score),
              "original_actor_minus_protocol_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(protocol_raw_score),
              "actual_actor_minus_other_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(alternative_competition_score),
              "actual_actor_minus_protocol_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(protocol_competition_score),
              "native_selected_writer_steps":last.picked.iter()
                  .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>(),
              "native_selected_weights_q15":last.p.clone(),
              "native_positive_support":positive_support,
              "asked_actor_source_positive":source_present,
              "later_presented_source":later,
              "source_grading_only":true,
              "actual_original_native_output":true}));
        }
        let reciprocal_source = source_pairs.values().filter(|b| b[0] && b[1]).count();
        let reciprocal_greedy = generated_pairs.values().filter(|b| b[0] && b[1]).count();
        assert_eq!(source_pairs.len(), 12);
        assert_eq!(actor_top1_pairs.len(), 12);
        let reciprocal_actor_top1 = actor_top1_pairs.values().filter(|p| p[0] && p[1]).count();
        let mut ordinary_sum = 0u64;
        let mut ordinary_correct = 0usize;
        for (ix, text) in ORDINARY16[..4].iter().enumerate() {
            let ids = seq(tok, text);
            assert!(ids.len() > 2);
            let target = *ids.last().unwrap();
            let (greedy, loss, _, _, _) = eval(m, &prepared, &ids[..ids.len() - 1], target);
            ordinary_sum = ordinary_sum.checked_add(loss).unwrap();
            ordinary_correct += usize::from(greedy == target);
            emit(json!({"stage":"AR028F_ORIGINAL_NATIVE_ORDINARY4",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"ordinary_index":ix,
              "original_BPE_target":target,"actual_native_greedy":greedy,
              "original_masked_BPE_loss":loss,
              "control_is_not_sealed_S21":true}));
        }
        emit(json!({"stage":"AR028F_ORIGINAL_NATIVE_EVAL_SUMMARY",
            "topology":topology,"arm":arm,"phase":phase,"score_shift":shift,
            "actor_cases":24,"actual_original_BPE_loss_sum":loss_total,
            "correct_greedy_BPE":correct,
            "later_presented_correct_greedy_BPE":later_presented_correct,
            "actual_actor_source_positive":target_source_positive,
            "actual_actor_top1":actual_actor_top1,
            "source_asked_vs_other_shift8_margin_sum":source_margin_sum,
            "actual_other_actor_top1":wrong_actor_top1,
            "reciprocal_actual_actor_top1":reciprocal_actor_top1,
            "positive_support_singleton":support_singleton,
            "reciprocal_physical_actor_source_positive":reciprocal_source,
            "reciprocal_full_greedy_BPE_pairs":reciprocal_greedy,
            "ordinary4_masked_BPE_loss_sum":ordinary_sum,
            "ordinary4_correct_BPE":ordinary_correct,
            "original_NTP_and_source_labels_posthoc_only":true}));
    };
    for shift in [8u32] {
        research_set_native_score_shift(shift);
        for lr_q8 in [8192i32] {
            for wrong in [false, true] {
                let arm = format!(
                    "shift{}_lr{}_{}",
                    shift,
                    lr_q8,
                    if wrong { "wrong_BPE" } else { "correct_BPE" }
                );
                let mut candidate = model.clone();
                measure(&candidate, &arm, "before", shift);
                let mut combined = ButterflyV4Grad::zeros_for(&candidate);
                let mut train_loss = 0u64;
                let mut bptt_count = 0usize;
                let mut active_final_score_grad = 0usize;
                let mut singleton = 0usize;
                for pair in training.chunks_exact(2) {
                    assert_eq!(pair[0].side, 0);
                    assert_eq!(pair[1].side, 1);
                    for (index, c) in pair.iter().enumerate() {
                        let tgt = if wrong {
                            pair[1 - index].target
                        } else {
                            c.target
                        };
                        let mut tokens = c.ids.clone();
                        tokens.push(tgt);
                        let mut mask = vec![0u8; tokens.len()];
                        *mask.last_mut().unwrap() = 1;
                        let mut grad = ButterflyV4Grad::zeros_for(&candidate);
                        let (loss, n, trace) = candidate
                            .research_original_gradient_support_trace(&tokens, &mask, &mut grad)
                            .unwrap();
                        assert_eq!(n, 1);
                        let finalstep = trace.iter().find(|x| x.final_supervised).unwrap();
                        singleton += usize::from(finalstep.sparse_support == 1);
                        active_final_score_grad += usize::from(finalstep.dq_full_nonzero > 0);
                        train_loss = train_loss.checked_add(loss).unwrap();
                        bptt_count += 1;
                        let src = grad.g_kv.as_ref().unwrap();
                        let flatten=|v:&uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad|->Vec<i64> {
                        [&v.b_in[..],&v.diag_q12[..],&v.b_out[..]].concat()
                    };
                        emit(json!({"stage":"AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD",
                       "topology":topology,"arm":arm,"article":c.article,
                       "reverse":c.reverse,"swap":c.swap,"side":c.side,
                       "target_BPE":tgt,"original_BPE_loss":loss,
                       "WQ_param_gradient_i64":flatten(&src.wq),
                       "WK_param_gradient_i64":flatten(&src.wk),
                       "native_real_BPE_only":true,
                       "physical_writer_label_NOT_used_in_gradient":true}));
                        let dst = combined.g_kv.as_mut().unwrap();
                        for (a, b) in [(&mut dst.wq, &src.wq), (&mut dst.wk, &src.wk)] {
                            for (out, inc) in [
                                (&mut a.b_in, &b.b_in),
                                (&mut a.diag_q12, &b.diag_q12),
                                (&mut a.b_out, &b.b_out),
                            ] {
                                assert_eq!(out.len(), inc.len());
                                for (x, y) in out.iter_mut().zip(inc) {
                                    *x = x.checked_add(*y).unwrap();
                                }
                            }
                        }
                    }
                }
                assert_eq!(bptt_count, 24);
                let before_q = candidate.kv.as_ref().unwrap().wq.clone();
                let before_k = candidate.kv.as_ref().unwrap().wk.clone();
                let flatten_g =
                    |g: &uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad| -> Vec<i64> {
                        [&g.b_in[..], &g.diag_q12[..], &g.b_out[..]].concat()
                    };
                let gq = flatten_g(&combined.g_kv.as_ref().unwrap().wq);
                let gk = flatten_g(&combined.g_kv.as_ref().unwrap().wk);
                let mut moments = KvAdamStateV4::zeros(candidate.cfg.dim);
                candidate
                    .apply_research_source_wq_wk_step(
                        combined.g_kv.as_ref().unwrap(),
                        &mut moments,
                        lr_q8,
                        20,
                        16,
                        0,
                    )
                    .unwrap();
                let after = candidate.kv.as_ref().unwrap();
                let param_delta =
                    |old: &uor_r4_native_vector::butterfly_rotor::ButterflyLinear,
                     after: &uor_r4_native_vector::butterfly_rotor::ButterflyLinear|
                     -> Vec<i64> {
                        old.b_in
                            .shears
                            .iter()
                            .zip(&after.b_in.shears)
                            .map(|(o, n)| i64::from(*n) - i64::from(*o))
                            .chain(
                                old.diag_q12
                                    .iter()
                                    .zip(&after.diag_q12)
                                    .map(|(o, n)| i64::from(*n) - i64::from(*o)),
                            )
                            .chain(
                                old.b_out
                                    .shears
                                    .iter()
                                    .zip(&after.b_out.shears)
                                    .map(|(o, n)| i64::from(*n) - i64::from(*o)),
                            )
                            .collect()
                    };
                let delta_q = param_delta(&before_q, &after.wq);
                let delta_k = param_delta(&before_k, &after.wk);
                let paramdot = |g: &[i64], d: &[i64]| -> i128 {
                    assert_eq!(g.len(), d.len());
                    g.iter()
                        .zip(d)
                        .map(|(&a, &b)| i128::from(a) * i128::from(b))
                        .sum()
                };
                emit(json!({"stage":"AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS",
                "topology":topology,"arm":arm,"lr_q8":lr_q8,
                "WQ_batch_grad_i64":gq,"WK_batch_grad_i64":gk,
                "WQ_native_update_i64":delta_q,"WK_native_update_i64":delta_k,
                "original_WQ_gradient_dot_native_update":paramdot(&gq,&delta_q).to_string(),
                "original_WK_gradient_dot_native_update":paramdot(&gk,&delta_k).to_string(),
                "source_labels_NOT_in_optimizer":true,
                "actual_native_AdamW_step":true}));
                let count_change = |a: &[i16], b: &[i16]| -> usize {
                    a.iter().zip(b).filter(|(x, y)| x != y).count()
                };
                let wq_changed = count_change(&before_q.b_in.shears, &after.wq.b_in.shears)
                    + count_change(&before_q.diag_q12, &after.wq.diag_q12)
                    + count_change(&before_q.b_out.shears, &after.wq.b_out.shears);
                let wk_changed = count_change(&before_k.b_in.shears, &after.wk.b_in.shears)
                    + count_change(&before_k.diag_q12, &after.wk.diag_q12)
                    + count_change(&before_k.b_out.shears, &after.wk.b_out.shears);
                emit(json!({"stage":"AR028F_REAL_NATIVE_WQ_WK_UPDATE",
                "topology":topology,"arm":arm,"score_shift":shift,
                "wrong_BPE_control":wrong,
                "original_native_masked_NTP_BPTT_calls":bptt_count,
                "native_NTP_training_loss_sum":train_loss,
                "native_final_supervised_query_score_grad_active":active_final_score_grad,
                "native_final_supervised_singleton_support":singleton,
                "native_WQ_parameter_changes":wq_changed,
                "native_WK_parameter_changes":wk_changed,
                "actual_native_optimizer":"apply_research_source_wq_wk_step",
                "original_optimizer_lr_q8":lr_q8,
                "original_optimizer_wd_shift":20,
                "original_optimizer_epsilon":16,
                "original_optimizer_step_seed":0,
                "original_BPE_loss_only_no_writer_teacher":true,
                "original_other_model_parameters_frozen":true}));
                measure(&candidate, &arm, "after", shift);
                if !wrong {
                    let mut frozen_zero = model.clone();
                    let q0 = frozen_zero.kv.as_ref().unwrap().wq.clone();
                    let k0 = frozen_zero.kv.as_ref().unwrap().wk.clone();
                    let zg = ButterflyV4Grad::zeros_for(&frozen_zero);
                    let mut zm = KvAdamStateV4::zeros(frozen_zero.cfg.dim);
                    frozen_zero
                        .apply_research_source_wq_wk_step(
                            zg.g_kv.as_ref().unwrap(),
                            &mut zm,
                            lr_q8,
                            20,
                            16,
                            0,
                        )
                        .unwrap();
                    let za = frozen_zero.kv.as_ref().unwrap();
                    let zdq = param_delta(&q0, &za.wq);
                    let zdk = param_delta(&k0, &za.wk);
                    emit(json!({"stage":"AR028F_NATIVE_ZERO_GRAD_ADAMW_CONTROL",
                    "topology":topology,"score_shift":shift,"lr_q8":lr_q8,
                    "WQ_zero_gradient_update_i64":zdq,
                    "WK_zero_gradient_update_i64":zdk,
                    "no_original_BPE_gradient":true,
                    "no_source_label":true}));
                    measure(&frozen_zero, "shift8_lr8192_zero_grad", "after", shift);
                }
            }
        }
    }
    research_set_native_score_shift(0);
    emit(json!({"stage":"AR028F_COMPLETE","topology":topology,
        "matched_original_BPE_learning_arms":2,
        "actual_native_BPTT_calls":48,
        "original_frozen_checkpoint_unchanged":true,
        "original_native_score_shift_reset":true,
        "original_heldout_S21_TEST_unopened":true,
        "no_model_promotion":true}));
}
/// AR028g native original WQ/WK AdamW grouping with frozen authentic BPE
/// gradients. No source-writer address is an optimizer input.
fn ar028g_frozen_gradient_native_pairing(model:&ButterflyV4Model,
    training:&[Case],tok:&ByteBpeTokenizer,topology:&str,receipt:&str) {
    use uor_r4_native_vector::butterfly_kvread::research_set_native_score_shift;
    use uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad;
    let original_bytes=fs::read(receipt).expect("frozen original AR028f native BPE gradients");
    let original_sha=sha(&original_bytes);
    let native=String::from_utf8(original_bytes).unwrap();
    let mut original=std::collections::BTreeMap::<(usize,bool,bool,usize,bool),(Vec<i64>,Vec<i64>)>::new();
    let mut full=std::collections::BTreeMap::<bool,(Vec<i64>,Vec<i64>)>::new();
    let mut stage_count=0usize;
    for line in native.lines() {
        let record:Value=serde_json::from_str(line).unwrap();
        if record["stage"]=="AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD" {
            stage_count+=1;
            assert_eq!(record["topology"],topology);
            assert_eq!(record["native_real_BPE_only"],true);
            assert_eq!(record["physical_writer_label_NOT_used_in_gradient"],true);
            let wrong=record["arm"].as_str().unwrap().ends_with("wrong_BPE");
            let key=(record["article"].as_u64().unwrap() as usize,
                record["reverse"].as_bool().unwrap(),
                record["swap"].as_bool().unwrap(),
                record["side"].as_u64().unwrap() as usize,wrong);
            let vector=|name:&str|->Vec<i64> {
                record[name].as_array().unwrap().iter().map(|v|v.as_i64().unwrap()).collect()
            };
            let q=vector("WQ_param_gradient_i64");
            let k=vector("WK_param_gradient_i64");
            assert_eq!(q.len(),11264);
            assert_eq!(k.len(),11264);
            assert!(original.insert(key,(q,k)).is_none());
        }
        if record["stage"]=="AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS"{
            assert_eq!(record["topology"],topology);
            let wrong=record["arm"].as_str().unwrap().ends_with("wrong_BPE");
            let vector=|name:&str|->Vec<i64> {
                record[name].as_array().unwrap().iter().map(|v|v.as_i64().unwrap()).collect()
            };
            assert!(full.insert(wrong,(vector("WQ_batch_grad_i64"),
                vector("WK_batch_grad_i64"))).is_none());
        }
    }
    assert_eq!(stage_count,48);
    assert_eq!(original.len(),48);
    assert_eq!(full.len(),2);
    assert_eq!(training.len(),24);
    let add=|dst:&mut ButterflyLinearGrad, src:&[i64]| {
        assert_eq!(dst.b_in.len()+dst.diag_q12.len()+dst.b_out.len(),src.len());
        let mut offset=0usize;
        for segment in [&mut dst.b_in[..],&mut dst.diag_q12[..],&mut dst.b_out[..]] {
            let size=segment.len();
            for (o,&g) in segment.iter_mut().zip(&src[offset..offset+size]) {
                *o=o.checked_add(g).unwrap();
            }
            offset+=size;
        }
    };
    let vec_from=|g:&ButterflyLinearGrad|->Vec<i64>{
        [&g.b_in[..],&g.diag_q12[..],&g.b_out[..]].concat()
    };
    let original_pair_keys=(0..training.len()).step_by(2).map(|i|{
        let a=&training[i];let b=&training[i+1];
        assert_eq!(a.side,0);assert_eq!(b.side,1);
        assert_eq!((a.article,a.reverse,a.swap),(b.article,b.reverse,b.swap));
        (a.article,a.reverse,a.swap)
    }).collect::<Vec<_>>();
    assert_eq!(original_pair_keys.len(),12);
    assert!(matches!(topology,"ring1"|"ring7"));
    let uniform_only=std::env::var_os("AR028G_UNIFORM_12_NATIVE").is_some();
    research_set_native_score_shift(8);
    let measure=|m:&ButterflyV4Model,arm:&str,phase:&str,shift:u32| {
        let prepared=ButterflyV4Prepared::from_model(m).unwrap();
        let mut loss_total=0u64;
        let mut correct=0usize;
        let mut source_margin_sum=0i64;
        let mut target_source_positive=0usize;
        let mut support_singleton=0usize;
        let mut later_presented_correct=0usize;
        let mut actual_actor_top1=0usize;
        let mut wrong_actor_top1=0usize;
        let mut actor_top1_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        let mut source_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        let mut generated_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        for c in training {
            let mut slow=m.new_session();
            let mut fast=prepared.new_session();
            let mut prediction=0u16;
            let mut actual_loss=0u64;
            for (step,&t) in c.ids.iter().enumerate() {
                if step+1==c.ids.len() {
                    let mut cloned=slow.clone();
                    let probe=m.research_native_target_loss_probe(t,c.target,&mut cloned).unwrap();
                    assert_eq!(probe.loss,probe.coarse_loss+probe.fine_loss);
                    actual_loss=probe.loss;
                }
                let out=m.step(t,&mut slow).unwrap();
                prediction=prepared.step_greedy(t,&mut fast).unwrap();
                assert_eq!(prediction,out.greedy_token);
            }
            let mem=&fast.kv_mem;
            let last=fast.kv_last.as_ref().unwrap();
            let source_step=if c.side==0 {c.source0_step} else {c.source1_step};
            let writer=source_step-1;
            let source_present=last.picked.iter().zip(&last.p)
                .any(|(&e,&weight)|weight>0 && mem.entry_step[e]==source_step);
            let positive_support=last.p.iter().filter(|&&x|x>0).count();
            assert!(positive_support>=1 && positive_support<=8);
            let actual_first_writer=mem.entry_step[last.picked[0]]-1;
            let q:[i32;KV_KEY_DIM]=last.q_out[..KV_KEY_DIM].try_into().unwrap();
            let source_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==source_step).unwrap();
            let other_step=if c.side==0 {c.source1_step} else {c.source0_step};
            let other_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==other_step).unwrap();
            let protocol_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==4).unwrap();
            let asked_raw_score=kv_score(&q,mem.key(0,source_entry));
            let other_raw_score=kv_score(&q,mem.key(0,other_entry));
            let protocol_raw_score=kv_score(&q,mem.key(0,protocol_entry));
            let score_at_shift8=|v:i32|->i32 {
                let out=(i64::from(v)+(1i64<<7))>>8;
                i32::try_from(out).unwrap()
            };
            let requested_competition_score=score_at_shift8(asked_raw_score);
            let alternative_competition_score=score_at_shift8(other_raw_score);
            let protocol_competition_score=score_at_shift8(protocol_raw_score);
            let top1_requested=actual_first_writer==writer;
            let top1_other=actual_first_writer==other_step-1;
            let key=(c.article,c.reverse,c.swap);
            let matched=prediction==c.target;
            source_margin_sum+=i64::from(requested_competition_score)
                -i64::from(alternative_competition_score);
            let later=source_step==c.source0_step.max(c.source1_step);
            source_pairs.entry(key).or_insert([false;2])[c.side]=source_present;
            generated_pairs.entry(key).or_insert([false;2])[c.side]=matched;
            loss_total=loss_total.checked_add(actual_loss).unwrap();
            correct+=usize::from(matched);
            target_source_positive+=usize::from(source_present);
            actual_actor_top1+=usize::from(top1_requested);
            wrong_actor_top1+=usize::from(top1_other);
            actor_top1_pairs.entry(key).or_insert([false;2])[c.side]=top1_requested;
            support_singleton+=usize::from(positive_support==1);
            later_presented_correct+=usize::from(later && matched);
            emit(json!({"stage":"AR028G_ORIGINAL_NATIVE_EVAL_CASE",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"article":c.article,"reverse":c.reverse,
              "swap":c.swap,"side":c.side,
              "prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
              "original_correct_BPE":c.target,"original_actual_greedy":prediction,
              "actual_masked_original_BPE_loss":actual_loss,
              "source_writer_step":writer,"other_writer_step":
                 if c.side==0 {c.source1_step-1} else {c.source0_step-1},
              "native_first_selected_writer_step":actual_first_writer,
              "native_requested_actor_top1":top1_requested,
              "native_other_actor_top1":top1_other,
              "original_actor_minus_other_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(other_raw_score),
              "original_actor_minus_protocol_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(protocol_raw_score),
              "actual_actor_minus_other_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(alternative_competition_score),
              "actual_actor_minus_protocol_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(protocol_competition_score),
              "native_selected_writer_steps":last.picked.iter()
                  .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>(),
              "native_selected_weights_q15":last.p.clone(),
              "native_positive_support":positive_support,
              "asked_actor_source_positive":source_present,
              "later_presented_source":later,
              "source_grading_only":true,
              "actual_original_native_output":true}));
        }
        let reciprocal_source=source_pairs.values()
            .filter(|b|b[0] && b[1]).count();
        let reciprocal_greedy=generated_pairs.values()
            .filter(|b|b[0] && b[1]).count();
        assert_eq!(source_pairs.len(),12);
        assert_eq!(actor_top1_pairs.len(),12);
        let reciprocal_actor_top1=actor_top1_pairs.values()
            .filter(|p|p[0] && p[1]).count();
        let mut ordinary_sum=0u64;
        let mut ordinary_correct=0usize;
        for (ix,text) in ORDINARY16[..4].iter().enumerate() {
            let ids=seq(tok,text);
            assert!(ids.len()>2);
            let target=*ids.last().unwrap();
            let (greedy,loss,_,_,_)=eval(m,&prepared,&ids[..ids.len()-1],target);
            ordinary_sum=ordinary_sum.checked_add(loss).unwrap();
            ordinary_correct+=usize::from(greedy==target);
            emit(json!({"stage":"AR028G_ORIGINAL_NATIVE_ORDINARY4",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"ordinary_index":ix,
              "original_BPE_target":target,"actual_native_greedy":greedy,
              "original_masked_BPE_loss":loss,
              "control_is_not_sealed_S21":true}));
        }
        emit(json!({"stage":"AR028G_ORIGINAL_NATIVE_EVAL_SUMMARY",
            "topology":topology,"arm":arm,"phase":phase,"score_shift":shift,
            "actor_cases":24,"actual_original_BPE_loss_sum":loss_total,
            "correct_greedy_BPE":correct,
            "later_presented_correct_greedy_BPE":later_presented_correct,
            "actual_actor_source_positive":target_source_positive,
            "actual_actor_top1":actual_actor_top1,
            "source_asked_vs_other_shift8_margin_sum":source_margin_sum,
            "actual_other_actor_top1":wrong_actor_top1,
            "reciprocal_actual_actor_top1":reciprocal_actor_top1,
            "positive_support_singleton":support_singleton,
            "reciprocal_physical_actor_source_positive":reciprocal_source,
            "reciprocal_full_greedy_BPE_pairs":reciprocal_greedy,
            "ordinary4_masked_BPE_loss_sum":ordinary_sum,
            "ordinary4_correct_BPE":ordinary_correct,
            "original_NTP_and_source_labels_posthoc_only":true}));
    };
    for wrong in [false,true] {
        let target=if wrong {"wrong_BPE"} else {"correct_BPE"};
        let mut groups=Vec::<ButterflyV4Grad>::new();
        let mut all=ButterflyV4Grad::zeros_for(model);
        for (article,rev,swap) in &original_pair_keys {
            let mut g=ButterflyV4Grad::zeros_for(model);
            for side in [0usize,1usize] {
                let (q,k)=original.get(&(*article,*rev,*swap,side,wrong)).unwrap();
                let reader=g.g_kv.as_mut().unwrap();
                add(&mut reader.wq,q);add(&mut reader.wk,k);
            }
            {
                let src=g.g_kv.as_ref().unwrap();
                let dst=all.g_kv.as_mut().unwrap();
                add(&mut dst.wq,&vec_from(&src.wq));
                add(&mut dst.wk,&vec_from(&src.wk));
            }
            groups.push(g);
        }
        assert_eq!(groups.len(),12);
        let saved=full.get(&wrong).unwrap();
        assert_eq!(vec_from(&all.g_kv.as_ref().unwrap().wq),saved.0);
        assert_eq!(vec_from(&all.g_kv.as_ref().unwrap().wk),saved.1);
        emit(json!({"stage":"AR028G_FULL_BATCH_EXACT_ORIGINAL_PARITY",
             "topology":topology,"original_BPE_training_target":target,
             "original_grad_receipt_sha256":original_sha,
             "real_frozen_BPTT_gradient_cases":24,
             "native_WQ_full_gradient_sha256":sha(&saved.0.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
             "native_WK_full_gradient_sha256":sha(&saved.1.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
             "twelve_pair_sums_equal_original_full_batch":true,
             "source_writer_identity_not_used_in_training":true}));
        let schedules:&[&str]=if uniform_only {
            &["uniform_12_native_steps"]
        } else {
            &["full_1_native_step","paired_12_native_steps"]
        };
        let split_signed=|value:i64,index:usize|->i64 {
            let baseline=value/12;
            let rem=value%12;
            baseline+if (index as i64)<rem.abs() {rem.signum()} else {0}
        };
        let mut uniform_groups=Vec::<ButterflyV4Grad>::new();
        if uniform_only {
            for group_index in 0..12usize {
                let mut g=ButterflyV4Grad::zeros_for(model);
                let q=saved.0.iter().map(|&x|split_signed(x,group_index)).collect::<Vec<_>>();
                let k=saved.1.iter().map(|&x|split_signed(x,group_index)).collect::<Vec<_>>();
                let dst=g.g_kv.as_mut().unwrap();
                add(&mut dst.wq,&q);add(&mut dst.wk,&k);
                uniform_groups.push(g);
            }
            let total_q=uniform_groups.iter().map(|g|vec_from(&g.g_kv.as_ref().unwrap().wq))
                .collect::<Vec<_>>();
            let total_k=uniform_groups.iter().map(|g|vec_from(&g.g_kv.as_ref().unwrap().wk))
                .collect::<Vec<_>>();
            for i in 0..saved.0.len() {
                assert_eq!(total_q.iter().map(|v|v[i]).sum::<i64>(),saved.0[i]);
                assert_eq!(total_k.iter().map(|v|v[i]).sum::<i64>(),saved.1[i]);
            }
            emit(json!({"stage":"AR028G_UNIFORM_FULL_GRADIENT_EXACT_PARITY",
                "topology":topology,"original_BPE_training_target":target,
                "native_complete_WQWK_gradient_sums_equal_frozen_original":true,
                "twelve_uniform_steps":12,
                "native_original_gradient_receipt_sha256":original_sha,
                "physical_source_labels_used_in_optimizer":false}));
        }
        for &schedule in schedules {
            let sequential=schedule!="full_1_native_step";
            let uniform=schedule=="uniform_12_native_steps";
            let arm=format!("{}_{}",schedule,target);
            let mut candidate=model.clone();
            measure(&candidate,&arm,"before",8);
            let mut moments=KvAdamStateV4::zeros(candidate.cfg.dim);
            let before_q=candidate.kv.as_ref().unwrap().wq.clone();
            let before_k=candidate.kv.as_ref().unwrap().wk.clone();
            if sequential {
                let actual_groups=if uniform {&uniform_groups} else {&groups};
                assert_eq!(actual_groups.len(),12);
                for (pair_index,g) in actual_groups.iter().enumerate() {
                    candidate.apply_research_source_wq_wk_step(
                        g.g_kv.as_ref().unwrap(),&mut moments,8192,20,16,pair_index as u64).unwrap();
                }
            } else {
                candidate.apply_research_source_wq_wk_step(
                    all.g_kv.as_ref().unwrap(),&mut moments,8192,20,16,0).unwrap();
            }
            let after=candidate.kv.as_ref().unwrap();
            let count_change=|a:&[i16],b:&[i16]|->usize {
                a.iter().zip(b).filter(|(x,y)|x!=y).count()
            };
            let count_linear=|a:&uor_r4_native_vector::butterfly_rotor::ButterflyLinear,
                              b:&uor_r4_native_vector::butterfly_rotor::ButterflyLinear|->usize{
                count_change(&a.b_in.shears,&b.b_in.shears)+
                count_change(&a.diag_q12,&b.diag_q12)+
                count_change(&a.b_out.shears,&b.b_out.shears)
            };
            let updated_q=count_linear(&before_q,&after.wq);
            let updated_k=count_linear(&before_k,&after.wk);
            emit(json!({"stage":"AR028G_ACTUAL_NATIVE_ORIGINAL_ADAMW",
                "topology":topology,"arm":arm,
                "original_native_BPE_gradient_cases_reused":24,
                "actual_native_WQ_WK_optimizer_steps":if sequential{12}else{1},
                "native_original_WQ_changed_coordinates":updated_q,
                "native_original_WK_changed_coordinates":updated_k,
                "native_optimizer_lr_q8":8192,"wd_shift":20,"eps":16,
                "step_seeds":if sequential{(0u64..12).collect::<Vec<_>>()}else{vec![0u64]},
                "optimizer_native":"apply_research_source_wq_wk_step",
                "stale_frozen_gradients_not_fresh_BPTT":true,
                "source_writer_not_supervised":true}));
            measure(&candidate,&arm,"after",8);
        }
    }
    research_set_native_score_shift(0);
    emit(json!({"stage":if uniform_only {"AR028G_UNIFORM_NATIVE_COMPLETE"}
            else {"AR028G_FROZEN_NATIVE_COMPLETE"},
        "topology":topology,
        "real_original_BPTT_cases_reused_from_AR028f":48,
        "native_optimizer_steps_correct_wrong":if uniform_only {
            vec![12,12]
        }else{vec![1,12,1,12]},
        "score_shift_research_reset":true,
        "original_checkpoint_unchanged":true,
        "S21_TEST_unopened":true,"no_model_promotion":true}));
}
/// AR028n: original frozen next-BPE BPTT gradients passed through actual
/// native WQ/WK optimizer, with a separately labeled counterfactual TRUE-WRONG
/// BPE contrast and tiny integer finite parameter-direction controls. No
/// physical source writer label enters ANY parameter update or objective.
fn ar028n_original_param_transport(model:&ButterflyV4Model,
    training:&[Case],tok:&ByteBpeTokenizer,topology:&str,receipt:&str) {
    use uor_r4_native_vector::butterfly_kvread::research_set_native_score_shift;
    use uor_r4_native_vector::butterfly_rotor::{ButterflyLinear,ButterflyLinearGrad};
    assert!(matches!(topology,"ring1"|"ring7"));
    assert_eq!(training.len(),24);
    let bytes=fs::read(receipt).expect("real frozen original native BPTT WQ/WK receipt");
    let original_sha=sha(&bytes);
    let mut true_by_case=std::collections::BTreeMap::<(usize,bool,bool,usize,bool),(Vec<i64>,Vec<i64>)>::new();
    let mut supplied=std::collections::BTreeMap::<bool,(Vec<i64>,Vec<i64>)>::new();
    for line in String::from_utf8(bytes).unwrap().lines(){
        let v:Value=serde_json::from_str(line).unwrap();
        if v["stage"]=="AR028F_PER_CASE_REAL_NATIVE_PARAM_GRAD" {
            assert_eq!(v["topology"],topology);
            assert_eq!(v["native_real_BPE_only"],true);
            assert_eq!(v["physical_writer_label_NOT_used_in_gradient"],true);
            let wrong=v["arm"].as_str().unwrap().ends_with("wrong_BPE");
            let key=(v["article"].as_u64().unwrap() as usize,
                v["reverse"].as_bool().unwrap(),v["swap"].as_bool().unwrap(),
                v["side"].as_u64().unwrap() as usize,wrong);
            let numbers=|f:&str|->Vec<i64>{v[f].as_array().unwrap().iter()
                .map(|x|x.as_i64().unwrap()).collect()};
            let q=numbers("WQ_param_gradient_i64");
            let k=numbers("WK_param_gradient_i64");
            assert_eq!(q.len(),11264);assert_eq!(k.len(),11264);
            assert!(true_by_case.insert(key,(q,k)).is_none());
        }
        if v["stage"]=="AR028F_REAL_NATIVE_PARAM_UPDATE_VECTORS" {
            assert_eq!(v["topology"],topology);
            let wrong=v["arm"].as_str().unwrap().ends_with("wrong_BPE");
            let numbers=|f:&str|->Vec<i64>{v[f].as_array().unwrap().iter()
                .map(|x|x.as_i64().unwrap()).collect()};
            assert!(supplied.insert(wrong,(numbers("WQ_batch_grad_i64"),
                numbers("WK_batch_grad_i64"))).is_none());
        }
    }
    assert_eq!(true_by_case.len(),48);
    assert_eq!(supplied.len(),2);
    let mut expected=std::collections::BTreeMap::<bool,(Vec<i64>,Vec<i64>)>::new();
    for wrong in [false,true] {
        let mut sumq=vec![0i64;11264];let mut sumk=vec![0i64;11264];
        for c in training {
            let (q,k)=true_by_case.get(&(c.article,c.reverse,c.swap,c.side,wrong)).unwrap();
            for i in 0..11264 {
                sumq[i]=sumq[i].checked_add(q[i]).unwrap();
                sumk[i]=sumk[i].checked_add(k[i]).unwrap();
            }
        }
        assert_eq!(&sumq,&supplied[&wrong].0);
        assert_eq!(&sumk,&supplied[&wrong].1);
        expected.insert(wrong,(sumq,sumk));
    }
    let true_batch=&expected[&false];let wrong_batch=&expected[&true];
    let difference=|a:&[i64],b:&[i64]|->Vec<i64>{
        a.iter().zip(b).map(|(&x,&y)|x.checked_sub(y).unwrap()).collect()
    };
    let contr_q=difference(&true_batch.0,&wrong_batch.0);
    let contr_k=difference(&true_batch.1,&wrong_batch.1);
    let negate=|v:&[i64]|->Vec<i64>{v.iter().map(|x|x.checked_neg().unwrap()).collect()};
    let reverse_q=negate(&contr_q);let reverse_k=negate(&contr_k);
    let dot=|a:&[i64],b:&[i64]|->i128{
        a.iter().zip(b).map(|(&x,&y)|i128::from(x)*i128::from(y)).sum()
    };
    let lossgrad_norm=|g:&[i64]|->i128{dot(g,g)};
    emit(json!({"stage":"AR028N_FROZEN_FULL_PARAMETER_GRADIENT_PARITY",
        "topology":topology,"actual_native_original_AR028F_source_SHA256":original_sha,
        "native_original_BPTT_cases_reused":48,
        "full_WQ_gradient_dimension":contr_q.len(),
        "full_WK_gradient_dimension":contr_k.len(),
        "true_WQ_grad_norm_sq":lossgrad_norm(&true_batch.0).to_string(),
        "wrong_WQ_grad_norm_sq":lossgrad_norm(&wrong_batch.0).to_string(),
        "true_WK_grad_norm_sq":lossgrad_norm(&true_batch.1).to_string(),
        "wrong_WK_grad_norm_sq":lossgrad_norm(&wrong_batch.1).to_string(),
        "true_dot_wrong_WQ":dot(&true_batch.0,&wrong_batch.0).to_string(),
        "true_dot_wrong_WK":dot(&true_batch.1,&wrong_batch.1).to_string(),
        "contrast_WQ_gradient_i64":contr_q,
        "contrast_WK_gradient_i64":contr_k,
        "contrast_is_counterfactual_original_BPE_true_minus_wrong":true,
        "physical_actor_labels_never_enter_native_gradient":true}));
    research_set_native_score_shift(8);
    let measure=|m:&ButterflyV4Model,arm:&str,phase:&str,shift:u32| {
        let prepared=ButterflyV4Prepared::from_model(m).unwrap();
        let mut loss_total=0u64;
        let mut correct=0usize;
        let mut source_margin_sum=0i64;
        let mut target_source_positive=0usize;
        let mut support_singleton=0usize;
        let mut later_presented_correct=0usize;
        let mut actual_actor_top1=0usize;
        let mut wrong_actor_top1=0usize;
        let mut actor_top1_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        let mut source_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        let mut generated_pairs=std::collections::BTreeMap::<(usize,bool,bool),[bool;2]>::new();
        for c in training {
            let mut slow=m.new_session();
            let mut fast=prepared.new_session();
            let mut prediction=0u16;
            let mut actual_loss=0u64;
            let mut wrong_loss=0u64;
            let matched_wrong=training.iter().find(|x|x.article==c.article &&
                x.reverse==c.reverse && x.swap==c.swap && x.side!=c.side).unwrap().target;
            assert_ne!(matched_wrong,c.target);
            for (step,&t) in c.ids.iter().enumerate() {
                if step+1==c.ids.len() {
                    let mut cloned=slow.clone();
                    let probe=m.research_native_target_loss_probe(t,c.target,&mut cloned).unwrap();
                    assert_eq!(probe.loss,probe.coarse_loss+probe.fine_loss);
                    actual_loss=probe.loss;
                    let other=m.research_native_target_loss_probe(
                        t,matched_wrong,&mut slow.clone()).unwrap();
                    wrong_loss=other.loss;
                }
                let out=m.step(t,&mut slow).unwrap();
                prediction=prepared.step_greedy(t,&mut fast).unwrap();
                assert_eq!(prediction,out.greedy_token);
            }
            let mem=&fast.kv_mem;
            let last=fast.kv_last.as_ref().unwrap();
            let source_step=if c.side==0 {c.source0_step} else {c.source1_step};
            let writer=source_step-1;
            let source_present=last.picked.iter().zip(&last.p)
                .any(|(&e,&weight)|weight>0 && mem.entry_step[e]==source_step);
            let positive_support=last.p.iter().filter(|&&x|x>0).count();
            assert!(positive_support>=1 && positive_support<=8);
            let actual_first_writer=mem.entry_step[last.picked[0]]-1;
            let q:[i32;KV_KEY_DIM]=last.q_out[..KV_KEY_DIM].try_into().unwrap();
            let source_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==source_step).unwrap();
            let other_step=if c.side==0 {c.source1_step} else {c.source0_step};
            let other_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==other_step).unwrap();
            let protocol_entry=(mem.start..mem.keys.len())
                .find(|&e|mem.entry_step[e]==4).unwrap();
            let asked_raw_score=kv_score(&q,mem.key(0,source_entry));
            let other_raw_score=kv_score(&q,mem.key(0,other_entry));
            let protocol_raw_score=kv_score(&q,mem.key(0,protocol_entry));
            let score_at_shift8=|v:i32|->i32 {
                let out=(i64::from(v)+(1i64<<7))>>8;
                i32::try_from(out).unwrap()
            };
            let requested_competition_score=score_at_shift8(asked_raw_score);
            let alternative_competition_score=score_at_shift8(other_raw_score);
            let protocol_competition_score=score_at_shift8(protocol_raw_score);
            let top1_requested=actual_first_writer==writer;
            let top1_other=actual_first_writer==other_step-1;
            let key=(c.article,c.reverse,c.swap);
            let matched=prediction==c.target;
            source_margin_sum+=i64::from(requested_competition_score)
                -i64::from(alternative_competition_score);
            let later=source_step==c.source0_step.max(c.source1_step);
            source_pairs.entry(key).or_insert([false;2])[c.side]=source_present;
            generated_pairs.entry(key).or_insert([false;2])[c.side]=matched;
            loss_total=loss_total.checked_add(actual_loss).unwrap();
            correct+=usize::from(matched);
            target_source_positive+=usize::from(source_present);
            actual_actor_top1+=usize::from(top1_requested);
            wrong_actor_top1+=usize::from(top1_other);
            actor_top1_pairs.entry(key).or_insert([false;2])[c.side]=top1_requested;
            support_singleton+=usize::from(positive_support==1);
            later_presented_correct+=usize::from(later && matched);
            emit(json!({"stage":"AR028N_ORIGINAL_NATIVE_EVAL_CASE",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"article":c.article,"reverse":c.reverse,
              "swap":c.swap,"side":c.side,
              "prefix_sha256":sha(&c.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
              "original_correct_BPE":c.target,"original_wrong_BPE":matched_wrong,
              "original_actual_greedy":prediction,
              "actual_masked_original_BPE_loss":actual_loss,
              "actual_masked_wrong_BPE_loss":wrong_loss,
              "original_final_query64":q.to_vec(),
              "physical_requested_key64":mem.key(0,source_entry).to_vec(),
              "physical_other_actor_key64":mem.key(0,other_entry).to_vec(),
              "physical_protocol_key64":mem.key(0,protocol_entry).to_vec(),
              "source_writer_step":writer,"other_writer_step":
                 if c.side==0 {c.source1_step-1} else {c.source0_step-1},
              "native_first_selected_writer_step":actual_first_writer,
              "native_requested_actor_top1":top1_requested,
              "native_other_actor_top1":top1_other,
              "original_actor_minus_other_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(other_raw_score),
              "original_actor_minus_protocol_raw_Q18_score_margin":
                  i64::from(asked_raw_score)-i64::from(protocol_raw_score),
              "actual_actor_minus_other_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(alternative_competition_score),
              "actual_actor_minus_protocol_shift8_competition_margin":
                  i64::from(requested_competition_score)-i64::from(protocol_competition_score),
              "native_selected_writer_steps":last.picked.iter()
                  .map(|&e|mem.entry_step[e]-1).collect::<Vec<_>>(),
              "native_selected_weights_q15":last.p.clone(),
              "native_positive_support":positive_support,
              "asked_actor_source_positive":source_present,
              "later_presented_source":later,
              "source_grading_only":true,
              "actual_original_native_output":true}));
        }
        let reciprocal_source=source_pairs.values()
            .filter(|b|b[0] && b[1]).count();
        let reciprocal_greedy=generated_pairs.values()
            .filter(|b|b[0] && b[1]).count();
        assert_eq!(source_pairs.len(),12);
        assert_eq!(actor_top1_pairs.len(),12);
        let reciprocal_actor_top1=actor_top1_pairs.values()
            .filter(|p|p[0] && p[1]).count();
        let mut ordinary_sum=0u64;
        let mut ordinary_correct=0usize;
        for (ix,text) in ORDINARY16[..4].iter().enumerate() {
            let ids=seq(tok,text);
            assert!(ids.len()>2);
            let target=*ids.last().unwrap();
            let (greedy,loss,_,_,_)=eval(m,&prepared,&ids[..ids.len()-1],target);
            ordinary_sum=ordinary_sum.checked_add(loss).unwrap();
            ordinary_correct+=usize::from(greedy==target);
            emit(json!({"stage":"AR028N_ORIGINAL_NATIVE_ORDINARY4",
              "topology":topology,"arm":arm,"phase":phase,
              "score_shift":shift,"ordinary_index":ix,
              "original_BPE_target":target,"actual_native_greedy":greedy,
              "original_masked_BPE_loss":loss,
              "control_is_not_sealed_S21":true}));
        }
        emit(json!({"stage":"AR028N_ORIGINAL_NATIVE_EVAL_SUMMARY",
            "topology":topology,"arm":arm,"phase":phase,"score_shift":shift,
            "actor_cases":24,"actual_original_BPE_loss_sum":loss_total,
            "correct_greedy_BPE":correct,
            "later_presented_correct_greedy_BPE":later_presented_correct,
            "actual_actor_source_positive":target_source_positive,
            "actual_actor_top1":actual_actor_top1,
            "source_asked_vs_other_shift8_margin_sum":source_margin_sum,
            "actual_other_actor_top1":wrong_actor_top1,
            "reciprocal_actual_actor_top1":reciprocal_actor_top1,
            "positive_support_singleton":support_singleton,
            "reciprocal_physical_actor_source_positive":reciprocal_source,
            "reciprocal_full_greedy_BPE_pairs":reciprocal_greedy,
            "ordinary4_masked_BPE_loss_sum":ordinary_sum,
            "ordinary4_correct_BPE":ordinary_correct,
            "original_NTP_and_source_labels_posthoc_only":true}));
    };

    let to_grad=|wq:&[i64],wk:&[i64]|->ButterflyV4Grad {
        assert_eq!(wq.len(),11264);
        assert_eq!(wk.len(),11264);
        let mut g=ButterflyV4Grad::zeros_for(model);
        let reader=g.g_kv.as_mut().unwrap();
        let assign=|dst:&mut ButterflyLinearGrad,src:&[i64]| {
            assert_eq!(dst.b_in.len()+dst.diag_q12.len()+dst.b_out.len(),src.len());
            let n=dst.b_in.len();let d=dst.diag_q12.len();
            dst.b_in.copy_from_slice(&src[..n]);
            dst.diag_q12.copy_from_slice(&src[n..n+d]);
            dst.b_out.copy_from_slice(&src[n+d..]);
        };
        assign(&mut reader.wq,wq);
        assign(&mut reader.wk,wk);
        g
    };
    let native_deltas=|a:&ButterflyLinear,b:&ButterflyLinear|->Vec<i64> {
        a.b_in.shears.iter().zip(&b.b_in.shears)
        .map(|(&x,&y)|i64::from(y)-i64::from(x))
        .chain(a.diag_q12.iter().zip(&b.diag_q12)
            .map(|(&x,&y)|i64::from(y)-i64::from(x)))
        .chain(a.b_out.shears.iter().zip(&b.b_out.shears)
            .map(|(&x,&y)|i64::from(y)-i64::from(x)))
        .collect()
    };
    let direct_step=|lin:&mut ButterflyLinear,g:&[i64],sign:i64| {
        assert_eq!(g.len(),11264);
        let maxabs=g.iter().map(|x|x.unsigned_abs()).max().unwrap().max(1) as i128;
        let mut i=0usize;
        for field in [&mut lin.b_in.shears[..],&mut lin.diag_q12[..],&mut lin.b_out.shears[..]] {
            for original in field {
                let native_delta=i128::from(sign)*i128::from(g[i])*16i128/maxabs;
                let candidate=i128::from(*original)+native_delta;
                *original=candidate.clamp(i128::from(i16::MIN),i128::from(i16::MAX)) as i16;
                i+=1;
            }
        }
        assert_eq!(i,11264);
    };
    measure(model,"frozen_shift8","before",8);
    for (arm,kind,q,k) in [
        ("adam_true_original_BPE","adam",&true_batch.0,&true_batch.1),
        ("adam_wrong_original_BPE","adam",&wrong_batch.0,&wrong_batch.1),
        ("adam_counterfactual_true_minus_wrong","adam",&contr_q,&contr_k),
        ("adam_counterfactual_wrong_minus_true","adam",&reverse_q,&reverse_k),
        ("direct_descent_contrast_max16LSB","direct",&contr_q,&contr_k),
        ("direct_ascent_contrast_max16LSB","reverse",&contr_q,&contr_k)
    ] {
        let mut candidate=model.clone();
        let orig=candidate.kv.as_ref().unwrap();
        let beforeq=orig.wq.clone();let beforek=orig.wk.clone();
        if kind=="adam" {
            let g=to_grad(q,k);
            let mut state=KvAdamStateV4::zeros(candidate.cfg.dim);
            candidate.apply_research_source_wq_wk_step(
                g.g_kv.as_ref().unwrap(),&mut state,8192,20,16,0).unwrap();
        } else {
            let sign=if kind=="direct"{-1}else{1};
            let reader=candidate.kv.as_mut().unwrap();
            direct_step(&mut reader.wq,q,sign);
            direct_step(&mut reader.wk,k,sign);
        }
        let updated=candidate.kv.as_ref().unwrap();
        let dq=native_deltas(&beforeq,&updated.wq);
        let dk=native_deltas(&beforek,&updated.wk);
        assert_eq!(dq.len(),11264);assert_eq!(dk.len(),11264);
        emit(json!({"stage":"AR028N_ACTUAL_NATIVE_PARAMETER_STEP",
            "topology":topology,"arm":arm,
            "operator":kind,
            "genuine_original_native_WQWK_AdamW":kind=="adam",
            "research_direct_finite_parameter_sensitivity":kind!="adam",
            "original_BPE_true_only_training":arm=="adam_true_original_BPE",
            "counterfactual_BPE_difference_objective":arm.contains("counterfactual") || kind!="adam",
            "native_optimizer_steps":if kind=="adam"{1}else{0},
            "native_optimizer_lr_q8":if kind=="adam"{8192}else{0},
            "native_optimizer_wd_shift":if kind=="adam"{20}else{0},
            "native_optimizer_eps":if kind=="adam"{16}else{0},
            "direct_max_parameter_LSB":if kind=="adam"{0}else{16},
            "native_WQ_parameter_delta_i64":dq,
            "native_WK_parameter_delta_i64":dk,
            "actual_WQ_changed_coordinates":dq.iter().filter(|&&x|x!=0).count(),
            "actual_WK_changed_coordinates":dk.iter().filter(|&&x|x!=0).count(),
            "original_WQ_gradient_dot_update":dot(q,&dq).to_string(),
            "original_WK_gradient_dot_update":dot(k,&dk).to_string(),
            "source_identity_not_in_any_update":true
        }));
        measure(&candidate,arm,"after",8);
    }
    research_set_native_score_shift(0);
    emit(json!({"stage":"AR028N_ORIGINAL_NATIVE_COMPLETE",
        "topology":topology,"original_frozen_BPTT_cases_reused":48,
        "genuine_native_AdamW_single_steps":4,
        "direct_signed_16LSB_parameter_interventions":2,
        "original_research_score_shift_reset":true,
        "S21_TEST_unopened":true,
        "no_model_checkpoint_promotion":true}));
}
/// AR028n independent direct-direction audit input. Exact original frozen
/// untrained WQ/WK parameter slices exported by the same native Rust model,
/// not a Python guess at the binary checkpoint serializer.
fn ar028n_export_frozen_original_params(model:&ButterflyV4Model,topology:&str) {
    use uor_r4_native_vector::butterfly_rotor::ButterflyLinear;
    let flatten=|l:&ButterflyLinear|->Vec<i16>{
        [&l.b_in.shears[..],&l.diag_q12[..],&l.b_out.shears[..]].concat()
    };
    let kv=model.kv.as_ref().unwrap();
    let q=flatten(&kv.wq);
    let k=flatten(&kv.wk);
    assert_eq!(q.len(),11264);
    assert_eq!(k.len(),11264);
    emit(json!({"stage":"AR028N_FROZEN_NATIVE_PARAMETER_ARRAYS",
        "topology":topology,"original_checkpoint_SHA256":MODEL,
        "original_tokenizer_SHA256":TOKENIZER,
        "original_WQ_i16":q,"original_WK_i16":k,
        "actual_original_parameter_shape_11264_each":true,
        "source_labels_never_enter_export":true,
        "no_learning_no_model_promotion":true}));
}
fn train_angles(m: &mut ButterflyV4Model, training: &[Case], arm: &str, wrong: bool) {
    assert_eq!(training.len(), 24);
    if std::env::var_os("AR027F_TRACE_ONLY").is_some() {
        for c in training.iter() {
            let mut grad = ButterflyV4Grad::zeros_for(m);
            let mut ids = c.ids.clone();
            ids.push(c.target);
            let mut mask = vec![0u8; ids.len()];
            *mask.last_mut().unwrap() = 1;
            let (loss, count, rows) = m.research_original_gradient_support_trace(&ids,&mask,&mut grad).unwrap();
            assert_eq!(count,1);
            let mut support = Vec::new();
            for x in rows {
                support.push(json!({
                    "step":x.step, "final_supervised":x.final_supervised,
                    "picked":x.picked,"sparse_support":x.sparse_support,
                    "copy_grad_present":x.copy_grad_present,
                    "copy_dp_nonzero":x.copy_dp_nonzero,"copy_dg_nonzero":x.copy_dg_nonzero,
                    "gate_q15":x.gate_q15,"cursor_nonempty":x.cursor_nonempty,
                    "dx_nonzero":x.dx_nonzero,"dr_nonzero":x.dr_nonzero,
                    "read_dp_nonzero":x.read_dp_nonzero,"combined_dp_nonzero":x.combined_dp_nonzero,
                    "dz_nonzero":x.dz_nonzero,
                    "o_copy_read_timing":x.o_copy_read_timing.iter().map(|r|json!({
                        "read_step":r.read_step,"head":r.head,
                        "selected_count":r.selected_count,
                        "positive_support":r.positive_support,
                        "writer_steps":r.writer_steps,
                        "selected_weights_q15":r.selected_weights_q15,
                        "copy_gate_q15":r.copy_gate_q15,
                        "copy_cursor_nonempty":r.copy_cursor_nonempty,
                        "copy_grad_present":r.copy_grad_present,
                        "copy_dg_nonzero":r.copy_dg_nonzero,
                        "dr_nonzero":r.dr_nonzero,
                        "read_dp":r.read_dp,"copy_dp":r.copy_dp,
                        "combined_dp":r.combined_dp,"centered_dz":r.centered_dz
                    })).collect::<Vec<_>>(),
                    "n_nonzero_writer_score_credit":x.n_nonzero_writer_score_credit.iter()
                        .map(|r|json!({
                            "read_step":r.read_step,"head":r.head,
                            "source_entry":r.source_entry,
                            "source_value_step":r.source_value_step,
                            "writer_key_step":r.writer_key_step,
                            "positive_weight_q15":r.positive_weight_q15,
                            "centered_dz":r.centered_dz,
                            "key64":r.key64.to_vec(),
                            "query64":r.query64.to_vec(),
                            "raw_dz_times_key_nonzero":r.raw_dz_times_key_nonzero,
                            "raw_dz_times_query_nonzero":r.raw_dz_times_query_nonzero,
                            "shifted_query_adjoint_nonzero":r.shifted_query_adjoint_nonzero,
                            "shifted_writer_adjoint_nonzero":r.shifted_writer_adjoint_nonzero,
                            "raw_query_adjoint_L1":r.raw_query_adjoint_L1.to_string(),
                            "raw_writer_adjoint_L1":r.raw_writer_adjoint_L1.to_string(),
                            "shifted_query_adjoint_L1":r.shifted_query_adjoint_L1,
                            "shifted_writer_adjoint_L1":r.shifted_writer_adjoint_L1
                        })).collect::<Vec<_>>(),
                    "score_groups_processed":x.score_groups_processed,
                    "score_groups_singleton":x.score_groups_singleton,
                    "score_groups_nonzero_dp":x.score_groups_nonzero_dp,
                    "score_groups_uniform_dp":x.score_groups_uniform_dp,
                    "score_groups_nonzero_dp_zero_dz":x.score_groups_nonzero_dp_zero_dz,
                    "score_groups_nonuniform_dp_zero_dz":x.score_groups_nonuniform_dp_zero_dz,
                    "score_groups_positive_sparse":x.score_groups_positive_sparse,
                    "i_active_score_gaps":x.i_active_score_gaps.iter().map(|g|json!({
                        "head":g.head,"step":g.step,"total_visible":g.total_visible,
                        "topk_len":g.topk_len,"positive_support":g.positive_support,
                        "score_first":g.score_first,"score_second":g.score_second,
                        "gap_first_second":g.gap_first_second,
                        "second_eligible_by_exact_threshold":g.second_eligible_by_exact_threshold,
                        "weight_first":g.weight_first,"weight_second":g.weight_second,
                        "first_entry_value_step":g.first_entry_value_step,
                        "second_entry_value_step":g.second_entry_value_step,
                        "first_entry_key_writer_step":g.first_entry_key_writer_step,
                        "second_entry_key_writer_step":g.second_entry_key_writer_step,
                        "nonzero_dr":g.nonzero_dr,"nonzero_dp":g.nonzero_dp,
                        "nonzero_dz":g.nonzero_dz,
                        "copy_cursor":g.copy_cursor,"copy_grad_present":g.copy_grad_present
                    })).collect::<Vec<_>>(),
                    "h_active_groups":x.h_active_groups,
                    "h_active_support_singleton":x.h_active_support_singleton,
                    "h_active_pairs":x.h_active_pairs,
                    "h_active_distinct_pairs":x.h_active_distinct_pairs,
                    "h_active_overlap_pairs":x.h_active_overlap_pairs,
                    "h_active_nonzero_dot_pairs":x.h_active_nonzero_dot_pairs,
                    "h_active_cancelled_pairs":x.h_active_cancelled_pairs,
                    "h_active_copy_difference_pairs":x.h_active_copy_difference_pairs,

                    "score_groups_nonzero_read_dp":x.score_groups_nonzero_read_dp,
                    "score_groups_nonzero_copy_dp":x.score_groups_nonzero_copy_dp,
                    "score_groups_nonuniform_value_vectors":x.score_groups_nonuniform_value_vectors,
                    "score_groups_nonuniform_value_dot_before_shift":x.score_groups_nonuniform_value_dot_before_shift,
                    "score_groups_nonuniform_read_dp_after_shift":x.score_groups_nonuniform_read_dp_after_shift,
                    "score_groups_nonuniform_copy_dp":x.score_groups_nonuniform_copy_dp,
                    "score_groups_nonuniform_combined_dp":x.score_groups_nonuniform_combined_dp,
                    "score_groups_all_read_dp_rounded_zero":x.score_groups_all_read_dp_rounded_zero,
                    "score_groups_copy_cursor_suppressed":x.score_groups_copy_cursor_suppressed,
                    "q_product_pre_nonzero":x.q_product_pre_nonzero,
                    "q_product_post_nonzero":x.q_product_post_nonzero,
                    "k_product_pre_nonzero":x.k_product_pre_nonzero,
                    "k_product_post_nonzero":x.k_product_post_nonzero,
                    "dq_full_nonzero":x.dq_full_nonzero,"dc_full_nonzero":x.dc_full_nonzero,
                    "wq_param_nonzero_after":x.wq_param_nonzero_after,
                    "wk_param_nonzero_after":x.wk_param_nonzero_after
                }));
            }
            emit(json!({"stage":"AR027F_ORIGINAL_NATIVE_CREDIT_TRACE","arm":arm,
                "article":c.article,"side":c.side,"reverse":c.reverse,"swap":c.swap,
                "actual_original_BPE_loss":loss,
                "source_actor0_value_step":c.source0_step,
                "source_actor1_value_step":c.source1_step,
                "source_actor0_writer_step":c.source0_step-1,
                "source_actor1_writer_step":c.source1_step-1,
                "source_addresses_posthoc_grading_only":true,
                "trace_rows":support,
                "wq_group_nonzero":grad.g_kv.as_ref().unwrap().wq.b_in.iter()
                    .chain(&grad.g_kv.as_ref().unwrap().wq.diag_q12)
                    .chain(&grad.g_kv.as_ref().unwrap().wq.b_out)
                    .filter(|&&x|x!=0).count(),
                "wk_group_nonzero":grad.g_kv.as_ref().unwrap().wk.b_in.iter()
                    .chain(&grad.g_kv.as_ref().unwrap().wk.diag_q12)
                    .chain(&grad.g_kv.as_ref().unwrap().wk.b_out)
                    .filter(|&&x|x!=0).count()}));
        }
        return;
    }
    let upstream = matches!(arm,
        "conditioned_upstream_original_BPE_train" | "conditioned_upstream_wrong_BPE_control");
    let mut moments = KvAdamStateV4::zeros(m.cfg.dim);
    for epoch in 0..2 {
        let mut theta_sum = [0i64; 32];
        let mut upstream_sum = ButterflyV4Grad::zeros_for(m);
        let mut conditioner_sum = [[0i64;2];32];
        let mut conditioner_nonzero_examples=0usize;
        let mut train_total = 0u64;
        let mut active = 0usize;
        let mut cases_with_gradient = 0usize;
        for pair in training.chunks_exact(2) {
            assert_eq!(pair[0].side, 0);
            assert_eq!(pair[1].side, 1);
            for (index, c) in pair.iter().enumerate() {
                let tgt = if wrong {
                    pair[1 - index].target
                } else {
                    c.target
                };
                let mut grad = ButterflyV4Grad::zeros_for(m);
                let loss = native_target_grad(m, &c.ids, tgt, &mut grad);
                train_total = train_total.checked_add(loss).unwrap();
                let g = grad.g_kv.as_ref().unwrap();
                if upstream {
                    let dst = upstream_sum.g_kv.as_mut().unwrap();
                    for (a,b) in [(&mut dst.wq,&g.wq),(&mut dst.wk,&g.wk)] {
                        for (d,v) in [(&mut a.b_in,&b.b_in),(&mut a.diag_q12,&b.diag_q12),(&mut a.b_out,&b.b_out)] {
                            for (x,y) in d.iter_mut().zip(v) { *x=x.checked_add(*y).unwrap(); }
                        }
                    }
                }
                let nz = g.relation_theta.iter().filter(|&&x| x != 0).count();
                active += nz;
                cases_with_gradient += usize::from(nz > 0);
                for (sum, &v) in theta_sum.iter_mut().zip(&g.relation_theta) {
                    *sum = sum.checked_add(v).unwrap();
                }
                let cnz=g.relation_conditioner.iter().flatten().filter(|&&v|v!=0).count();
                conditioner_nonzero_examples+=usize::from(cnz>0);
                for (dst,src) in conditioner_sum.iter_mut().zip(&g.relation_conditioner) {
                    for (a,&b) in dst.iter_mut().zip(src) {*a=a.checked_add(b).unwrap();}
                }
                emit(
                    json!({"stage":"train_original_BPE_gradient","arm":arm,"epoch":epoch,
             "article":c.article,"reverse":c.reverse,"swap":c.swap,
             "side":c.side,"target":tgt,"original_true_masked_BPE_loss":loss,
             "intentionally_wrong_target_control":wrong,
              "theta_grad_32":g.relation_theta.to_vec(),
             "theta_grad_nonzero_coordinates":nz,
             "conditioner_grad_32x2":g.relation_conditioner.to_vec(),
             "conditioner_grad_nonzero_coordinates":cnz,
             "original_native_BPTT":true}),
                );
            }
        }
        let mut combined = ButterflyV4Grad::zeros_for(m);
        combined.g_kv.as_mut().unwrap().relation_theta = theta_sum;
        combined.g_kv.as_mut().unwrap().relation_conditioner = conditioner_sum;
        let before = angles(m);
        let local_before=conditioners(m);
        let (moved,local_moved) = if m.kv.as_ref().unwrap()
            .relation_transport.as_ref().unwrap().local_conditioner.is_some() {
                m.apply_research_local_relation_step(&combined,256,128).unwrap()
            } else {
                (m.apply_research_relation_gradient_step(&combined,256).unwrap(),0)
            };
        if upstream {
            let g=upstream_sum.g_kv.as_ref().unwrap();
            let nz=|v:&[i64]| v.iter().filter(|&&x|x!=0).count();
            emit(json!({"stage":"upstream_gradient_support","arm":arm,"epoch":epoch,
                "wq_nonzero":nz(&g.wq.b_in)+nz(&g.wq.diag_q12)+nz(&g.wq.b_out),
                "wk_nonzero":nz(&g.wk.b_in)+nz(&g.wk.diag_q12)+nz(&g.wk.b_out)}));
            m.apply_research_source_wq_wk_step(g,&mut moments,8192,20,16,epoch as u64).unwrap();
        }
        let after = angles(m);
        let local_after=conditioners(m);
        emit(
            json!({"stage":"train_transport_step","arm":arm,"epoch":epoch,
        "train_correct_or_wrong_original_BPE_loss":train_total,
        "gradient_nonzero_count":active,"cases_with_nonzero_angle_gradient":cases_with_gradient,
        "sum_gradient_32":theta_sum.to_vec(),"angles_before":before,
         "angles_after":after,"changed_angles":moved,
        "conditioner_sum_gradient_32x2":conditioner_sum.to_vec(),
        "conditioner_before":local_before,"conditioner_after":local_after,
        "conditioner_changed_weights":local_moved,
        "conditioner_gradient_nonzero_examples":conditioner_nonzero_examples,
        "rule":"signed original BPE BPTT angular surrogate SGD base256 conditioner128",
        "no_gold_physical_source_address":true}),
        );
    }
}
fn original_target_loss(m: &ButterflyV4Model, c: &Case) -> u64 {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    native_target_grad(m, &c.ids, c.target, &mut grad)
}
fn check_default_identity(source: &ButterflyV4Model, identity: &ButterflyV4Model, c: &Case) {
    let (mut sa, mut sb) = (source.new_session(), identity.new_session());
    let (pa, pb) = (
        ButterflyV4Prepared::from_model(source).unwrap(),
        ButterflyV4Prepared::from_model(identity).unwrap(),
    );
    let (mut fa, mut fb) = (pa.new_session(), pb.new_session());
    for &token in &c.ids {
        let a = source.step(token, &mut sa).unwrap();
        let b = identity.step(token, &mut sb).unwrap();
        assert_eq!(a, b, "AR027 identity cannot change original native logits");
        assert_eq!(
            pa.step_greedy(token, &mut fa).unwrap(),
            pb.step_greedy(token, &mut fb).unwrap()
        );
        assert_eq!(sa.carry, sb.carry);
        assert_eq!(sa.kv_mem, sb.kv_mem);
        assert_eq!(fa.kv_mem, fb.kv_mem);
    }
}
fn finite_difference_theta_probe(m: &ButterflyV4Model, c: &Case) {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    let before = native_target_grad(m, &c.ids, c.target, &mut grad);
    let saved = grad.g_kv.as_ref().unwrap().relation_theta;
    let mut observed = Vec::new();
    for i in 0..4 {
        let mut up = m.clone();
        let mut down = m.clone();
        let initial = i32::from(angles(m)[i]);
        up.kv
            .as_mut()
            .unwrap()
            .relation_transport
            .as_mut()
            .unwrap()
            .half_angles_q15[i] = (initial + 64).clamp(-8192, 8192) as i16;
        down.kv
            .as_mut()
            .unwrap()
            .relation_transport
            .as_mut()
            .unwrap()
            .half_angles_q15[i] = (initial - 64).clamp(-8192, 8192) as i16;
        let plus = original_target_loss(&up, c);
        let minus = original_target_loss(&down, c);
        let empirical = (i128::from(plus) - i128::from(minus)).signum();
        observed.push(json!({"angle_index":i,"native_BPE_loss_plus_64":plus,
      "native_BPE_loss_minus_64":minus,
      "empirical_finite_difference_sign":empirical,
      "actual_BPTT_surrogate_theta_grad":saved[i],
      "surrogate_sign_agreement":i128::from(saved[i]).signum()==empirical}));
    }
    emit(
        json!({"stage":"angular_finite_difference_probe","article":c.article,
    "reverse":c.reverse,"swap":c.swap,"side":c.side,
    "actual_original_BPE_loss":before,"angle_checks":observed,
    "straight_through_derivative_not_exact_discrete_jacobian":true}),
    );
}
/// AR027w: entirely frozen saved-original-score ablation using the ORIGINAL
/// Rust 64-way head loss kernel. It does not perform a second model forward,
/// change original copy gate, run BPTT, or instantiate a no-copy runtime model.
fn ar027w_saved_native_head_loss(model:&ButterflyV4Model,input:&str,topology:&str) {
    use std::io::{BufRead,BufReader};
    use uor_r4_native_vector::butterfly_rotor::loss_and_grad_64;
    let bytes=fs::read(input).expect("original AR027v receipt");
    let receipt_sha=sha(&bytes);
    let reader=BufReader::new(std::io::Cursor::new(bytes));
    let vec64=|v:&Value,key:&str|->[i32;64] {
        let array=v[key].as_array().expect("original recorded score row");
        assert_eq!(array.len(),64);
        array.iter().map(|x|i32::try_from(x.as_i64().unwrap()).unwrap())
            .collect::<Vec<_>>().try_into().unwrap()
    };
    let mut cases=0usize;
    let mut records=0usize;
    for text in reader.lines() {
        let line=text.unwrap();
        let v:Value=serde_json::from_str(&line).unwrap();
        if v["stage"] != "AR027V_ORIGINAL_PROJECTED" {
            continue;
        }
        records+=1;
        assert_eq!(v["topology"],topology);
        assert!([0,2,3].contains(&v["article"].as_u64().unwrap()));
        assert_eq!(v["source_labels_posthoc_only"],true);
        assert_eq!(v["original_forward_and_BPTT_unchanged"],true);
        let tc=v["true_coarse_cell"].as_u64().unwrap() as usize;
        let wc=v["wrong_coarse_cell"].as_u64().unwrap() as usize;
        let tf=v["true_fine_slot"].as_u64().unwrap() as usize;
        let wf=v["wrong_fine_slot"].as_u64().unwrap() as usize;
        assert_eq!(tc,v["true_slot"].as_u64().unwrap() as usize/64);
        assert_eq!(wc,v["wrong_slot"].as_u64().unwrap() as usize/64);
        assert_ne!(tc,wc);
        let mc=vec64(&v,"native_original_full_coarse_mixed");
        let rc=vec64(&v,"native_original_full_coarse_raw");
        let mt=vec64(&v,"native_original_true_cell_fine_mixed");
        let rt=vec64(&v,"native_original_true_cell_fine_raw");
        let mw=vec64(&v,"native_original_wrong_cell_fine_mixed");
        let rw=vec64(&v,"native_original_wrong_cell_fine_raw");
        let calc=|scores:&[i32;64],target:usize|{
            loss_and_grad_64(scores,target,model.cfg.loss_kind).0
        };
        let mixed_true_coarse=calc(&mc,tc);
        let mixed_wrong_coarse=calc(&mc,wc);
        let mixed_true_fine=calc(&mt,tf);
        let mixed_wrong_fine=calc(&mw,wf);
        // Hard gate: exact original native mixed-head receipt consistency.
        assert_eq!(mixed_true_coarse,v["native_true_coarse_loss"].as_u64().unwrap());
        assert_eq!(mixed_wrong_coarse,v["native_wrong_coarse_loss"].as_u64().unwrap());
        assert_eq!(mixed_true_fine,v["native_true_fine_loss"].as_u64().unwrap());
        assert_eq!(mixed_wrong_fine,v["native_wrong_fine_loss"].as_u64().unwrap());
        let mixed_true=mixed_true_coarse.checked_add(mixed_true_fine).unwrap();
        let mixed_wrong=mixed_wrong_coarse.checked_add(mixed_wrong_fine).unwrap();
        assert_eq!(mixed_true,v["native_original_true_NTP_loss"].as_u64().unwrap());
        assert_eq!(mixed_wrong,v["native_original_wrong_NTP_loss"].as_u64().unwrap());
        let raw_true_coarse=calc(&rc,tc);
        let raw_wrong_coarse=calc(&rc,wc);
        let raw_true_fine=calc(&rt,tf);
        let raw_wrong_fine=calc(&rw,wf);
        let raw_true=raw_true_coarse.checked_add(raw_true_fine).unwrap();
        let raw_wrong=raw_wrong_coarse.checked_add(raw_wrong_fine).unwrap();
        let advantage_mixed=i128::from(mixed_wrong)-i128::from(mixed_true);
        let advantage_raw=i128::from(raw_wrong)-i128::from(raw_true);
        let source_vote=|slot:u64|{
            v["native_copy_slots_by_head"].as_array().unwrap().iter()
                .flat_map(|h|h.as_array().unwrap())
                .any(|entry| {
                    let pair=entry.as_array().unwrap();
                    pair[0].as_u64().unwrap()==slot && pair[1].as_i64().unwrap()>0
                })
        };
        cases+=1;
        emit(json!({"stage":"AR027W_ORIGINAL_RUST_HEAD_LOSS_ABLATION",
            "topology":topology,
            "article":v["article"],"reverse":v["reverse"],
            "swap":v["swap"],"side":v["side"],
            "true_target":v["true_target"],"wrong_target":v["wrong_target"],
            "true_coarse_cell":tc,"wrong_coarse_cell":wc,
            "true_fine_slot":tf,"wrong_fine_slot":wf,
            "copy_coarse_gates":v["native_copy_coarse_gates_q15"],
            "copy_fine_gates":v["native_copy_fine_gates_q15"],
            "copy_votes_true_token":source_vote(v["true_slot"].as_u64().unwrap()),
            "copy_votes_wrong_token":source_vote(v["wrong_slot"].as_u64().unwrap()),
            "original_mixed_true_coarse":mixed_true_coarse,
            "original_mixed_true_fine":mixed_true_fine,
            "original_mixed_wrong_coarse":mixed_wrong_coarse,
            "original_mixed_wrong_fine":mixed_wrong_fine,
            "original_mixed_true_loss":mixed_true,"original_mixed_wrong_loss":mixed_wrong,
            "counterfactual_raw_true_coarse":raw_true_coarse,
            "counterfactual_raw_true_fine":raw_true_fine,
            "counterfactual_raw_wrong_coarse":raw_wrong_coarse,
            "counterfactual_raw_wrong_fine":raw_wrong_fine,
            "counterfactual_raw_true_loss":raw_true,
            "counterfactual_raw_wrong_loss":raw_wrong,
            "original_wrong_minus_true_advantage":advantage_mixed.to_string(),
            "no_output_copy_wrong_minus_true_advantage":advantage_raw.to_string(),
            "copy_effect_on_advantage":(advantage_mixed-advantage_raw).to_string(),
            "copy_effect_on_true_loss":(i128::from(mixed_true)-i128::from(raw_true)).to_string(),
            "copy_effect_on_wrong_loss":(i128::from(mixed_wrong)-i128::from(raw_wrong)).to_string(),
            "original_greedy_true_BPE":v["native_original_greedy_BPE"]==v["true_target"],
            "source_labels_grade_only":true,"original_native_mixed_loss_exact_parity":true,
            "counterfactual_score_only_not_no_copy_inference":true
        }));
    }
    assert_eq!(records,24);
    assert_eq!(cases,24);
    emit(json!({"stage":"AR027W_ABLATION_COMPLETE",
       "topology":topology,"original_input_sha256":receipt_sha,
       "loss_kind":format!("{:?}",model.cfg.loss_kind),
       "native_original_loss_kernel":"butterfly_rotor::loss_and_grad_64",
       "original_native_cases":cases,
       "S21_TEST_unopened":true,"no_model_promotion":true,
       "no_native_inference_or_BPTT_modification":true}));
}
/// AR027x original R4 64-way loss kernel on immutable projected output
/// score arrays in three score-only conditions. No change to model forward.
fn ar027x_saved_gate_vs_vote(
    model: &ButterflyV4Model,
    original: &str,
    earlier: &str,
    topology: &str,
) {
    use std::io::{BufRead, BufReader};
    use uor_r4_native_vector::butterfly_rotor::loss_and_grad_64;
    let bytes = fs::read(original).expect("original AR027v frozen receipts");
    let input_sha = sha(&bytes);
    let oldbytes = fs::read(earlier).expect("original AR027w native Rust receipt");
    let old_sha = sha(&oldbytes);
    let old: std::collections::BTreeMap<(usize, bool, bool, usize), Value> =
        BufReader::new(std::io::Cursor::new(oldbytes))
            .lines()
            .map(|line| serde_json::from_str::<Value>(&line.unwrap()).unwrap())
            .filter(|v| v["stage"] == "AR027W_ORIGINAL_RUST_HEAD_LOSS_ABLATION")
            .map(|v| {
                let key = (
                    v["article"].as_u64().unwrap() as usize,
                    v["reverse"].as_bool().unwrap(),
                    v["swap"].as_bool().unwrap(),
                    v["side"].as_u64().unwrap() as usize,
                );
                (key, v)
            })
            .collect();
    assert_eq!(old.len(), 24);
    let vec64 = |v: &Value, k: &str| -> [i32; 64] {
        let array = v[k].as_array().unwrap();
        assert_eq!(array.len(), 64);
        array
            .iter()
            .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
            .collect::<Vec<_>>()
            .try_into()
            .unwrap()
    };
    let loss =
        |arr: &[i32; 64], target: usize| loss_and_grad_64(arr, target, model.cfg.loss_kind).0;
    let mut cases = 0usize;
    for line in BufReader::new(std::io::Cursor::new(bytes)).lines() {
        let v: Value = serde_json::from_str(&line.unwrap()).unwrap();
        if v["stage"] != "AR027V_ORIGINAL_PROJECTED" {
            continue;
        }
        assert_eq!(v["topology"], topology);
        let key = (
            v["article"].as_u64().unwrap() as usize,
            v["reverse"].as_bool().unwrap(),
            v["swap"].as_bool().unwrap(),
            v["side"].as_u64().unwrap() as usize,
        );
        assert!([0, 2, 3].contains(&key.0));
        let oldcase = &old[&key];
        let tc = v["true_coarse_cell"].as_u64().unwrap() as usize;
        let wc = v["wrong_coarse_cell"].as_u64().unwrap() as usize;
        let tf = v["true_fine_slot"].as_u64().unwrap() as usize;
        let wf = v["wrong_fine_slot"].as_u64().unwrap() as usize;
        assert_ne!(tc, wc);
        let raw_c = vec64(&v, "native_original_full_coarse_raw");
        let raw_t = vec64(&v, "native_original_true_cell_fine_raw");
        let raw_w = vec64(&v, "native_original_wrong_cell_fine_raw");
        let orig_c = vec64(&v, "native_original_full_coarse_mixed");
        let orig_t = vec64(&v, "native_original_true_cell_fine_mixed");
        let orig_w = vec64(&v, "native_original_wrong_cell_fine_mixed");
        let gates = |field: &str| -> Vec<i64> {
            v[field]
                .as_array()
                .unwrap()
                .iter()
                .map(|q| q.as_i64().unwrap())
                .collect()
        };
        let cg = gates("native_copy_coarse_gates_q15");
        let fg = gates("native_copy_fine_gates_q15");
        assert!(!cg.is_empty() && cg.len() == fg.len());
        assert!(cg.iter().chain(&fg).all(|&g| (0..=32768).contains(&g)));
        let gate_only = |scores: &[i32; 64], gs: &[i64]| -> [i32; 64] {
            std::array::from_fn(|i| {
                let acc = (32768 - gs.iter().sum::<i64>()) * i64::from(scores[i]);
                ((acc + (1 << 14)) >> 15).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            })
        };
        let gc = gate_only(&raw_c, &cg);
        let gt = gate_only(&raw_t, &fg);
        let gw = gate_only(&raw_w, &fg);
        let component = |c: &[i32; 64], t: &[i32; 64], w: &[i32; 64]| {
            [loss(c, tc), loss(t, tf), loss(c, wc), loss(w, wf)]
        };
        let raw = component(&raw_c, &raw_t, &raw_w);
        let gate = component(&gc, &gt, &gw);
        let original = component(&orig_c, &orig_t, &orig_w);
        for (i, field) in [
            "native_true_coarse_loss",
            "native_true_fine_loss",
            "native_wrong_coarse_loss",
            "native_wrong_fine_loss",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(
                original[i],
                v[*field].as_u64().unwrap(),
                "original AR027v native actual loss parity"
            );
        }
        for (i, field) in [
            "counterfactual_raw_true_coarse",
            "counterfactual_raw_true_fine",
            "counterfactual_raw_wrong_coarse",
            "counterfactual_raw_wrong_fine",
        ]
        .iter()
        .enumerate()
        {
            assert_eq!(
                raw[i],
                oldcase[*field].as_u64().unwrap(),
                "original AR027w native no-output-copy exact parity"
            );
        }
        let advantage = |a: &[u64; 4]| {
            i128::from(a[2]) + i128::from(a[3]) - i128::from(a[0]) - i128::from(a[1])
        };
        assert_eq!(
            advantage(&raw).to_string(),
            oldcase["no_output_copy_wrong_minus_true_advantage"]
                .as_str()
                .unwrap()
        );
        assert_eq!(
            advantage(&original).to_string(),
            oldcase["original_wrong_minus_true_advantage"]
                .as_str()
                .unwrap()
        );
        let signed_gate = advantage(&gate) - advantage(&raw);
        let signed_votes = advantage(&original) - advantage(&gate);
        let signed_total = advantage(&original) - advantage(&raw);
        assert_eq!(signed_gate + signed_votes, signed_total);
        cases += 1;
        emit(json!({"stage":"AR027X_THREE_WAY_NATIVE_SCORE_ABLATION",
            "topology":topology,"article":key.0,
            "reverse":key.1,"swap":key.2,"side":key.3,
            "original_true_target":v["true_target"],
            "original_wrong_target":v["wrong_target"],
            "original_true_coarse_cell":tc,"original_wrong_coarse_cell":wc,
            "original_true_fine_slot":tf,"original_wrong_fine_slot":wf,
            "copy_coarse_gates":cg,"copy_fine_gates":fg,
            "copy_source_slots":v["native_copy_slots_by_head"],
            "raw_original_projected_coarse_scores":raw_c.to_vec(),
            "raw_original_projected_true_fine_scores":raw_t.to_vec(),
            "raw_original_projected_wrong_fine_scores":raw_w.to_vec(),
            "gate_only_attenuated_coarse_scores":gc.to_vec(),
            "gate_only_attenuated_true_fine_scores":gt.to_vec(),
            "gate_only_attenuated_wrong_fine_scores":gw.to_vec(),
            "original_mixed_coarse_scores":orig_c.to_vec(),
            "original_mixed_true_fine_scores":orig_t.to_vec(),
            "original_mixed_wrong_fine_scores":orig_w.to_vec(),
            "raw_component_losses":raw.to_vec(),
            "gate_only_component_losses":gate.to_vec(),
            "original_mixed_component_losses":original.to_vec(),
            "raw_wrong_minus_true_advantage":advantage(&raw).to_string(),
            "gate_only_wrong_minus_true_advantage":advantage(&gate).to_string(),
            "original_wrong_minus_true_advantage":advantage(&original).to_string(),
            "gate_attenuation_effect_on_advantage":signed_gate.to_string(),
            "actual_source_votes_effect_on_advantage":signed_votes.to_string(),
            "total_copy_effect_on_advantage":signed_total.to_string(),
            "original_greedy_true_BPE":v["native_original_greedy_BPE"]==v["true_target"],
            "original_v_w_source_loss_parity":true,
            "score_ablation_only_not_new_inference":true,
            "source_labels_posthoc_grading_only":true}));
    }
    assert_eq!(cases, 24);
    emit(json!({"stage":"AR027X_THREE_WAY_COMPLETE",
        "topology":topology,"original_AR027v_sha256":input_sha,
        "original_AR027w_sha256":old_sha,
        "actual_original_loss_kind":format!("{:?}",model.cfg.loss_kind),
        "native_original_64way_loss_kernel":"butterfly_rotor::loss_and_grad_64",
        "original_TRAIN_cases":cases,
        "S21_TEST_unopened":true,"no_model_promotion":true,
        "frozen_model_unchanged":true}));
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert!(args.len()==3 || args.len()==4, "usage: model tokenizer [none|ring1|ring7]");
    let coupling=if args.len()==4 {args[3].as_str()} else {"none"};
    assert!(matches!(coupling,"none"|"ring1"|"ring7"));
    let modelbytes = fs::read(&args[1]).unwrap();
    let tokbytes = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&modelbytes), MODEL);
    assert_eq!(sha(&tokbytes), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&modelbytes).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let train = cases(&tok, &[0, 2, 3]);
    let strict = cases(&tok, &[1, 4, 5]);
    assert_eq!(train.len(), 24);
    assert_eq!(strict.len(), 24);
    emit(
        json!({"stage":"seal","schema":"ar027d/native-upstream-probe/1","cross_plane_variant":coupling,
    "original_checkpoint_sha256":MODEL,"original_tokenizer_sha256":TOKENIZER,
    "train_articles":[0,2,3],"strict_articles":[1,4,5],
    "train_cases":24,"strict_cases_per_arm":24,"original_AR027_dependency":"a13fb86f6fd084397275d6baf6e1b5c5d2e4cb25","reciprocal_pairs_per_arm":12,
    "physical_source_addresses_used_only_for_posthoc_grading":true,
    "no_S21_TEST_access":true,"no_artifact_promotion":true,
    "reference_prepared_same_kv_forward":true,
    "strict_gate":{"physical_reciprocal_at_least":2,"generated_reciprocal_at_least":1,
      "second_presented_BPE_at_least":1,"ordinary4_nondegradation":true}}),
    );
    if let Ok(saved_path)=env::var("AR027W_SAVED_ORIGINAL_NATIVE_SCORES") {
        assert!(matches!(coupling,"ring1"|"ring7"));
        ar027w_saved_native_head_loss(&model,&saved_path,coupling);
        assert_eq!(sha(&model.to_bytes()),MODEL);
        return;
    }
    if let Ok(old_v) = env::var("AR027X_ORIGINAL_V") {
        let old_w = env::var("AR027X_ORIGINAL_W").unwrap();
        assert!(matches!(coupling, "ring1" | "ring7"));
        ar027x_saved_gate_vs_vote(&model, &old_v, &old_w, coupling);
        assert_eq!(sha(&model.to_bytes()), MODEL);
        return;
    }
    let mut identity = model.clone();
    identity
        .enable_research_relation_transport([0i16; 32])
        .unwrap();
    for c in strict.iter().step_by(4) {
        check_default_identity(&model, &identity, c);
    }
    emit(json!({"stage":"identity_parity","cases":6,
    "every_original_native_token_greedy_hidden_carry_physical_memory_equal":true}));
    let mut fixed = model.clone();
    let mut fixed_angles = [0i16; 32];
    for (i, x) in fixed_angles.iter_mut().enumerate() {
        *x = if i % 2 == 0 { 512 } else { -512 };
    }
    fixed
        .enable_research_relation_transport(fixed_angles)
        .unwrap();
    let mut local_control = identity.clone();
    let mut correct = identity.clone();
    let mut wrong = identity.clone();
    local_control.enable_research_local_relation_conditioner().unwrap();
    correct.enable_research_local_relation_conditioner().unwrap();
    wrong.enable_research_local_relation_conditioner().unwrap();
    let mut global=identity.clone();
    if coupling != "none" {
        let stride=if coupling=="ring1" {1} else {7};
        for m in [&mut identity,&mut fixed,&mut local_control,&mut correct,&mut wrong,&mut global] {
            m.enable_research_cross_plane_coupling(stride).unwrap();
        }
    }
    if std::env::var_os("AR027J_RANK_ONLY").is_some() {
        let candidate=&identity;
        ar027j_actor_rank(candidate,&tok,&train,coupling);
        emit(json!({"stage":"AR027J_RANK_COMPLETE",
            "topology":coupling,"frozen_original_checkpoint_unchanged":sha(&model.to_bytes())==MODEL,
            "source_labels_only_posthoc_grading":true,
            "no_model_promotion":true,"S21_TEST_unopened":true}));
        return;
    }
    if std::env::var_os("AR027T_FULL_LEXICAL_CREDIT").is_some() {
        ar027t_full_original_lexical_credit(&tok,&identity,coupling);
        return;
    }
    if std::env::var_os("AR028E_NATIVE_LR_SWEEP").is_some() {
        ar028e_lr_sweep(&identity,&train,&tok,coupling);
        emit(json!({"stage":"AR028E_FROZEN_RESEARCH_ONLY",
            "topology":coupling,"original_model_bytes_unchanged":sha(&model.to_bytes())==MODEL,
            "S21_TEST_unopened":true,"no_checkpoint_promotion":true}));
        return;
    }
    if std::env::var_os("AR027S_PILOT_ORIGINAL_BPE").is_some() {
        ar027s_pilot_original_BPE(&tok,&identity);
        return;
    }
    if std::env::var_os("AR027S_VALIDATE_PERMUTATIONS").is_some() {
        ar027s_validate_permutation_roster(&tok,&identity,sha(&model.to_bytes())==MODEL);
        return;
    }
    if std::env::var_os("AR027U_EMBEDDING_DUALITY_ONLY").is_some() {
        ar027u_original_output_duality(&tok,&identity,coupling);
        return;
    }
    if std::env::var_os("AR028J_NATIVE_COMBINED_READ").is_some() {
        ar028j_original_combined_read(&tok,&identity,coupling);
        return;
    }
    if std::env::var_os("AR028I_NATIVE_ACTOR_VALUE_SWAP").is_some() {
        ar028i_original_physical_value_swap(&tok,&identity,coupling);
        return;
    }
    if std::env::var_os("AR028H_NATIVE_VALUE_ABLATION").is_some() {
        ar028h_native_value_and_copy_ablation(&tok,&identity,coupling);
        assert_eq!(sha(&model.to_bytes()),MODEL);
        return;
    }
    if std::env::var_os("AR027V_NATIVE_HEAD_ONLY").is_some() {
        ar027v_projected_head(&tok,&identity,coupling);
        return;
    }
    if std::env::var_os("AR028A_QUERY_CREDIT_ONLY").is_some() {
        ar028a_query_score_adjoint(&identity,&train,coupling);
        return;
    }
    if std::env::var_os("AR028N_EXPORT_FROZEN_WQWK").is_some() {
        ar028n_export_frozen_original_params(&identity,coupling);
        return;
    }
    if let Ok(saved)=std::env::var("AR028N_FROZEN_NATIVE_PARAMETER_TRANSPORT") {
        ar028n_original_param_transport(&identity,&train,&tok,coupling,&saved);
        return;
    }
    if let Ok(saved)=std::env::var("AR028G_FROZEN_GRADIENT_NATIVE_PAIRING") {
        ar028g_frozen_gradient_native_pairing(&identity,&train,&tok,coupling,&saved);
        assert_eq!(sha(&model.to_bytes()),MODEL);
        return;
    }
    if std::env::var_os("AR027L_VECTOR_ONLY").is_some() {
        ar027l_vector_readout(&identity, &train, coupling);
        emit(json!({"stage":"AR027L_VECTOR_COMPLETE",
            "topology":coupling,"train_cases":24,
            "frozen_original_checkpoint_unchanged":sha(&model.to_bytes())==MODEL,
            "source_positions_posthoc_grading_only":true,
            "no_model_promotion":true,"S21_TEST_unopened":true}));
        return;
    }
    if std::env::var_os("AR027P_PAIRED_CREDIT_ONLY").is_some() {
        ar027p_paired_original_credit(&identity, &train, coupling);
        emit(json!({"stage":"AR027P_PAIRED_CREDIT_COMPLETE",
            "topology":coupling,"correct_and_wrong_each":24,
            "frozen_original_model_unchanged":sha(&model.to_bytes())==MODEL,
            "source_addresses_grading_only":true,
            "no_model_promotion":true,"S21_TEST_unopened":true}));
        return;
    }
    if std::env::var_os("AR027Q_PRECENTER_ONLY").is_some() {
        ar027q_paired_precenter(&identity, &train, coupling);
        emit(
            json!({"stage":"AR027Q_PRECENTER_COMPLETE","topology":coupling,
            "frozen_checkpoint_unchanged":sha(&model.to_bytes())==MODEL,
            "source_positions_grading_only":true,"S21_TEST_unopened":true,
            "no_model_promotion":true}),
        );
        return;
    }
    if std::env::var_os("AR028B_TRAIN_COMPETITION_ONLY").is_some() {
        ar028b_train_and_eval(&identity, &train, &tok, coupling);
        return;
    }
    if std::env::var_os("AR028D_SHIFT8_NATIVE_QUERY_ONLY").is_some() {
        use uor_r4_native_vector::butterfly_kvread::research_set_native_score_shift;
        research_set_native_score_shift(8);
        ar028d_shift8_query_score_adjoint(&identity, &train, coupling);
        research_set_native_score_shift(0);
        emit(json!({"stage":"AR028D_SHIFT8_RESEARCH_SHIFT_RESET",
            "topology":coupling,"score_shift_reset":true,
            "frozen_original_model":sha(&model.to_bytes())==MODEL,
            "no_checkpoint_promotion":true,"S21_TEST_unopened":true}));
        return;
    }
    if std::env::var_os("AR028F_NATIVE_PARAM_COUPLING").is_some() {
        ar028f_param_coupling(&identity, &train, &tok, coupling);
        emit(json!({"stage":"AR028F_RESEARCH_ONLY_FROZEN",
            "topology":coupling,"original_checkpoint_unchanged":sha(&model.to_bytes())==MODEL,
            "S21_TEST_unopened":true,"no_model_promotion":true}));
        return;
    }
    if std::env::var_os("AR028K_NATIVE_SOURCE_COMPETITION").is_some() {
        ar028k_native_key_geometry(&tok, &identity, coupling);
        return;
    }
    // This diagnostic proves the derivative is an original NTP-based surrogate,
    // not an unverified source-identity-labelled gradient.
    let baseline_probe = train
        .iter()
        .find(|c| {
            let mut g = ButterflyV4Grad::zeros_for(&identity);
            native_target_grad(&identity, &c.ids, c.target, &mut g);
            g.g_kv
                .as_ref()
                .unwrap()
                .relation_theta
                .iter()
                .any(|&x| x != 0)
        })
        .unwrap_or(&train[0]);
    finite_difference_theta_probe(&identity, baseline_probe);
    train_angles(&mut global,&train,"global_original_BPE_control",false);
    train_angles(&mut local_control, &train, "conditioned_transport_only_original_BPE", false);
    train_angles(&mut correct, &train, "conditioned_upstream_original_BPE_train", false);
    train_angles(&mut wrong, &train, "conditioned_upstream_wrong_BPE_control", true);
    let mut ar027m_correct=identity.clone();
    let mut ar027m_wrong=identity.clone();
    ar027m_correct.enable_research_local_relation_conditioner().unwrap();
    ar027m_wrong.enable_research_local_relation_conditioner().unwrap();
    // Both arms inherit EXACTLY the already-configured causal geometry from
    // identity.clone(); do not re-enable the same cross-plane sidecar.
    assert_eq!(
        ar027m_correct.kv.as_ref().unwrap().relation_transport.as_ref().unwrap().cross_plane_stride,
        identity.kv.as_ref().unwrap().relation_transport.as_ref().unwrap().cross_plane_stride
    );
    if std::env::var_os("AR027M_MATCHED_TRAIN").is_some() {
        train_ar027m_conditioner_only(&mut ar027m_correct,&train,
            "ar027m_correct_original_BPE_conditioner_only",false);
        train_ar027m_conditioner_only(&mut ar027m_wrong,&train,
            "ar027m_wrong_original_BPE_conditioner_only",true);
    }
    if std::env::var_os("AR027F_TRACE_ONLY").is_some() {
        emit(json!({"stage":"AR027F_TRACE_COMPLETE",
            "trace_source":"native KvOriginalCreditStep original masked BPE",
            "no_model_promotion":true,
            "frozen_model_unchanged":sha(&model.to_bytes())==MODEL,
            "no_S21_TEST_access":true}));
        return;
    }
    let arms = [
        ("baseline", &model),
        ("identity", &identity),
        ("fixed_angles", &fixed),
        ("global_original_BPE_control",&global),
        ("conditioned_transport_only_original_BPE",&local_control),
        ("conditioned_upstream_original_BPE_train",&correct),
        ("conditioned_upstream_wrong_BPE_control",&wrong),
        ("ar027m_correct_original_BPE_conditioner_only",&ar027m_correct),
        ("ar027m_wrong_original_BPE_conditioner_only",&ar027m_wrong),
    ];
    emit(
        json!({"stage":"trained_before_strict","arms":arms.iter().map(|(a,m)|json!({
     "arm":a,"angles":angles(m),"conditioner":m.kv.as_ref()
         .and_then(|k|k.relation_transport.as_ref())
         .and_then(|t|t.local_conditioner.as_ref()).map(|v|v.to_vec())})).collect::<Vec<_>>(),
     "no_strict_labels_used_in_optimizer":true,
     "original_model_checkpoint_unchanged":sha(&model.to_bytes())==MODEL}),
    );
    let mut stats = Vec::new();
    for (arm, m) in arms {
        let p = ButterflyV4Prepared::from_model(m).unwrap();
        let mut physical = 0usize;
        let mut generated = 0usize;
        let mut second = 0usize;
        let mut correct_bpe = 0usize;
        let mut strict_loss = 0u64;
        let mut positive_separation = 0usize;
        let mut separation_sum = 0i128;
        for cases in strict.chunks_exact(2) {
            let a = original_case_eval(m, &p, &cases[0], arm);
            let b = original_case_eval(m, &p, &cases[1], arm);
            assert_eq!(
                a.source0, b.source0,
                "original writer actor0 K must not change with query"
            );
            assert_eq!(
                a.source1, b.source1,
                "original writer actor1 K must not change with query"
            );
            let reciprocal = a.margin > 0 && b.margin < 0;
            let fully_generated = a.correct && b.correct;
            let second_presented = if cases[0].reverse {
                a.correct
            } else {
                b.correct
            };
            physical += usize::from(reciprocal);
            generated += usize::from(fully_generated);
            second += usize::from(second_presented);
            correct_bpe += usize::from(a.correct) + usize::from(b.correct);
            strict_loss += a.native_loss + b.native_loss;
            positive_separation += usize::from(a.margin > b.margin);
            separation_sum += i128::from(a.margin - b.margin);
            emit(json!({"stage":"strict_pair","arm":arm,
        "article":a.article,"reverse":a.reverse,"swap":a.swap,
        "actor0_query_margin":a.margin,"actor1_query_margin":b.margin,
        "original_same_physical_writer_K64_across_queries":true,
        "physical_source_reciprocal":reciprocal,
        "generated_actual_reciprocal":fully_generated,
        "second_presented_native_BPE_correct":second_presented,
        "greedy_actor0":a.greedy,"greedy_actor1":b.greedy,
        "correct_native_BPE_actor0":a.correct,"correct_native_BPE_actor1":b.correct}));
        }
        let mut ordinary_loss = 0u64;
        let mut ordinary_correct = 0usize;
        for (i, text) in ORDINARY16[..4].iter().enumerate() {
            let t = seq(&tok, text);
            let target = *t.last().unwrap();
            let prefix = &t[..t.len() - 1];
            let (greedy, loss, coarse, fine, _) = eval(m, &p, prefix, target);
            let mut check = ButterflyV4Grad::zeros_for(m);
            assert_eq!(loss, native_target_grad(m, prefix, target, &mut check));
            ordinary_loss += loss;
            ordinary_correct += usize::from(greedy == target);
            emit(json!({"stage":"ordinary","arm":arm,"id":i,
         "target":target,"greedy":greedy,"correct":greedy==target,
         "original_true_NTP":loss,"coarse_loss":coarse,"fine_loss":fine,
         "reference_prepared_and_original_BPTT_agree":true}));
        }
        let summary = json!({"stage":"arm_summary","arm":arm,
       "physical_reciprocal":physical,
       "actual_generated_reciprocal":generated,
       "real_second_presented_BPE_correct":second,
       "strict_actual_correct_BPE":correct_bpe,
       "strict24_original_true_next_BPE_loss":strict_loss,
       "ordinary4_original_NTP":ordinary_loss,
       "ordinary4_actual_correct_BPE":ordinary_correct,
       "positive_actor_margin_separation_pairs":positive_separation,
       "actor_margin_separation_sum":separation_sum.to_string(),
        "angles":angles(m),"conditioner":m.kv.as_ref()
          .and_then(|k|k.relation_transport.as_ref())
          .and_then(|t|t.local_conditioner.as_ref()).map(|v|v.to_vec()),
          "no_checkpoint_saved":true});
        emit(summary.clone());
        stats.push(summary);
    }
    let original = &stats[0];
    let trained = &stats[4];
    let eligible = trained["physical_reciprocal"].as_u64().unwrap() >= 2
        && trained["actual_generated_reciprocal"].as_u64().unwrap() >= 1
        && trained["real_second_presented_BPE_correct"]
            .as_u64()
            .unwrap()
            >= 1
        && trained["ordinary4_original_NTP"].as_u64().unwrap()
            <= original["ordinary4_original_NTP"].as_u64().unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL);
    emit(
        json!({"stage":"summary","ar027_semantic_promotion_gate":eligible,
    "actual_original_BPE_inference_was_executed":true,
    "actual_original_masked_BPE_BPTT_trained_angles":true,
    "angular_gradient_is_piecewise_rounded_straight_through_surrogate":true,
    "causal_QK_local_conditioner_trainable":true,
    "original_frozen_checkpoint_unchanged":true,
    "model_checkpoint_promoted":false,
    "S21_TEST_unopened":true,"arm_results":stats}),
    );
}
