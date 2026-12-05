//! Preregistered separate integer-latent feasibility and actor-source proxy assay.
use super::*;
use crate::anti;
use crate::contrast;
const QRAW: &str = "b0677ddff9e96f532829b9be6eee9da33f9a3a2993af5686a478217525a1a198";
const PRIOR_WEIGHT: &str = "1c1b02ec449a0aabc55438b0d220bffb227d1a247e4397e50e6c0ac8ac552673";

pub fn run() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        4,
        "raw original native Q64 states, original frozen checkpoint, original tokenizer"
    );
    let raw = fs::read_to_string(&args[1]).unwrap();
    let modelbytes = fs::read(&args[2]).unwrap();
    let tokbytes = fs::read(&args[3]).unwrap();
    assert_eq!(sha(raw.as_bytes()), QRAW);
    assert_eq!(sha(&modelbytes), MODEL);
    assert_eq!(sha(&tokbytes), TOK);
    let header: Value = serde_json::from_str(raw.lines().next().unwrap()).unwrap();
    assert_eq!(header["model_sha256"], MODEL);
    assert_eq!(header["tokenizer_sha256"], TOK);
    assert_eq!(header["data_sha256"], DATA);
    let rows = decode(&raw);
    assert_eq!(rows.len(), 192);
    let training = rows.iter().filter(|r| r.article < 2).collect::<Vec<_>>();
    let strict = rows.iter().filter(|r| r.article >= 2).collect::<Vec<_>>();
    assert_eq!(training.len(), 96);
    assert_eq!(strict.len(), 96);
    assert_eq!(rows.iter().map(|r| r.q.len()).sum::<usize>(), 8208);
    let original_correct = 0usize;
    emit(
        json!({"stage":"seal","schema":"ar026c/contrastive-integer-native-Q64/1",
   "original_model_sha256":MODEL,"tokenizer_sha256":TOK,
   "original_state_receipt_uncompressed_sha256":QRAW,
   "original_input_BPE_sha256":DATA,
   "train_articles":[0,1],"strict_articles":[2,3],
   "original_native_token_steps":8208,
   "original_native_streams":192,"train_streams":96,"strict_streams":96,
   "dim":DIM,"horizons":H,"epochs":EPOCHS,"parameters":128,
   "floor_min":128,"floor_max":1024,"variance_threshold_quarter":true,
   "no_original_native_model_update":true,"S21_TEST_unopened":true,
   "no_source_index_in_training":true}),
    );
    let floors = anti::floors(&training);
    emit(json!({"stage":"train_floor_seal",
   "floor":floors.floor.to_vec(),
   "floor_sha256":anti::hash_i32(&floors.floor),
   "train_pairs":floors.pairs,
   "train_source_variance":floors.source_v.iter().map(|v|v.to_string()).collect::<Vec<_>>(),
   "train_target_variance":floors.target_v.iter().map(|v|v.to_string()).collect::<Vec<_>>(),
   "source_variance_sha256":anti::hash_variance(&floors.source_v),
   "target_variance_sha256":anti::hash_variance(&floors.target_v),
   "floor_max_saturation":floors.saturated,
   "only_train_source_used":true}));
    let mut unconstrained = initial_weights();
    let (uloss, uupdates, upairs) = train_predictor(&mut unconstrained, &training, false);
    assert_eq!(
        weights_hash(&unconstrained),
        PRIOR_WEIGHT,
        "original AR026 training baseline must exactly reproduce"
    );
    emit(
        json!({"stage":"training_seal","arm":"unconstrained_correct",
   "train_total_L1":uloss,"train_updates":uupdates,"train_pairs":upairs,
   "floor_projections":0,"weights":unconstrained.to_vec(),
   "weights_sha256":weights_hash(&unconstrained),"prior_AR026_weight_sha256_matched":true,
   "before_strict":true}),
    );
    let mut correct = initial_weights();
    let (closs, cupdates, cpairs, cproject) =
        anti::train_projected(&mut correct, &training, false, &floors.floor);
    let mut wrong = initial_weights();
    let (wloss, wupdates, wpairs, wproject) =
        anti::train_projected(&mut wrong, &training, true, &floors.floor);
    assert_eq!(upairs, cpairs);
    assert_eq!(upairs, wpairs);
    for (arm, w, l, u, p, project) in [
        ("floor_correct", &correct, closs, cupdates, cpairs, cproject),
        ("floor_shuffled", &wrong, wloss, wupdates, wpairs, wproject),
    ] {
        let below = (0..DIM).filter(|&d| w[d].abs() < floors.floor[d]).count();
        emit(json!({"stage":"training_seal","arm":arm,"train_total_L1":l,
      "train_updates":u,"train_pairs":p,"floor_projections":project,
      "posttrain_below_variance_floor":below,
      "weights":w.to_vec(),"weights_sha256":weights_hash(w),
      "before_strict":true}));
    }
    let mut contrast_correct = initial_weights();
    let (kcloss, kcupdates, kcpairs, kcactive, kcproject) =
        contrast::contrastive_train(&mut contrast_correct, &training, false, &floors.floor);
    let mut contrast_wrong = initial_weights();
    let (kwloss, kwupdates, kwpairs, kwactive, kwproject) =
        contrast::contrastive_train(&mut contrast_wrong, &training, true, &floors.floor);
    assert_eq!(kcpairs, kwpairs);
    for (arm, w, l, u, p, a, pr) in [
        (
            "contrast_correct",
            &contrast_correct,
            kcloss,
            kcupdates,
            kcpairs,
            kcactive,
            kcproject,
        ),
        (
            "contrast_shuffled",
            &contrast_wrong,
            kwloss,
            kwupdates,
            kwpairs,
            kwactive,
            kwproject,
        ),
    ] {
        emit(
            json!({"stage":"contrast_training_seal","arm":arm,"train_total_positive_L1":l,
           "train_updates":u,"train_pairs":p,"margin_activated_pairs":a,
           "floor_projections":pr,"weights_sha256":weights_hash(w),
           "weights":w.to_vec(),"before_strict":true}),
        );
    }
    let zero = [0i32; 128];
    let identity = initial_weights();
    let states = [
        ("zero", &zero),
        ("identity", &identity),
        ("unconstrained_correct", &unconstrained),
        ("floor_correct", &correct),
        ("floor_shuffled", &wrong),
        ("contrast_correct", &contrast_correct),
        ("contrast_shuffled", &contrast_wrong),
    ];
    emit(
        json!({"stage":"training_complete_seal","arms":states.iter().map(|(a,_)|a).collect::<Vec<_>>(),
   "weights_sha256s":states.iter().map(|(a,w)|json!({"arm":a,"hash":weights_hash(w)})).collect::<Vec<_>>(),
   "no_strict_label_in_gradients":true,
   "all_trained_before_strict":true}),
    );
    let mut metrics = Vec::<Value>::new();
    for (arm, w) in &states {
        for metric in evaluate(arm, w, &strict) {
            emit(metric.clone());
            metrics.push(metric);
        }
    }
    let mut rankings = Vec::<Value>::new();
    for (arm, w) in &states {
        for h in H {
            let metric = contrast::evaluate_ranking(arm, w, &strict, h);
            emit(metric.clone());
            rankings.push(metric);
        }
    }
    let rank = |arm: &str, h: usize| {
        rankings
            .iter()
            .find(|v| v["arm"] == arm && v["horizon"] == h)
            .unwrap()
    };
    let get = |arm: &str, h: usize| {
        metrics
            .iter()
            .find(|v| v["arm"] == arm && v["horizon"] == h)
            .unwrap()
    };
    let mut latent_feas = true;
    let mut noncollapse = true;
    let mut predictive = true;
    for h in H {
        let correct_loss = get("floor_correct", h)["total_L1"].as_u64().unwrap();
        let base_loss = get("identity", h)["total_L1"].as_u64().unwrap();
        let shuffled_loss = get("floor_shuffled", h)["total_L1"].as_u64().unwrap();
        let retained = get("floor_correct", h)["var_retained_25pct_dimensions"]
            .as_u64()
            .unwrap();
        noncollapse &= retained >= 32;
        predictive &=
            correct_loss * 100 <= base_loss * 95 && correct_loss * 100 <= shuffled_loss * 95;
        latent_feas &= retained >= 32
            && correct_loss * 100 <= base_loss * 95
            && correct_loss * 100 <= shuffled_loss * 95;
    }
    // All 96 frozen original actual GREEDY responses remain unchanged.
    let actual_correct = strict.iter().filter(|r| r.target == r.greedy).count();
    let actual_recip = strict
        .chunks_exact(2)
        .filter(|pair| pair[0].target == pair[0].greedy && pair[1].target == pair[1].greedy)
        .count();
    assert_eq!(actual_correct, original_correct);
    for (arm, w) in &states {
        for row in &strict {
            let before = &row.q[row.q.len() - 2];
            let pred = if *arm == "zero" {
                [0i32; DIM]
            } else {
                predict(w, before)
            };
            emit(
                json!({"stage":"strict_query_prediction","arm":arm,"panel":row.panel,
         "article":row.article,"reverse":row.reverse,"swap":row.swap,"side":row.side,
         "q64_predicted_quantized":pred.to_vec(),
         "original_last_Q64_quantized":row.q.last().unwrap().to_vec(),
         "original_native_greedy":row.greedy,"original_BPE_target":row.target,
         "no_target_BPE_in_predictor":true}),
            );
        }
    }
    let mut contrast_variance = true;
    let mut contrast_rank = true;
    let mut contrast_future_L1 = true;
    for h in H {
        let c = get("contrast_correct", h)["total_L1"].as_u64().unwrap();
        let s = get("contrast_shuffled", h)["total_L1"].as_u64().unwrap();
        let retained = get("contrast_correct", h)["var_retained_25pct_dimensions"]
            .as_u64()
            .unwrap();
        contrast_variance &= retained >= 32;
        contrast_future_L1 &= c * 100 <= s * 95;
        let cr = rank("contrast_correct", h);
        let sh = rank("contrast_shuffled", h);
        let b = rank("floor_correct", h);
        let correct = cr["correct_order"].as_u64().unwrap();
        let pairs = cr["pairs"].as_u64().unwrap();
        let shuffled = sh["correct_order"].as_u64().unwrap();
        let baseline = b["correct_order"].as_u64().unwrap();
        contrast_rank &= correct * 100 >= pairs * 60
            && correct * 100 >= shuffled * 100 + pairs * 10
            && correct * 100 >= baseline * 100 + pairs * 10;
    }
    let contrast_qualified = contrast_variance && contrast_rank && contrast_future_L1;
    let full = contrast_qualified && actual_correct >= 1 && actual_recip >= 2;
    assert_eq!(sha(&modelbytes), MODEL);
    emit(
        json!({"stage":"summary","latent_anti_collapse_pass":noncollapse,
   "latent_predictive_loss_pass":predictive,
   "latent_feasibility_pass":latent_feas,
   "contrast_variance_pass":contrast_variance,
   "contrast_ranking_pass":contrast_rank,
   "contrast_future_L1_pass":contrast_future_L1,
   "contrast_latent_qualified":contrast_qualified,
   "original_native_BPE_correct_strict96":actual_correct,
   "original_native_BPE_reciprocal_strict48":actual_recip,
   "original_native_full_GLM_gate":full,
   "ordinary_native_nondegradation_vacuous_original_unchanged":true,
   "frozen_original_model_unchanged":true,"no_checkpoint_promoted":true,
   "S21_TEST_unopened":true}),
    );
}
