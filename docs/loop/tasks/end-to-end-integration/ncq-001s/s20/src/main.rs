//! S.20: original native V4 CPU source-address adjoint-route proof.
//! Historical S18b exposed corpus. No model fitting, checkpoints or serving edits.
use serde_json::json;
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{
        kv_score, kv_sparsemax, kv_top_k, KvBackState, KvReadGrad, KvStepCache, KV_KEY_DIM,
    },
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
    source_credit::{
        kv_backward_step_with_source_credit, project_source_credit, route_source_credit,
        source_credit,
    },
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const A: [&str; 20] = [
    "Emma", "Lily", "Peter", "Bella", "Daisy", "Jane", "John", "Lucy", "Mary", "Mia", "Molly",
    "Rose", "Sally", "Emily", "Anna", "Ella", "Amy", "Jill", "Kim", "Lisa",
];
const V: [&str; 20] = [
    "ball", "tree", "star", "rock", "bear", "frog", "picture", "rainbow", "doll", "rabbit",
    "squirrel", "flower", "kitchen", "garden", "boat", "truck", "stick", "cake", "book", "toy",
];
fn hex(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn cohort(i: usize) -> &'static str {
    if i < 6 {
        "train"
    } else if i < 8 {
        "dev"
    } else {
        "exposed-test"
    }
}
fn passage(i: usize, reversed: bool) -> String {
    let f = |side: usize| format!("{} carried the {}.", A[2 * i + side], V[2 * i + side]);
    if reversed {
        format!("{} {}", f(1), f(0))
    } else {
        format!("{} {}", f(0), f(1))
    }
}
fn position(v: &[u16], needle: &[u16]) -> usize {
    let choices: Vec<_> = v
        .windows(needle.len())
        .enumerate()
        .filter(|(_, x)| *x == needle)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(choices.len(), 1, "unambiguous original BPE source position");
    choices[0]
}
fn norm_g(g: &uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad) -> i128 {
    g.diag_q12
        .iter()
        .chain(g.b_in.iter())
        .chain(g.b_out.iter())
        .map(|x| i128::from(x.abs()))
        .sum()
}
fn run(
    model: &ButterflyV4Prepared,
    kv: &uor_r4_native_vector::butterfly_kvread::KvRead,
    tok: &ByteBpeTokenizer,
    i: usize,
    reversed: bool,
    side: usize,
) -> (serde_json::Value, KvReadGrad) {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let content = format!(
        "{} What did {} carry?",
        passage(i, reversed),
        A[2 * i + side]
    );
    let encoded = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &content,
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let ids: Vec<u16> = encoded
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source: Vec<u16> = tok
        .encode(&format!(" {}", passage(i, reversed)))
        .into_iter()
        .map(|x| u16::try_from(x).unwrap())
        .collect();
    let source_end = 4 + source.len();
    assert_eq!(&ids[4..source_end], source);
    let to_step = |word: &str| {
        let needle: Vec<u16> = tok
            .encode(&format!(" {word}"))
            .into_iter()
            .map(|x| u16::try_from(x).unwrap())
            .collect();
        4 + position(&ids[4..source_end], &needle)
    };
    let gold_step = to_step(V[2 * i + side]);
    let partner_step = to_step(V[2 * i + 1 - side]);
    assert_ne!(gold_step, partner_step);
    let mut s = model.new_session();
    let mut history: Vec<KvStepCache> = vec![];
    for &id in &ids {
        model.step_greedy(id, &mut s).unwrap();
        history.push(s.kv_last.as_ref().unwrap().clone());
    }
    let last = history.last().unwrap();
    assert_eq!(s.kv_mem.steps, ids.len());
    let q: &[i32; KV_KEY_DIM] = last.q_out[..KV_KEY_DIM].try_into().unwrap();
    let all: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|e| kv_score(q, &s.kv_mem.keys[e]))
        .collect();
    let top = kv_top_k(&all);
    assert_eq!(
        top.iter()
            .map(|&(e, _)| e + s.kv_mem.start)
            .collect::<Vec<_>>(),
        last.picked
    );
    assert_eq!(top.iter().map(|&(_, z)| z).collect::<Vec<_>>(), last.z);
    assert_eq!(kv_sparsemax(&last.z).0, last.p);
    let source_entries: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .filter(|&e| s.kv_mem.entry_step[e] >= 4 && s.kv_mem.entry_step[e] < source_end)
        .collect();
    let lookup = |step| {
        source_entries
            .iter()
            .copied()
            .find(|&e| s.kv_mem.entry_step[e] == step)
            .unwrap()
    };
    let gold = lookup(gold_step);
    let partner = lookup(partner_step);
    assert_eq!(s.kv_mem.tokens[gold], ids[gold_step]);
    assert_eq!(s.kv_mem.tokens[partner], ids[partner_step]);
    for &e in &source_entries {
        let step = s.kv_mem.entry_step[e];
        assert_eq!(
            &s.kv_mem.keys[e][..],
            &history[step - 1].c_out[..KV_KEY_DIM]
        );
    }
    // No source label enters any native forward step, only here after replay.
    let baseline = last.picked.clone();
    let baseline_weights = last.p.clone();
    let correct = source_credit(&s.kv_mem, last, gold, &source_entries).unwrap();
    let exchanged = source_credit(&s.kv_mem, last, partner, &source_entries).unwrap();
    assert_eq!(correct.gold_entry, gold);
    assert_eq!(exchanged.gold_entry, partner);
    assert_ne!(correct.gold_entry, exchanged.gold_entry);
    assert_ne!(
        correct.query_grad, exchanged.query_grad,
        "exchanged source labels must alter question credit"
    );
    let mut st = KvBackState::new(s.kv_mem.steps, model.cfg.dim);
    route_source_credit(&correct, last, &mut st).unwrap();
    let gold_key = &history[correct.gold_key_step];
    let rival_key = &history[correct.rival_key_step];
    let mut grad = KvReadGrad::zeros_for(kv);
    project_source_credit(kv, &correct, last, gold_key, rival_key, &mut grad).unwrap();
    let mut integrated = KvReadGrad::zeros_for(kv);
    let mut integrated_state = KvBackState::new(s.kv_mem.steps, model.cfg.dim);
    for t in (0..history.len()).rev() {
        let mut dx = vec![0; model.cfg.dim];
        kv_backward_step_with_source_credit(
            kv,
            &s.kv_mem,
            &history[t],
            &mut dx,
            None,
            &mut integrated_state,
            &mut integrated,
            if t == history.len() - 1 {
                Some(&correct)
            } else {
                None
            },
        )
        .unwrap();
        assert!(
            dx.iter().all(|&v| v == 0),
            "source-only trunk-off backward should not alter dx"
        );
    }
    assert_eq!(integrated.wq.diag_q12, grad.wq.diag_q12);
    assert_eq!(integrated.wq.b_in, grad.wq.b_in);
    assert_eq!(integrated.wq.b_out, grad.wq.b_out);
    assert_eq!(integrated.wk.diag_q12, grad.wk.diag_q12);
    assert_eq!(integrated.wk.b_in, grad.wk.b_in);
    assert_eq!(integrated.wk.b_out, grad.wk.b_out);
    assert_eq!(
        integrated_state.dc, st.dc,
        "real reverse step consumes exactly the same lagged source adjoint"
    );
    let mut without_label = KvReadGrad::zeros_for(kv);
    let mut no_label_state = KvBackState::new(s.kv_mem.steps, model.cfg.dim);
    for t in (0..history.len()).rev() {
        let mut dx = vec![0; model.cfg.dim];
        kv_backward_step_with_source_credit(
            kv,
            &s.kv_mem,
            &history[t],
            &mut dx,
            None,
            &mut no_label_state,
            &mut without_label,
            None,
        )
        .unwrap();
        assert!(dx.iter().all(|&v| v == 0));
    }
    assert_eq!(norm_g(&without_label.wq), 0);
    assert_eq!(norm_g(&without_label.wk), 0);
    assert!(no_label_state
        .dc
        .iter()
        .all(|row| row.iter().all(|&x| x == 0)));
    let wq_gradient_l1 = norm_g(&grad.wq);
    let wk_gradient_l1 = norm_g(&grad.wk);
    let q_grad_l1: i64 = correct.query_grad.iter().map(|&x| i64::from(x).abs()).sum();
    let key_grad_l1: i64 = correct
        .gold_key_grad
        .iter()
        .chain(correct.rival_key_grad.iter())
        .map(|&x| i64::from(x).abs())
        .sum();
    let adjoint_key_step_l1: i64 = st.dc.iter().flat_map(|a| a.iter()).map(|&x| x.abs()).sum();
    assert_eq!(baseline, last.picked);
    assert_eq!(baseline_weights, last.p);
    assert!(
        correct.gold_key_step < correct.gold_step && correct.rival_key_step < correct.rival_step
    );
    let active = last
        .picked
        .iter()
        .take(last.support)
        .any(|&idx| idx == gold);
    let receipt = json!({
     "article":i,"cohort":cohort(i),"order_reversed":reversed,"side":side,
     "source_candidate_count":source_entries.len(),
     "original_gold_step":gold_step,"original_gold_token":ids[gold_step],
     "gold_entry":gold,"rival_entry":correct.rival_entry,
     "gold_key_preceding_step":correct.gold_key_step,
     "rival_key_preceding_step":correct.rival_key_step,
     "all_source_key_lag_parity":true,"native_top8_and_sparsemax_parity":true,
     "gold_native_top8":last.picked.contains(&gold),
     "gold_native_active_support":active,
     "original_active_support_count":last.support,
     "correct_label_loss":correct.loss,"exchanged_label_loss":exchanged.loss,
     "source_query_gradient_l1":q_grad_l1,"source_key_gradient_l1":key_grad_l1,
     "source_key_lag_adjoint_l1":adjoint_key_step_l1,
     "native_butterfly_query_parameter_gradient_l1":wq_gradient_l1.to_string(),
     "native_butterfly_key_parameter_gradient_l1":wk_gradient_l1.to_string(),
     "swapped_label_changes_query_adjoint":true,
     "no_source_label_has_zero_projection_gradients":true,
     "native_reverse_sequence_gradient_parity":true,
     "correct_label_has_nonzero_butterfly_query_gradient":wq_gradient_l1>0,
     "correct_label_has_nonzero_butterfly_key_gradient":wk_gradient_l1>0,
     "label_exchange_changes_gold":correct.gold_entry!=exchanged.gold_entry,
     "frozen_source_label_exposure":"previously exposed s18b"
    });
    (receipt, integrated)
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3, "s20 TOKENIZER CHECKPOINT");
    let tb = fs::read(&args[1]).unwrap();
    let cb = fs::read(&args[2]).unwrap();
    assert_eq!(
        hex(&tb),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        hex(&cb),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let m = ButterflyV4Model::from_bytes(&cb).unwrap();
    let kv = m.kv.as_ref().unwrap();
    let prepared = ButterflyV4Prepared::from_model(&m).unwrap();
    for i in 0..10 {
        for reversed in [false, true] {
            for side in 0..2 {
                println!("{}", run(&prepared, kv, &tok, i, reversed, side).0);
            }
        }
    }
}

#[cfg(test)]
mod frozen_parity;
