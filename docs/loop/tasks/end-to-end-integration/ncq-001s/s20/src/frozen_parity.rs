//! Opt-in finite witness on the first published S20 TRAIN prompt.
use super::*;
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyLinearAdamStateV4, ButterflyV4AdamState, ButterflyV4Grad, KvAdamStateV4,
};

fn compare_moments(a: &ButterflyLinearAdamStateV4, b: &ButterflyLinearAdamStateV4) {
    assert_eq!(a.m_b_in, b.m_b_in);
    assert_eq!(a.v_b_in, b.v_b_in);
    assert_eq!(a.m_diag, b.m_diag);
    assert_eq!(a.v_diag, b.v_diag);
    assert_eq!(a.m_b_out, b.m_b_out);
    assert_eq!(a.v_b_out, b.v_b_out);
}

#[test]
#[ignore = "requires S21B_FROZEN_INPUTS pointing to the original pinned artifact and tokenizer"]
fn s21b_real_frozen_s20_gradient_matches_full_optimizer() -> Result<(), Box<dyn std::error::Error>>
{
    let root = std::path::PathBuf::from(std::env::var("S21B_FROZEN_INPUTS")?);
    let token_bytes = fs::read(root.join("tokenizer.json"))?;
    let model_bytes = fs::read(root.join("kv-ptr.uorbfy04"))?;
    assert_eq!(
        hex(&token_bytes),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        hex(&model_bytes),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let original = ButterflyV4Model::from_bytes(&model_bytes)?;
    let source = original.kv.as_ref().ok_or("missing V4 reader")?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&token_bytes).ok_or("missing tokenizer")?;
    let archive = include_str!("../evidence/source-credit.jsonl");
    let expected: serde_json::Value =
        serde_json::from_str(archive.lines().next().ok_or("missing receipt")?)?;
    let (receipt, gradient) = run(
        &ButterflyV4Prepared::from_model(&original)?,
        source,
        &tokenizer,
        0,
        false,
        0,
    );
    assert_eq!(receipt, expected);
    let mut digest = Sha256::new();
    for part in [&gradient.wq, &gradient.wk] {
        assert!(norm_g(part) > 0);
        for word in part.b_in.iter().chain(&part.diag_q12).chain(&part.b_out) {
            digest.update(word.to_le_bytes());
        }
    }

    let mut full = original.clone();
    let mut scoped = original.clone();
    let mut full_moments = ButterflyV4AdamState::zeros_for(&full);
    let mut scoped_moments = KvAdamStateV4::zeros(original.cfg.dim);
    let mut all_grads = ButterflyV4Grad::zeros_for(&original);
    all_grads.g_kv = Some(gradient);
    let step_seed = 0x6e63_7121;
    full.apply_adamw_step(
        &all_grads,
        &mut full_moments,
        8192,
        20,
        16,
        true,
        true,
        step_seed,
    );
    scoped.apply_research_source_wq_wk_step(
        all_grads.g_kv.as_ref().ok_or("missing gradient")?,
        &mut scoped_moments,
        8192,
        20,
        16,
        step_seed,
    )?;
    let full_read = full.kv.as_ref().ok_or("missing reference reader")?;
    let scoped_read = scoped.kv.as_mut().ok_or("missing scoped reader")?;
    assert_ne!(scoped_read.wq, source.wq);
    assert_ne!(scoped_read.wk, source.wk);
    assert_eq!(scoped_read.wq, full_read.wq);
    assert_eq!(scoped_read.wk, full_read.wk);
    let full_moments = full_moments
        .kv
        .as_ref()
        .ok_or("missing reference moments")?;
    compare_moments(&scoped_moments.wq, &full_moments.wq);
    compare_moments(&scoped_moments.wk, &full_moments.wk);
    assert_eq!(scoped.step, full.step);
    assert_eq!(scoped.step, original.step + 1);
    scoped_read.wq = source.wq.clone();
    scoped_read.wk = source.wk.clone();
    scoped.step = original.step;
    assert_eq!(scoped.to_bytes(), model_bytes);
    println!(
        "S21B-FROZEN-PARITY {}",
        json!({"gradient_sha256":format!("{:x}",digest.finalize()),
        "article":0,"reversed":false,"side":0,"cohort":"train","loss":receipt["correct_label_loss"],
        "wq_gradient_l1":receipt["native_butterfly_query_parameter_gradient_l1"],
        "wk_gradient_l1":receipt["native_butterfly_key_parameter_gradient_l1"],
        "poststep":full.step,"matching_projection_moment_arrays":12,"matching_weight_projections":2,
        "zero_nonprojection_model_changes":true,"archived_s20_receipt_equal":true})
    );
    Ok(())
}
