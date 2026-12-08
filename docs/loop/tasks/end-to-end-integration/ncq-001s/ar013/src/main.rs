//! AR-013 original native all-head copy-to-lexical trace. No training.
#![recursion_limit = "512"]
mod roster;
use roster::*;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_rotor::Q15_ONE,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const Q8_0: [i32; 4] = [Q15_ONE, 0, 0, 0];
const Q8_2: [i32; 4] = [0, Q15_ONE, 0, 0];
const PANEL: [usize; 6] = [0, 2, 3, 1, 4, 5];
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn tok(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&u| u16::try_from(u).unwrap())
        .collect()
}
fn unique(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let found = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "ambiguous physical source span");
    found[0]
}
struct Row {
    a: usize,
    swap: bool,
    rev: bool,
    actor: usize,
    ids: Vec<u16>,
    steps: [usize; 2],
    expected: u16,
}
fn row(t: &ByteBpeTokenizer, a: usize, swap: bool, rev: bool, actor: usize) -> Row {
    let p = DialogueProtocol::literal_roles_v2(t).unwrap();
    let text = text(a, actor, rev, swap);
    let e = p.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let ids = e
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let pass = tok(t, &format!(" {}", passage(a, rev, swap)));
    let end = 4 + pass.len();
    assert_eq!(&ids[4..end], pass);
    let steps = std::array::from_fn(|j| {
        let actor = toks_actor(t, a, j);
        let val = tok(t, &format!(" {}", VALUES[2 * a + (j ^ usize::from(swap))]));
        assert_eq!(val.len(), 1);
        let a0 = 4 + unique(&ids[4..end], &actor);
        let v0 = 4 + unique(&ids[4..end], &val);
        assert!(a0 + actor.len() < v0);
        v0
    });
    let target = tok(
        t,
        &format!(" {}", VALUES[2 * a + (actor ^ usize::from(swap))]),
    )[0];
    Row {
        a,
        swap,
        rev,
        actor,
        ids,
        steps,
        expected: target,
    }
}
fn toks_actor(t: &ByteBpeTokenizer, a: usize, actor: usize) -> Vec<u16> {
    tok(t, &format!(" {}", ACTORS[2 * a + actor]))
}
fn run_one(
    model: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    r: &Row,
    condition: &str,
    frame: Option<[i32; 4]>,
) {
    let mut s = model.new_session();
    let mut fast = p.new_session();
    for (i, &token) in r.ids.iter().enumerate().take(r.ids.len() - 1) {
        let out = model.step(token, &mut s).unwrap();
        let fast_token = p.step_greedy(token, &mut fast).unwrap();
        assert_eq!(out.greedy_token, fast_token);
        assert_eq!(s.carry, fast.carry);
        assert_eq!(s.kv_mem, fast.kv_mem);
        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
    }
    let last = *r.ids.last().unwrap();
    let starting = s.clone();
    let actual = model
        .research_native_copy_output_trace(last, &s, frame)
        .unwrap();
    assert_eq!(starting, s, "AR-013 read-only caller state");
    let original_greedy = model.step(last, &mut s).unwrap();
    let fast_greedy = p.step_greedy(last, &mut fast).unwrap();
    assert_eq!(original_greedy.greedy_token, fast_greedy);
    assert_eq!(s.carry, fast.carry);
    assert_eq!(s.kv_mem, fast.kv_mem);
    if frame.is_none() || frame == Some(Q8_0) {
        assert_eq!(actual.actual_greedy, original_greedy.greedy_token);
        assert_eq!(actual.mixed_coarse, original_greedy.coarse_scores);
        assert_eq!(actual.choices[1].coarse, original_greedy.selected_coarse);
    }
    let first = if r.steps[0] < r.steps[1] { 0 } else { 1 };
    let target_slot = usize::from(model.vocab_perm[usize::from(r.expected)]);
    let target_c = target_slot / 64;
    let target_f = target_slot % 64;
    let actual_src_entries: [usize; 2] = std::array::from_fn(|j| {
        (s.kv_mem.start..s.kv_mem.keys.len())
            .find(|&e| s.kv_mem.entry_step[e] == r.steps[j])
            .unwrap()
    });
    let mut source_votes = [0i64; 2];

    let mut voted_target = 0i64;
    let mut source_picked = [false; 2];
    let mut source_sparse_positive = [false; 2];
    let mut source_cursor = [false; 2];
    let mut head_rows = Vec::new();
    for h in &actual.heads {
        for &(e, _, w) in &h.original_picks {
            for j in 0..2 {
                if e == actual_src_entries[j] {
                    source_picked[j] = true;
                    if w > 0 {
                        source_sparse_positive[j] = true;
                    }
                }
            }
        }
        for &(e, w) in &h.cursor {
            for j in 0..2 {
                if e == actual_src_entries[j] && w > 0 {
                    source_cursor[j] = true;
                }
            }
        }
        for &(e, _, _t, slot, w) in &h.actual_voted_entries {
            if w <= 0 {
                continue;
            }
            for j in 0..2 {
                if e == actual_src_entries[j] {
                    source_votes[j] += i64::from(w) * i64::from(h.gate_q15);
                }
            }
            if slot == target_slot {
                voted_target += i64::from(w) * i64::from(h.gate_q15);
            }
        }
        head_rows.push(
            json!({"head":h.head,"gate_q15":h.gate_q15,"gate_pre":h.gate_pre,
   "picked_entry_score_weight":h.original_picks,
   "cursor_entries_weight":h.cursor,
   "actual_voted_entries_step_token_slot_weight":h.actual_voted_entries,
   "actual_voted_slots":h.actual_voted_slots,
   "copy_present":actual.copy_present}),
        );
    }
    let actor_votes = source_votes[r.actor];
    let raw = &actual.choices[0];
    let mixed = &actual.choices[1];
    let target_raw_coarse = actual.raw_coarse[target_c];
    let target_mixed_coarse = actual.mixed_coarse[target_c];
    let chosen_raw_coarse = actual.raw_coarse[raw.coarse];
    let chosen_mixed_coarse = actual.mixed_coarse[mixed.coarse];
    // Reconstruct target fine explicitly only when it is in the chosen cell.
    let target_fine_in_actual_cell = if mixed.coarse == target_c {
        Some([mixed.raw_fine[target_f], mixed.mixed_fine[target_f]])
    } else {
        None
    };
    let target_copy_gate_nonzero = actual.gates.iter().any(|&g| g > 0);
    println!(
        "{}",
        json!({"stage":"native_attribution",
  "panel":if [0,2,3].contains(&r.a){"historical_train"}else{"historical_gradient_unseen"},
  "article":r.a,"swap":r.swap,"reverse":r.rev,"actor":r.actor,
  "prefix_sha256":sha(&r.ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
  "frame_condition":condition,"expected":r.expected,"target_slot":target_slot,
  "target_coarse":target_c,"target_fine":target_f,
  "source_steps":r.steps,"source_entries":actual_src_entries,
  "first_physical_source":first,"head_count":actual.read_head_count,
  "visible_source_entries":actual.visible_source_entries,
  "copy_present":actual.copy_present,"gate_all_zero":actual.all_gates_zero,
  "per_head":head_rows,"copy_gates":actual.gates,
  "actor_source_picked":source_picked[r.actor],
  "actor_source_sparse_positive":source_sparse_positive[r.actor],
  "actor_source_cursor":source_cursor[r.actor],
  "actor_source_weighted_gate_votes":actor_votes.to_string(),
  "actor_source_votes_by_actor":[source_votes[0].to_string(),source_votes[1].to_string()],
  "target_token_weighted_gate_votes":voted_target.to_string(),
  "any_copy_gate_nonzero":target_copy_gate_nonzero,
  "raw_coarse_scores":actual.raw_coarse.to_vec(),
  "mixed_coarse_scores":actual.mixed_coarse.to_vec(),
  "coarse_admissible":actual.coarse_admissible,
  "target_raw_coarse_score":target_raw_coarse,
  "target_mixed_coarse_score":target_mixed_coarse,
  "chosen_raw_coarse_score":chosen_raw_coarse,
  "chosen_mixed_coarse_score":chosen_mixed_coarse,
  "target_fine_if_selected_cell":target_fine_in_actual_cell,
  "actual_raw_no_copy":{"coarse":raw.coarse,"fine":raw.fine,
      "generated":raw.generated,"raw_fine":raw.raw_fine.to_vec(),"mixed_fine":raw.mixed_fine.to_vec()},
  "actual_with_copy":{"coarse":mixed.coarse,"fine":mixed.fine,
      "generated":mixed.generated,"raw_fine":mixed.raw_fine.to_vec(),"mixed_fine":mixed.mixed_fine.to_vec()},
  "actual_generated":actual.actual_greedy,
  "correct_generated":actual.actual_greedy==r.expected,
  "copy_changed_greedy":raw.generated!=mixed.generated,
  "target_coarse_admissible":actual.coarse_admissible[target_c],
  "original_fast_reference_all_prefix_tokens":true,
  "no_gold_source_used_by_model":true})
    );
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3, "AR013 FROZEN_MODEL TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar013/native-copy-output/1",
 "original_model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,
 "original_articles":PANEL,"source_labels_used_only_for_grade":true,
 "frame_conditions":["original_null","q8_frame2"],
 "no_training":true,"sealed_s21_unopened":true,"model_unchanged":true})
    );
    if let Ok(tag) = env::var("AR013_SINGLE_ROW") {
        assert_eq!(
            tag, "article0_swap0_reverse0_actor0",
            "only preregistered replay row"
        );
        let r = row(&tokenizer, 0, false, false, 0);
        run_one(&model, &prep, &r, "original_null", None);
        run_one(&model, &prep, &r, "q8_frame2", Some(Q8_2));
        return;
    }
    for &a in &PANEL {
        for sw in [false, true] {
            for rev in [false, true] {
                for actor in 0..2 {
                    let r = row(&tokenizer, a, sw, rev, actor);
                    run_one(&model, &prep, &r, "original_null", None);
                    run_one(&model, &prep, &r, "q8_frame2", Some(Q8_2));
                }
            }
        }
    }
    println!(
        "{}",
        json!({"stage":"summary","original_actor_questions":PANEL.len()*8,
  "true_native_counterfactual_runs":PANEL.len()*8*2,
  "model_sha256":sha(&model.to_bytes()),
  "model_or_weights_modified":false,"S21_test_accessed":false})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn physical_span_unique() {
        assert_eq!(unique(&[1, 2, 3, 4], &[2, 3]), 1);
    }
    #[test]
    #[should_panic(expected = "ambiguous physical source span")]
    fn duplicate_provenance_rejected() {
        unique(&[1, 2, 1, 2], &[1, 2]);
    }
}
