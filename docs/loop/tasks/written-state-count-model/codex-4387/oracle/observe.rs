
const PIN: &str = "0e74766ca27b7495cc4199dfa91c26925abeb60d";

fn main() -> Res<()> {
    assert_eq!(usize::BITS, 64);
    let args: Vec<_> = std::env::args_os().collect();
    if args.len() != 3 {
        return Err("usage: v4-exposure-oracle TRAIN_DIRECTORY FROZEN_ARM1_REPORT".into());
    }
    let corpus_dir = Path::new(&args[1]);
    let report: Value = serde_json::from_slice(&fs::read(&args[2]).map_err(|e| e.to_string())?)
        .map_err(|e| e.to_string())?;
    let cfg = &report["config"];
    assert_eq!(report["best_stage"], 3);
    let read_cfg = |key: &str| cfg[key].as_u64().unwrap() as usize;
    let pretrain_tokens = read_cfg("pretrain_tokens");
    let pretrain_stages = read_cfg("pretrain_stages");
    let sft_tokens = read_cfg("sft_tokens");
    let sft_eos_shift = read_cfg("sft_eos_shift") as u32;
    let batch_size = read_cfg("batch_size");
    let seq_len = read_cfg("seq_len");
    let seed = read_cfg("seed") as u64;
