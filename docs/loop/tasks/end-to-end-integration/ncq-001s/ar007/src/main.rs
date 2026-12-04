//! AR-005 | Native reader-writer frame and one-step next-BPE credit, frozen V4 baseline.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
    },
    prediction_competition::PredictionCreditMode,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const HELDOUT: [usize; 3] = [1, 4, 5];
const EXTRA: [usize; 1] = [6];
const ORDINARY: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];
fn hash(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn tokens(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&u| u16::try_from(u).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let matches = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, a)| (a == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(matches.len(), 1, "nonunique span");
    matches[0]
}
#[derive(Clone)]
struct Row {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    ids: Vec<u16>,
    source_end: usize,
    steps: [usize; 2],
    expected: u16,
}
fn row(t: &ByteBpeTokenizer, article: usize, swap: bool, reverse: bool, side: usize) -> Row {
    let message = text(article, side, reverse, swap);
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let encode = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &message,
    }]);
    assert_eq!(encode.special_token_occurrences, 0);
    let ids = encode
        .tokens
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source = tokens(t, &format!(" {}", passage(article, reverse, swap)));
    let source_end = 4 + source.len();
    assert_eq!(&ids[4..source_end], source);
    let steps = std::array::from_fn(|j| {
        let name = tokens(t, &format!(" {}", ACTORS[2 * article + j]));
        let value = tokens(
            t,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
        );
        assert_eq!(value.len(), 1);
        let actor_pos = 4 + one(&ids[4..source_end], &name);
        let step = 4 + one(&ids[4..source_end], &value);
        assert!(actor_pos + name.len() < step);
        step
    });
    assert_ne!(steps[0], steps[1]);
    let qactor = tokens(t, &format!(" {}", ACTORS[2 * article + side]));
    assert_eq!(
        qactor.last(),
        tokens(t, &format!(" {}", ACTORS[2 * article + 1 - side])).last()
    );
    let qactor_start = source_end + one(&ids[source_end..], &qactor);
    assert!(qactor_start + qactor.len() <= ids.len());
    let expected = tokens(
        t,
        &format!(" {}", VALUES[2 * article + (side ^ usize::from(swap))]),
    )[0];
    Row {
        article,
        swap,
        reverse,
        side,
        ids,
        source_end,
        steps,
        expected,
    }
}
fn rows(t: &ByteBpeTokenizer, arts: &[usize]) -> Vec<Row> {
    let mut out = Vec::new();
    for &a in arts {
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in 0..2 {
                    out.push(row(t, a, swap, reverse, side));
                }
            }
        }
    }
    out
}
fn dot(a: &[i32], b: &[i32]) -> i128 {
    assert_eq!(a.len(), b.len());
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn sub(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(&x, &y)| x - y).collect()
}
fn add(a: &[i32], b: &[i32]) -> Vec<i32> {
    a.iter().zip(b).map(|(&x, &y)| x + y).collect()
}
fn norm(a: &[i32]) -> f64 {
    (dot(a, a) as f64).sqrt()
}
fn cosine(a: &[i32], b: &[i32]) -> Option<f64> {
    let x = norm(a) * norm(b);
    if x > 0.0 {
        Some(dot(a, b) as f64 / x)
    } else {
        None
    }
}
#[derive(Clone)]
struct Observation {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    query: Vec<i32>,
    keys: [Vec<i32>; 2],
    scores: [i32; 2],
    norm: ([i128; 2], i128),
    predicted: u16,
    expected: u16,
    positive: [bool; 2],
    steps: [usize; 2],
    first: usize,
}
fn replay(
    model: &ButterflyV4Model,
    t: &ByteBpeTokenizer,
    r: &Row,
    arm: &str,
    panel: &str,
) -> Observation {
    let p = ButterflyV4Prepared::from_model(model).unwrap();
    let mut fast = p.new_session();
    let mut reference = model.new_session();
    let mut prev_writer_keys = [None::<Vec<i32>>, None::<Vec<i32>>];
    let mut predicted = 0u16;
    for (i, &v) in r.ids.iter().enumerate() {
        predicted = p.step_greedy(v, &mut fast).unwrap();
        let out = model.step(v, &mut reference).unwrap();
        assert_eq!(predicted, out.greedy_token);
        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(reference.carry, fast.carry);
        assert_eq!(reference.kv_mem, fast.kv_mem);
        for j in 0..2 {
            if i + 1 == r.steps[j] {
                prev_writer_keys[j] =
                    Some(fast.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec());
            }
        }
    }
    let cache = fast.kv_last.as_ref().unwrap();
    let q = cache.q_out[..KV_KEY_DIM].to_vec();
    let mem = &fast.kv_mem;
    let entries: [usize; 2] = std::array::from_fn(|j| {
        (mem.start..mem.keys.len())
            .find(|&e| mem.entry_step[e] == r.steps[j])
            .unwrap()
    });
    assert_ne!(entries[0], entries[1]);
    let keys: [Vec<i32>; 2] = std::array::from_fn(|j| {
        let k = mem.keys[entries[j]].to_vec();
        assert_eq!(prev_writer_keys[j].as_ref().unwrap(), &k);
        k
    });
    let scores: [i32; 2] = std::array::from_fn(|j| {
        let q64: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
        kv_score(q64, &mem.keys[entries[j]])
    });
    let positive: [bool; 2] = std::array::from_fn(|j| {
        cache
            .picked
            .iter()
            .zip(&cache.p)
            .any(|(&e, &w)| e == entries[j] && w > 0)
    });
    let first = if r.steps[0] < r.steps[1] { 0 } else { 1 };
    let n = (
        [dot(&keys[0], &keys[0]), dot(&keys[1], &keys[1])],
        dot(&q, &q),
    );
    println!(
        "{}",
        json!({"stage":"readout","arm":arm,"panel":panel,
  "article":r.article,"swap":r.swap,"reverse":r.reverse,"side":r.side,
  "prefix_len":r.ids.len(),"prefix_sha256":hash(&r.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
  "source_end":r.source_end,"actual_writer_steps":r.steps,"first_side":first,
  "query64":q,"physical_key0":keys[0],"physical_key1":keys[1],
  "source_native_scores":scores,"source_sparse_positive":positive,
  "expected":r.expected,"greedy":predicted,"query_norm2":n.1.to_string(),
  "key_norm2":[n.0[0].to_string(),n.0[1].to_string()],
  "reference_fast_parity_all_tokens":true})
    );
    Observation {
        article: r.article,
        swap: r.swap,
        reverse: r.reverse,
        side: r.side,
        query: q,
        keys,
        scores,
        norm: n,
        predicted,
        expected: r.expected,
        positive,
        steps: r.steps,
        first,
    }
}
fn pick<'a>(os: &'a [Observation], a: usize, sw: bool, rev: bool, side: usize) -> &'a Observation {
    let all = os
        .iter()
        .filter(|r| r.article == a && r.swap == sw && r.reverse == rev && r.side == side)
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 1);
    all[0]
}
fn panel_summary(obs: &[Observation], arm: &str, panel: &str, articles: &[usize]) {
    let mut first = 0;
    let mut actor_right = 0;
    let mut reciprocal = 0;
    let mut correct_first = 0;
    let mut correct_second = 0;
    let mut second_positive = 0;
    let mut aligned = 0;
    let mut dominance = 0;
    let mut absent = 0;
    let mut ratios = Vec::new();
    for &a in articles {
        for sw in [false, true] {
            for rev in [false, true] {
                let x = pick(obs, a, sw, rev, 0);
                let y = pick(obs, a, sw, rev, 1);
                assert_eq!(x.keys, y.keys);
                assert_eq!(x.steps, y.steps);
                assert_eq!(x.first, y.first);
                let dq = sub(&x.query, &y.query);
                let dk = sub(&x.keys[0], &x.keys[1]);
                let d = dot(&dq, &dk);
                let b = dot(&add(&x.query, &y.query), &dk);
                let quotient = if b == 0 {
                    None
                } else {
                    Some((d as f64 / b as f64).abs())
                };
                if let Some(q) = quotient {
                    ratios.push(q);
                } else {
                    absent += 1;
                }
                aligned += usize::from(d > 0);
                dominance += usize::from(d > 0 && d.abs() > b.abs());
                reciprocal += usize::from(x.scores[0] > x.scores[1] && y.scores[1] > y.scores[0]);
                for r in [x, y] {
                    first += usize::from(r.scores[r.first] > r.scores[1 - r.first]);
                    actor_right += usize::from(r.scores[r.side] > r.scores[1 - r.side]);
                    if r.side == r.first {
                        correct_first += usize::from(r.predicted == r.expected);
                    } else {
                        correct_second += usize::from(r.predicted == r.expected);
                        second_positive += usize::from(r.positive[r.side]);
                    }
                }
                println!(
                    "{}",
                    json!({"stage":"query_pair","arm":arm,"panel":panel,
     "article":a,"swap":sw,"reverse":rev,
     "writer_frame_key_difference":dk,"query_frame_actor_difference":dq,
     "raw_bias_two_B":b.to_string(),"raw_discrimination_two_D":d.to_string(),
     "raw_D_over_abs_B":quotient,"positive_identity_alignment":d>0,
     "discrimination_dominates":d>0&&d.abs()>b.abs(),
     "key_cosine":cosine(&x.keys[0],&x.keys[1]),
     "query_contrast_key_cosine":cosine(&dq,&dk),
     "source_0_scores":[x.scores[0],y.scores[0]],
     "source_1_scores":[x.scores[1],y.scores[1]],
     "native_reciprocal":x.scores[0]>x.scores[1]&&y.scores[1]>y.scores[0]})
                );
            }
        }
    }
    ratios.sort_by(f64::total_cmp);
    let median = if ratios.is_empty() {
        None
    } else {
        Some(if ratios.len() % 2 == 0 {
            (ratios[ratios.len() / 2 - 1] + ratios[ratios.len() / 2]) / 2.0
        } else {
            ratios[ratios.len() / 2]
        })
    };
    println!(
        "{}",
        json!({"stage":"panel_summary","arm":arm,"panel":panel,
  "articles":articles,"queries":obs.len(),"pairs":obs.len()/2,"first_source_wins":first,
  "correct_source_wins":actor_right,"correct_first_greedy":correct_first,
  "correct_second_greedy":correct_second,"second_source_positive":second_positive,
  "reciprocal_pairs":reciprocal,"positive_alignment_pairs":aligned,
  "discrimination_dominates_pairs":dominance,"finite_bias_pairs":ratios.len(),
  "zero_bias_pairs":absent,"median_abs_D_over_B":median})
    );
}
fn source_order_pairs(obs: &[Observation], arm: &str, panel: &str, arts: &[usize]) {
    let mut changes = 0;
    let mut count = 0;
    for &a in arts {
        for sw in [false, true] {
            for side in 0..2 {
                let normal = pick(obs, a, sw, false, side);
                let reversed = pick(obs, a, sw, true, side);
                assert_eq!(
                    normal.expected, reversed.expected,
                    "unchanged task relation"
                );
                let write_change = [
                    normal.keys[0] != reversed.keys[0],
                    normal.keys[1] != reversed.keys[1],
                ];
                let qchange = normal.query != reversed.query;
                changes += write_change.iter().filter(|&&b| b).count();
                count += 2;
                println!(
                    "{}",
                    json!({"stage":"order_counterfactual","arm":arm,"panel":panel,
    "article":a,"swap":sw,"side":side,"expected":normal.expected,
    "source_key0_changed":write_change[0],"source_key1_changed":write_change[1],
    "query_changed":qchange,"normal_source_scores":normal.scores,
    "reversed_source_scores":reversed.scores,
    "original_key0_norm2":normal.norm.0[0].to_string(),
    "reversed_key0_norm2":reversed.norm.0[0].to_string(),
    "original_key1_norm2":normal.norm.0[1].to_string(),
    "reversed_key1_norm2":reversed.norm.0[1].to_string(),
    "normal_steps":normal.steps,"reversed_steps":reversed.steps})
                );
            }
        }
    }
    println!(
        "{}",
        json!({"stage":"order_summary","arm":arm,"panel":panel,
  "source_keys_changed":changes,"source_keys_compared":count})
    );
}
fn gradient(
    model: &ButterflyV4Model,
    rows: &[Row],
    mode: PredictionCreditMode,
) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(model);
    g.g_kv.as_mut().unwrap().trunk = true;
    let mut total = 0;
    for r in rows {
        let mut ts = r.ids.clone();
        ts.push(r.expected);
        let mut mask = vec![0u8; ts.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n, _) = model
            .accumulate_sequence_grad_credit_mode_with_evidence(&ts, &mask, &mut g, mode)
            .unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    (g, total)
}
fn grad_norm(g: &ButterflyV4Grad) -> Value {
    let k = g.g_kv.as_ref().unwrap();
    let stats = |lin: &uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad| {
        let parts = lin
            .b_in
            .iter()
            .chain(&lin.diag_q12)
            .chain(&lin.b_out)
            .copied()
            .collect::<Vec<_>>();
        let nonzero = parts.iter().filter(|&&v| v != 0).count();
        let l1 = parts
            .iter()
            .fold(0u128, |a, &b| a + u128::from(b.unsigned_abs()));
        (nonzero, l1)
    };
    let (qn, ql) = stats(&k.wq);
    let (kn, kl) = stats(&k.wk);
    json!({"wq_nonzero":qn,"wk_nonzero":kn,
       "wq_abs_sum":ql.to_string(),"wk_abs_sum":kl.to_string(),
       "wq_len":k.wq.b_in.len()+k.wq.diag_q12.len()+k.wq.b_out.len(),
       "wk_len":k.wk.b_in.len()+k.wk.diag_q12.len()+k.wk.b_out.len()})
}
fn ordinary_loss(model: &ButterflyV4Model, t: &ByteBpeTokenizer) -> u64 {
    let mut total = 0;
    for &sentence in &ORDINARY {
        let v = tokens(t, sentence);
        assert!(v.len() > 3);
        let mut mask = vec![0u8; v.len()];
        *mask.last_mut().unwrap() = 1;
        let mut g = ButterflyV4Grad::zeros_for(model);
        let (loss, n) = model.accumulate_sequence_grad(&v, &mask, &mut g).unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    total
}
fn compare_model(a: &ButterflyV4Model, b: &ButterflyV4Model) -> Value {
    assert_eq!(a.cfg, b.cfg);
    assert_eq!(a.vocab_perm, b.vocab_perm);
    let before = a.kv.as_ref().unwrap();
    let after = b.kv.as_ref().unwrap();
    let mut changed = 0usize;
    let count = |a: &[i16], b: &[i16]| a.iter().zip(b).filter(|(x, y)| x != y).count();
    for (u, v) in [(&before.wq, &after.wq), (&before.wk, &after.wk)] {
        changed += count(&u.b_in.shears, &v.b_in.shears);
        changed += count(&u.diag_q12, &v.diag_q12);
        changed += count(&u.b_out.shears, &v.b_out.shears);
    }
    let mut original = b.clone();
    original.step = a.step;
    let original_k = original.kv.as_mut().unwrap();
    original_k.wq = before.wq.clone();
    original_k.wk = before.wk.clone();
    assert_eq!(
        &original, a,
        "only WQ/WK may change other than optimizer step"
    );
    json!({"wq_wk_coordinates_changed":changed,
       "non_wq_wk_state_unchanged":true,
       "original_model_unchanged":true,"updated_model_not_saved":true})
}
// AR-007 registered directional credit diagnostic, using original integer native score.
fn pair_stats(
    obs: &[Observation],
    arm: &str,
    panel: &str,
    articles: &[usize],
    frozen: Option<&[Observation]>,
) {
    let mut margin_improved = 0usize;
    let mut margin_degraded = 0usize;
    let mut positive_improved = 0usize;
    let mut unchanged = 0usize;
    let mut second_margin_improved = 0usize;
    let mut first_margin_improved = 0usize;
    let mut heldout_good = 0usize;
    let mut reciprocal = 0usize;
    for &a in articles {
        for sw in [false, true] {
            for rev in [false, true] {
                let x = pick(obs, a, sw, rev, 0);
                let y = pick(obs, a, sw, rev, 1);
                let dk = sub(&x.keys[0], &x.keys[1]);
                let b = dot(&add(&x.query, &y.query), &dk);
                let d = dot(&sub(&x.query, &y.query), &dk);
                // Exactly twice the raw actor-specific reciprocal feasibility margin.
                let m = d - b.abs();
                let mut original = None;
                if let Some(base) = frozen {
                    let p = pick(base, a, sw, rev, 0);
                    let q = pick(base, a, sw, rev, 1);
                    let original_dk = sub(&p.keys[0], &p.keys[1]);
                    let before_b = dot(&add(&p.query, &q.query), &original_dk);
                    let before_d = dot(&sub(&p.query, &q.query), &original_dk);
                    let prev = before_d - before_b.abs();
                    original = Some(prev);
                    if m > prev {
                        margin_improved += 1;
                    } else if m < prev {
                        margin_degraded += 1;
                    } else {
                        unchanged += 1;
                    }
                    if m > 0 && prev <= 0 {
                        positive_improved += 1;
                    }
                }
                for actor in [x, y] {
                    let signed = if actor.side == 0 {
                        i128::from(actor.scores[0] - actor.scores[1])
                    } else {
                        i128::from(actor.scores[1] - actor.scores[0])
                    };
                    heldout_good += usize::from(signed > 0);
                    if let Some(base) = frozen {
                        let old = pick(base, a, sw, rev, actor.side);
                        let prev = if old.side == 0 {
                            i128::from(old.scores[0] - old.scores[1])
                        } else {
                            i128::from(old.scores[1] - old.scores[0])
                        };
                        if signed > prev {
                            if actor.side == actor.first {
                                first_margin_improved += 1;
                            } else {
                                second_margin_improved += 1;
                            }
                        }
                    }
                }
                reciprocal += usize::from(x.scores[0] > x.scores[1] && y.scores[1] > y.scores[0]);
                println!(
                    "{}",
                    json!({"stage":"pair_margin","arm":arm,"panel":panel,
          "article":a,"swap":sw,"reverse":rev,
          "raw_bias_two_B":b.to_string(),"raw_discrimination_two_D":d.to_string(),
          "raw_reciprocal_margin_two":m.to_string(),
          "frozen_reciprocal_margin_two":original.map(|v|v.to_string()),
          "native_source_margin_actor0":x.scores[0]-x.scores[1],
          "native_source_margin_actor1":y.scores[1]-y.scores[0],
          "real_reciprocal":x.scores[0]>x.scores[1]&&y.scores[1]>y.scores[0]})
                );
            }
        }
    }
    println!(
        "{}",
        json!({"stage":"margin_summary","arm":arm,"panel":panel,
      "episodes":obs.len()/2,"raw_reciprocal_margin_improved":margin_improved,
      "raw_reciprocal_margin_degraded":margin_degraded,
      "raw_reciprocal_margin_unchanged":unchanged,
      "raw_margin_new_positive":positive_improved,
      "native_second_source_margin_improved":second_margin_improved,
      "native_first_source_margin_improved":first_margin_improved,
      "native_correct_source_queries":heldout_good,"native_reciprocal_pairs":reciprocal})
    );
}
fn ordinary16_loss(model: &ButterflyV4Model, tok: &ByteBpeTokenizer) -> u64 {
    const ADD: [&str; 12] = [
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
    let mut total = ordinary_loss(model, tok);
    for s in ADD {
        let ts = tokens(tok, s);
        assert!(ts.len() > 3 && ts.len() < 128);
        let mut mask = vec![0u8; ts.len()];
        *mask.last_mut().unwrap() = 1;
        let mut g = ButterflyV4Grad::zeros_for(model);
        let (loss, n) = model.accumulate_sequence_grad(&ts, &mask, &mut g).unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    total
}
fn avg_gradient(g: &mut ButterflyV4Grad, len: i64) {
    assert!(len > 0);
    let kv = g.g_kv.as_mut().unwrap();
    for lin in [&mut kv.wq, &mut kv.wk] {
        for x in lin
            .b_in
            .iter_mut()
            .chain(lin.diag_q12.iter_mut())
            .chain(lin.b_out.iter_mut())
        {
            *x /= len;
        }
    }
}
fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR007 MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(hash(&mb), MODEL);
    assert_eq!(hash(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(hash(&model.to_bytes()), MODEL);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let train = rows(&tok, &TRAIN);
    let held = rows(&tok, &HELDOUT);
    let extra = rows(&tok, &EXTRA);
    assert_eq!((train.len(), held.len(), extra.len()), (24, 24, 8));
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar007/predictive-relational-credit/1",
      "checkpoint_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
      "training_articles":TRAIN,"heldout_articles":HELDOUT,"extra_articles":EXTRA,
      "historical_exposed_actor_fixtures":true,"s21_test_opened":false,
      "native_next_bpe_only":true,"source_address_training":false,"no_checkpoint_saved":true,
      "training_arm_sizes":[24,12,12],"seed":7,"optimizer_steps":1,
      "lr_q8":512,"wd_shift":20,"eps":16})
    );
    let panels = [
        ("train24", &train, TRAIN.as_slice()),
        ("strict_heldout24", &held, HELDOUT.as_slice()),
        ("extra8", &extra, EXTRA.as_slice()),
    ];
    let mut frozen_panels = Vec::new();
    for (panel, rows, arts) in panels {
        let obs = rows
            .iter()
            .map(|r| replay(&model, &tok, r, "frozen", panel))
            .collect::<Vec<_>>();
        panel_summary(&obs, "frozen", panel, arts);
        pair_stats(&obs, "frozen", panel, arts, None);
        frozen_panels.push(obs);
    }
    let ordinary4 = ordinary_loss(&model, &tok);
    let ordinary16 = ordinary16_loss(&model, &tok);
    println!(
        "{}",
        json!({"stage":"original_ordinary","ordinary4_loss":ordinary4,
       "ordinary16_loss":ordinary16})
    );
    let first = train
        .iter()
        .filter(|r| r.side == usize::from(r.reverse))
        .cloned()
        .collect::<Vec<_>>();
    let second = train
        .iter()
        .filter(|r| r.side != usize::from(r.reverse))
        .cloned()
        .collect::<Vec<_>>();
    assert_eq!((first.len(), second.len()), (12, 12));
    let arms = [
        ("balanced24", &train),
        ("first12", &first),
        ("second12", &second),
    ];
    for (arm, train_rows) in arms {
        let (mut g, loss) = gradient(&model, train_rows, PredictionCreditMode::CopyOnly);
        let credit = grad_norm(&g);
        avg_gradient(&mut g, train_rows.len() as i64);
        let normalized = grad_norm(&g);
        let mut fitted = model.clone();
        let mut moments = ButterflyV4AdamState::zeros_for(&model);
        fitted
            .apply_research_source_wq_wk_step(
                g.g_kv.as_ref().unwrap(),
                moments.kv.as_mut().unwrap(),
                512,
                20,
                16,
                7,
            )
            .unwrap();
        assert_eq!(hash(&model.to_bytes()), MODEL);
        let changes = compare_model(&model, &fitted);
        println!(
            "{}",
            json!({"stage":"credit","arm":arm,"train_rows":train_rows.len(),
        "native_next_bpe_loss":loss,"raw_gradient":credit,"mean_gradient":normalized,
        "parameter_change":changes,"source_address_training":false})
        );
        for (panel, rs, arts) in panels {
            let obs = rs
                .iter()
                .map(|r| replay(&fitted, &tok, r, arm, panel))
                .collect::<Vec<_>>();
            panel_summary(&obs, arm, panel, arts);
            let idx = match panel {
                "train24" => 0,
                "strict_heldout24" => 1,
                "extra8" => 2,
                _ => unreachable!(),
            };
            pair_stats(&obs, arm, panel, arts, Some(&frozen_panels[idx]));
        }
        let loss4 = ordinary_loss(&fitted, &tok);
        let loss16 = ordinary16_loss(&fitted, &tok);
        println!(
            "{}",
            json!({"stage":"ordinary","arm":arm,
        "baseline4":ordinary4,"updated4":loss4,"nondegrading4":loss4<=ordinary4,
        "baseline16":ordinary16,"updated16":loss16,"nondegrading16":loss16<=ordinary16,
        "checkpoint_saved":false})
        );
    }
}
fn main() {
    run()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_pair_margin_symmetry() {
        let k0 = [4, 1];
        let k1 = [2, 3];
        let q0 = [1, 2];
        let q1 = [3, 4];
        let dk = sub(&k0, &k1);
        let dq = sub(&q0, &q1);
        let b = dot(&add(&q0, &q1), &dk);
        let d = dot(&dq, &dk);
        assert_eq!(b + d, 2 * dot(&q0, &dk));
        assert_eq!(b - d, 2 * dot(&q1, &dk));
    }
    #[test]
    #[should_panic(expected = "nonunique span")]
    fn no_ambiguous_source() {
        one(&[1, 2, 1, 2], &[1, 2]);
    }
}
