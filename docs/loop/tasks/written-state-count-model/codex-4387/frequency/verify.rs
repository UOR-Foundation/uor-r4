#![forbid(unsafe_code)]

use std::env;
use std::fs::File;
use std::io::{self, Read, Write};

const NOMINAL: usize = 250_000_000;
const HIER_VOCAB: usize = 4_096;
const UORT_HEADER_BYTES: usize = 64;
const PERM_OFFSET: usize = 60;

include!("trainer_functions.rs");

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [train, checkpoint] = args.as_slice() else {
        return Err("usage: verify TRAIN.tokens.u16 CHECKPOINT.uorbfy04".into());
    };
    let mut train = File::open(train)?;
    let mut header = [0; UORT_HEADER_BYTES];
    train.read_exact(&mut header)?;
    if &header[..4] != b"UORT" {
        return Err("TRAIN does not have UORT magic".into());
    }

    let mut raw = vec![0; 2 * 250_000];
    let mut ids = Vec::with_capacity(250_000);
    let mut histogram = [0; HIER_VOCAB];
    let mut bos = 0;
    let mut out_of_vocabulary = 0;
    for _ in 0..NOMINAL / 250_000 {
        train.read_exact(&mut raw)?;
        ids.clear();
        ids.extend(
            raw.chunks_exact(2)
                .map(|pair| u16::from_le_bytes([pair[0], pair[1]])),
        );
        for &id in &ids {
            bos += usize::from(id == 0);
            out_of_vocabulary += usize::from(usize::from(id) >= HIER_VOCAB);
        }
        for (sum, chunk) in histogram.iter_mut().zip(compute_train_token_counts(&ids)) {
            *sum += chunk;
        }
    }
    let (mapping, _) = build_frequency_sorted_vocab_perm(&histogram);
    let mut checkpoint_stream = File::open(checkpoint)?;
    let mut prefix = [0; PERM_OFFSET + 2 * HIER_VOCAB];
    checkpoint_stream.read_exact(&mut prefix)?;
    if &prefix[..8] != b"UORBFY04"
        || prefix[8..12] != 1_u32.to_le_bytes()
        || prefix[12..16] != (HIER_VOCAB as u32).to_le_bytes()
    {
        return Err("unexpected UORBFY04 magic, format version, or vocabulary size".into());
    }
    let mapping_bytes: Vec<_> = mapping.iter().flat_map(|slot| slot.to_le_bytes()).collect();
    let saved = &prefix[PERM_OFFSET..];
    if let Some((id, (expected, actual))) = mapping_bytes
        .chunks_exact(2)
        .zip(saved.chunks_exact(2))
        .enumerate()
        .find(|(_, (expected, actual))| expected != actual)
    {
        return Err(format!(
            "permutation mismatch at original ID {id}: {expected:?} vs {actual:?}"
        )
        .into());
    }
    let counted: u64 = histogram.iter().sum();
    if counted + bos as u64 + out_of_vocabulary as u64 != NOMINAL as u64 {
        return Err("nominal position ledger did not reconcile".into());
    }
    io::stdout().lock().write_all(&mapping_bytes)?;
    eprintln!("nominal_positions={NOMINAL}");
    eprintln!("bos_positions={bos}");
    eprintln!("out_of_vocabulary_positions={out_of_vocabulary}");
    eprintln!("counted_non_bos_positions={counted}");
    eprintln!(
        "distinct_counted_original_ids={}",
        histogram.iter().filter(|&&count| count > 0).count()
    );
    eprintln!("matched_original_id_slots={}", mapping.len());
    eprintln!("bos_slot={}", mapping[0]);
    Ok(())
}
