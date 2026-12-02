use sha2::{Digest, Sha256};
use std::error::Error;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

#[cfg(feature = "hook")]
use uor_r4_native_vector::butterfly_kvread::{kv_sparsemax, kv_top_k};

#[cfg(feature = "hook")]
mod readout;

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args_os().skip(1);
    let model_path = args.next().ok_or("expected MODEL [force-score]")?;
    let force_score = match args.next() {
        None => false,
        Some(mode) if mode == "force-score" => true,
        _ => return Err("expected MODEL [force-score]".into()),
    };
    if args.next().is_some() || (force_score && !cfg!(feature = "hook")) {
        return Err("force-score requires the hook build and no other arguments".into());
    }

    let model = ButterflyV4Model::from_bytes(&std::fs::read(model_path)?)?;
    let prepared = ButterflyV4Prepared::from_model(&model)?;
    let mut session = prepared.new_session();
    let prefix = [2, 42, 128, 92, 42, 128, 81, 364, 22, 123];
    let mut next = 2;
    for step in 0..prefix.len() + 8 {
        let token = prefix.get(step).copied().unwrap_or(next);
        #[cfg(not(feature = "hook"))]
        {
            next = prepared.step_greedy(token, &mut session)?;
        }
        #[cfg(feature = "hook")]
        {
            let (output, scores) = readout::step(&prepared, token, &mut session, |_, _, all| {
                if force_score && !all.is_empty() {
                    let address = (step / 3) % all.len();
                    all[address] = all.iter().max().unwrap().checked_add(1_000_000).unwrap();
                }
            })?;
            next = output;
            let top = kv_top_k(&scores.effective);
            let cache = session
                .kv_last
                .as_ref()
                .ok_or("missing native step cache")?;
            let picks: Vec<_> = top.iter().map(|(e, _)| e + session.kv_mem.start).collect();
            let selected_scores: Vec<_> = top.iter().map(|(_, score)| *score).collect();
            assert_eq!(picks, cache.picked);
            assert_eq!(selected_scores, cache.z);
            assert_eq!(kv_sparsemax(&selected_scores).0, cache.p);
            if !force_score {
                assert_eq!(scores.effective, scores.original);
            }
        }

        let cache = session
            .kv_last
            .as_ref()
            .ok_or("missing native step cache")?;
        // Preserve the registration's field order and byte encoding in the digest.
        let state = format!(
            "{:?}{:?}{:?}{:?}{:?}{:?}{:?}",
            session.carry,
            session.shift_hist,
            session.kv_mem,
            cache,
            session.last_hidden_coarse_q15(),
            session.last_hidden_fine_q15(),
            (session.tokens_seen, next)
        );
        println!("{step} {token} {next} {:x}", Sha256::digest(state));
    }
    Ok(())
}
