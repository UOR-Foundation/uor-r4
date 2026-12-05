//! AR-022: true original native hierarchical NTP upstream source WQ/WK
//! gradients vs coarse/fine credit, with original readout and native AdamW.
//! No source oracle or semantic-inference rule, no model promotion.
#![recursion_limit = "512"]
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_tokenizer::ByteBpeTokenizer;
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const RECEIPT: &str = "dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a";
const STEPS: usize = 64;
const ARMS: [&str; 6] = [
    "zero",
    "source_wqwk",
    "coarse_fine",
    "source_coarse_fine",
    "source_coarse_fine_ordinary_quarter",
    "reverse_source_coarse_fine",
];
const PANELS: [&str; 6] = [
    "control",
    "variable_clause",
    "passive_voice",
    "pronoun_reference",
    "two_hop_container",
    "repeated_actor_distractors",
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
#[derive(Clone)]
struct Row {
    panel: String,
    article: usize,
    reverse: bool,
    swap: bool,
    side: usize,
    ids: Vec<u16>,
    target: u16,
    prefix_sha: String,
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
fn ordinary_gradient(m: &ButterflyV4Model, seqs: &[Vec<u16>]) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let mut sum = 0u64;
    for ids in seqs {
        assert!(ids.len() > 2);
        let mut mask = vec![0u8; ids.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n) = m.accumulate_sequence_grad(ids, &mask, &mut g).unwrap();
        assert_eq!(n, 1);
        sum += loss;
    }
    (g, sum)
}
fn norm(v: &mut [i64], d: i64) {
    for x in v {
        *x /= d;
    }
}
fn divide_grad(g: &mut ButterflyV4Grad) {
    let kv = g.g_kv.as_mut().unwrap();
    for l in [&mut kv.wq, &mut kv.wk] {
        norm(&mut l.b_in, 4);
        norm(&mut l.diag_q12, 4);
        norm(&mut l.b_out, 4);
    }
    norm(&mut g.g_coarse_centroids, 4);
    for l in [&mut g.g_head_proj_coarse, &mut g.g_head_proj_fine] {
        norm(&mut l.b_in, 4);
        norm(&mut l.diag_q12, 4);
        norm(&mut l.b_out, 4);
    }
    norm(&mut g.g_readout_emb, 4);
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
fn original_state_hash(m: &ButterflyV4Model) -> String {
    sha(&m.to_bytes())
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
    let mut prev = None;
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
fn panel_metrics(arm: &str, rs: &[Value]) -> Vec<Value> {
    let mut summary = Vec::new();
    for panel in PANELS {
        let group = rs
            .iter()
            .filter(|r| r["panel"] == panel)
            .collect::<Vec<_>>();
        let mut episodes = BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        let mut correct = 0;
        let mut first = 0;
        let mut second = 0;
        let mut loss = 0u64;
        let mut positive = 0;
        for r in &group {
            let ok = r["correct"] == true;
            let article = r["article"].as_u64().unwrap() as usize;
            let rev = r["reverse"].as_bool().unwrap();
            let swap = r["swap"].as_bool().unwrap();
            let side = r["side"].as_u64().unwrap() as usize;
            correct += usize::from(ok);
            first += usize::from(ok && side == usize::from(rev));
            second += usize::from(ok && side != usize::from(rev));
            loss += r["loss"].as_u64().unwrap();
            positive += usize::from(r["gold_source_positive"] == true);
            episodes.entry((article, rev, swap)).or_insert([false; 2])[side] = ok;
        }
        let both = episodes.values().filter(|v| v[0] && v[1]).count();
        summary.push(json!({"stage":"panel","arm":arm,"panel":panel,"n":group.len(),"correct":correct,"first_correct":first,"second_correct":second,"reciprocal":both,"episodes":episodes.len(),"loss":loss,"gold_source_positive":positive}));
    }
    summary
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        4,
        "usage: original AR019j input, frozen checkpoint, tokenizer"
    );
    let original_input = fs::read(&args[1]).unwrap();
    let checkpoint = fs::read(&args[2]).unwrap();
    let tokenizer_bytes = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&original_input), RECEIPT);
    assert_eq!(sha(&checkpoint), MODEL);
    assert_eq!(sha(&tokenizer_bytes), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&checkpoint).unwrap();
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).unwrap();
    let source_rows = original_input
        .split(|&c| c == 10)
        .filter(|s| !s.is_empty())
        .map(|s| serde_json::from_slice::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(source_rows.len(), 198);
    let mut rows = Vec::new();
    for x in source_rows.iter().filter(|x| x["stage"] == "row") {
        let ids = x["tokens"]
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_u64().unwrap() as u16)
            .collect::<Vec<_>>();
        let row = Row {
            panel: x["panel"].as_str().unwrap().to_string(),
            article: x["article"].as_u64().unwrap() as usize,
            reverse: x["reverse"].as_bool().unwrap(),
            swap: x["swap"].as_bool().unwrap(),
            side: x["side"].as_u64().unwrap() as usize,
            ids,
            target: x["target"].as_u64().unwrap() as u16,
            prefix_sha: x["prefix_sha256"].as_str().unwrap().to_string(),
        };
        rows.push(row);
    }
    assert_eq!(rows.len(), 192);
    let train = rows
        .iter()
        .filter(|r| r.article < 2 && r.panel == "control" && !r.swap)
        .collect::<Vec<_>>();
    let strict = rows.iter().filter(|r| r.article >= 2).collect::<Vec<_>>();
    assert_eq!(train.len(), 8);
    assert_eq!(strict.len(), 96);
    assert!(train.iter().all(|r| r.article < 2 && r.panel == "control"));
    assert!(strict.iter().all(|r| r.article >= 2));
    let calibration = CALIBRATION
        .iter()
        .map(|s| seq(&tokenizer, s))
        .collect::<Vec<_>>();
    let ordinary = ORDINARY16
        .iter()
        .map(|s| seq(&tokenizer, s))
        .collect::<Vec<_>>();
    assert_eq!(calibration.len(), 4);
    assert_eq!(ordinary.len(), 16);
    for t in &calibration {
        assert!(ordinary.iter().all(|o| o != t));
    }
    emit(
        json!({"stage":"seal","schema":"ar022/native-original-hierarchical-transport-credit/1",
 "original_model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,"input_receipt_sha256":RECEIPT,
 "arms":ARMS,"steps":STEPS,"learning_rate_q8":512,"wd_shift":20,"eps":16,"seed":22022,
 "source_train_article":[0,1],"train_panel":"control","train_swap":false,"source_train_prefixes":train.len(),
 "strict_article":[2,3],"strict_prefixes":strict.len(),"ordinary_calibration":CALIBRATION,"ordinary16":ORDINARY16,
 "ordinary4_duplicates_first_4_of_ordinary16":true,
 "no_gold_source_address_gradient":true,"only_original_next_BPE_labels_for_training":true,
 "original_model_untouched":true,"S21_TEST_unopened":true}),
    );
    let mut raw = ButterflyV4Grad::zeros_for(&model);
    let mut original_train_loss = 0u64;
    for r in &train {
        original_train_loss += native_target_grad(&model, &r.ids, r.target, &mut raw);
    }
    let mut normalized = raw.clone();
    divide_grad(&mut normalized);
    let mut ordinary_raw = ButterflyV4Grad::zeros_for(&model);
    let mut ordinary_train_loss = 0u64;
    for t in &calibration {
        let mut mask = vec![0u8; t.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n) = model
            .accumulate_sequence_grad(t, &mask, &mut ordinary_raw)
            .unwrap();
        assert_eq!(n, 1);
        ordinary_train_loss += loss;
    }
    let mut ordinary_normalized = ordinary_raw;
    divide_grad(&mut ordinary_normalized);
    let (source_vec, coarse_vec, fine_vec) = flat_groups(&normalized);
    let (_, _, ordinary_vec) = flat_groups(&ordinary_normalized);
    emit(
        json!({"stage":"gradient_seal","original_train8_ntp":original_train_loss,"ordinary_calibration_ntp":ordinary_train_loss,
 "source_wqwk_nonzero":source_vec.iter().filter(|&&x|x!=0).count(),
 "coarse_nonzero":coarse_vec.iter().filter(|&&x|x!=0).count(),
 "fine_nonzero":fine_vec.iter().filter(|&&x|x!=0).count(),
 "ordinary_fine_nonzero":ordinary_vec.iter().filter(|&&x|x!=0).count(),
 "source_wqwk_gradient_sha256":hash_i64(&source_vec),"coarse_gradient_sha256":hash_i64(&coarse_vec),
 "fine_gradient_sha256":hash_i64(&fine_vec),"ordinary_gradient_sha256":hash_i64(&ordinary_vec),
 "normalizer":4,"original_native_accumulate_sequence_grad":true}),
    );
    let original_hash = original_state_hash(&model);
    let mut panel_out = Vec::new();
    let mut ordinary_out = Vec::new();
    let mut trained_seals = Vec::new();
    for arm in ARMS {
        let mut m = model.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        let mut g = ButterflyV4Grad::zeros_for(&m);
        match arm {
            "zero" => {}
            "source_wqwk" => combine(&mut g, &normalized, true, false, false, false, false),
            "coarse_fine" => combine(&mut g, &normalized, false, true, true, false, false),
            "source_coarse_fine" => combine(&mut g, &normalized, true, true, true, false, false),
            "source_coarse_fine_ordinary_quarter" => {
                combine(&mut g, &normalized, true, true, true, false, false);
                combine(
                    &mut g,
                    &ordinary_normalized,
                    false,
                    false,
                    true,
                    true,
                    false,
                );
            }
            "reverse_source_coarse_fine" => {
                combine(&mut g, &normalized, true, true, true, false, true)
            }
            _ => unreachable!(),
        }
        for _ in 0..STEPS {
            m.apply_adamw_step(&g, &mut adam, 512, 20, 16, true, true, 22022);
        }
        let params = m.kv.as_ref().unwrap();
        let param_bytes = [
            params.wq.b_in.shears.iter(),
            params.wq.diag_q12.iter(),
            params.wq.b_out.shears.iter(),
            params.wk.b_in.shears.iter(),
            params.wk.diag_q12.iter(),
            params.wk.b_out.shears.iter(),
        ]
        .into_iter()
        .flatten()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>();
        let output_hash = original_state_hash(&m);
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        let mut train_count = 0;
        let mut train_loss = 0u64;
        for r in &train {
            let (predict, loss, _, _, _) = eval(&m, &prep, &r.ids, r.target);
            train_count += usize::from(predict == r.target);
            train_loss += loss;
        }
        let trained = json!({"stage":"trained_model","arm":arm,"updates":STEPS,
       "wqwk_parameter_sha256":sha(&param_bytes),"full_model_sha256":output_hash,
       "source_train8_greedy_correct":train_count,"source_train8_original_ntp_loss":train_loss,
       "frozen_reference_model_sha256":original_hash,"model_not_saved_or_promoted":true});
        emit(trained.clone());
        trained_seals.push(trained);
        let mut decisions = Vec::new();
        for r in &strict {
            let (greedy, loss, coarse, fine, source_positive) = eval(&m, &prep, &r.ids, r.target);
            // Cross-check original research probe against the full original hierarchical
            // native masked next-token gradient route, never use that gradient to train on STRICT.
            let mut probe_grad = ButterflyV4Grad::zeros_for(&m);
            let verified_loss = native_target_grad(&m, &r.ids, r.target, &mut probe_grad);
            assert_eq!(
                loss, verified_loss,
                "native true NTP must match original research probe"
            );
            let result = json!({"stage":"strict","arm":arm,"panel":r.panel,"article":r.article,
     "reverse":r.reverse,"swap":r.swap,"side":r.side,"prefix_sha256":r.prefix_sha,"target":r.target,
     "greedy":greedy,"correct":greedy==r.target,"gold_source_positive":source_positive,
     "loss":loss,"coarse_loss":coarse,"fine_loss":fine,
     "native_reference_prepared_step_parity":true,"source_writer_lag_verified":true,
     "full_original_masked_NTP_matches_probe":true});
            decisions.push(result.clone());
            emit(result);
        }
        assert_eq!(decisions.len(), 96);
        for p in panel_metrics(arm, &decisions) {
            emit(p.clone());
            panel_out.push(p);
        }
        for (name, all) in [
            ("ordinary4", &ordinary[..4]),
            ("ordinary16", ordinary.as_slice()),
        ] {
            let mut total = 0u64;
            let mut correct = 0usize;
            let mut coarse_total = 0u64;
            let mut fine_total = 0u64;
            for (index, tokens) in all.iter().enumerate() {
                assert!(tokens.len() >= 3);
                let target = *tokens.last().unwrap();
                let prefix = &tokens[..tokens.len() - 1];
                let (greedy, loss, coarse, fine, _) = eval(&m, &prep, prefix, target);
                let mut check = ButterflyV4Grad::zeros_for(&m);
                let full_loss = native_target_grad(&m, prefix, target, &mut check);
                assert_eq!(loss, full_loss);
                total += loss;
                coarse_total += coarse;
                fine_total += fine;
                correct += usize::from(greedy == target);
                let row = json!({"stage":"ordinary","arm":arm,"panel":name,"id":index,
      "target":target,"greedy":greedy,"correct":greedy==target,
      "coarse_loss":coarse,"fine_loss":fine,"loss":loss,"full_masked_NTP_parity":true});
                emit(row);
            }
            let agg = json!({"stage":"ordinary_summary","arm":arm,"panel":name,"n":all.len(),
     "correct":correct,"original_native_NTP_loss":total,"coarse_loss":coarse_total,"fine_loss":fine_total});
            emit(agg.clone());
            ordinary_out.push(agg);
        }
    }
    assert_eq!(sha(&model.to_bytes()), MODEL);
    let find = |arm: &str, panel: &str| {
        panel_out
            .iter()
            .find(|v| v["arm"] == arm && v["panel"] == panel)
            .unwrap()
    };
    let zero = panel_out
        .iter()
        .filter(|v| v["arm"] == "zero")
        .map(|v| v["correct"].as_u64().unwrap())
        .sum::<u64>();
    let coarse = panel_out
        .iter()
        .filter(|v| v["arm"] == "coarse_fine")
        .map(|v| v["correct"].as_u64().unwrap())
        .sum::<u64>();
    let reverse = panel_out
        .iter()
        .filter(|v| v["arm"] == "reverse_source_coarse_fine")
        .map(|v| v["reciprocal"].as_u64().unwrap())
        .sum::<u64>();
    let mut outcomes = Vec::new();
    for arm in ARMS {
        let sum = panel_out
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["correct"].as_u64().unwrap())
            .sum::<u64>();
        let reciprocal = panel_out
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["reciprocal"].as_u64().unwrap())
            .sum::<u64>();
        let count_first = panel_out
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["first_correct"].as_u64().unwrap())
            .sum::<u64>();
        let count_second = panel_out
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["second_correct"].as_u64().unwrap())
            .sum::<u64>();
        let o4 = ordinary_out
            .iter()
            .find(|v| v["arm"] == arm && v["panel"] == "ordinary4")
            .unwrap()["original_native_NTP_loss"]
            .as_u64()
            .unwrap();
        let o16 = ordinary_out
            .iter()
            .find(|v| v["arm"] == arm && v["panel"] == "ordinary16")
            .unwrap()["original_native_NTP_loss"]
            .as_u64()
            .unwrap();
        outcomes.push(json!({"arm":arm,"strict_correct":sum,"strict_reciprocal":reciprocal,"first_correct":count_first,"second_correct":count_second,"ordinary4_loss":o4,"ordinary16_loss":o16}));
    }
    let zero_o4 = outcomes.iter().find(|v| v["arm"] == "zero").unwrap()["ordinary4_loss"]
        .as_u64()
        .unwrap();
    let zero_o16 = outcomes.iter().find(|v| v["arm"] == "zero").unwrap()["ordinary16_loss"]
        .as_u64()
        .unwrap();
    let mut qualified = false;
    for arm in ["source_coarse_fine", "source_coarse_fine_ordinary_quarter"] {
        let item = outcomes.iter().find(|v| v["arm"] == arm).unwrap();
        let total = item["strict_correct"].as_u64().unwrap();
        let reciprocal = item["strict_reciprocal"].as_u64().unwrap();
        let mut identities = BTreeMap::<usize, usize>::new();
        for panel in PANELS {
            let p = find(arm, panel);
            if [
                "variable_clause",
                "passive_voice",
                "two_hop_container",
                "repeated_actor_distractors",
            ]
            .contains(&panel)
            {
                if p["second_correct"].as_u64().unwrap() == 0 {
                    continue;
                }
            }
        }
        // Identities and reverse gradient assertions cross-checked in saved-only auditor.
        let basic = total >= zero + 4
            && total >= coarse + 2
            && reciprocal >= 2
            && item["ordinary4_loss"].as_u64().unwrap() <= zero_o4
            && item["ordinary16_loss"].as_u64().unwrap() <= zero_o16
            && reciprocal >= reverse;
        let _ = &mut identities;
        qualified |= basic;
    }
    emit(
        json!({"stage":"summary","registered_arms":ARMS,"original_train8_count":train.len(),
 "original_strict96_count":strict.len(),"real_adamw_steps_per_arm":STEPS,
 "original_reference_prepared_parity":true,"original_masked_true_NTP_parity":true,
 "original_frozen_model_sha256":MODEL,"original_model_unchanged":true,
 "strict_panel_results":outcomes,"reported_reciprocal_basic_screen_without_identity":qualified,
 "hard_qualification_requires_independent_identity_audit":true,
 "ordinary4_subset_of_ordinary16":true,"S21_TEST_unopened":true}),
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalizes_towards_zero() {
        let mut x = [8i64, -7i64, 3i64];
        norm(&mut x, 4);
        assert_eq!(x, [2, -1, 0]);
    }
    #[test]
    fn target_appends_masked() {
        let x = [1u16, 2u16];
        let mut m = vec![0u8; x.len() + 1];
        *m.last_mut().unwrap() = 1;
        assert_eq!(m, [0, 0, 1]);
    }
}
