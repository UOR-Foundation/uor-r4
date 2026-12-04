//! AR-008 frozen native per-row prediction-gradient geometry.
//! No optimizer steps, source address targets, or checkpoint writes.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_rotor_v4::{ButterflyV4Grad, ButterflyV4Model},
    prediction_competition::PredictionCreditMode,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn toks(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn find_one(haystack: &[u16], needle: &[u16]) -> usize {
    assert!(!needle.is_empty());
    let positions = haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, w)| (w == needle).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(positions.len(), 1, "ambiguous original source location");
    positions[0]
}
#[derive(Clone)]
struct Row {
    a: usize,
    sw: bool,
    rev: bool,
    actor: usize,
    ids: Vec<u16>,
    target: u16,
    source_steps: [usize; 2],
    first: usize,
}
fn row(t: &ByteBpeTokenizer, a: usize, sw: bool, rev: bool, actor: usize) -> Row {
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let text = text(a, actor, rev, sw);
    let encoded = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let ids = encoded
        .tokens
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let passage = toks(t, &format!(" {}", passage(a, rev, sw)));
    let source_end = 4 + passage.len();
    assert_eq!(&ids[4..source_end], passage);
    let actor_q = toks(t, &format!(" {}", ACTORS[2 * a + actor]));
    assert!(actor_q.len() >= 2);
    assert_eq!(
        actor_q.last(),
        toks(t, &format!(" {}", ACTORS[2 * a + 1 - actor])).last()
    );
    assert!(source_end + find_one(&ids[source_end..], &actor_q) + actor_q.len() <= ids.len());
    let source_steps = std::array::from_fn(|j| {
        let actor_in_passage = toks(t, &format!(" {}", ACTORS[2 * a + j]));
        let value = toks(t, &format!(" {}", VALUES[2 * a + (j ^ usize::from(sw))]));
        assert_eq!(value.len(), 1);
        let actor_start = 4 + find_one(&ids[4..source_end], &actor_in_passage);
        let value_start = 4 + find_one(&ids[4..source_end], &value);
        assert!(actor_start + actor_in_passage.len() < value_start);
        value_start
    });
    let target = toks(
        t,
        &format!(" {}", VALUES[2 * a + (actor ^ usize::from(sw))]),
    )[0];
    let first = if source_steps[0] < source_steps[1] {
        0
    } else {
        1
    };
    assert_eq!(first, usize::from(rev), "frozen physical source order");
    Row {
        a,
        sw,
        rev,
        actor,
        ids,
        target,
        source_steps,
        first,
    }
}
fn gvec(l: &uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad) -> Vec<i64> {
    l.b_in
        .iter()
        .chain(&l.diag_q12)
        .chain(&l.b_out)
        .copied()
        .collect()
}
#[derive(Clone)]
struct G {
    a: usize,
    sw: bool,
    rev: bool,
    actor: usize,
    target: u16,
    first: usize,
    wq: Vec<i64>,
    wk: Vec<i64>,
    loss: u64,
}
fn dot(a: &[i64], b: &[i64]) -> i128 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .try_fold(0i128, |acc, item| {
            acc.checked_add(item)
                .ok_or("gradient inner product overflow")
        })
        .unwrap()
}
fn norm(a: &[i64]) -> i128 {
    dot(a, a)
}
fn cosine(a: &[i64], b: &[i64]) -> Option<f64> {
    let aa = norm(a) as f64;
    let bb = norm(b) as f64;
    if aa == 0.0 || bb == 0.0 {
        None
    } else {
        Some(dot(a, b) as f64 / (aa * bb).sqrt())
    }
}
fn zeros(v: &[i64]) -> usize {
    v.iter().filter(|&&x| x == 0).count()
}
fn abs_sum(v: &[i64]) -> u128 {
    v.iter().map(|&x| u128::from(x.unsigned_abs())).sum()
}
fn run_row(m: &ButterflyV4Model, r: Row) -> G {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    grad.g_kv.as_mut().expect("original KV").trunk = true;
    let mut seq = r.ids.clone();
    seq.push(r.target);
    let mut mask = vec![0u8; seq.len()];
    *mask.last_mut().unwrap() = 1;
    let (loss, n, _evidence) = m
        .accumulate_sequence_grad_credit_mode_with_evidence(
            &seq,
            &mask,
            &mut grad,
            PredictionCreditMode::CopyOnly,
        )
        .unwrap();
    assert_eq!(n, 1);
    let kv = grad.g_kv.as_ref().unwrap();
    let wq = gvec(&kv.wq);
    let wk = gvec(&kv.wk);
    assert_eq!(wq.len(), wk.len());
    assert!(!wq.is_empty());
    let q_n = norm(&wq);
    let k_n = norm(&wk);
    println!(
        "{}",
        json!({"stage":"gradient","article":r.a,"swap":r.sw,
    "reverse":r.rev,"actor":r.actor,"correct_target":r.target,
    "physical_first_actor":r.first,"source_steps":r.source_steps,
    "prefix_sha256":sha(&r.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
    "native_next_bpe_loss":loss,"supervised_positions":n,
    "wq_gradient":wq,"wk_gradient":wk,
    "wq_norm2":q_n.to_string(),"wk_norm2":k_n.to_string(),
    "wq_nonzero":wq.len()-zeros(&wq),"wk_nonzero":wk.len()-zeros(&wk),
    "wq_l1":abs_sum(&wq).to_string(),"wk_l1":abs_sum(&wk).to_string(),
    "no_source_address_loss":true,"original_weights_unchanged":true})
    );
    G {
        a: r.a,
        sw: r.sw,
        rev: r.rev,
        actor: r.actor,
        target: r.target,
        first: r.first,
        wq,
        wk,
        loss,
    }
}
fn get(gs: &[G], a: usize, sw: bool, rev: bool, actor: usize) -> &G {
    let candidates = gs
        .iter()
        .filter(|r| r.a == a && r.sw == sw && r.rev == rev && r.actor == actor)
        .collect::<Vec<_>>();
    assert_eq!(candidates.len(), 1);
    candidates[0]
}
fn pair(_gs: &[G], family: &str, left: &G, right: &G) {
    assert_eq!(left.a, right.a);
    let target_equal = left.target == right.target;
    let physical_equal = left.first == right.first;
    let same_actor = left.actor == right.actor;
    let qw = dot(&left.wq, &right.wq);
    let kw = dot(&left.wk, &right.wk);
    println!(
        "{}",
        json!({"stage":"pair","family":family,
   "article":left.a,
   "left":[left.sw,left.rev,left.actor],
   "right":[right.sw,right.rev,right.actor],
   "target_equal":target_equal,"same_actor":same_actor,
   "same_physical_fact_order":physical_equal,
   "wq_dot":qw.to_string(),"wk_dot":kw.to_string(),
   "wq_norm2":[norm(&left.wq).to_string(),norm(&right.wq).to_string()],
   "wk_norm2":[norm(&left.wk).to_string(),norm(&right.wk).to_string()],
   "wq_cosine":cosine(&left.wq,&right.wq),
   "wk_cosine":cosine(&left.wk,&right.wk)})
    );
}
fn contrast_summary(gs: &[G], family: &str, pairs: &[(&G, &G)]) {
    assert_eq!(pairs.len(), 12);
    let mut cq = Vec::new();
    let mut ck = Vec::new();
    let mut qp = 0usize;
    let mut kp = 0usize;
    for &(a, b) in pairs {
        let q = cosine(&a.wq, &b.wq).unwrap();
        let k = cosine(&a.wk, &b.wk).unwrap();
        cq.push(q);
        ck.push(k);
        qp += usize::from(dot(&a.wq, &b.wq) > 0);
        kp += usize::from(dot(&a.wk, &b.wk) > 0);
        pair(gs, family, a, b);
    }
    cq.sort_by(f64::total_cmp);
    ck.sort_by(f64::total_cmp);
    let mean = |xs: &[f64]| xs.iter().sum::<f64>() / xs.len() as f64;
    println!(
        "{}",
        json!({"stage":"family_summary","family":family,
  "n":12,"wq_positive_dots":qp,"wk_positive_dots":kp,
  "wq_cos_mean":mean(&cq),"wk_cos_mean":mean(&ck),
  "wq_cos_median":(cq[5]+cq[6])/2.0,"wk_cos_median":(ck[5]+ck[6])/2.0,
  "wq_cos_values_sorted":cq,"wk_cos_values_sorted":ck})
    );
}
fn aggregate(gs: &[G], physical_first: bool, param: &str) -> Vec<i64> {
    let template = if param == "wq" { &gs[0].wq } else { &gs[0].wk };
    let mut sum = vec![0i64; template.len()];
    let mut n = 0;
    for g in gs {
        if (g.actor == g.first) == physical_first {
            let src = if param == "wq" { &g.wq } else { &g.wk };
            for (dst, &v) in sum.iter_mut().zip(src) {
                *dst = dst
                    .checked_add(v)
                    .expect("aggregate original gradient coordinate overflow");
            }
            n += 1;
        }
    }
    assert_eq!(n, 12);
    sum
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR008 MODEL TOKENIZER");
    let model_bytes = fs::read(&args[1]).unwrap();
    let token_bytes = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&model_bytes), MODEL);
    assert_eq!(sha(&token_bytes), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(
        sha(&model.to_bytes()),
        MODEL,
        "original frozen model roundtrip"
    );
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&token_bytes).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar008/native-gradient-frame/1",
    "model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
    "articles":TRAIN,"original_train_examples":24,
    "excluded_gradient_heldout_articles":[1,4,5,6],
    "reserved_s21_test_opened":false,"no_checkpoint_written":true,
    "no_optimization_step":true,"no_gold_source_address_credit":true,
    "gradient_mode":"native next BPE CopyOnly",
    "pair_families":{"R":"same actor/target reversed passage order",
    "Q":"different actor/target identical passage",
    "V":"same actor different target swapped values",
    "T":"same target different actor and value association"}})
    );
    if let Ok(registered_case) = env::var("AR008_SINGLE_ROW") {
        assert_eq!(
            registered_case, "article0_swap0_reverse0_actor0",
            "only the exact preregistered deterministic replay row is permitted"
        );
        let _ = run_row(&model, row(&t, 0, false, false, 0));
        return;
    }
    let mut gs = Vec::new();
    for &a in &TRAIN {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    gs.push(run_row(&model, row(&t, a, sw, rev, actor)));
                }
            }
        }
    }
    assert_eq!(gs.len(), 24);
    let mut r = Vec::new();
    let mut q = Vec::new();
    let mut v = Vec::new();
    let mut t_pairs = Vec::new();
    for &a in &TRAIN {
        for sw in [false, true] {
            for actor in 0..2 {
                let left = get(&gs, a, sw, false, actor);
                let right = get(&gs, a, sw, true, actor);
                assert_eq!(left.target, right.target);
                assert_eq!(left.actor, right.actor);
                assert_ne!(left.first == left.actor, right.first == right.actor);
                r.push((left, right));
            }
            for rev in [false, true] {
                let left = get(&gs, a, sw, rev, 0);
                let right = get(&gs, a, sw, rev, 1);
                assert_ne!(left.target, right.target);
                q.push((left, right));
            }
        }
        for rev in [false, true] {
            for actor in 0..2 {
                let left = get(&gs, a, false, rev, actor);
                let right = get(&gs, a, true, rev, actor);
                assert_ne!(left.target, right.target);
                v.push((left, right));
            }
            for actor in 0..2 {
                let left = get(&gs, a, false, rev, actor);
                let right = get(&gs, a, true, rev, 1 - actor);
                assert_eq!(left.target, right.target);
                assert_ne!(left.actor, right.actor);
                t_pairs.push((left, right));
            }
        }
    }
    for (name, pairs) in [("R", &r), ("Q", &q), ("V", &v), ("T", &t_pairs)] {
        contrast_summary(&gs, name, pairs);
    }
    for parameter in ["wq", "wk"] {
        let first = aggregate(&gs, true, parameter);
        let second = aggregate(&gs, false, parameter);
        let mut common = Vec::with_capacity(first.len());
        let mut relation = Vec::with_capacity(first.len());
        for (&f, &s) in first.iter().zip(&second) {
            common.push(f.checked_add(s).unwrap());
            relation.push(f.checked_sub(s).unwrap());
        }
        let energy_ratio = if norm(&common) > 0 {
            Some((norm(&relation) as f64 / norm(&common) as f64).sqrt())
        } else {
            None
        };
        println!(
            "{}",
            json!({"stage":"physical_aggregate","parameter":parameter,
     "first_source_rows":12,"second_source_rows":12,
     "first_norm2":norm(&first).to_string(),
     "second_norm2":norm(&second).to_string(),
     "first_second_dot":dot(&first,&second).to_string(),
     "first_second_cosine":cosine(&first,&second),
     "common_norm2":norm(&common).to_string(),
     "contrast_norm2":norm(&relation).to_string(),
     "contrast_to_common_norm":energy_ratio,
     "first_source_aggregate":first,"second_source_aggregate":second})
        );
    }
    let train_loss: u64 = gs.iter().map(|g| g.loss).sum();
    let frozen_sha = sha(&model.to_bytes());
    assert_eq!(frozen_sha, MODEL);
    println!(
        "{}",
        json!({"stage":"summary","gradient_rows":24,"paired_contrasts":48,
    "total_native_next_bpe_loss":train_loss,
    "historical_exposed_train_only":true,
    "excluded_strict_gradient_heldout_untouched":true,
    "checkpoint_written":false,"model_unchanged_sha256":frozen_sha})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_signed_gradient_inner_products() {
        let a = [4i64, -6, 2];
        let b = [-3i64, 5, 1];
        assert_eq!(dot(&a, &b), -40);
        assert_eq!(norm(&a), 56);
        assert_eq!(cosine(&[1, 0], &[0, 1]), Some(0.0));
    }
    #[test]
    #[should_panic(expected = "ambiguous original source location")]
    fn duplicate_source_span_rejected() {
        find_one(&[1, 2, 1, 2], &[1, 2]);
    }
}
