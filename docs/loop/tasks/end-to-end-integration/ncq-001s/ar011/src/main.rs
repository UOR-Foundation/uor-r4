//! AR-011 native original next-BPE frame-selection loss reachability.
//! Frozen reference full KV read including every rival, sparsemax, cursor and copy.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::{quat_mul_q15, Q15_ONE},
    butterfly_rotor_v4::{ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const Q8: [[i32; 4]; 8] = [
    [Q15_ONE, 0, 0, 0],
    [-Q15_ONE, 0, 0, 0],
    [0, Q15_ONE, 0, 0],
    [0, -Q15_ONE, 0, 0],
    [0, 0, Q15_ONE, 0],
    [0, 0, -Q15_ONE, 0],
    [0, 0, 0, Q15_ONE],
    [0, 0, 0, -Q15_ONE],
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn tok(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&i| u16::try_from(i).unwrap())
        .collect()
}
fn unique(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let all = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(all.len(), 1, "ambiguous actor/value source span");
    all[0]
}
fn rotate(q: &[i32; KV_KEY_DIM], frame: [i32; 4]) -> [i32; KV_KEY_DIM] {
    let mut out = [0i32; KV_KEY_DIM];
    for (dst, src) in out.chunks_exact_mut(4).zip(q.chunks_exact(4)) {
        dst.copy_from_slice(&quat_mul_q15(frame, [src[0], src[1], src[2], src[3]]));
    }
    out
}
struct Row {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    ids: Vec<u16>,
    source_steps: [usize; 2],
    expected: u16,
}
fn build(t: &ByteBpeTokenizer, a: usize, swap: bool, reverse: bool, side: usize) -> Row {
    let text = text(a, side, reverse, swap);
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let enc = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let ids = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let passage = tok(t, &format!(" {}", passage(a, reverse, swap)));
    let src_end = 4 + passage.len();
    assert_eq!(&ids[4..src_end], passage);
    let source_steps = std::array::from_fn(|j| {
        let actor = tok(t, &format!(" {}", ACTORS[2 * a + j]));
        let value = tok(t, &format!(" {}", VALUES[2 * a + (j ^ usize::from(swap))]));
        assert_eq!(value.len(), 1);
        let actor_step = 4 + unique(&ids[4..src_end], &actor);
        let val_step = 4 + unique(&ids[4..src_end], &value);
        assert!(actor_step + actor.len() < val_step);
        val_step
    });
    assert_ne!(source_steps[0], source_steps[1]);
    let query = tok(t, &format!(" {}", ACTORS[2 * a + side]));
    assert_eq!(
        query.last(),
        tok(t, &format!(" {}", ACTORS[2 * a + 1 - side])).last()
    );
    assert!(src_end + unique(&ids[src_end..], &query) + query.len() <= ids.len());
    let expected = tok(
        t,
        &format!(" {}", VALUES[2 * a + (side ^ usize::from(swap))]),
    )[0];
    Row {
        article: a,
        swap,
        reverse,
        side,
        ids,
        source_steps,
        expected,
    }
}
fn native_row(m: &ButterflyV4Model, p: &ButterflyV4Prepared, r: &Row) -> Vec<u64> {
    let mut prior = m.new_session();
    let mut optimized = p.new_session();
    let mut keys = [None::<Vec<i32>>, None::<Vec<i32>>];
    let mut optimized_prediction = 0u16;
    for (i, &id) in r.ids.iter().enumerate() {
        optimized_prediction = p.step_greedy(id, &mut optimized).unwrap();
        let o = m.step(id, &mut prior).unwrap();
        assert_eq!(
            o.greedy_token, optimized_prediction,
            "fast/reference greedy per token"
        );
        assert_eq!(o.hidden_coarse_q15, optimized.last_hidden_coarse_q15());
        assert_eq!(o.hidden_fine_q15, optimized.last_hidden_fine_q15());
        assert_eq!(prior.carry, optimized.carry);
        assert_eq!(prior.kv_mem, optimized.kv_mem);
        for j in 0..2 {
            if i + 1 == r.source_steps[j] {
                keys[j] = Some(optimized.kv_last.as_ref().unwrap().c_out[..KV_KEY_DIM].to_vec());
            }
        }
    }
    let mem = &optimized.kv_mem;
    let entries: [usize; 2] = std::array::from_fn(|j| {
        (mem.start..mem.keys.len())
            .find(|&e| mem.entry_step[e] == r.source_steps[j])
            .unwrap()
    });
    for j in 0..2 {
        assert_eq!(
            &mem.keys[entries[j]][..],
            keys[j].as_ref().unwrap().as_slice()
        );
    }
    // Reconstruct the exact pre-final token state; no frame has been selected from target.
    let mut before = m.new_session();
    for &id in &r.ids[..r.ids.len() - 1] {
        m.step(id, &mut before).unwrap();
    }
    let original_before = before.clone();
    let last = *r.ids.last().unwrap();
    let mut b = before.clone();
    let original = m
        .research_native_target_loss_probe(last, r.expected, &mut b)
        .unwrap();
    assert_eq!(b, prior);
    let mut mask = vec![0u8; r.ids.len() + 1];
    *mask.last_mut().unwrap() = 1;
    let mut sequence = r.ids.clone();
    sequence.push(r.expected);
    let mut g = ButterflyV4Grad::zeros_for(m);
    let (loss, count) = m
        .accumulate_sequence_grad(&sequence, &mask, &mut g)
        .unwrap();
    assert_eq!(count, 1);
    assert_eq!(
        loss, original.loss,
        "real unmodified NTP and reference loss probe parity"
    );
    let original_q = original.query_head0;
    let mut native_scores = Vec::new();
    for &(entry, sc) in &original.head0_scores {
        assert_eq!(sc, kv_score(&original_q, &b.kv_mem.keys[entry]));
        native_scores.push((entry, sc));
    }
    assert_eq!(
        original.head0_scores.len(),
        b.kv_mem.visible(),
        "every visible rival must remain in frame candidate evaluation"
    );
    let mut losses = Vec::new();
    let mut scores_by_frame = Vec::new();
    let mut picked_by_frame = Vec::new();
    let mut positive_by_frame = Vec::new();
    let mut q_by_frame = Vec::new();
    let mut selected_change = 0usize;
    let mut score_change = 0usize;
    let mut loss_change = 0usize;
    for (i, &frame) in Q8.iter().enumerate() {
        let snap = before.clone();
        let probe = m
            .research_native_frame_loss_probe(last, r.expected, &before, frame)
            .unwrap();
        assert_eq!(before, snap, "original caller session must be read-only");
        assert_eq!(probe.head0_scores.len(), original.head0_scores.len());
        assert_eq!(
            probe.visible_keys_head0, original.visible_keys_head0,
            "writer memory must remain unchanged"
        );
        let transformed = rotate(&original_q, frame);
        assert_eq!(probe.query_head0, transformed);
        for (&(entry, s), &(key_entry, ref key)) in
            probe.head0_scores.iter().zip(&probe.visible_keys_head0)
        {
            assert_eq!(entry, key_entry);
            assert_eq!(s, kv_score(&transformed, key));
        }
        if i == 0 {
            assert_eq!(
                probe, original,
                "identity reader frame must be exact original native probe"
            );
        }
        selected_change += usize::from(probe.head0_picked != original.head0_picked);
        score_change += usize::from(probe.head0_scores != original.head0_scores);
        loss_change += usize::from(probe.loss != original.loss);
        losses.push(probe.loss);
        scores_by_frame.push(probe.head0_scores);
        picked_by_frame.push(probe.head0_picked);
        positive_by_frame.push(probe.head0_positive);
        q_by_frame.push(probe.query_head0.to_vec());
    }
    assert_eq!(before, original_before);
    let original_entries = [entries[0], entries[1]];
    let first = if r.source_steps[0] < r.source_steps[1] {
        0
    } else {
        1
    };
    let best_loss = losses.iter().copied().min().unwrap();
    let best_indices = losses
        .iter()
        .enumerate()
        .filter_map(|(i, &v)| (v == best_loss).then_some(i))
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"stage":"row","article":r.article,"swap":r.swap,"reverse":r.reverse,
   "side":r.side,"prefix_sha256":sha(&r.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
   "expected":r.expected,"native_greedy":optimized_prediction,
   "native_original_loss":original.loss,"native_original_coarse_loss":original.coarse_loss,
   "native_original_fine_loss":original.fine_loss,
   "source_steps":r.source_steps,"source_entries":original_entries,
   "first_physical_source_side":first,"native_original_source_scores":[
      original.head0_scores.iter().find(|&&(e,_)|e==entries[0]).unwrap().1,
      original.head0_scores.iter().find(|&&(e,_)|e==entries[1]).unwrap().1],
   "original_visible_rivals":original.head0_scores.len(),
   "original_query64":original_q.to_vec(),
   "original_visible_keys_head0":original.visible_keys_head0.iter()
       .map(|&(e, ref key)| (e,key.to_vec())).collect::<Vec<_>>(),
   "frame_query64":q_by_frame,
   "frame_actual_all_rival_scores":scores_by_frame,
   "frame_actual_sparse_picks":picked_by_frame,
   "frame_actual_sparse_positive":positive_by_frame,
   "original_sparse_picks":original.head0_picked,
   "original_sparse_positive":original.head0_positive,
   "frame_native_total_next_bpe_losses":losses,
   "frame_best_loss":best_loss,"posthoc_best_frame_indices":best_indices,
   "sham_matches_original_native":true,
   "frame_score_changes":score_change,"frame_sparse_pick_changes":selected_change,
   "frame_next_bpe_loss_changes":loss_change,
   "source_keys_unchanged":true,"no_source_address_training":true,
   "all_original_fast_reference_tokens_match":true})
    );
    vec![
        u64::from(loss_change != 0),
        u64::from(selected_change != 0),
        u64::from(score_change != 0),
        u64::from(best_loss < original.loss),
    ]
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR011 MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let m = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&m.to_bytes()), M);
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let p = ButterflyV4Prepared::from_model(&m).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar011/true-next-bpe-frame-credit/1",
  "model_sha256":M,"tokenizer_sha256":T,"train_articles":TRAIN,
  "train_rows":24,"frames_per_row":8,"strict_heldout_not_opened":true,
  "sealed_s21_test_not_opened":true,"no_training":true,"model_unchanged":true,
  "frame_descriptor_inferred":false,"no_gold_source_address_in_operators":true,
  "reader_only_frame_cut":true,"full_original_native_kv_copy_and_coarse_fine_loss":true})
    );
    if let Ok(tag) = env::var("AR011_SINGLE_ROW") {
        assert_eq!(
            tag, "article0_swap0_reverse0_actor0",
            "only preregistered native one-row replay"
        );
        native_row(&m, &p, &build(&t, 0, false, false, 0));
        return;
    }
    let mut counters = [0u64; 4];
    let mut n = 0usize;
    for a in TRAIN {
        for swap in [false, true] {
            for rev in [false, true] {
                for side in 0..2 {
                    let data = native_row(&m, &p, &build(&t, a, swap, rev, side));
                    for (j, x) in data.iter().enumerate() {
                        counters[j] += x;
                    }
                    n += 1;
                }
            }
        }
    }
    assert_eq!(n, 24);
    println!(
        "{}",
        json!({"stage":"summary","original_rows":n,
    "native_counterfactuals":n*8,
    "rows_with_true_next_bpe_loss_difference":counters[0],
    "rows_with_native_sparse_picks_changed":counters[1],
    "rows_with_native_source_scores_changed":counters[2],
    "rows_with_posthoc_lower_real_next_bpe_loss":counters[3],
    "model_still_original_sha":sha(&m.to_bytes()),
    "frame_selection_learned":false,"checkpoint_written":false,
    "source_label_gradient":false})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn q8_composition_and_identity() {
        let q = [11, 234, -500, 60].repeat(16);
        let x: [i32; KV_KEY_DIM] = q.try_into().unwrap();
        assert_eq!(rotate(&x, Q8[0]), x);
        assert_eq!(rotate(&rotate(&x, Q8[2]), Q8[3]), x);
    }
    #[test]
    #[should_panic(expected = "ambiguous actor/value source span")]
    fn unique_source_refusal() {
        unique(&[1, 2, 1, 2], &[1, 2]);
    }
}
