#![cfg_attr(not(feature = "cuda"), forbid(unsafe_code))]
#![cfg_attr(not(feature = "cuda"), allow(dead_code))]

mod cuda;
mod driver_check;
mod finite;
#[allow(dead_code, clippy::identity_op)]
#[path = "../../../../../../../crates/uor-r4-integer/src/lawful_likelihood.rs"]
pub mod lawful_likelihood;
mod train_eval;

use sha2::{Digest, Sha256};
use std::{
    env,
    error::Error,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

pub fn fail(msg: impl Into<String>) -> Box<dyn Error> {
    msg.into().into()
}

pub fn verify_file_sha256(path: &Path, expected_hex: &str, label: &str) -> Result<Vec<u8>> {
    let mut file = File::open(path)
        .map_err(|e| fail(format!("failed opening {label} at {}: {e}", path.display())))?;
    let len = file.metadata()?.len();
    let mut buf = Vec::with_capacity(usize::try_from(len)?);
    file.read_to_end(&mut buf)?;
    let actual = hex::encode(Sha256::digest(&buf));
    if actual != expected_hex {
        return Err(fail(format!(
            "{label} SHA-256 mismatch at {}: actual={actual} expected={expected_hex}",
            path.display()
        )));
    }
    Ok(buf)
}

pub fn load_uort_tokens(bytes: &[u8]) -> Result<Vec<u16>> {
    if bytes.len() < 64 || &bytes[..4] != b"UORT" {
        return Err(fail("invalid UORT header"));
    }
    let version = u32::from_le_bytes(bytes[4..8].try_into()?);
    let count = u64::from_le_bytes(bytes[8..16].try_into()?);
    let vocab = u32::from_le_bytes(bytes[16..20].try_into()?);
    if version != 1 || vocab != 4096 {
        return Err(fail(format!(
            "unsupported UORT version={version} vocab={vocab}"
        )));
    }
    let payload = &bytes[64..];
    if count.checked_mul(2) != Some(payload.len() as u64) {
        return Err(fail("UORT payload byte count mismatch"));
    }
    let mut tokens = Vec::with_capacity(usize::try_from(count)?);
    for pair in payload.chunks_exact(2) {
        let id = u16::from_le_bytes([pair[0], pair[1]]);
        if id >= 4096 {
            return Err(fail(format!("UORT token id {id} >= 4096")));
        }
        tokens.push(id);
    }
    Ok(tokens)
}

fn flag_val(args: &[String], name: &str) -> Result<String> {
    for i in 0..args.len() {
        if args[i] == name {
            return args
                .get(i + 1)
                .cloned()
                .ok_or_else(|| fail(format!("missing value for {name}")));
        }
    }
    Err(fail(format!("missing required flag {name}")))
}

fn opt_flag_val(args: &[String], name: &str) -> Option<String> {
    for i in 0..args.len() {
        if args[i] == name {
            return args.get(i + 1).cloned();
        }
    }
    None
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    let Some(cmd) = args.get(1).map(String::as_str) else {
        return Err(fail(
            "usage: p5-train <finite|train|eval-devtest|pack-if-pass> [flags]",
        ));
    };
    let rest = &args[2..];
    match cmd {
        "finite" => {
            let out = PathBuf::from(flag_val(rest, "--out")?);
            finite::run_finite(&out)
        }
        "train" => {
            let p4_path = PathBuf::from(flag_val(rest, "--p4")?);
            let seed1_path = PathBuf::from(flag_val(rest, "--seed1")?);
            let r_path = PathBuf::from(flag_val(rest, "--r-uort")?);
            let devtune_path = PathBuf::from(flag_val(rest, "--dev-tune")?);
            let out_dir = PathBuf::from(flag_val(rest, "--ckpt-dir")?);
            let report_path = PathBuf::from(flag_val(rest, "--report")?);
            let min_epochs = opt_flag_val(rest, "--min-epochs")
                .map(|s| s.parse::<usize>())
                .transpose()?
                .unwrap_or(3);
            let max_epochs = opt_flag_val(rest, "--max-epochs")
                .map(|s| s.parse::<usize>())
                .transpose()?
                .unwrap_or(6);
            let k_block = opt_flag_val(rest, "--k")
                .map(|s| s.parse::<usize>())
                .transpose()?
                .unwrap_or(64);
            train_eval::run_train(train_eval::TrainArgs {
                p4_path: &p4_path,
                seed1_path: &seed1_path,
                r_path: &r_path,
                devtune_path: &devtune_path,
                out_dir: &out_dir,
                report_path: &report_path,
                min_epochs,
                max_epochs,
                k_block,
            })
        }
        "eval-devtest" => {
            let p4_path = PathBuf::from(flag_val(rest, "--p4")?);
            let ckpt_dir = PathBuf::from(flag_val(rest, "--ckpt-dir")?);
            let train_report_path = PathBuf::from(flag_val(rest, "--train-report")?);
            let devtest_dir = PathBuf::from(flag_val(rest, "--devtest-dir")?);
            let rstar_path = PathBuf::from(flag_val(rest, "--rstar")?);
            let out_report = PathBuf::from(flag_val(rest, "--out")?);
            train_eval::run_eval_devtest(train_eval::EvalDevTestArgs {
                p4_path: &p4_path,
                ckpt_dir: &ckpt_dir,
                train_report_path: &train_report_path,
                devtest_dir: &devtest_dir,
                rstar_path: &rstar_path,
                out_report: &out_report,
            })
        }
        "pack-if-pass" => {
            let devtest_report = PathBuf::from(flag_val(rest, "--devtest-report")?);
            let p4_path = PathBuf::from(flag_val(rest, "--p4")?);
            let seed1_path = PathBuf::from(flag_val(rest, "--seed1")?);
            let tokenizer_path = PathBuf::from(flag_val(rest, "--tokenizer")?);
            let s1_ckpt_path = PathBuf::from(flag_val(rest, "--s1-ckpt")?);
            let out_p5_path = PathBuf::from(flag_val(rest, "--out-p5")?);
            let out_report_path = PathBuf::from(flag_val(rest, "--report")?);
            train_eval::run_pack_if_pass(
                &devtest_report,
                &p4_path,
                &seed1_path,
                &tokenizer_path,
                &s1_ckpt_path,
                &out_p5_path,
                &out_report_path,
            )
        }
        other => Err(fail(format!("unknown subcommand {other}"))),
    }
}

#[cfg(test)]
mod tests {
    use crate::cuda::{
        parse_uorknc03_descriptors, parse_uors2c01_slices, parse_uors3c01_slices,
        parse_uors6b01_weights, EvalArmRecordOutHost, EvalSpotOutHost, SlotStepCmdHost,
    };
    use crate::driver_check::run_driver_4096_check;
    use crate::finite::{
        build_synthetic_p5_bundle, cpu_eval_p4_window_brier_and_bits, make_p4_state_with_s1,
    };
    use crate::train_eval::{
        bvgk_decide_and_apply, evaluate_p5_gate, mean_brier_micro, micro_bpb, paired_record_ci,
        rel_change_ppm, split_records_on_bos, SlotBatchScheduler,
    };
    use uor_r4_discrete::p5_brier_core::{
        batch_brier_q32, p5_bvgk_step_cpu, p5_score_block_cpu, P5BatchBrier, P5RowBrier, P5S1State,
        P5_BLOCKS, P5_VOCAB,
    };

    #[test]
    fn cuda_abi_struct_sizes_match_kernel_static_asserts() {
        assert_eq!(std::mem::size_of::<SlotStepCmdHost>(), 16);
        assert_eq!(std::mem::size_of::<EvalArmRecordOutHost>(), 64);
        assert_eq!(std::mem::size_of::<EvalSpotOutHost>(), 56);
    }

    #[test]
    fn slot_scheduler_visits_every_causal_target_exactly_once_in_order() {
        let stream: Vec<u16> = vec![0, 5, 10, 42, 7, 0, 11, 12, 0, 20, 21, 22, 23, 24, 25, 0, 99];
        let recs = split_records_on_bos(&stream).expect("split");
        assert_eq!(recs.len(), 4);
        let expected_targets: usize = recs.iter().map(|&(_, l)| l - 1).sum();
        assert_eq!(expected_targets, 13);

        let mut sched = SlotBatchScheduler::new(&stream, &recs, 2, 3).expect("sched");
        let mut seen = Vec::new();
        let mut resets = 0usize;
        while let Some((n_rows, offs, cnts, cmds)) = sched.next_batch() {
            assert_eq!(n_rows as usize, cmds.len());
            assert_eq!(offs.len(), 2);
            assert_eq!(cnts.len(), 2);
            for cmd in cmds {
                if cmd.reset_record != 0 {
                    resets += 1;
                }
                seen.push((cmd.tok, cmd.target));
            }
        }
        assert_eq!(resets, 4);
        assert_eq!(seen.len(), expected_targets);
        // Verify exact multiset equality with sequential scan of all records
        let mut expected_pairs = Vec::new();
        for &(ro, rl) in &recs {
            for pos in 1..rl {
                expected_pairs.push((stream[ro + pos - 1], stream[ro + pos]));
            }
        }
        seen.sort_unstable();
        expected_pairs.sort_unstable();
        assert_eq!(seen, expected_pairs);
    }

    #[test]
    fn bvgk_decide_and_apply_matches_p5_bvgk_step_cpu_exactly() {
        let mut s_a = P5S1State::reseeded(32, 4, 1234, [0x22; 32]).expect("s1");
        let mut s_b = s_a.clone();
        // Build deterministic synthetic rows
        let mut rows = Vec::new();
        for i in 0..16u64 {
            let win = vec![0u16, 2, 3, 4, 9, 6, 8, 3, 7];
            let mut pick_b = vec![1_000_000_000u64; 4 * (win.len() - 2)];
            // Reward picking pos=3 (succ=9 == target) especially at pc=1 (d=0)
            pick_b[2] = 100_000_000 + i * 10;
            pick_b[(win.len() - 2) + 2] = 300_000_000 + i * 10;
            pick_b[2 * (win.len() - 2) + 2] = 500_000_000 + i * 10;
            rows.push(P5RowBrier {
                window: win,
                target: 9,
                no_pick_brier_q32: 1_200_000_000,
                pick_brier_q32: pick_b,
            });
        }
        let batch = P5BatchBrier::new(rows).expect("batch");
        let coords: Vec<u32> = vec![16, 17, 18, 19, 28, 29, 30, 31];
        let scores = p5_score_block_cpu(&s_a, &batch, &coords).expect("score");
        let epoch0 = s_a.epoch;
        let parent_sha = s_a.parent_trunk_sha256;
        let rec_a = bvgk_decide_and_apply(&mut s_a, &coords, &scores, |scratch_roots| {
            let tmp = P5S1State::from_roots(32, 4, epoch0, parent_sha, scratch_roots.to_vec())?;
            Ok(batch_brier_q32(&tmp, &batch)?)
        })
        .expect("decide_apply");
        let rec_b = p5_bvgk_step_cpu(&mut s_b, &batch, &coords).expect("cpu_step");
        assert_eq!(rec_a, rec_b);
        assert_eq!(s_a, s_b);
    }

    #[test]
    fn non_extrapolating_p5_gate_rules_are_exact() {
        let base = 1_000_000_000u128;
        // Sub-day run with only 0.5% drop MUST NOT pass via fake linear extrapolation!
        let (pass_small, v_small, _) = evaluate_p5_gate(
            base,
            995_000_000,
            999_000_000,
            999_000_000,
            1_001_000_000,
            500_000,
            499_000,
            [-6_000_000, -4_000_000],
            [-5_000_000, -3_000_000],
            1_500, // 25 min -> 0.5% is NOT >= 1% actual
            0,
            0,
        );
        assert!(!pass_small);
        assert_eq!(v_small, "P5_S1_FROZEN_AT_DEFAULT");

        // Actual 1.2% drop in <= 1 GPU-day beating both controls without raising BPB PASSES.
        let (pass_ok, v_ok, _) = evaluate_p5_gate(
            base,
            988_000_000,
            995_000_000,
            996_000_000,
            1_002_000_000,
            500_000,
            500_000,
            [-14_000_000, -10_000_000],
            [-10_000_000, -6_000_000],
            1_500,
            0,
            0,
        );
        assert!(pass_ok);
        assert_eq!(v_ok, "P5_QUALIFIED");

        // Rising BPB fails even when Brier drops 2%.
        let (pass_bpb, v_bpb, _) = evaluate_p5_gate(
            base,
            980_000_000,
            995_000_000,
            996_000_000,
            1_002_000_000,
            500_000,
            500_001,
            [-22_000_000, -18_000_000],
            [-18_000_000, -14_000_000],
            1_500,
            0,
            0,
        );
        assert!(!pass_bpb);
        assert_eq!(v_bpb, "P5_S1_FROZEN_AT_DEFAULT");

        // Instrument failure overrides everything.
        let (pass_inst, v_inst, _) = evaluate_p5_gate(
            base,
            980_000_000,
            995_000_000,
            996_000_000,
            1_002_000_000,
            500_000,
            490_000,
            [-22_000_000, -18_000_000],
            [-18_000_000, -14_000_000],
            1_500,
            1,
            0,
        );
        assert!(!pass_inst);
        assert_eq!(v_inst, "INSTRUMENT_FAILED");
    }

    #[test]
    fn synthetic_bundle_parsers_driver_check_and_bootstrap_ci_work_on_host() {
        let b = build_synthetic_p5_bundle().expect("synth bundle");
        let (oc, desc) = parse_uorknc03_descriptors(&b.counts_v3).expect("knc");
        assert_eq!(oc, 3);
        assert_eq!(desc.len(), 3 * 18);
        assert_eq!(
            parse_uors3c01_slices(&b.s3_compact).expect("s3").p_ctx_len,
            1
        );
        assert_eq!(
            parse_uors2c01_slices(&b.s2_compact).expect("s2").ctx_len,
            [1, 1, 1]
        );
        assert_eq!(
            parse_uors6b01_weights(&b.s6_bytes).expect("s6").len(),
            2640 * 22
        );

        let s1 = P5S1State::reseeded(P5_VOCAB, P5_BLOCKS, 4390, [0x11; 32]).expect("s1");
        let p4s = make_p4_state_with_s1(&b, &s1).expect("p4s");
        let (br, bq, _) =
            cpu_eval_p4_window_brier_and_bits(&p4s, &[0, 5, 10, 42, 10, 5], 42).expect("cpu eval");
        assert!(br > 0 && bq > 0);

        let dcheck = run_driver_4096_check().expect("driver check");
        assert_eq!(dcheck["pass"], true);

        let xs = vec![90u128; 100];
        let ys = vec![100u128; 100];
        let ci = paired_record_ci(&xs, &ys, 1000, 4393).expect("ci");
        assert_eq!(ci, [-1000, -1000]);
        assert_eq!(mean_brier_micro(1u128 << 32, 1), 1_000_000);
        assert_eq!(rel_change_ppm(990, 1000), -10_000);
        assert_eq!(micro_bpb(4096 * 100, 100), 1_000_000);
    }
}
