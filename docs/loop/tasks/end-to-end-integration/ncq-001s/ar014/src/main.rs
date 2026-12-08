//! AR-014 original next-BPE native coarse/copy credit, one scoped step, no source labels.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
    },
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
const EXTRA: [usize; 1] = [6];
const ORIGINAL_ORDINARY: [&str; 16] = [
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
fn sha(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn token_ids(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let m = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, w)| (w == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(m.len(), 1, "physical source actor/value span not unique");
    m[0]
}
struct Row {
    a: usize,
    swap: bool,
    rev: bool,
    side: usize,
    ids: Vec<u16>,
    steps: [usize; 2],
    target: u16,
}
fn row(t: &ByteBpeTokenizer, a: usize, swap: bool, rev: bool, side: usize) -> Row {
    let p = DialogueProtocol::literal_roles_v2(t).unwrap();
    let msg = text(a, side, rev, swap);
    let enc = p.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &msg,
    }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let ids = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let pass = token_ids(t, &format!(" {}", passage(a, rev, swap)));
    let boundary = 4 + pass.len();
    assert_eq!(&ids[4..boundary], pass);
    let steps = std::array::from_fn(|j| {
        let actor = token_ids(t, &format!(" {}", ACTORS[2 * a + j]));
        let value = token_ids(t, &format!(" {}", VALUES[2 * a + (j ^ usize::from(swap))]));
        assert_eq!(value.len(), 1);
        let actor_step = 4 + one(&ids[4..boundary], &actor);
        let value_step = 4 + one(&ids[4..boundary], &value);
        assert!(actor_step + actor.len() < value_step);
        value_step
    });
    assert_ne!(steps[0], steps[1]);
    let expected = token_ids(
        t,
        &format!(" {}", VALUES[2 * a + (side ^ usize::from(swap))]),
    )[0];
    Row {
        a,
        swap,
        rev,
        side,
        ids,
        steps,
        target: expected,
    }
}
fn train_rows(t: &ByteBpeTokenizer) -> Vec<Row> {
    let mut out = Vec::new();
    for &a in &TRAIN {
        for swap in [false, true] {
            for rev in [false, true] {
                for side in 0..2 {
                    out.push(row(t, a, swap, rev, side));
                }
            }
        }
    }
    assert_eq!(out.len(), 24);
    out
}
fn sum_gradients(model: &ButterflyV4Model, rows: &[Row]) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(model);
    let mut loss = 0u64;
    for r in rows {
        let mut tokens = r.ids.clone();
        tokens.push(r.target);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let mut one = ButterflyV4Grad::zeros_for(model);
        let (l, n) = model
            .accumulate_sequence_grad(&tokens, &mask, &mut one)
            .unwrap();
        assert_eq!(n, 1);
        loss = loss.checked_add(l).unwrap();
        for (dst, src) in g.g_coarse_centroids.iter_mut().zip(one.g_coarse_centroids) {
            *dst = dst.checked_add(src).unwrap();
        }
        let d = g.g_kv.as_mut().unwrap();
        let s = one.g_kv.unwrap();
        for (target, src) in [(&mut d.copy_w, s.copy_w), (&mut d.copy_b, s.copy_b)] {
            assert_eq!(target.len(), src.len());
            for (x, y) in target.iter_mut().zip(src) {
                *x = x.checked_add(y).unwrap();
            }
        }
        assert_eq!(d.copy_w_x.len(), s.copy_w_x.len());
        for (x, y) in d.copy_w_x.iter_mut().zip(s.copy_w_x) {
            for (dst, val) in x.iter_mut().zip(y) {
                *dst = dst.checked_add(val).unwrap();
            }
        }
        for (x, y) in d.copy_b_x.iter_mut().zip(s.copy_b_x) {
            for (dst, val) in x.iter_mut().zip(y) {
                *dst = dst.checked_add(val).unwrap();
            }
        }
    }
    assert_eq!(rows.len(), 24);
    for x in &mut g.g_coarse_centroids {
        *x /= 24;
    }
    let kv = g.g_kv.as_mut().unwrap();
    for x in kv.copy_w.iter_mut().chain(kv.copy_b.iter_mut()) {
        *x /= 24;
    }
    for v in kv.copy_w_x.iter_mut().chain(kv.copy_b_x.iter_mut()) {
        for x in v {
            *x /= 24;
        }
    }
    (g, loss)
}
fn count_diff(a: &[i16], b: &[i16]) -> usize {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).filter(|(x, y)| x != y).count()
}
fn avg_stats(x: &[i64]) -> (usize, String) {
    (
        x.iter().filter(|&&v| v != 0).count(),
        x.iter()
            .fold(0u128, |s, &v| s + u128::from(v.unsigned_abs()))
            .to_string(),
    )
}
fn fit(orig: &ButterflyV4Model, grad: &ButterflyV4Grad, mode: u8) -> ButterflyV4Model {
    let mut fitted = orig.clone();
    let mut state = ButterflyV4AdamState::zeros_for(orig);
    fitted
        .apply_research_coarse_copy_credit_step(grad, &mut state, mode, 512, 20, 16, 9)
        .unwrap();
    assert_eq!(fitted.step, orig.step + 1);
    assert_eq!(fitted.cfg, orig.cfg);
    let mut canonical = fitted.clone();
    canonical.step = orig.step;
    if mode == 0 {
        let n = count_diff(&orig.coarse_centroids, &fitted.coarse_centroids);
        assert!(n > 0, "coarse credit must move native i16 parameters");
        canonical.coarse_centroids = orig.coarse_centroids.clone();
        assert_eq!(
            canonical.to_bytes(),
            orig.to_bytes(),
            "coarse slice must preserve every other parameter"
        );
        println!(
            "{}",
            json!({"stage":"updated_slice","arm":"coarse_only",
     "coarse_i16_coordinates_changed":n,"copy_gate_coordinates_changed":0,
     "all_other_model_bytes_unchanged":true,"original_serialized_model_unchanged":true,
     "optimizer_steps":1,"trained_checkpoint_saved":false})
        );
    } else {
        let before = orig.kv.as_ref().unwrap().copy.as_ref().unwrap();
        let after = fitted.kv.as_ref().unwrap().copy.as_ref().unwrap();
        let n = count_diff(&before.w, &after.w) + count_diff(&before.b_q14, &after.b_q14);
        assert!(n > 0, "copy gate credit must move native i16 parameters");
        canonical.kv.as_mut().unwrap().copy = orig.kv.as_ref().unwrap().copy.clone();
        assert_eq!(
            canonical.to_bytes(),
            orig.to_bytes(),
            "copy-gate slice must preserve every other parameter"
        );
        println!(
            "{}",
            json!({"stage":"updated_slice","arm":"copy_gate_only",
    "coarse_i16_coordinates_changed":0,"copy_gate_coordinates_changed":n,
    "all_other_model_bytes_unchanged":true,"original_serialized_model_unchanged":true,
    "optimizer_steps":1,"trained_checkpoint_saved":false})
        );
    }
    assert_eq!(sha(&orig.to_bytes()), MODEL);
    fitted
}
fn evaluate(
    model: &ButterflyV4Model,
    t: &ByteBpeTokenizer,
    arm: &str,
    panel: &str,
    articles: &[usize],
) {
    let prepared = ButterflyV4Prepared::from_model(model).unwrap();
    let single = env::var("AR014_SINGLE_ROW").ok();
    if let Some(v) = &single {
        assert_eq!(v, "train_article0_swap0_reverse0_side0");
    }
    let mut total = 0usize;
    for &a in articles {
        for swap in [false, true] {
            for rev in [false, true] {
                for side in 0..2 {
                    if single.is_some()
                        && !(panel == "train24" && a == 0 && !swap && !rev && side == 0)
                    {
                        continue;
                    }
                    let r = row(t, a, swap, rev, side);
                    let mut s = model.new_session();
                    let mut fast = prepared.new_session();
                    let mut prev = [None::<Vec<i32>>, None::<Vec<i32>>];
                    for (i, &token) in r.ids.iter().enumerate() {
                        let original = model.step(token, &mut s).unwrap();
                        let accelerated = prepared.step_greedy(token, &mut fast).unwrap();
                        assert_eq!(original.greedy_token, accelerated);
                        assert_eq!(original.hidden_coarse_q15, fast.last_hidden_coarse_q15());
                        assert_eq!(original.hidden_fine_q15, fast.last_hidden_fine_q15());
                        assert_eq!(s.carry, fast.carry);
                        assert_eq!(s.kv_mem, fast.kv_mem);
                        for j in 0..2 {
                            if i + 1 == r.steps[j] {
                                prev[j] = Some(
                                    fast.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec(),
                                );
                            }
                        }
                    }
                    let entries: [usize; 2] = std::array::from_fn(|j| {
                        (s.kv_mem.start..s.kv_mem.keys.len())
                            .find(|&e| s.kv_mem.entry_step[e] == r.steps[j])
                            .unwrap()
                    });
                    let original_keys = std::array::from_fn::<_, 2, _>(|j| {
                        let k = s.kv_mem.keys[entries[j]].to_vec();
                        assert_eq!(&k, prev[j].as_ref().unwrap());
                        k
                    });
                    let q = fast.kv_last.as_ref().unwrap().q_out[..KV_KEY_DIM].to_vec();
                    let query: &[i32; KV_KEY_DIM] = q.as_slice().try_into().unwrap();
                    let src = [
                        kv_score(query, &s.kv_mem.keys[entries[0]]),
                        kv_score(query, &s.kv_mem.keys[entries[1]]),
                    ];
                    let first = if r.steps[0] < r.steps[1] { 0 } else { 1 };
                    let source_pos = [0, 1].map(|j| {
                        fast.kv_last
                            .as_ref()
                            .unwrap()
                            .picked
                            .iter()
                            .zip(&fast.kv_last.as_ref().unwrap().p)
                            .any(|(&e, &w)| e == entries[j] && w > 0)
                    });
                    let before_s = {
                        let mut cur = model.new_session();
                        for &token in r.ids.iter().take(r.ids.len() - 1) {
                            model.step(token, &mut cur).unwrap();
                        }
                        cur
                    };
                    let trace = model
                        .research_native_copy_output_trace(*r.ids.last().unwrap(), &before_s, None)
                        .unwrap();
                    let target_c = usize::from(model.vocab_perm[usize::from(r.target)]) / 64;
                    assert_eq!(
                        trace.actual_greedy,
                        prepared
                            .step_greedy(*r.ids.last().unwrap(), &mut {
                                let mut st = prepared.new_session();
                                for &v in r.ids.iter().take(r.ids.len() - 1) {
                                    prepared.step_greedy(v, &mut st).unwrap();
                                }
                                st
                            })
                            .unwrap()
                    );
                    let vote = trace
                        .heads
                        .iter()
                        .flat_map(|head| {
                            head.actual_voted_entries
                                .iter()
                                .map(move |v| (head.gate_q15, *v))
                        })
                        .any(|(g, (e, _, tok, _, w))| {
                            e == entries[side] && tok == r.target && g > 0 && w > 0
                        });
                    let loss = {
                        let mut mutable = before_s.clone();
                        let obs = model
                            .research_native_target_loss_probe(
                                *r.ids.last().unwrap(),
                                r.target,
                                &mut mutable,
                            )
                            .unwrap();
                        assert_eq!(
                            obs.head0_scores
                                .iter()
                                .find(|&&(e, _)| e == entries[0])
                                .unwrap()
                                .1,
                            src[0]
                        );
                        obs.loss
                    };
                    println!(
                        "{}",
                        json!({"stage":"actor_eval","arm":arm,"panel":panel,"article":a,
      "swap":swap,"reverse":rev,"actor":side,"expected":r.target,
      "actual_native_greedy":trace.actual_greedy,
      "correct_generated_next_bpe":trace.actual_greedy==r.target,
      "source_steps":r.steps,"source_entries":entries,"first_physical_actor":first,
      "source_scores":src,"source_keys":original_keys,
      "native_query64":q,"correct_source_sparse_positive":source_pos[side],
      "correct_source_copy_vote":vote,"copy_gates":trace.gates,
      "target_coarse":target_c,"native_chosen_coarse":trace.choices[1].coarse,
      "target_mixed_coarse":trace.mixed_coarse[target_c],
      "top_mixed_coarse":trace.mixed_coarse[trace.choices[1].coarse],
      "copy_changes_generated":trace.choices[0].generated!=trace.actual_greedy,
      "native_next_bpe_loss":loss,"per_token_reference_fast_parity":true})
                    );
                    total += 1;
                }
            }
        }
    }
    assert_eq!(
        total,
        if single.is_some() {
            usize::from(panel == "train24")
        } else {
            articles.len() * 8
        }
    );
}
fn ordinary(model: &ButterflyV4Model, t: &ByteBpeTokenizer, arm: &str) {
    let prepared = ButterflyV4Prepared::from_model(model).unwrap();
    let mut aggregate = 0u64;
    for (j, &sentence) in ORIGINAL_ORDINARY.iter().enumerate() {
        let ids = token_ids(t, sentence);
        assert!(ids.len() > 3);
        let mut mask = vec![0u8; ids.len()];
        *mask.last_mut().unwrap() = 1;
        let mut g = ButterflyV4Grad::zeros_for(model);
        let (loss, n) = model.accumulate_sequence_grad(&ids, &mask, &mut g).unwrap();
        assert_eq!(n, 1);
        let mut reference = model.new_session();
        let mut fast = prepared.new_session();
        let mut generated = 0u16;
        for &v in ids.iter().take(ids.len() - 1) {
            generated = model.step(v, &mut reference).unwrap().greedy_token;
            assert_eq!(generated, prepared.step_greedy(v, &mut fast).unwrap());
        }
        aggregate += loss;
        println!(
            "{}",
            json!({"stage":"ordinary_eval","arm":arm,"ordinary_index":j,
    "native_loss":loss,"correct_next_bpe":generated==*ids.last().unwrap(),
    "native_generated":generated,"target":*ids.last().unwrap(),
    "original_fast_reference_parity":true})
        );
    }
    println!(
        "{}",
        json!({"stage":"ordinary_summary","arm":arm,
  "ordinary4_loss":"from_per_row","ordinary16_loss":aggregate})
    );
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR014 FROZEN_MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let frozen = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&frozen.to_bytes()), MODEL);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar014/native-coarse-copy-credit/1",
  "original_model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
  "historical_train_articles":TRAIN,"gradient_unseen_not_fresh_articles":STRICT,
  "historical_extra_article":EXTRA,"S21_test_sealed":true,
  "optimizer_arms":["frozen","coarse_only","copy_gate_only"],
  "native_next_bpe_training_only":true,"one_step_each":true,
  "lr_q8":512,"wd_shift":20,"eps":16,"seed":9,
  "no_gold_source_addresses":true,"no_checkpoint_saved":true})
    );
    let rows = train_rows(&tok);
    let (gradient, original_loss) = sum_gradients(&frozen, &rows);
    let coarse = avg_stats(&gradient.g_coarse_centroids);
    let copy = gradient.g_kv.as_ref().unwrap();
    let copy_w = avg_stats(&copy.copy_w);
    let copy_b = avg_stats(&copy.copy_b);
    println!(
        "{}",
        json!({"stage":"credit","train_rows":24,"original_next_bpe_loss":original_loss,
  "coarse_nonzero":coarse.0,"coarse_l1":coarse.1,
  "copy_weight_nonzero":copy_w.0,"copy_weight_l1":copy_w.1,
  "copy_bias_nonzero":copy_b.0,"copy_bias_l1":copy_b.1,
  "prediction_only":true,"source_address_target":false})
    );
    let coarse_model = fit(&frozen, &gradient, 0);
    let gate_model = fit(&frozen, &gradient, 1);
    for (name, m) in [
        ("frozen", &frozen),
        ("coarse_only", &coarse_model),
        ("copy_gate_only", &gate_model),
    ] {
        for (p, articles) in [
            ("train24", TRAIN.as_slice()),
            ("strict24", STRICT.as_slice()),
            ("extra8", EXTRA.as_slice()),
        ] {
            evaluate(m, &tok, name, p, articles);
        }
        if env::var("AR014_SINGLE_ROW").is_err() {
            ordinary(m, &tok, name);
        }
    }
    assert_eq!(sha(&frozen.to_bytes()), MODEL);
    println!(
        "{}",
        json!({"stage":"summary","model_frozen_original_sha":MODEL,
  "total_train":24,"strict_not_trained":24,"extra_not_trained":8,
  "ordinary_rows":16,"trained_production_checkpoint_saved":false,
  "S21_test_opened":false,"no_source_address_supervision":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn source_span_unique() {
        assert_eq!(one(&[1, 2, 3, 4], &[2, 3]), 1);
    }
    #[test]
    #[should_panic(expected = "physical source actor/value span not unique")]
    fn duplicate_source_refusal() {
        one(&[1, 2, 1, 2], &[1, 2]);
    }
}
