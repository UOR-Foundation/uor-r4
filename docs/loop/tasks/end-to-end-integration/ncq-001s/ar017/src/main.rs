//! AR-017 frozen original native next-BPE score-to-lexical-loss credit.
#![recursion_limit = "512"]
mod coverage;
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared, ButterflyV4Session,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
const ORDINARY: [&str; 16] = [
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
fn token_ids(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn one(h: &[u16], v: &[u16]) -> usize {
    assert!(!v.is_empty());
    let p = h
        .windows(v.len())
        .enumerate()
        .filter_map(|(i, w)| (w == v).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(p.len(), 1, "AR017 source occurrence ambiguous");
    p[0]
}
struct Row {
    article: usize,
    swap: bool,
    reverse: bool,
    actor: usize,
    ids: Vec<u16>,
    steps: [usize; 2],
    expected: u16,
}
fn row(t: &ByteBpeTokenizer, a: usize, sw: bool, rev: bool, actor: usize) -> Row {
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let encoded = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &text(a, actor, rev, sw),
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let ids = encoded
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let passage = ids_of_passage(t, a, rev, sw);
    let end = 4 + passage.len();
    assert_eq!(&ids[4..end], passage);
    let steps = std::array::from_fn(|j| {
        let actor_ids = token_ids(t, &format!(" {}", ACTORS[2 * a + j]));
        let val_ids = token_ids(t, &format!(" {}", VALUES[2 * a + (j ^ usize::from(sw))]));
        assert_eq!(val_ids.len(), 1);
        let first = 4 + one(&ids[4..end], &actor_ids);
        let second = 4 + one(&ids[4..end], &val_ids);
        assert!(first + actor_ids.len() < second);
        second
    });
    assert_ne!(steps[0], steps[1]);
    let expected = token_ids(
        t,
        &format!(" {}", VALUES[2 * a + (actor ^ usize::from(sw))]),
    )[0];
    Row {
        article: a,
        swap: sw,
        reverse: rev,
        actor,
        ids,
        steps,
        expected,
    }
}
fn ids_of_passage(t: &ByteBpeTokenizer, a: usize, rev: bool, sw: bool) -> Vec<u16> {
    token_ids(t, &format!(" {}", passage(a, rev, sw)))
}
fn before_last(
    m: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    tokens: &[u16],
) -> (ButterflyV4Session, u16, u16) {
    assert!(!tokens.is_empty());
    let mut s = m.new_session();
    let mut f = p.new_session();
    for &token in &tokens[..tokens.len() - 1] {
        let reference = m.step(token, &mut s).unwrap();
        let actual = p.step_greedy(token, &mut f).unwrap();
        assert_eq!(reference.greedy_token, actual);
        assert_eq!(reference.hidden_coarse_q15, f.last_hidden_coarse_q15());
        assert_eq!(reference.hidden_fine_q15, f.last_hidden_fine_q15());
        assert_eq!(s.carry, f.carry);
        assert_eq!(s.kv_mem, f.kv_mem);
    }
    let before = s.clone();
    let last = *tokens.last().unwrap();
    let r = m.step(last, &mut s).unwrap();
    let fp = p.step_greedy(last, &mut f).unwrap();
    assert_eq!(r.greedy_token, fp);
    assert_eq!(r.hidden_coarse_q15, f.last_hidden_coarse_q15());
    assert_eq!(r.hidden_fine_q15, f.last_hidden_fine_q15());
    assert_eq!(s.carry, f.carry);
    assert_eq!(s.kv_mem, f.kv_mem);
    (before, last, fp)
}
fn eval_row(m: &ButterflyV4Model, p: &ButterflyV4Prepared, r: &Row) {
    let (before, last, original_greedy) = before_last(m, p, &r.ids);
    let starting = before.clone();
    let result = m
        .research_native_full_source_batch_credit(last, r.expected, &before)
        .unwrap();
    assert_eq!(
        before, starting,
        "research source loss cannot mutate its original caller"
    );
    assert_eq!(result.original_model_greedy, original_greedy);
    let mut baseline_s = before.clone();
    let baseline = m
        .research_native_target_loss_probe(last, r.expected, &mut baseline_s)
        .unwrap();
    assert_eq!(
        result.original_sparse.loss, baseline.loss,
        "original sham exact target NTP loss"
    );
    assert_eq!(result.original_sparse.coarse_loss, baseline.coarse_loss);
    assert_eq!(result.original_sparse.fine_loss, baseline.fine_loss);
    assert_eq!(
        result.original_sparse.source_scores,
        result.full_source.source_scores
    );
    assert_eq!(
        result.full_source.original_source_scores,
        result.original_sparse.original_source_scores
    );
    let n = result.full_source.source_scores.len();
    assert_eq!(n, result.finite.len());
    assert!((1..=64).contains(&n));
    assert_eq!(result.full_source.source_weights.iter().sum::<i32>(), 32768);
    assert_eq!(
        coverage::weights(&result.full_source.source_scores),
        result.full_source.source_weights
    );
    let mem = &baseline_s.kv_mem;
    let start = result.full_source.physical_start;
    let entries = (start..start + n).collect::<Vec<_>>();
    let source_entries: [usize; 2] = std::array::from_fn(|j| {
        entries
            .iter()
            .copied()
            .find(|&e| mem.entry_step[e] == r.steps[j])
            .unwrap()
    });
    assert_eq!(
        result.full_source.source_tokens,
        (start..start + n)
            .map(|e| mem.tokens[e])
            .collect::<Vec<_>>()
    );
    assert_eq!(
        mem.tokens[source_entries[r.actor]], r.expected,
        "original physical actor source value must match offline expected BPE"
    );
    let excluded = result
        .finite
        .iter()
        .filter(|v| !v.original_sparse_positive)
        .collect::<Vec<_>>();
    let excluded_changed = excluded
        .iter()
        .filter(|v| {
            v.plus_loss != result.full_source.loss || v.minus_loss != result.full_source.loss
        })
        .count();
    let excluded_changed_coarse = excluded
        .iter()
        .filter(|v| {
            v.plus_coarse_loss != result.full_source.coarse_loss
                || v.minus_coarse_loss != result.full_source.coarse_loss
        })
        .count();
    let excluded_changed_fine = excluded
        .iter()
        .filter(|v| {
            v.plus_fine_loss != result.full_source.fine_loss
                || v.minus_fine_loss != result.full_source.fine_loss
        })
        .count();
    let target_slot = usize::from(m.vocab_perm[usize::from(r.expected)]);
    let target_coarse = target_slot / 64;
    let admissible = (0..64)
        .map(|cell| {
            (0..64).any(|f| {
                let token = usize::from(m.vocab_inv[cell * 64 + f]);
                token < m.cfg.vocab && (m.cfg.vocab == 1 || token != 0)
            })
        })
        .collect::<Vec<_>>();
    let full_cell = (0..64)
        .filter(|&c| admissible[c])
        .max_by(|&a, &b| {
            result.full_source.coarse[a]
                .cmp(&result.full_source.coarse[b])
                .then_with(|| b.cmp(&a))
        })
        .unwrap();
    let original_cell = (0..64)
        .filter(|&c| admissible[c])
        .max_by(|&a, &b| {
            result.original_sparse.coarse[a]
                .cmp(&result.original_sparse.coarse[b])
                .then_with(|| b.cmp(&a))
        })
        .unwrap();
    let correct_source_local = source_entries[r.actor] - start;
    let finite = result
        .finite
        .iter()
        .map(|d| {
            assert_eq!(
                d.base_q15_weight,
                result.full_source.source_weights[d.physical_entry - start]
            );
            json!({"physical_entry":d.physical_entry,
              "original_sparse_positive":d.original_sparse_positive,
              "base_weight":d.base_q15_weight,"plus_weight":d.plus_q15_weight,
              "minus_weight":d.minus_q15_weight,
              "plus_loss":d.plus_loss,"minus_loss":d.minus_loss,
              "plus_coarse_loss":d.plus_coarse_loss,"minus_coarse_loss":d.minus_coarse_loss,
              "plus_fine_loss":d.plus_fine_loss,"minus_fine_loss":d.minus_fine_loss
            })
        })
        .collect::<Vec<_>>();
    println!(
        "{}",
        json!({"stage":"actor_row",
  "panel":if TRAIN.contains(&r.article){"train24"}else{"historical_strict24"},
  "article":r.article,"swap":r.swap,"reverse":r.reverse,"actor":r.actor,
  "prefix_sha256":sha(&r.ids.iter().flat_map(|t|t.to_le_bytes()).collect::<Vec<_>>()),
  "last_input":last,"expected_for_native_loss_only":r.expected,
  "original_generated":original_greedy,
  "full_source_copy_only_greedy":result.full_source_greedy,
  "full_source_copy_only_selected_coarse":result.full_source_greedy_coarse,
  "full_source_copy_only_correct_generated":result.full_source_greedy==r.expected,
  "original_correct_generated":original_greedy==r.expected,
  "source_steps_offline":r.steps,"source_entries_offline":source_entries,
  "query64":baseline.query_head0.to_vec(),
  "physical_start":start,"memory_keys64":(start..start+n).map(|e|mem.keys[e].to_vec()).collect::<Vec<_>>(),
  "source_tokens_from_original_memory":result.full_source.source_tokens,
  "source_scores":result.full_source.source_scores,
  "original_sparse_positive":result.full_source.original_sparse_positive,
  "source_full_weights":result.full_source.source_weights,
  "source_lexical_votes":result.full_source.source_slots,
  "original_sparse_votes":result.original_sparse.source_slots,
  "copy_gate_q15":result.full_source.gate_q15,
  "raw_coarse":result.full_source.raw_coarse.to_vec(),
  "raw_target_fine":result.full_source.raw_target_fine.to_vec(),
  "original_sparse_coarse":result.original_sparse.coarse.to_vec(),
  "original_sparse_target_fine":result.original_sparse.target_fine.to_vec(),
  "full_source_coarse":result.full_source.coarse.to_vec(),
  "full_source_target_fine":result.full_source.target_fine.to_vec(),
  "target_coarse":target_coarse,"target_fine":target_slot%64,
  "admissible_coarse":admissible,
  "original_sparse_chosen_coarse":original_cell,
  "full_source_chosen_coarse":full_cell,
  "original_sparse_loss":result.original_sparse.loss,
  "original_sparse_coarse_loss":result.original_sparse.coarse_loss,
  "original_sparse_fine_loss":result.original_sparse.fine_loss,
  "full_source_loss":result.full_source.loss,
  "full_source_coarse_loss":result.full_source.coarse_loss,
  "full_source_fine_loss":result.full_source.fine_loss,
  "perturb_all_sources":finite,
  "excluded_source_count":excluded.len(),
  "excluded_source_true_loss_changes":excluded_changed,
  "excluded_source_coarse_loss_changes":excluded_changed_coarse,
  "excluded_source_fine_loss_changes":excluded_changed_fine,
  "actual_correct_source_original_sparse_positive":
      result.full_source.original_sparse_positive[correct_source_local],
  "actual_correct_source_full_weight":result.full_source.source_weights[correct_source_local],
  "original_model_checkpoint_unchanged":true,
  "no_source_oracle_in_native_operator":true,
  "earlier_hidden_KV_residual_remained_original_sparse":true,
  "all_source_finite_score_not_parameter_gradient":true})
    );
}
fn ordinary(m: &ButterflyV4Model, p: &ButterflyV4Prepared, t: &ByteBpeTokenizer) {
    for (idx, phrase) in ORDINARY.iter().enumerate() {
        let x = token_ids(t, phrase);
        assert!(x.len() > 3);
        let input = &x[..x.len() - 1];
        let target = *x.last().unwrap();
        let (before, last, original_greedy) = before_last(m, p, input);
        let sham = m
            .research_native_full_source_lexical_loss(last, target, &before, None, true)
            .unwrap();
        let full = m
            .research_native_full_source_lexical_loss(last, target, &before, None, false)
            .unwrap();
        let mut sequence = input.to_vec();
        sequence.push(target);
        let mut mask = vec![0u8; sequence.len()];
        *mask.last_mut().unwrap() = 1;
        let mut gradient = ButterflyV4Grad::zeros_for(m);
        let (loss, count) = m
            .accumulate_sequence_grad(&sequence, &mask, &mut gradient)
            .unwrap();
        assert_eq!(count, 1);
        assert_eq!(loss, sham.loss);
        let (full_greedy, full_greedy_coarse) =
            m.research_native_full_source_greedy(last, &before).unwrap();
        println!(
            "{}",
            json!({"stage":"ordinary_row","ordinary_index":idx,"expected":target,
     "original_greedy":original_greedy,
     "full_source_copy_only_greedy":full_greedy,
     "full_source_copy_only_selected_coarse":full_greedy_coarse,
     "original_loss":sham.loss,
     "full_source_loss":full.loss,
     "full_source_coarse_loss":full.coarse_loss,
     "full_source_fine_loss":full.fine_loss,
     "copy_gate_q15":full.gate_q15,
     "original_fast_reference_parity":true})
        );
    }
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR017 ORIGINAL_MODEL ORIGINAL_TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let m = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&m.to_bytes()), M);
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let p = ButterflyV4Prepared::from_model(&m).unwrap();
    let (loss_code, loss_param) = m.cfg.loss_kind.code();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar017/real-hierarchical-next-bpe-copy-coverage-credit/1",
   "original_model_sha256":M,"original_tokenizer_sha256":T,
   "train_articles":TRAIN,"historical_strict_articles":STRICT,
   "extra6_not_opened":true,"sealed_S21_not_opened":true,
   "finite_source_score_shift":1024,"source_floor":65536,
   "no_source_address_used_in_operator":true,
   "model_checkpoint_unchanged":true,"no_training":true,
   "original_KV_residual_not_replaced":true,
    "true_original_hierarchical_loss_reused":true,
   "loss_kind_code":loss_code,"loss_kind_parameter":loss_param})
    );
    if let Ok(tag) = env::var("AR017_SINGLE_ROW") {
        assert_eq!(tag, "article0_swap0_reverse0_actor0");
        eval_row(&m, &p, &row(&t, 0, false, false, 0));
        return;
    }
    for a in TRAIN.into_iter().chain(STRICT) {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    eval_row(&m, &p, &row(&t, a, sw, rev, actor));
                }
            }
        }
    }
    ordinary(&m, &p, &t);
    assert_eq!(sha(&m.to_bytes()), M);
    println!(
        "{}",
        json!({"stage":"summary","actor_rows":48,"ordinary_rows":16,
    "original_model_sha256":M,
    "training_or_checkpoint_saved":false,"sealed_S21_test_opened":false,
    "no_parameter_gradient_or_learned_actor_claim":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn baseline_normalizer_mass() {
        let s = [-60000, -40000, 10000, 85000];
        assert_eq!(coverage::weights(&s).iter().sum::<i32>(), 32768);
    }
    #[test]
    #[should_panic(expected = "AR017 source occurrence ambiguous")]
    fn duplicate_actor_refusal() {
        one(&[1, 2, 1, 2], &[1, 2]);
    }
}
