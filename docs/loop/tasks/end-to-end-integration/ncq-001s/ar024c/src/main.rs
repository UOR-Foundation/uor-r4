//! AR-024c: original native off-support gradient-eligibility and generation falsifier.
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
use uor_r4_native_vector::prediction_competition::PredictionCreditMode;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
#[path = "../../s49/src/roster.rs"]
mod roster;
use roster::*;
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const STEPS: usize = 64;
const ARMS: [&str; 5] = ["zero", "original", "read_only", "copy_only", "combined"];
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
fn source_only(dst: &mut ButterflyV4Grad, src: &ButterflyV4Grad) {
    let to = dst.g_kv.as_mut().unwrap();
    let from = src.g_kv.as_ref().unwrap();
    for (target, base) in [(&mut to.wq, &from.wq), (&mut to.wk, &from.wk)] {
        for (a, b) in [
            (&mut target.b_in, &base.b_in),
            (&mut target.diag_q12, &base.diag_q12),
            (&mut target.b_out, &base.b_out),
        ] {
            assert_eq!(a.len(), b.len());
            for (x, &y) in a.iter_mut().zip(b) {
                *x = x.checked_add(y).unwrap();
            }
        }
    }
}
fn source_normalize(g: &mut ButterflyV4Grad) {
    let k = g.g_kv.as_mut().unwrap();
    for l in [&mut k.wq, &mut k.wk] {
        for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
            for x in v.iter_mut() {
                *x /= 12;
            }
        }
    }
}
fn training_grad(m: &ButterflyV4Model, c: &Case, mode: &str) -> (ButterflyV4Grad, u64, Value) {
    let mut ids = c.ids.clone();
    ids.push(c.target);
    let mut mask = vec![0u8; ids.len()];
    *mask.last_mut().unwrap() = 1;
    let mut g = ButterflyV4Grad::zeros_for(m);
    if mode == "original" {
        let (loss, n) = m.accumulate_sequence_grad(&ids, &mask, &mut g).unwrap();
        assert_eq!(n, 1);
        (
            g,
            loss,
            json!({"visible":0,"off_support":0,"read_nonzero":0,"copy_nonzero":0,"centered_nonzero":0,"research_surrogate":false}),
        )
    } else {
        let selected = match mode {
            "read_only" => PredictionCreditMode::ReadOnly,
            "copy_only" => PredictionCreditMode::CopyOnly,
            "combined" => PredictionCreditMode::Combined,
            _ => unreachable!(),
        };
        let (loss, n, stats) = m
            .accumulate_sequence_grad_credit_mode_with_evidence(&ids, &mask, &mut g, selected)
            .unwrap();
        assert_eq!(n, 1);
        (
            g,
            loss,
            json!({"visible":stats.visible,"off_support":stats.off_support,
             "read_nonzero":stats.read_nonzero,"copy_nonzero":stats.copy_nonzero,
             "centered_nonzero":stats.centered_nonzero,
             "research_surrogate":true}),
        )
    }
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "frozen model and tokenizer");
    let modelbytes = fs::read(&args[1]).unwrap();
    let tokbytes = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&modelbytes), MODEL);
    assert_eq!(sha(&tokbytes), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&modelbytes).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let train = cases(&tok, &[0, 2, 3]);
    let heldout = cases(&tok, &[1, 4, 5]);
    assert_eq!(train.len(), 24);
    assert_eq!(heldout.len(), 24);
    emit(
        json!({"stage":"seal","schema":"ar024c/original-native-offsupport-credit/1",
        "frozen_model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
        "train_articles":[0,2,3],"heldout_articles":[1,4,5],
        "train_cases":train.len(),"heldout_cases":heldout.len(),
        "heldout_reciprocal_pairs":12,"arms":ARMS,
        "steps":STEPS,"gradient_divisor":12,"lr_q8":512,"wd_shift":20,"eps":16,
        "seed":24025,"sparse_skip":true,"learn_pkm_keys":true,
        "original_forward_unchanged":true,"S21_TEST_unopened":true,
        "no_source_address_training":true,"checkpoint_never_promoted":true}),
    );
    let baseline = ButterflyV4Grad::zeros_for(&model);
    let mut vectors = Vec::<(&str, ButterflyV4Grad)>::new();
    vectors.push(("zero", baseline));
    let mut original_losses = None::<Vec<u64>>;
    let mut original_zero_keys = Vec::<(usize, bool, bool, usize)>::new();
    for arm in ARMS.iter().skip(1) {
        let mut total = ButterflyV4Grad::zeros_for(&model);
        let mut losses = Vec::new();
        let mut nonzero = 0;
        let mut rescued = 0;
        let mut counts = Vec::new();
        for c in &train {
            let (grad, loss, evidence) = training_grad(&model, c, arm);
            let (s, _, _) = flat_groups(&grad);
            assert_eq!(s.len(), 22528);
            if *arm == "original" && s.iter().all(|&x| x == 0) {
                original_zero_keys.push((c.article, c.reverse, c.swap, c.side));
            }
            nonzero += usize::from(s.iter().any(|&x| x != 0));
            losses.push(loss);
            source_only(&mut total, &grad);
            counts.push((
                c.article,
                c.reverse,
                c.swap,
                c.side,
                s.iter().any(|&x| x != 0),
            ));
            emit(json!({"stage":"train_gradient","arm":arm,
                "article":c.article,"reverse":c.reverse,"swap":c.swap,"side":c.side,
                "target":c.target,"loss":loss,
                "source_grad_nonzero":s.iter().any(|&x|x!=0),
                "source_grad_sha256":hash_i64(&s),
                "source_grad_nonzero_count":s.iter().filter(|&&x|x!=0).count(),
                "prediction_evidence":evidence,
                "true_original_masked_next_BPE_loss":true}));
        }
        if *arm == "original" {
            assert_eq!(original_zero_keys.len(), 12);
            original_losses = Some(losses.clone());
        } else {
            assert_eq!(
                losses,
                original_losses.as_ref().unwrap().clone(),
                "surrogate and original forward losses MUST match"
            );
            rescued = counts
                .iter()
                .filter(|(a, r, s, side, now)| {
                    *now && original_zero_keys.contains(&(*a, *r, *s, *side))
                })
                .count();
        }
        source_normalize(&mut total);
        let combined = flat_groups(&total).0;
        emit(json!({"stage":"gradient_seal","arm":arm,
            "total_train_NTP":losses.iter().sum::<u64>(),
            "examples_with_source_gradient":nonzero,
            "previously_zero_grad_examples_restored":rescued,
            "source_gradient_normalized_sha256":hash_i64(&combined),
            "source_gradient_normalized_nz":combined.iter().filter(|&&x|x!=0).count(),
            "source_gradient_nonzero_only":true}));
        vectors.push((arm, total));
    }
    assert_eq!(vectors.len(), ARMS.len());
    let mut states = Vec::new();
    for (arm, g) in vectors {
        let mut m = model.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        for _ in 0..STEPS {
            m.apply_adamw_step(&g, &mut adam, 512, 20, 16, true, true, 24025);
        }
        emit(json!({"stage":"trained_model","arm":arm,"steps":STEPS,
            "wqwk_parameter_sha256":source_digest(&m),
            "original_model_sha256":MODEL,
            "trained_model_sha256":sha(&m.to_bytes()),
            "no_checkpoint_saved":true}));
        states.push((arm, m));
    }
    emit(json!({"stage":"training_complete_seal","arms":ARMS,
        "no_heldout_gradient":true,
        "trained_before_strict_evaluation":true,
        "hashes":states.iter().map(|(a,m)|json!({"arm":a,"sha256":sha(&m.to_bytes())})).collect::<Vec<_>>()}));
    let mut measures = Vec::new();
    for (arm, m) in &states {
        let prepared = ButterflyV4Prepared::from_model(m).unwrap();
        let mut physical_both = 0usize;
        let mut generated_both = 0usize;
        let mut second_correct = 0usize;
        let mut strict_correct = 0usize;
        let mut strict_loss = 0u64;
        for pair in heldout.chunks_exact(2) {
            let a = original_case_eval(m, &prepared, &pair[0], arm);
            let b = original_case_eval(m, &prepared, &pair[1], arm);
            assert_eq!(a.source0, b.source0);
            assert_eq!(a.source1, b.source1);
            let physical = a.margin > 0 && b.margin < 0;
            let generated = a.correct && b.correct;
            let second = if pair[0].reverse {
                a.correct
            } else {
                b.correct
            };
            physical_both += usize::from(physical);
            generated_both += usize::from(generated);
            second_correct += usize::from(second);
            strict_correct += usize::from(a.correct) + usize::from(b.correct);
            strict_loss += a.native_loss + b.native_loss;
            emit(json!({"stage":"pair","arm":arm,"article":a.article,
                "reverse":a.reverse,"swap":a.swap,
                "physical_fixed_actor0_k64":a.source0.to_vec(),
                "physical_fixed_actor1_k64":a.source1.to_vec(),
                "actor0_query_margin":a.margin,"actor1_query_margin":b.margin,
                "source_reciprocal":physical,"generated_reciprocal":generated,
                "second_presented_correct":second,
                "physical_identity_same_under_query":true}));
        }
        let mut ordinary = 0u64;
        for (i, text) in ORDINARY16[..4].iter().enumerate() {
            let tokens = seq(&tok, text);
            let target = *tokens.last().unwrap();
            let prefix = &tokens[..tokens.len() - 1];
            let (greedy, loss, coarse, fine, _) = eval(m, &prepared, prefix, target);
            let mut check = ButterflyV4Grad::zeros_for(m);
            assert_eq!(loss, native_target_grad(m, prefix, target, &mut check));
            ordinary += loss;
            emit(json!({"stage":"ordinary","arm":arm,"id":i,"target":target,
                "greedy":greedy,"correct":greedy==target,
                "loss":loss,"coarse_loss":coarse,"fine_loss":fine}));
        }
        emit(json!({"stage":"arm_summary","arm":arm,
            "physical_reciprocal":physical_both,
            "generated_reciprocal":generated_both,
            "second_presented_correct":second_correct,
            "strict_correct":strict_correct,
            "strict_loss":strict_loss,"ordinary4_loss":ordinary}));
        measures.push((
            *arm,
            physical_both,
            generated_both,
            second_correct,
            strict_correct,
            strict_loss,
            ordinary,
        ));
    }
    let get = |name: &str| measures.iter().find(|x| x.0 == name).unwrap();
    let zero = get("zero");
    let combined = get("combined");
    let qualified = combined.1 >= 2
        && combined.2 >= 1
        && combined.3 >= 1
        && combined.5 <= zero.5
        && combined.6 <= zero.6;
    assert_eq!(sha(&model.to_bytes()), MODEL);
    emit(json!({"stage":"summary","arms":ARMS,"train_cases":24,
        "heldout_cases_per_arm":24,"steps_per_arm":STEPS,
        "combined_behavior_gate_without_gradient_eligibility":qualified,
        "combined_source_reciprocal":combined.1,
        "combined_generated_reciprocal":combined.2,
        "combined_second_presented":combined.3,
        "strict_zero_loss":zero.5,
        "strict_combined_loss":combined.5,
        "ordinary_zero_loss":zero.6,
        "ordinary_combined_loss":combined.6,
        "original_frozen_checkpoint_unchanged":true,
        "S21_TEST_unopened":true,"no_model_promoted":true}));
}
