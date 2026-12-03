//! S35D posthoc registered optimizer-only side-effect control.
//! No NTP labels or source addresses enter this experiment.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model,
};
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn geometric_hash(m: &ButterflyV4Model) -> String {
    let k = m.kv.as_ref().unwrap();
    let mut h = Sha256::new();
    for l in [&k.wq, &k.wk] {
        for x in l
            .b_in
            .shears
            .iter()
            .chain(&l.diag_q12)
            .chain(&l.b_out.shears)
        {
            h.update(x.to_le_bytes());
        }
    }
    format!("{:x}", h.finalize())
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        3,
        "USAGE S35D ORIGINAL_V4_MODEL REGISTERED_S35_RECEIPT"
    );
    let bytes = fs::read(&args[1]).unwrap();
    let orig_sha = sha(&bytes);
    assert_eq!(
        orig_sha,
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let original = fs::read_to_string(&args[2]).unwrap();
    let steps: Vec<Value> = original
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .filter(|v: &Value| v["stage"] == "one_native_full_adamw_step")
        .collect();
    assert_eq!(steps.len(), 3);
    let after = |arm: &str| -> String {
        steps.iter().find(|v| v["arm"] == arm).unwrap()["after_wq_wk_sha256"]
            .as_str()
            .unwrap()
            .to_string()
    };
    let correct = after("correct");
    let exchanged = after("exchanged");
    let disabled = after("disabled");
    assert_eq!(
        correct, exchanged,
        "label-specific native geometric update differs from other arm"
    );
    let mut m = ButterflyV4Model::from_bytes(&bytes).unwrap();
    assert_eq!(sha(&m.to_bytes()), orig_sha);
    let before_geometry = geometric_hash(&m);
    assert_eq!(before_geometry, disabled);
    let mut grad = ButterflyV4Grad::zeros_for(&m);
    grad.g_kv.as_mut().unwrap().trunk = true;
    let mut adam = ButterflyV4AdamState::zeros_for(&m);
    m.apply_adamw_step(&grad, &mut adam, 512, 20, 16, true, true, 35);
    let after_geometry = geometric_hash(&m);
    let after_model_sha = sha(&m.to_bytes());
    assert_eq!(
        after_geometry, correct,
        "S35D zero-gradient WQ/WK differs from real NTP arm"
    );
    assert_ne!(
        after_geometry, before_geometry,
        "expected WQ/WK zero-gradient optimizer movement"
    );
    println!(
        "{}",
        json!({
            "schema":"ncq001s35d/original-native-zero-adamw-gradient/1",
            "original_checkpoint_sha256":orig_sha,
            "original_s35_evidence_sha256":sha(original.as_bytes()),
            "geometry_before_sha256":before_geometry,
            "geometry_after_zero_gradient_sha256":after_geometry,
            "geometry_after_correct_ntp_sha256":correct,
            "geometry_after_exchanged_ntp_sha256":exchanged,
            "geometry_after_disabled_no_update_sha256":disabled,
            "whole_model_after_zero_gradient_sha256":after_model_sha,
            "optimizer_effects_equal_both_ntp_arm_geometries":true,
            "all_parameter_gradients_zero":true,
            "fixed_lr_q8":512,"fixed_wd_shift":20,"fixed_eps":16,
            "fixed_sparse_skip":true,"fixed_learn_pkm_keys":true,"fixed_seed":35,
            "original_test_opened":false
        })
    );
}
