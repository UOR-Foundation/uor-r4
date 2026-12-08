//! AR-016 original frozen native all-source Q15 source/value coverage diagnostic.
//! Real model memory, writer-key one-step lag and original score; NO training.
#![recursion_limit = "512"]
mod coverage;
mod roster;
use coverage::{perturb, weights};
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_copy_coarse, kv_copy_fine, kv_score},
    butterfly_rotor::{quat_conj_q15, quat_mul_q15, ACT_CLAMP, Q15_ONE},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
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
fn ids(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let found = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, w)| (w == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "source passage actor/value must be unique");
    found[0]
}
#[derive(Clone)]
struct Fixture {
    article: usize,
    sw: bool,
    rev: bool,
    actor: usize,
    expected: u16,
    source_ids: [u16; 2],
    steps: [usize; 2],
    tokens: Vec<u16>,
}
fn fixture(t: &ByteBpeTokenizer, article: usize, sw: bool, rev: bool, actor: usize) -> Fixture {
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let body = text(article, actor, rev, sw);
    let enc = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &body,
    }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let tokens = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&tokens[..4], &[0, 55, 2728, 28]);
    let source = ids(t, &format!(" {}", passage(article, rev, sw)));
    let source_end = 4 + source.len();
    assert_eq!(&tokens[4..source_end], source);
    let mut source_ids = [0u16; 2];
    let steps = std::array::from_fn(|j| {
        let a = ids(t, &format!(" {}", ACTORS[2 * article + j]));
        let v = ids(
            t,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(sw))]),
        );
        assert_eq!(v.len(), 1);
        source_ids[j] = v[0];
        let actor_step = 4 + one(&tokens[4..source_end], &a);
        let value_step = 4 + one(&tokens[4..source_end], &v);
        assert!(actor_step + a.len() < value_step);
        value_step
    });
    assert_ne!(steps[0], steps[1]);
    let query = ids(t, &format!(" {}", ACTORS[2 * article + actor]));
    assert!(source_end + one(&tokens[source_end..], &query) + query.len() <= tokens.len());
    let expected = ids(
        t,
        &format!(" {}", VALUES[2 * article + (actor ^ usize::from(sw))]),
    )[0];
    Fixture {
        article,
        sw,
        rev,
        actor,
        expected,
        source_ids,
        steps,
        tokens,
    }
}
fn rotate(v: &[i32], g: [i32; 4]) -> Vec<i32> {
    assert_eq!(v.len() % 4, 0);
    v.chunks_exact(4)
        .flat_map(|x| quat_mul_q15(g, [x[0], x[1], x[2], x[3]]))
        .collect()
}
fn native_score(q: &[i32], k: &[i32]) -> i32 {
    let a: &[i32; 64] = q.try_into().unwrap();
    let b: &[i32; 64] = k.try_into().unwrap();
    kv_score(a, b)
}
#[derive(Default)]
struct Totals {
    rows: usize,
    entries: usize,
    original_absent: usize,
    full_covered: usize,
    finite_absent_plus: usize,
    finite_absent_minus: usize,
    finite_absent_both: usize,
    actor_source_original_positive: usize,
    actor_source_now_positive: usize,
    actor_source_finite_plus: usize,
    actor_source_finite_minus: usize,
    q8_checks: usize,
    relative_checks: usize,
    offset_checks: usize,
    source_correct: usize,
    original_source_correct: usize,
    lexical_target_present: usize,
    lexical_target_positive: usize,
    total_coverage_min: i32,
    total_coverage_max: i32,
}
fn run_one(
    model: &ButterflyV4Model,
    prepared: &ButterflyV4Prepared,
    f: &Fixture,
    tot: &mut Totals,
) {
    let mut reference = model.new_session();
    let mut fast = prepared.new_session();
    let mut writer_keys: [Option<Vec<i32>>; 2] = [None, None];
    let mut output = 0u16;
    for (i, &id) in f.tokens.iter().enumerate() {
        let o = model.step(id, &mut reference).unwrap();
        output = prepared.step_greedy(id, &mut fast).unwrap();
        assert_eq!(o.greedy_token, output);
        assert_eq!(o.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(o.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(reference.carry, fast.carry);
        assert_eq!(reference.kv_mem, fast.kv_mem);
        for j in 0..2 {
            if i + 1 == f.steps[j] {
                writer_keys[j] = Some(fast.kv_last.as_ref().unwrap().c_out[..64].to_vec());
            }
        }
    }
    let q = fast.kv_last.as_ref().unwrap().q_out[..64].to_vec();
    let mem = &fast.kv_mem;
    let first = mem.start;
    let n = mem.keys.len() - first;
    assert!(
        n > 0 && n <= 64,
        "research source coverage bounded to 64 visible entries"
    );
    let entries = (first..mem.keys.len()).collect::<Vec<_>>();
    let keys = entries
        .iter()
        .map(|&e| mem.keys[e].to_vec())
        .collect::<Vec<_>>();
    let value_tokens = entries.iter().map(|&e| mem.tokens[e]).collect::<Vec<_>>();
    let entry_steps = entries
        .iter()
        .map(|&e| mem.entry_step[e])
        .collect::<Vec<_>>();
    let source_entries: [usize; 2] = std::array::from_fn(|j| {
        (first..mem.keys.len())
            .find(|&e| mem.entry_step[e] == f.steps[j])
            .unwrap()
    });
    for j in 0..2 {
        assert_eq!(mem.tokens[source_entries[j]], f.source_ids[j]);
        assert_eq!(
            mem.keys[source_entries[j]].to_vec(),
            writer_keys[j].as_ref().unwrap().as_slice()
        );
    }
    let scores = keys.iter().map(|k| native_score(&q, k)).collect::<Vec<_>>();
    let full = weights(&scores);
    let sparse = fast.kv_last.as_ref().unwrap();
    let native_positive = entries
        .iter()
        .map(|&e| {
            sparse
                .picked
                .iter()
                .zip(&sparse.p)
                .any(|(&i, &w)| i == e && w > 0)
        })
        .collect::<Vec<_>>();
    let plus = (0..n)
        .map(|j| perturb(&scores, j, 1024))
        .collect::<Vec<_>>();
    let minus = (0..n)
        .map(|j| perturb(&scores, j, -1024))
        .collect::<Vec<_>>();
    let plus_own = (0..n).map(|j| plus[j][j] != full[j]).collect::<Vec<_>>();
    let minus_own = (0..n).map(|j| minus[j][j] != full[j]).collect::<Vec<_>>();
    let plus_any = (0..n).map(|j| plus[j] != full).collect::<Vec<_>>();
    let minus_any = (0..n).map(|j| minus[j] != full).collect::<Vec<_>>();
    assert_eq!(full.iter().map(|&x| i64::from(x)).sum::<i64>(), 32768);
    assert!(full.iter().all(|&x| x > 0));
    let shifted = scores
        .iter()
        .map(|&x| x.checked_add(250000).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(full, weights(&shifted));
    let mut q8_pass = 0usize;
    for g in Q8 {
        let qr = rotate(&q, g);
        let kr = keys.iter().map(|k| rotate(k, g)).collect::<Vec<_>>();
        assert!(qr
            .iter()
            .chain(kr.iter().flatten())
            .all(|&x| x.abs() < ACT_CLAMP));
        let rotated = kr.iter().map(|k| native_score(&qr, k)).collect::<Vec<_>>();
        assert_eq!(rotated, scores);
        assert_eq!(weights(&rotated), full);
        q8_pass += n;
    }
    let qg = [0, Q15_ONE, 0, 0];
    let kg = [0, 0, Q15_ONE, 0];
    let rel = quat_mul_q15(qg, quat_conj_q15(kg));
    let q_rot = rotate(&q, qg);
    let restored = keys
        .iter()
        .map(|k| {
            let observed = rotate(k, kg);
            native_score(&q_rot, &rotate(&observed, rel))
        })
        .collect::<Vec<_>>();
    assert_eq!(restored, scores);
    assert_eq!(weights(&restored), full);
    let lexical_slots = entries
        .iter()
        .map(|&e| usize::from(model.vocab_perm[usize::from(mem.tokens[e])]))
        .collect::<Vec<_>>();
    let votes = lexical_slots
        .iter()
        .copied()
        .zip(full.iter().copied())
        .collect::<Vec<_>>();
    let coarse = kv_copy_coarse(&votes);
    assert_eq!(coarse.iter().map(|&x| i64::from(x)).sum::<i64>(), 32768);
    for cell in 0..64 {
        let fine = kv_copy_fine(&votes, cell);
        assert_eq!(
            fine.iter().map(|&x| i64::from(x)).sum::<i64>(),
            i64::from(coarse[cell])
        );
    }
    let source_local = source_entries.map(|e| e - first);
    let source_scores = source_local.map(|j| scores[j]);
    let source_full = source_local.map(|j| full[j]);
    let source_original_positive = source_local.map(|j| native_positive[j]);
    let actor = f.actor;
    let target_slot = usize::from(model.vocab_perm[usize::from(f.expected)]);
    assert_eq!(lexical_slots[source_local[actor]], target_slot);
    let target_value_mass = votes
        .iter()
        .filter(|&&(slot, _)| slot == target_slot)
        .map(|&(_, w)| i64::from(w))
        .sum::<i64>();
    let pref = if source_scores[0] > source_scores[1] {
        0
    } else if source_scores[1] > source_scores[0] {
        1
    } else {
        2
    };
    let full_pref = if source_full[0] > source_full[1] {
        0
    } else if source_full[1] > source_full[0] {
        1
    } else {
        2
    };
    assert_eq!(
        pref, full_pref,
        "normalization must preserve actor source rank absent tie"
    );
    let mut raw_absent = 0;
    let mut recovered_plus = 0;
    let mut recovered_minus = 0;
    let mut recovered_both = 0;
    for j in 0..n {
        if !native_positive[j] {
            raw_absent += 1;
            recovered_plus += usize::from(plus_any[j]);
            recovered_minus += usize::from(minus_any[j]);
            recovered_both += usize::from(plus_any[j] && minus_any[j]);
        }
    }
    tot.rows += 1;
    tot.entries += n;
    tot.original_absent += raw_absent;
    tot.full_covered += full.iter().filter(|&&w| w > 0).count();
    tot.finite_absent_plus += recovered_plus;
    tot.finite_absent_minus += recovered_minus;
    tot.finite_absent_both += recovered_both;
    tot.actor_source_original_positive += usize::from(source_original_positive[actor]);
    tot.actor_source_now_positive += usize::from(source_full[actor] > 0);
    tot.actor_source_finite_plus += usize::from(plus_any[source_local[actor]]);
    tot.actor_source_finite_minus += usize::from(minus_any[source_local[actor]]);
    tot.q8_checks += q8_pass;
    tot.relative_checks += n;
    tot.offset_checks += n;
    tot.source_correct += usize::from(full_pref == actor);
    tot.original_source_correct += usize::from(pref == actor);
    tot.lexical_target_present += usize::from(lexical_slots.contains(&target_slot));
    tot.lexical_target_positive += usize::from(target_value_mass > 0);
    tot.total_coverage_min = if tot.rows == 1 {
        *full.iter().min().unwrap()
    } else {
        tot.total_coverage_min.min(*full.iter().min().unwrap())
    };
    tot.total_coverage_max = tot.total_coverage_max.max(*full.iter().max().unwrap());
    println!(
        "{}",
        json!({"stage":"row","panel":if TRAIN.contains(&f.article){"train24"}else{"historical_strict24"},
  "article":f.article,"swap":f.sw,"reverse":f.rev,"actor":f.actor,
  "prefix_sha256":sha(&f.tokens.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>()),
  "native_original_greedy":output,"expected_offline_only":f.expected,
  "original_q64":q,"memory_entry_indices":entries,
  "memory_keys64":keys,"memory_tokens":value_tokens,
  "memory_entry_steps":entry_steps,"source_entries_offline":[source_entries[0],source_entries[1]],
  "source_steps_offline":f.steps,
  "native_original_scores":scores,"native_original_sparse_positive":native_positive,
  "native_full_coverage_q15":full,"lexical_slots_from_observed_values":lexical_slots,
  "lexical_coarse_mass_q15":coarse.to_vec(),
  "finite_plus1024_own_weight_changed":plus_own,
  "finite_minus1024_own_weight_changed":minus_own,
  "finite_plus1024_any_weight_changed":plus_any,
  "finite_minus1024_any_weight_changed":minus_any,
  "positive_target_token_lexical_mass_offline":target_value_mass,
  "real_original_actor_source_positive":source_original_positive[actor],
  "full_coverage_actor_source_positive":source_full[actor]>0,
  "native_original_actor_source_scores":source_scores,
  "full_coverage_actor_source_q15":source_full,
  "native_original_actor_preference":pref,
  "full_coverage_actor_preference":full_pref,
  "all_visible_keys_included":true,
  "source_value_from_original_memory":true,
  "finite_score_credit_not_native_next_bpe_credit":true,
  "model_unchanged":true})
    );
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR016 FROZEN_MODEL ORIGINAL_TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), M);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let prepared = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar016/all-source-geometric-coverage/1",
  "model_sha256":M,"tokenizer_sha256":T,
  "train_articles":TRAIN,"historical_strict_articles":STRICT,
  "sealed_s21_test_not_opened":true,"extra_article6_not_opened":true,
  "score_floor":65536,"score_offset_control":250000,
  "finite_differences":[-1024,1024],"max_visible_entries":64,
  "no_training":true,"source_address_oracle_used_in_coverage":false,
  "source_token_from_physical_memory":true,
  "original_native_next_bpe_credit_not_measured":true})
    );
    let mut t = Totals::default();
    if let Ok(tag) = env::var("AR016_SINGLE_ROW") {
        assert_eq!(tag, "article0_swap0_reverse0_actor0");
        run_one(
            &model,
            &prepared,
            &fixture(&tok, 0, false, false, 0),
            &mut t,
        );
        return;
    }
    for a in TRAIN.into_iter().chain(STRICT) {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    run_one(&model, &prepared, &fixture(&tok, a, sw, rev, actor), &mut t);
                }
            }
        }
    }
    assert_eq!(t.rows, 48);
    assert_eq!(sha(&model.to_bytes()), M);
    println!(
        "{}",
        json!({"stage":"summary","rows":t.rows,
  "visible_original_memory_entries":t.entries,
  "original_sparse_nonpositive_entries":t.original_absent,
  "full_positive_coverage_entries":t.full_covered,
  "original_nonpositive_entries_with_plus1024_any_weight_change":t.finite_absent_plus,
  "original_nonpositive_entries_with_minus1024_any_weight_change":t.finite_absent_minus,
  "original_nonpositive_entries_with_two_sided_any_weight_change":t.finite_absent_both,
  "actor_source_original_sparse_positive":t.actor_source_original_positive,
  "actor_source_full_cover_positive":t.actor_source_now_positive,
  "actor_source_plus1024_weight_effect":t.actor_source_finite_plus,
  "actor_source_minus1024_weight_effect":t.actor_source_finite_minus,
  "exact_common_q8_scores":t.q8_checks,
  "exact_relative_i_j_source_scores":t.relative_checks,
  "integer_offset_invariance_scores":t.offset_checks,
  "correct_actor_source_preference_original":t.original_source_correct,
  "correct_actor_source_preference_coverage":t.source_correct,
  "observed_target_memory_value_present_offline":t.lexical_target_present,
  "covered_target_value_positive_lexical_mass_offline":t.lexical_target_positive,
  "minimum_positive_full_coverage_weight":t.total_coverage_min,
  "maximum_positive_full_coverage_weight":t.total_coverage_max,
  "actual_original_next_bpe_learning_not_run":true,
  "no_new_greedy_generation_success_claim":true,
  "frozen_model_sha256":M,"s21_test_unopened":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn q8_exact_score_and_relative_transport() {
        let q = [123, -456, 789, 234].repeat(16);
        let k = [-233, 721, 882, 34].repeat(16);
        let s = native_score(&q, &k);
        for g in Q8 {
            assert_eq!(native_score(&rotate(&q, g), &rotate(&k, g)), s);
        }
        let i = Q8[2];
        let j = Q8[4];
        let t = quat_mul_q15(i, quat_conj_q15(j));
        assert_eq!(native_score(&rotate(&q, i), &rotate(&rotate(&k, j), t)), s);
    }
    #[test]
    fn integer_visible_token_value_coarse_fine_partition() {
        let votes = vec![(3 * 64 + 1, 700), (44 * 64 + 2, 21000), (3 * 64 + 4, 11068)];
        let c = kv_copy_coarse(&votes);
        assert_eq!(c.iter().sum::<i32>(), 32768);
        assert_eq!(c[3], 11768);
        assert_eq!(c[44], 21000);
        for cell in 0..64 {
            assert_eq!(kv_copy_fine(&votes, cell).iter().sum::<i32>(), c[cell]);
        }
    }
}
