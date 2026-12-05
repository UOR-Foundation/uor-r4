//! AR-023: online RECOMPUTED original hierarchical BPE gradients for native WQ/WK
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
const STEPS: usize = 12;
const ARMS: [&str; 5] = [
    "zero",
    "frozen_joint",
    "online_readout",
    "online_joint",
    "online_joint_ordinary",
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
fn projection_hash(m: &ButterflyV4Model) -> String {
    let kv = m.kv.as_ref().unwrap();
    let mut vals = Vec::new();
    for linear in [&kv.wq, &kv.wk] {
        for param in linear
            .b_in
            .shears
            .iter()
            .chain(&linear.diag_q12)
            .chain(&linear.b_out.shears)
        {
            vals.extend_from_slice(&param.to_le_bytes());
        }
    }
    sha(&vals)
}
fn batch_grad(m: &ButterflyV4Model, batch: &[&Row]) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let mut loss = 0u64;
    assert_eq!(batch.len(), 8);
    for row in batch {
        loss = loss
            .checked_add(native_target_grad(m, &row.ids, row.target, &mut g))
            .unwrap();
    }
    divide_grad(&mut g);
    (g, loss)
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 4, "input frozen model tokenizer");
    let raw = fs::read(&args[1]).unwrap();
    let frozen = fs::read(&args[2]).unwrap();
    let tokbytes = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&raw), RECEIPT);
    assert_eq!(sha(&frozen), MODEL);
    assert_eq!(sha(&tokbytes), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&frozen).unwrap();
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let originals = raw
        .split(|&x| x == 10)
        .filter(|s| !s.is_empty())
        .map(|s| serde_json::from_slice::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(originals.len(), 198);
    let mut rows = Vec::<Row>::new();
    for x in originals.iter().filter(|x| x["stage"] == "row") {
        rows.push(Row {
            panel: x["panel"].as_str().unwrap().to_string(),
            article: x["article"].as_u64().unwrap() as usize,
            reverse: x["reverse"].as_bool().unwrap(),
            swap: x["swap"].as_bool().unwrap(),
            side: x["side"].as_u64().unwrap() as usize,
            ids: x["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|t| t.as_u64().unwrap() as u16)
                .collect(),
            target: x["target"].as_u64().unwrap() as u16,
            prefix_sha: x["prefix_sha256"].as_str().unwrap().to_string(),
        });
    }
    assert_eq!(rows.len(), 192);
    let train = rows.iter().filter(|r| r.article < 2).collect::<Vec<_>>();
    let strict = rows.iter().filter(|r| r.article >= 2).collect::<Vec<_>>();
    assert_eq!(train.len(), 96);
    assert_eq!(strict.len(), 96);
    let mut batches = Vec::<Vec<&Row>>::new();
    for panel in PANELS {
        for swap in [false, true] {
            let mut batch = Vec::new();
            for article in 0..2 {
                for reverse in [false, true] {
                    for side in 0..2 {
                        let r = rows
                            .iter()
                            .find(|r| {
                                r.article == article
                                    && r.panel == panel
                                    && r.swap == swap
                                    && r.reverse == reverse
                                    && r.side == side
                            })
                            .unwrap();
                        batch.push(r);
                    }
                }
            }
            assert_eq!(batch.len(), 8);
            batches.push(batch);
        }
    }
    assert_eq!(batches.len(), STEPS);
    let keys = batches
        .iter()
        .flat_map(|b| {
            b.iter()
                .map(|r| (r.article, r.panel.clone(), r.swap, r.reverse, r.side))
        })
        .collect::<Vec<_>>();
    assert_eq!(keys.len(), 96);
    assert_eq!(
        keys.iter().collect::<std::collections::BTreeSet<_>>().len(),
        96
    );
    assert!(keys.iter().all(|(a, _, _, _, _)| *a < 2));
    let calibration = CALIBRATION
        .iter()
        .map(|s| seq(&tokenizer, s))
        .collect::<Vec<_>>();
    let ordinary = ORDINARY16
        .iter()
        .map(|s| seq(&tokenizer, s))
        .collect::<Vec<_>>();
    for t in &calibration {
        assert!(ordinary.iter().all(|x| x != t));
    }
    emit(
        json!({"stage":"seal","schema":"ar023/online-native-hierarchical-credit/1",
  "model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,"original_input_sha256":RECEIPT,
  "arms":ARMS,"steps":STEPS,"lr_q8":512,"wd_shift":20,"eps":16,"seed":23023,
  "minibatch_train_size":8,"train_rows":96,"strict_rows":96,
  "train_schedule":keys.iter().map(|(article,panel,swap,reverse,side)|json!({"article":article,"panel":panel,"swap":swap,"reverse":reverse,"side":side})).collect::<Vec<_>>(),
  "ordinary_calibration":CALIBRATION,"ordinary_heldout16":ORDINARY16,
  "ordinary4_first_four_of_ordinary16":true,
  "original_masked_next_BPE_only":true,"S21_TEST_unopened":true,"no_gold_source_address":true,
  "original_model_unchanged":true}),
    );
    // Freeze the twelve distinct original-minibatch gradient packets for frozen_joint.
    // This is intentionally not a single full-dataset gradient replicated twelve times.
    let frozen_batches = batches
        .iter()
        .map(|batch| batch_grad(&model, batch))
        .collect::<Vec<_>>();
    assert_eq!(frozen_batches.len(), STEPS);
    emit(
        json!({"stage":"frozen_gradient_seal","distinct_minibatches":frozen_batches.len(),
  "original_batch_ntp":frozen_batches.iter().map(|(_,loss)|loss).collect::<Vec<_>>(),
  "frozen_WQWK_gradient_sha256":frozen_batches.iter().map(|(g,_)|hash_i64(&flat_groups(g).0)).collect::<Vec<_>>(),
  "actual_original_hierarchical_BPTT":true}),
    );
    let mut trained = Vec::<(&str, ButterflyV4Model)>::new();
    for arm in ARMS {
        let mut m = model.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        for (batch_id, batch) in batches.iter().enumerate() {
            let (base, original_batch_loss) = if arm == "zero" {
                (ButterflyV4Grad::zeros_for(&m), 0u64)
            } else if arm == "frozen_joint" {
                frozen_batches[batch_id].clone()
            } else {
                batch_grad(&m, batch)
            };
            let mut selected = ButterflyV4Grad::zeros_for(&m);
            match arm {
                "zero" => {}
                "frozen_joint" | "online_joint" | "online_joint_ordinary" => {
                    combine(&mut selected, &base, true, true, true, false, false)
                }
                "online_readout" => combine(&mut selected, &base, false, true, true, false, false),
                _ => unreachable!(),
            }
            let ordinary_current_loss = if arm == "online_joint_ordinary" {
                let (mut og, loss) = ordinary_gradient(&m, &calibration);
                divide_grad(&mut og);
                combine(&mut selected, &og, false, false, true, true, false);
                Some(loss)
            } else {
                None
            };
            let (source, coarse, fine) = flat_groups(&selected);
            let gsrc = sha(&source
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>());
            let gcoarse = sha(&coarse
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>());
            let gfine = sha(&fine
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>());
            let frozen_source = hash_i64(&flat_groups(&frozen_batches[batch_id].0).0);
            m.apply_adamw_step(&selected, &mut adam, 512, 20, 16, true, true, 23023);
            emit(
                json!({"stage":"train_step","arm":arm,"step":batch_id+1,"panel":PANELS[batch_id/2],
    "swap":batch_id%2!=0,"batch_size":batch.len(),"train_loss_pre_update":original_batch_loss,
    "ordinary_calibration_loss_pre_update":ordinary_current_loss,
    "source_nonzero":source.iter().filter(|&&x|x!=0).count(),
    "coarse_nonzero":coarse.iter().filter(|&&x|x!=0).count(),
    "fine_nonzero":fine.iter().filter(|&&x|x!=0).count(),
    "source_grad_sha256":gsrc,"coarse_grad_sha256":gcoarse,"fine_grad_sha256":gfine,
    "frozen_original_batch_source_sha256":frozen_source,
    "wqwk_parameter_sha256_after_update":projection_hash(&m),
    "original_native_gradient_recomputed":arm!="frozen_joint"&&arm!="zero",
    "original_adamw_step":true}),
            );
        }
        emit(
            json!({"stage":"trained_model","arm":arm,"steps":STEPS,"checkpoint_sha256":original_state_hash(&m),
    "wqwk_parameter_sha256":projection_hash(&m),
    "checkpoint_not_saved_or_promoted":true,"heldout_not_used_for_optimizer":true}),
        );
        trained.push((arm, m));
    }
    assert_eq!(trained.len(), ARMS.len());
    emit(json!({"stage":"training_complete_seal","arm_names":ARMS,
    "final_model_hashes":trained.iter().map(|(a,m)|json!({"arm":a,"hash":original_state_hash(m)})).collect::<Vec<_>>(),
    "all_trained_before_heldout":true}));
    let mut all_panels = Vec::new();
    let mut ordinary_summaries = Vec::new();
    let mut all_strict = Vec::new();
    for (arm, m) in &trained {
        let prep = ButterflyV4Prepared::from_model(m).unwrap();
        let mut decisions = Vec::new();
        for r in &strict {
            let (pred, loss, coarse, fine, support) = eval(m, &prep, &r.ids, r.target);
            let mut full = ButterflyV4Grad::zeros_for(m);
            let check = native_target_grad(m, &r.ids, r.target, &mut full);
            assert_eq!(
                loss, check,
                "original masked next-BPE loss versus native probe"
            );
            let line = json!({"stage":"strict","arm":arm,"panel":r.panel,"article":r.article,
    "reverse":r.reverse,"swap":r.swap,"side":r.side,"target":r.target,
    "prefix_sha256":r.prefix_sha,"greedy":pred,"correct":pred==r.target,
    "loss":loss,"coarse_loss":coarse,"fine_loss":fine,
    "gold_source_positive":support,
    "original_native_forward_vs_prepared_exact":true,"physical_writer_key_lag_exact":true,
    "original_masked_next_BPE_gradient_loss_parity":true});
            emit(line.clone());
            decisions.push(line.clone());
            all_strict.push(line);
        }
        assert_eq!(decisions.len(), 96);
        for record in panel_metrics(arm, &decisions) {
            emit(record.clone());
            all_panels.push(record);
        }
        let mut original_rows = Vec::new();
        for (i, text) in ordinary.iter().enumerate() {
            let target = *text.last().unwrap();
            let prefix = &text[..text.len() - 1];
            let (pred, loss, coarse, fine, _) = eval(m, &prep, prefix, target);
            let mut exact = ButterflyV4Grad::zeros_for(m);
            assert_eq!(loss, native_target_grad(m, prefix, target, &mut exact));
            let record = json!({"stage":"ordinary","arm":arm,"id":i,"target":target,
    "greedy":pred,"correct":pred==target,"loss":loss,
    "coarse_loss":coarse,"fine_loss":fine,
    "original_masked_next_BPE_gradient_loss_parity":true});
            emit(record.clone());
            original_rows.push(record);
        }
        for (name, limit) in [("ordinary4", 4usize), ("ordinary16", 16usize)] {
            let mut sum = 0u64;
            let mut coarse = 0u64;
            let mut fine = 0u64;
            let mut good = 0usize;
            for x in original_rows.iter().take(limit) {
                sum += x["loss"].as_u64().unwrap();
                coarse += x["coarse_loss"].as_u64().unwrap();
                fine += x["fine_loss"].as_u64().unwrap();
                good += usize::from(x["correct"] == true);
            }
            let record = json!({"stage":"ordinary_summary","arm":arm,"panel":name,
    "n":limit,"correct":good,"loss":sum,"coarse_loss":coarse,"fine_loss":fine});
            emit(record.clone());
            ordinary_summaries.push(record);
        }
    }
    let lookup_ordinary = |arm: &str, panel: &str| {
        ordinary_summaries
            .iter()
            .find(|v| v["arm"] == arm && v["panel"] == panel)
            .unwrap()["loss"]
            .as_u64()
            .unwrap()
    };
    let lookup_panel = |arm: &str, panel: &str| {
        all_panels
            .iter()
            .find(|v| v["arm"] == arm && v["panel"] == panel)
            .unwrap()
    };
    let total = |arm: &str| {
        all_panels
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["correct"].as_u64().unwrap())
            .sum::<u64>()
    };
    let reciprocal = |arm: &str| {
        all_panels
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["reciprocal"].as_u64().unwrap())
            .sum::<u64>()
    };
    let ntp = |arm: &str| {
        all_panels
            .iter()
            .filter(|v| v["arm"] == arm)
            .map(|v| v["loss"].as_u64().unwrap())
            .sum::<u64>()
    };
    let zero4 = lookup_ordinary("zero", "ordinary4");
    let zero16 = lookup_ordinary("zero", "ordinary16");
    let mut qualifications = Vec::new();
    for arm in ["online_joint", "online_joint_ordinary"] {
        let second = [
            "variable_clause",
            "passive_voice",
            "two_hop_container",
            "repeated_actor_distractors",
        ]
        .iter()
        .all(|p| lookup_panel(arm, p)["second_correct"].as_u64().unwrap() >= 1);
        let mut ids = std::collections::BTreeSet::<usize>::new();
        for r in all_strict
            .iter()
            .filter(|r| r["arm"] == arm && r["correct"] == true)
        {
            let article = r["article"].as_u64().unwrap() as usize;
            let p = r["panel"].as_str().unwrap();
            let reverse = r["reverse"].as_bool().unwrap();
            let swap = r["swap"].as_bool().unwrap();
            let opposite = r["side"].as_u64().unwrap() as usize;
            if all_strict.iter().any(|x| {
                x["arm"] == arm
                    && x["panel"] == p
                    && x["article"] == article
                    && x["reverse"] == reverse
                    && x["swap"] == swap
                    && x["side"] != opposite
                    && x["correct"] == true
            }) {
                ids.insert(article);
            }
        }
        let gates = json!({"arm":arm,
   "strict_correct_at_least_4":total(arm)>=4,
   "strict_above_online_readout_by_2":total(arm)>=total("online_readout")+2,
   "strict_above_frozen_joint_by_2":total(arm)>=total("frozen_joint")+2,
   "reciprocal_two_or_more":reciprocal(arm)>=2,
   "reciprocal_both_heldout_articles":ids.len()>=2,
   "strict_second_on_each_hard_panel":second,
   "strict_NTP_nondegradation":ntp(arm)<=ntp("zero"),
   "ordinary4_NTP_nondegradation":lookup_ordinary(arm,"ordinary4")<=zero4,
   "ordinary16_NTP_nondegradation":lookup_ordinary(arm,"ordinary16")<=zero16});
        let mut passes = true;
        for key in [
            "strict_correct_at_least_4",
            "strict_above_online_readout_by_2",
            "strict_above_frozen_joint_by_2",
            "reciprocal_two_or_more",
            "reciprocal_both_heldout_articles",
            "strict_second_on_each_hard_panel",
            "strict_NTP_nondegradation",
            "ordinary4_NTP_nondegradation",
            "ordinary16_NTP_nondegradation",
        ] {
            passes &= gates[key] == true;
        }
        qualifications.push(json!({"arm":arm,"basic_qualified":passes,"gates":gates}));
    }
    let recorded = ARMS
        .iter()
        .map(|arm| {
            json!({"arm":arm,
  "strict_correct":total(arm),"reciprocal":reciprocal(arm),
  "strict_original_NTP":ntp(arm),
  "ordinary4_original_NTP":lookup_ordinary(arm,"ordinary4"),
  "ordinary16_original_NTP":lookup_ordinary(arm,"ordinary16")})
        })
        .collect::<Vec<_>>();
    assert_eq!(sha(&model.to_bytes()), MODEL);
    emit(
        json!({"stage":"summary","arms":ARMS,"train_minibatches":STEPS,
  "train_contexts":96,"heldout_contexts_per_arm":96,"original_adamw_updates_per_arm":STEPS,
  "native_ref_prepared_parity":true,"native_research_probe_original_masked_NTP_parity":true,
  "original_checkpoint_sha256":MODEL,"original_checkpoint_unchanged":true,
  "ordinary4_subset_of_ordinary16":true,"predeclared_qualification":qualifications,
  "measured":recorded,"S21_TEST_unopened":true,"no_checkpoint_promoted":true}),
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn integer_division_toward_zero() {
        let mut x = [-7i64, 7, 3, -3, 8, -8];
        norm(&mut x, 4);
        assert_eq!(x, [-1, 1, 0, 0, 2, -2]);
    }
    #[test]
    fn original_mask_is_target_only() {
        let prefix = vec![0u16, 55, 123];
        let mut v = prefix.clone();
        v.push(88);
        let mut mask = vec![0u8; v.len()];
        *mask.last_mut().unwrap() = 1;
        assert_eq!(mask, [0, 0, 0, 1]);
    }
}
