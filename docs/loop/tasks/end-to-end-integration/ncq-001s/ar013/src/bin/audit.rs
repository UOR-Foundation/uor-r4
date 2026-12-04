//! Independently audit original AR013 source->copy->coarse/fine scores from saved receipts.
//! Uses exact native integer copy transforms, no model weights or tokenizer.
use serde_json::{json, Value};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::butterfly_kvread::{kv_copy_coarse, kv_copy_fine, kv_mix_heads};
fn i(v: &Value) -> i32 {
    i32::try_from(v.as_i64().unwrap()).unwrap()
}
fn u(v: &Value) -> usize {
    v.as_u64().unwrap() as usize
}
fn ints(v: &Value) -> Vec<i32> {
    v.as_array().unwrap().iter().map(i).collect()
}
fn slot_vec(v: &Value) -> Vec<(usize, i32)> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|a| (u(&a[0]), i(&a[1])))
        .collect()
}
fn argbest(v: &[i32], allowed: &[bool]) -> usize {
    assert_eq!(v.len(), allowed.len());
    (0..v.len())
        .filter(|&j| allowed[j])
        .max_by(|&a, &b| v[a].cmp(&v[b]).then_with(|| b.cmp(&a)))
        .unwrap()
}
#[derive(Default)]
struct Count {
    rows: usize,
    copies: usize,
    copy_changes_greedy: usize,
    nonzero_gates: usize,
    correct_generated: usize,
    correct_source_sparse: usize,
    actor_source_copy_vote: usize,
    target_slot_copy_vote: usize,
    target_cell_beats: usize,
    target_cell_improved: usize,
    cursor_rows: usize,
    source_sparse_without_generated: usize,
    correct_source_vote_without_generated: usize,
    targets_wrong_cell: usize,
    copy_changed_coarse: usize,
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "audit original_native_jsonl");
    let all = fs::read_to_string(&args[1])
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    let seal = all
        .iter()
        .filter(|r| r["stage"] == "seal")
        .collect::<Vec<_>>();
    let rows = all
        .iter()
        .filter(|r| r["stage"] == "native_attribution")
        .collect::<Vec<_>>();
    let summary = all
        .iter()
        .filter(|r| r["stage"] == "summary")
        .collect::<Vec<_>>();
    assert_eq!(seal.len(), 1);
    assert_eq!(summary.len(), 1);
    assert_eq!(
        seal[0]["original_model_sha256"],
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    assert_eq!(
        seal[0]["tokenizer_sha256"],
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(seal[0]["sealed_s21_unopened"], true);
    let mut counted = BTreeMap::<(usize, bool, bool, usize, String), bool>::new();
    let mut by = BTreeMap::<(String, String), Count>::new();
    let mut head_checks = 0usize;
    let mut logit_checks = 0usize;
    let mut counterexamples = Vec::new();
    for r in rows {
        let a = u(&r["article"]);
        assert!([0, 2, 3, 1, 4, 5].contains(&a));
        let actor = u(&r["actor"]);
        let swap = r["swap"].as_bool().unwrap();
        let rev = r["reverse"].as_bool().unwrap();
        let panel = r["panel"].as_str().unwrap().to_owned();
        let condition = r["frame_condition"].as_str().unwrap().to_owned();
        assert!(condition == "original_null" || condition == "q8_frame2");
        assert!(counted
            .insert((a, swap, rev, actor, condition.clone()), true)
            .is_none());
        assert_eq!(r["no_gold_source_used_by_model"], true);
        assert_eq!(r["original_fast_reference_all_prefix_tokens"], true);
        assert_eq!(r["prefix_sha256"].as_str().unwrap().len(), 64);
        let expected = u(&r["expected"]);
        let actual = u(&r["actual_generated"]);
        assert_eq!(r["correct_generated"], actual == expected);
        let raw_c = r["actual_raw_no_copy"].clone();
        let copied = r["actual_with_copy"].clone();
        assert_eq!(actual, copied["generated"]);
        assert_eq!(
            r["copy_changed_greedy"],
            raw_c["generated"] != copied["generated"]
        );
        let raw_coarse = ints(&r["raw_coarse_scores"]);
        let mixed_coarse = ints(&r["mixed_coarse_scores"]);
        let allowed = r["coarse_admissible"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| x.as_bool().unwrap())
            .collect::<Vec<_>>();
        assert_eq!(
            (raw_coarse.len(), mixed_coarse.len(), allowed.len()),
            (64, 64, 64)
        );
        let target_c = u(&r["target_coarse"]);
        let target_f = u(&r["target_fine"]);
        assert_eq!(u(&r["target_slot"]), target_c * 64 + target_f);
        assert_eq!(r["target_raw_coarse_score"], raw_coarse[target_c]);
        assert_eq!(r["target_mixed_coarse_score"], mixed_coarse[target_c]);
        assert_eq!(r["target_coarse_admissible"], allowed[target_c]);
        let coarse_raw = argbest(&raw_coarse, &allowed);
        let coarse_mix = argbest(&mixed_coarse, &allowed);
        assert_eq!(u(&raw_c["coarse"]), coarse_raw);
        assert_eq!(u(&copied["coarse"]), coarse_mix);
        assert_eq!(r["chosen_raw_coarse_score"], raw_coarse[coarse_raw]);
        assert_eq!(r["chosen_mixed_coarse_score"], mixed_coarse[coarse_mix]);
        let nheads = u(&r["head_count"]);
        let heads = r["per_head"].as_array().unwrap();
        assert_eq!(heads.len(), nheads);
        let gates = ints(&r["copy_gates"]);
        assert_eq!(gates.len(), nheads);
        let has_copy = r["copy_present"].as_bool().unwrap();
        assert_eq!(r["gate_all_zero"], gates.iter().all(|&g| g == 0));
        let mut slots = Vec::new();
        let mut source_sum = [0i64; 2];
        let mut target_sum = 0i64;
        let source_entries = [u(&r["source_entries"][0]), u(&r["source_entries"][1])];
        let mut picked = [false; 2];
        let mut sparse = [false; 2];
        let mut cursor = [false; 2];
        let mut cursor_active = false;
        for (h, head) in heads.iter().enumerate() {
            assert_eq!(u(&head["head"]), h);
            assert_eq!(head["gate_q15"], gates[h]);
            let pick = head["picked_entry_score_weight"].as_array().unwrap();
            let c = head["cursor_entries_weight"].as_array().unwrap();
            let voted = head["actual_voted_entries_step_token_slot_weight"]
                .as_array()
                .unwrap();
            let vslots = slot_vec(&head["actual_voted_slots"]);
            if !c.is_empty() {
                cursor_active = true;
            }
            for item in pick {
                assert_eq!(item.as_array().unwrap().len(), 3);
                let e = u(&item[0]);
                let weight = i(&item[2]);
                for j in 0..2 {
                    if e == source_entries[j] {
                        picked[j] = true;
                        sparse[j] |= weight > 0;
                    }
                }
            }
            for item in c {
                let e = u(&item[0]);
                for j in 0..2 {
                    if e == source_entries[j] && i(&item[1]) > 0 {
                        cursor[j] = true;
                    }
                }
            }
            assert_eq!(voted.len(), vslots.len());
            for (item, &(slot, w)) in voted.iter().zip(&vslots) {
                assert_eq!(item.as_array().unwrap().len(), 5);
                let e = u(&item[0]);
                assert_eq!(u(&item[3]), slot);
                assert_eq!(i(&item[4]), w);
                for j in 0..2 {
                    if e == source_entries[j] && w > 0 {
                        source_sum[j] += i64::from(w) * i64::from(gates[h]);
                    }
                }
                if slot == u(&r["target_slot"]) && w > 0 {
                    target_sum += i64::from(w) * i64::from(gates[h]);
                }
            }
            slots.push(vslots);
            head_checks += 1;
        }
        assert_eq!(r["actor_source_picked"], picked[actor]);
        assert_eq!(r["actor_source_sparse_positive"], sparse[actor]);
        assert_eq!(r["actor_source_cursor"], cursor[actor]);
        assert_eq!(
            r["actor_source_weighted_gate_votes"],
            source_sum[actor].to_string()
        );
        assert_eq!(
            r["actor_source_votes_by_actor"][0],
            source_sum[0].to_string()
        );
        assert_eq!(
            r["actor_source_votes_by_actor"][1],
            source_sum[1].to_string()
        );
        assert_eq!(
            r["target_token_weighted_gate_votes"],
            target_sum.to_string()
        );
        assert_eq!(r["any_copy_gate_nonzero"], gates.iter().any(|&x| x > 0));
        let coarse_copies = slots.iter().map(|s| kv_copy_coarse(s)).collect::<Vec<_>>();
        for cell in 0..64 {
            let terms = coarse_copies
                .iter()
                .zip(&gates)
                .map(|(s, &g)| (s[cell], g))
                .collect::<Vec<_>>();
            let reconstructed = if !has_copy {
                raw_coarse[cell]
            } else {
                kv_mix_heads(raw_coarse[cell], &terms)
            };
            assert_eq!(
                mixed_coarse[cell], reconstructed,
                "native coarse copy mix mismatch"
            );
            logit_checks += 1;
        }
        for (copy_enabled, choice) in [(false, raw_c.clone()), (true, copied.clone())] {
            let cell = u(&choice["coarse"]);
            let raw = ints(&choice["raw_fine"]);
            let mixed = ints(&choice["mixed_fine"]);
            assert_eq!(raw.len(), 64);
            assert_eq!(mixed.len(), 64);
            for f in 0..64 {
                let t = slots
                    .iter()
                    .map(|s| kv_copy_fine(s, cell)[f])
                    .collect::<Vec<_>>();
                let terms = t
                    .iter()
                    .zip(&gates)
                    .map(|(&copy, &g)| (copy, g))
                    .collect::<Vec<_>>();
                // The raw-no-copy control must deliberately bypass copy mixing.
                let calculated = if copy_enabled && has_copy {
                    kv_mix_heads(raw[f], &terms)
                } else {
                    raw[f]
                };
                assert_eq!(
                    mixed[f], calculated,
                    "native selected-cell fine mix mismatch"
                );
                logit_checks += 1;
            }
        }
        let first = u(&r["first_physical_source"]);
        let c = by.entry((panel.clone(), condition.clone())).or_default();
        c.rows += 1;
        c.copies += usize::from(has_copy);
        c.copy_changes_greedy += usize::from(raw_c["generated"] != r["actual_generated"]);
        c.nonzero_gates += usize::from(gates.iter().any(|&x| x > 0));
        c.correct_generated += usize::from(actual == expected);
        c.correct_source_sparse += usize::from(sparse[actor]);
        c.actor_source_copy_vote += usize::from(source_sum[actor] > 0);
        c.target_slot_copy_vote += usize::from(target_sum > 0);
        c.target_cell_beats += usize::from(target_c == coarse_mix);
        c.target_cell_improved += usize::from(mixed_coarse[target_c] > raw_coarse[target_c]);
        c.cursor_rows += usize::from(cursor_active);
        c.source_sparse_without_generated += usize::from(sparse[actor] && actual != expected);
        c.correct_source_vote_without_generated +=
            usize::from(source_sum[actor] > 0 && actual != expected);
        c.targets_wrong_cell += usize::from(target_c != coarse_mix);
        c.copy_changed_coarse += usize::from(coarse_raw != coarse_mix);
        if source_sum[actor] > 0 && target_c != coarse_mix {
            counterexamples.push(json!({"panel":panel,"frame":condition,"article":a,
       "swap":swap,"reverse":rev,"actor":actor,"target_cell":target_c,
       "chosen_cell":coarse_mix,"target_mixed":mixed_coarse[target_c],
       "chosen_mixed":mixed_coarse[coarse_mix],
       "actor_weighted_votes":source_sum[actor].to_string()}));
        }
        let _ = first;
    }
    assert_eq!(counted.len(), 96);
    for ((panel, condition), c) in &by {
        println!(
            "{}",
            json!({"stage":"group_summary","panel":panel,"frame":condition,
   "rows":c.rows,"copy_present":c.copies,"nonzero_gate_rows":c.nonzero_gates,
   "copy_changes_greedy":c.copy_changes_greedy,
   "changed_coarse":c.copy_changed_coarse,
   "cursor_active_rows":c.cursor_rows,
   "correct_generated":c.correct_generated,
   "correct_actor_sparse":c.correct_source_sparse,
   "correct_actor_copy_votes":c.actor_source_copy_vote,
   "target_token_copy_votes":c.target_slot_copy_vote,
   "target_coarse_selected":c.target_cell_beats,
   "target_coarse_boosted":c.target_cell_improved,
   "sparse_correct_but_wrong_generated":c.source_sparse_without_generated,
   "copy_correct_source_but_wrong_generated":c.correct_source_vote_without_generated,
   "wrong_selected_coarse_cell":c.targets_wrong_cell})
        );
    }
    println!(
        "{}",
        json!({"stage":"audit","result":"PASS","rows":counted.len(),
   "per_head_sparsing_and_cursor_provenance_checks":head_checks,
   "exact_original_copy_mixture_cells":logit_checks,
   "genuine_actor_source_vote_but_wrong_coarse_counterexamples":counterexamples.len(),
   "counterexample_examples":counterexamples.into_iter().take(6).collect::<Vec<_>>(),
   "saved_only_no_model":true,"s21_test_unopened":true})
    );
}
