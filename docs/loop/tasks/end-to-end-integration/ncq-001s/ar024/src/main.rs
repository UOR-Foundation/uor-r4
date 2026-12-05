//! AR-024: fixed physical source-key causal NTP gradient tomography.
//! gradients vs coarse/fine credit, with original readout and native AdamW.
//! No source oracle or semantic-inference rule, no model promotion.
#![recursion_limit = "512"]
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_score, KV_KEY_DIM};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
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
const STEPS: usize = 1;
const ARMS: [&str; 6] = [
    "zero",
    "source_common",
    "source_contrast",
    "source_reverse_contrast",
    "readout_only",
    "source_plus_readout",
];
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
const CALIBRATION: [&str; 4] = [
    "A narrow trail curled through the cedar forest",
    "The lantern flickered beside the window",
    "Several birds crossed the morning sky",
    "A wooden boat drifted near the shore",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn hash_i64(v: &[i64]) -> String {
    sha(&v.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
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
fn norm(v: &mut [i64], d: i64) {
    for x in v {
        *x /= d;
    }
}
fn combine(
    g: &mut ButterflyV4Grad,
    src: &ButterflyV4Grad,
    source: bool,
    coarse: bool,
    fine: bool,
    ordinary_quarter: bool,
    reverse: bool,
) {
    if source {
        let dst = g.g_kv.as_mut().unwrap();
        let fr = src.g_kv.as_ref().unwrap();
        for (to, from) in [(&mut dst.wq, &fr.wq), (&mut dst.wk, &fr.wk)] {
            for (v, base) in [
                (&mut to.b_in, &from.b_in),
                (&mut to.diag_q12, &from.diag_q12),
                (&mut to.b_out, &from.b_out),
            ] {
                for (x, &y) in v.iter_mut().zip(base) {
                    *x += if reverse { -y } else { y };
                }
            }
        }
    }
    if coarse {
        for (x, &y) in g.g_coarse_centroids.iter_mut().zip(&src.g_coarse_centroids) {
            *x += y;
        }
        for (dst, from) in [
            (&mut g.g_head_proj_coarse.b_in, &src.g_head_proj_coarse.b_in),
            (
                &mut g.g_head_proj_coarse.diag_q12,
                &src.g_head_proj_coarse.diag_q12,
            ),
            (
                &mut g.g_head_proj_coarse.b_out,
                &src.g_head_proj_coarse.b_out,
            ),
        ] {
            for (x, &y) in dst.iter_mut().zip(from) {
                *x += y;
            }
        }
    }
    if fine {
        let d = if ordinary_quarter { 4 } else { 1 };
        for (x, &y) in g.g_readout_emb.iter_mut().zip(&src.g_readout_emb) {
            *x += y / d;
        }
        for (dst, from) in [
            (&mut g.g_head_proj_fine.b_in, &src.g_head_proj_fine.b_in),
            (
                &mut g.g_head_proj_fine.diag_q12,
                &src.g_head_proj_fine.diag_q12,
            ),
            (&mut g.g_head_proj_fine.b_out, &src.g_head_proj_fine.b_out),
        ] {
            for (x, &y) in dst.iter_mut().zip(from) {
                *x += y / d;
            }
        }
    }
}
fn flat_groups(g: &ButterflyV4Grad) -> (Vec<i64>, Vec<i64>, Vec<i64>) {
    let kv = g.g_kv.as_ref().unwrap();
    let mut s = Vec::new();
    for l in [&kv.wq, &kv.wk] {
        s.extend_from_slice(&l.b_in);
        s.extend_from_slice(&l.diag_q12);
        s.extend_from_slice(&l.b_out);
    }
    let mut c = g.g_coarse_centroids.clone();
    for v in [
        &g.g_head_proj_coarse.b_in,
        &g.g_head_proj_coarse.diag_q12,
        &g.g_head_proj_coarse.b_out,
    ] {
        c.extend_from_slice(v);
    }
    let mut f = g.g_readout_emb.clone();
    for v in [
        &g.g_head_proj_fine.b_in,
        &g.g_head_proj_fine.diag_q12,
        &g.g_head_proj_fine.b_out,
    ] {
        f.extend_from_slice(v);
    }
    (s, c, f)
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
fn group_div6(g: &mut ButterflyV4Grad) {
    let kv = g.g_kv.as_mut().unwrap();
    for l in [&mut kv.wq, &mut kv.wk] {
        norm(&mut l.b_in, 6);
        norm(&mut l.diag_q12, 6);
        norm(&mut l.b_out, 6);
    }
    norm(&mut g.g_coarse_centroids, 6);
    for l in [&mut g.g_head_proj_coarse, &mut g.g_head_proj_fine] {
        norm(&mut l.b_in, 6);
        norm(&mut l.diag_q12, 6);
        norm(&mut l.b_out, 6);
    }
    norm(&mut g.g_readout_emb, 6);
}
fn half(x: i64, y: i64, kind: &str) -> i64 {
    match kind {
        "common" => (x.checked_add(y).unwrap()) / 2,
        "contrast" => (x.checked_sub(y).unwrap()) / 2,
        "reverse" => -(x.checked_sub(y).unwrap() / 2),
        _ => unreachable!(),
    }
}
fn mixing(
    m: &ButterflyV4Model,
    a: &ButterflyV4Grad,
    b: &ButterflyV4Grad,
    source_kind: Option<&str>,
    readout: bool,
) -> ButterflyV4Grad {
    let mut ret = ButterflyV4Grad::zeros_for(m);
    if let Some(kind) = source_kind {
        let ka = a.g_kv.as_ref().unwrap();
        let kb = b.g_kv.as_ref().unwrap();
        let dst = ret.g_kv.as_mut().unwrap();
        for (target, one, two) in [(&mut dst.wq, &ka.wq, &kb.wq), (&mut dst.wk, &ka.wk, &kb.wk)] {
            for (out, aa, bb) in [
                (&mut target.b_in, &one.b_in, &two.b_in),
                (&mut target.diag_q12, &one.diag_q12, &two.diag_q12),
                (&mut target.b_out, &one.b_out, &two.b_out),
            ] {
                assert_eq!(out.len(), aa.len());
                assert_eq!(out.len(), bb.len());
                for ((v, &x), &y) in out.iter_mut().zip(aa).zip(bb) {
                    *v = half(x, y, kind);
                }
            }
        }
    }
    if readout {
        for ((t, &a), &b) in ret
            .g_coarse_centroids
            .iter_mut()
            .zip(&a.g_coarse_centroids)
            .zip(&b.g_coarse_centroids)
        {
            *t = half(a, b, "common");
        }
        for ((t, &a), &b) in ret
            .g_readout_emb
            .iter_mut()
            .zip(&a.g_readout_emb)
            .zip(&b.g_readout_emb)
        {
            *t = half(a, b, "common");
        }
        for (target, one, two) in [
            (
                &mut ret.g_head_proj_coarse,
                &a.g_head_proj_coarse,
                &b.g_head_proj_coarse,
            ),
            (
                &mut ret.g_head_proj_fine,
                &a.g_head_proj_fine,
                &b.g_head_proj_fine,
            ),
        ] {
            for (out, aa, bb) in [
                (&mut target.b_in, &one.b_in, &two.b_in),
                (&mut target.diag_q12, &one.diag_q12, &two.diag_q12),
                (&mut target.b_out, &one.b_out, &two.b_out),
            ] {
                for ((v, &x), &y) in out.iter_mut().zip(aa).zip(bb) {
                    *v = half(x, y, "common");
                }
            }
        }
    }
    ret
}
fn signed_cos(a: &[i64], b: &[i64]) -> (String, String, String, f64) {
    assert_eq!(a.len(), b.len());
    let dot = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum::<i128>();
    let aa = a
        .iter()
        .map(|&x| i128::from(x) * i128::from(x))
        .sum::<i128>();
    let bb = b
        .iter()
        .map(|&x| i128::from(x) * i128::from(x))
        .sum::<i128>();
    let cos = if aa == 0 || bb == 0 {
        0.0
    } else {
        (dot as f64) / ((aa as f64).sqrt() * (bb as f64).sqrt())
    };
    (dot.to_string(), aa.to_string(), bb.to_string(), cos)
}
fn source_digest(m: &ButterflyV4Model) -> String {
    let kv = m.kv.as_ref().unwrap();
    let mut bytes = Vec::<u8>::new();
    for l in [&kv.wq, &kv.wk] {
        for v in [&l.b_in.shears, &l.diag_q12, &l.b_out.shears] {
            bytes.extend(v.iter().flat_map(|x| x.to_le_bytes()));
        }
    }
    sha(&bytes)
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
fn source_group_hash(g: &ButterflyV4Grad) -> String {
    hash_i64(&flat_groups(g).0)
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    assert_eq!(a.len(), 3);
    let original = fs::read(&a[1]).unwrap();
    let tb = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&original), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&original).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let train = cases(&tok, &[0, 2, 3]);
    let heldout = cases(&tok, &[1, 4, 5]);
    assert_eq!(train.len(), 24);
    assert_eq!(heldout.len(), 24);
    assert_eq!(train.iter().filter(|c| c.side == 0).count(), 12);
    assert_eq!(train.iter().filter(|c| c.side == 1).count(), 12);

    emit(
        json!({"stage":"seal","schema":"ar024/physical-native-source-gradient-tomography/1",
  "checkpoint_sha256":MODEL,"tokenizer_sha256":TOKENIZER,"train_actor_articles":[0,2,3],
  "strict_actor_articles":[1,4,5],"training_cases":24,"strict_cases":24,"same_passage_pairs":12,
  "gradient_normalizer":6,"arms":ARMS,"original_AdamW_updates_per_arm":1,"lr_q8":512,
  "wd_shift":20,"eps":16,"seed":24024,"original_model_untouched":true,"S21_TEST_unopened":true}),
    );
    let mut grouped = [
        ButterflyV4Grad::zeros_for(&model),
        ButterflyV4Grad::zeros_for(&model),
    ];
    let mut perpair =
        BTreeMap::<(usize, bool, bool), Vec<(usize, Vec<i64>, Vec<i64>, Vec<i64>)>>::new();
    let mut full_train_loss = [0u64; 2];
    for c in &train {
        let mut raw = ButterflyV4Grad::zeros_for(&model);
        let loss = native_target_grad(&model, &c.ids, c.target, &mut raw);
        full_train_loss[c.side] += loss;
        combine(&mut grouped[c.side], &raw, true, true, true, false, false);
        let (s, k, f) = flat_groups(&raw);
        emit(
            json!({"stage":"train_gradient","article":c.article,"reverse":c.reverse,"swap":c.swap,"side":c.side,
   "source_BPE":c.target,"original_masked_NTP":loss,"source_vector":s,
   "coarse_gradient_sha256":hash_i64(&k),"fine_gradient_sha256":hash_i64(&f),
   "source_vector_sha256":hash_i64(&flat_groups(&raw).0),
   "loss_from_original_hierarchical_BPTT":true,"no_gold_source_address":true}),
        );
        perpair
            .entry((c.article, c.reverse, c.swap))
            .or_default()
            .push((c.side, flat_groups(&raw).0, k, f));
    }
    assert_eq!(perpair.len(), 12);
    for (key, pair) in &perpair {
        assert_eq!(pair.len(), 2);
        assert_eq!(pair[0].0, 0);
        assert_eq!(pair[1].0, 1);
        let (dot, a2, b2, cos) = signed_cos(&pair[0].1, &pair[1].1);
        let (cdot, ca2, cb2, ccos) = signed_cos(&pair[0].2, &pair[1].2);
        let (fdot, fa2, fb2, fcos) = signed_cos(&pair[0].3, &pair[1].3);
        emit(
            json!({"stage":"pair_gradient","article":key.0,"reverse":key.1,"swap":key.2,
   "source_dot":dot,"source_norm0_sq":a2,"source_norm1_sq":b2,"source_cosine":cos,
   "coarse_dot":cdot,"coarse_norm0_sq":ca2,"coarse_norm1_sq":cb2,"coarse_cosine":ccos,
   "fine_dot":fdot,"fine_norm0_sq":fa2,"fine_norm1_sq":fb2,"fine_cosine":fcos,
   "same_physical_passage":true}),
        );
    }
    for g in &mut grouped {
        group_div6(g);
    }
    let source_common = mixing(&model, &grouped[0], &grouped[1], Some("common"), false);
    let source_contrast = mixing(&model, &grouped[0], &grouped[1], Some("contrast"), false);
    let source_reverse = mixing(&model, &grouped[0], &grouped[1], Some("reverse"), false);
    let readout = mixing(&model, &grouped[0], &grouped[1], None, true);
    let joint = mixing(&model, &grouped[0], &grouped[1], Some("common"), true);
    let zero = ButterflyV4Grad::zeros_for(&model);
    let directions = [
        ("zero", &zero),
        ("source_common", &source_common),
        ("source_contrast", &source_contrast),
        ("source_reverse_contrast", &source_reverse),
        ("readout_only", &readout),
        ("source_plus_readout", &joint),
    ];
    let normal0 = flat_groups(&grouped[0]);
    let normal1 = flat_groups(&grouped[1]);
    emit(
        json!({"stage":"gradient_seal","original_actor0_train_loss":full_train_loss[0],
   "original_actor1_train_loss":full_train_loss[1],
   "group0_normalized_source_sha256":hash_i64(&normal0.0),
   "group1_normalized_source_sha256":hash_i64(&normal1.0),
   "group0_normalized_coarse_sha256":hash_i64(&normal0.1),
   "group1_normalized_coarse_sha256":hash_i64(&normal1.1),
   "group0_normalized_fine_sha256":hash_i64(&normal0.2),
   "group1_normalized_fine_sha256":hash_i64(&normal1.2),
   "common_source_sha256":source_group_hash(&source_common),
   "contrast_source_sha256":source_group_hash(&source_contrast),
   "reverse_source_sha256":source_group_hash(&source_reverse),
   "original_native_masked_BPE_training_only":true}),
    );
    #[derive(Clone)]
    struct PairRecord {
        article: usize,
        reverse: bool,
        swap: bool,
        separation: i64,
        physical_both: bool,
        generated_both: bool,
        second_correct: bool,
    }
    let mut results = BTreeMap::<String, Vec<PairRecord>>::new();
    let mut ordinary4 = BTreeMap::<String, u64>::new();
    let mut outcomes = Vec::<Value>::new();
    for (arm, grad) in directions {
        let mut m = model.clone();
        let mut state = ButterflyV4AdamState::zeros_for(&m);
        m.apply_adamw_step(grad, &mut state, 512, 20, 16, true, true, 24024);
        let prepared = ButterflyV4Prepared::from_model(&m).unwrap();
        let project_hash = source_digest(&m);
        emit(
            json!({"stage":"trained_model","arm":arm,"step":STEPS,"wqwk_parameter_sha256":project_hash,
    "checkpoint_sha256":sha(&m.to_bytes()),"original_frozen_checkpoint_sha256":MODEL,
    "no_checkpoint_saved_or_promoted":true}),
        );
        let mut pairs = Vec::<PairRecord>::new();
        let mut strict_loss = 0u64;
        let mut actual_correct = 0usize;
        let mut actual_second = 0usize;
        for pair in heldout.chunks_exact(2) {
            assert_eq!(pair[0].side, 0);
            assert_eq!(pair[1].side, 1);
            assert_eq!(
                (pair[0].article, pair[0].reverse, pair[0].swap),
                (pair[1].article, pair[1].reverse, pair[1].swap)
            );
            assert_eq!(pair[0].source0_step, pair[1].source0_step);
            assert_eq!(pair[0].source1_step, pair[1].source1_step);
            let a = original_case_eval(&m, &prepared, &pair[0], arm);
            let b = original_case_eval(&m, &prepared, &pair[1], arm);
            assert_eq!(
                a.source0, b.source0,
                "physical actor0 source key must be fixed under query swap"
            );
            assert_eq!(
                a.source1, b.source1,
                "physical actor1 source key must be fixed under query swap"
            );
            strict_loss += a.native_loss + b.native_loss;
            actual_correct += usize::from(a.correct) + usize::from(b.correct);
            let second = if pair[0].reverse {
                a.correct
            } else {
                b.correct
            };
            actual_second += usize::from(second);
            let physical = a.margin > 0 && b.margin < 0;
            let both = a.correct && b.correct;
            let separation = a.margin - b.margin;
            let rec = PairRecord {
                article: a.article,
                reverse: a.reverse,
                swap: a.swap,
                separation,
                physical_both: physical,
                generated_both: both,
                second_correct: second,
            };
            emit(
                json!({"stage":"pair","arm":arm,"article":a.article,"reverse":a.reverse,"swap":a.swap,
    "physical_fixed_actor0_k64":a.source0.to_vec(),"physical_fixed_actor1_k64":a.source1.to_vec(),
    "actor0_query_margin":a.margin,"actor1_query_margin":b.margin,
    "actor_query_margin_separation":separation,
    "correct_source_reciprocal":physical,"generated_answer_reciprocal":both,
    "second_presented_generated_correct":second,
    "actual_native_greedy_actor0":a.greedy,"actual_native_greedy_actor1":b.greedy,
    "correct_next_BPE_actor0":a.correct,"correct_next_BPE_actor1":b.correct,
    "source_key_identity_preserved":true}),
            );
            pairs.push(rec);
        }
        assert_eq!(pairs.len(), 12);
        let mut ordinary_loss = 0u64;
        let mut ordinary_good = 0usize;
        for (id, text) in ORDINARY16[..4].iter().enumerate() {
            let t = seq(&tok, text);
            let target = *t.last().unwrap();
            let prefix = &t[..t.len() - 1];
            let (greedy, loss, coarse, fine, _) = eval(&m, &prepared, prefix, target);
            let mut checked = ButterflyV4Grad::zeros_for(&m);
            assert_eq!(loss, native_target_grad(&m, prefix, target, &mut checked));
            ordinary_loss += loss;
            ordinary_good += usize::from(greedy == target);
            emit(
                json!({"stage":"ordinary","arm":arm,"id":id,"target":target,"greedy":greedy,
    "correct":greedy==target,"original_masked_NTP":loss,"coarse_loss":coarse,"fine_loss":fine,
    "original_NTP_parity":true}),
            );
        }
        ordinary4.insert(arm.to_string(), ordinary_loss);
        let physical_reciprocal = pairs.iter().filter(|p| p.physical_both).count();
        let generated_reciprocal = pairs.iter().filter(|p| p.generated_both).count();
        let avg_sep = pairs.iter().map(|p| p.separation).sum::<i64>() as f64 / 12.0;
        let result = json!({"stage":"arm_summary","arm":arm,"native_heldout24_correct_greedy":actual_correct,
   "native_heldout24_total_masked_NTP":strict_loss,
   "correct_second_presented":actual_second,
   "physical_reciprocal_count":physical_reciprocal,
   "generated_reciprocal_count":generated_reciprocal,
   "mean_actor_query_physical_margin_separation":avg_sep,
   "ordinary4_NTP":ordinary_loss,"ordinary4_correct":ordinary_good,
   "same_source_keys_under_actor_query":true});
        emit(result.clone());
        outcomes.push(result);
        results.insert(arm.to_string(), pairs);
    }
    let base = results.get("zero").unwrap();
    let common = results.get("source_common").unwrap();
    let improved = common
        .iter()
        .zip(base)
        .filter(|(x, b)| x.separation > b.separation)
        .count();
    let positive_physical = common.iter().filter(|x| x.physical_both).count();
    let second = common.iter().filter(|x| x.second_correct).count();
    let full = common.iter().filter(|x| x.generated_both).count();
    let o_baseline = *ordinary4.get("zero").unwrap();
    let o_common = *ordinary4.get("source_common").unwrap();
    let diagnostic = improved >= 8 && positive_physical >= 1 && o_common <= o_baseline;
    let semantic = diagnostic && second >= 1 && full >= 1;
    assert_eq!(sha(&model.to_bytes()), MODEL);
    emit(
        json!({"stage":"summary","recorded_arm_names":ARMS,"real_native_gradient_train_cases":train.len(),
   "strict_native_cases_per_arm":heldout.len(),"strict_reciprocal_pairs_per_arm":12,
   "source_common_margin_separation_improved_vs_zero_pairs":improved,
   "source_common_reciprocal_physical_source_pairs":positive_physical,
   "source_common_second_presented_correct_BPE":second,
   "source_common_reciprocal_generated_pairs":full,
   "source_common_ordinary4_NTP":o_common,"matched_zero_ordinary4_NTP":o_baseline,
   "diagnostic_qualification":diagnostic,"semantic_model_qualification":semantic,
   "model_original_hash_unchanged":true,"S21_TEST_unopened":true,
   "arm_results":outcomes,"no_model_promoted":true}),
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn zero_dot() {
        let a = [0i64, 0];
        let b = [0i64, 0];
        assert_eq!(signed_cos(&a, &b).3, 0.0);
    }
    #[test]
    fn direction_inverse() {
        assert_eq!(half(11, -5, "contrast"), 8);
        assert_eq!(half(11, -5, "reverse"), -8);
    }
}
