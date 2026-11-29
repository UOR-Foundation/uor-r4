use super::*;
use std::cmp::Reverse;
use uor_r4_native_vector::butterfly_rotor::{scores_64_to_q24_probs, LossKind};

const HEAD_WIDTH: usize = 64;
const PKM_TOP_K: usize = 4;

pub(super) struct Observation {
    winner: u16,
    boundary: Boundary,
    hidden: Vec<i32>,
    coarse: Vec<i32>,
    fine: Vec<i32>,
    routes: Vec<i32>,
    candidate_ids: [u16; 2],
    candidate_mass: [u64; 2],
}

pub(super) fn verify_gpu(expected: &str) -> Result<()> {
    let visible = std::env::var("CUDA_VISIBLE_DEVICES")?;
    require(visible == expected, "visible GPU differs from GO")?;
    require(
        CudaContext::device_count()? == 1,
        "expected exactly one visible GPU",
    )?;
    let ctx = CudaContext::new(0)?;
    let uuid: String = ctx
        .uuid()?
        .bytes
        .iter()
        .map(|&byte| format!("{:02x}", byte as u8))
        .collect();
    let expected_hex = expected
        .strip_prefix("GPU-")
        .ok_or("missing GPU UUID prefix")?
        .replace('-', "");
    require(
        uuid.eq_ignore_ascii_case(&expected_hex),
        "driver GPU UUID differs from GO",
    )?;
    require(
        ctx.compute_capability()? == (8, 9),
        "expected a physical SM89 GPU",
    )
}

pub(super) fn observe(
    model: &ButterflyV4Model,
    cubin: &[u8],
    canonical_cubin: &[u8],
    prompts: &[Prompt],
    candidates: &[u16; 2],
) -> Result<Vec<Observation>> {
    let cfg = model.cfg;
    let ctx = CudaContext::new(0)?;
    let stream = ctx.default_stream();
    let module = ctx.load_module(Ptx::from_binary(cubin.to_vec()))?;
    let kernel = module.load_function("bfy_v4_observe_records_kernel")?;
    let packed = FlatV4AdamWBuffers::pack(model, &ButterflyV4AdamState::zeros(cfg));
    let weights = stream.clone_htod(&packed.weights)?;
    drop(packed);
    let perm = stream.clone_htod(&model.vocab_perm)?;
    let inverse = stream.clone_htod(&model.vocab_inv)?;

    let mut tokens = Vec::new();
    let mut masks = Vec::new();
    let mut offsets = Vec::with_capacity(prompts.len());
    let mut lengths = Vec::with_capacity(prompts.len());
    for row in prompts {
        offsets.push(tokens.len() as u64);
        lengths.push((row.prefix.len() + 1) as u32);
        tokens.extend_from_slice(&row.prefix);
        // EOS is the stock evaluator's label-independent mass placeholder.
        tokens.push(EOS);
        masks.resize(tokens.len(), 0u8);
        masks[tokens.len() - 1] = 1;
    }
    let mut d_tokens = stream.clone_htod(&tokens)?;
    let masks = stream.clone_htod(&masks)?;
    let d_offsets = stream.clone_htod(&offsets)?;
    let d_lengths = stream.clone_htod(&lengths)?;
    let d_candidates = stream.clone_htod(candidates)?;
    let word_count = cfg.layers * cfg.dim;
    let shift_count = word_count * (SHIFT_MIX_TAPS_V4 - 1);
    let fine_count = (candidates.len() + 1) * HEAD_WIDTH;
    let route_count = cfg.layers * cfg.pkm_heads * PKM_TOP_K * 2;
    let count = prompts.len();
    let mut carry = stream.alloc_zeros::<i32>(count * word_count)?;
    let mut shift = stream.alloc_zeros::<i32>(count * shift_count)?;
    let mut mass = stream.alloc_zeros::<u64>(tokens.len())?;
    let mut greedy = stream.alloc_zeros::<u16>(tokens.len())?;
    let mut hidden = stream.alloc_zeros::<i32>(count * cfg.dim)?;
    let mut coarse = stream.alloc_zeros::<i32>(count * HEAD_WIDTH)?;
    let mut fine = stream.alloc_zeros::<i32>(count * fine_count)?;
    let mut routes = stream.alloc_zeros::<i32>(count * route_count)?;

    let (loss_code, loss_param) = cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let dim = cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = cfg.layers as u32;
    let vocab = cfg.vocab as u32;
    let branches = cfg.reglu_branches as u32;
    let heads = cfg.pkm_heads as u32;
    let sub_keys = cfg.pkm_sub_keys as u32;
    let head_dim = cfg.pkm_head_dim() as u32;
    let key_dim = cfg.pkm_key_dim() as u32;
    let reset_on_bos = 0u32;
    let candidate_count = candidates.len() as u32;
    let launch = LaunchConfig {
        grid_dim: (count as u32, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };
    let mut args = stream.launch_builder(&kernel);
    args.arg(&weights).arg(&perm).arg(&inverse);
    args.arg(&d_tokens)
        .arg(&masks)
        .arg(&d_offsets)
        .arg(&d_lengths);
    args.arg(&vocab).arg(&dim).arg(&stages).arg(&layers);
    args.arg(&branches)
        .arg(&heads)
        .arg(&sub_keys)
        .arg(&head_dim)
        .arg(&key_dim);
    args.arg(&loss_code).arg(&loss_param).arg(&reset_on_bos);
    args.arg(&mut carry)
        .arg(&mut shift)
        .arg(&mut mass)
        .arg(&mut greedy);
    args.arg(&d_candidates).arg(&candidate_count);
    args.arg(&mut hidden)
        .arg(&mut coarse)
        .arg(&mut fine)
        .arg(&mut routes);
    // The pinned observer extends the published argument order. Each block
    // reads its own packed prompt and writes disjoint state and trace ranges.
    unsafe { args.launch(launch)? };
    let carry_words = stream.clone_dtoh(&carry)?;
    let shift_words = stream.clone_dtoh(&shift)?;
    let observed_winners = stream.clone_dtoh(&greedy)?;
    let hidden = stream.clone_dtoh(&hidden)?;
    let coarse = stream.clone_dtoh(&coarse)?;
    let fine = stream.clone_dtoh(&fine)?;
    let routes = stream.clone_dtoh(&routes)?;
    stream.synchronize()?;
    let canonical = ctx.load_module(Ptx::from_binary(canonical_cubin.to_vec()))?;
    let mass_kernel = canonical.load_function("bfy_v4_eval_records_kernel")?;
    let boundaries: Vec<_> = offsets
        .iter()
        .zip(prompts)
        .map(|(&offset, row)| offset as usize + row.prefix.len())
        .collect();
    let mut candidate_masses = vec![[0; 2]; count];
    for (candidate, &id) in candidates.iter().enumerate() {
        for &boundary in &boundaries {
            tokens[boundary] = id;
        }
        stream.memcpy_htod(&tokens, &mut d_tokens)?;
        let mut args = stream.launch_builder(&mass_kernel);
        args.arg(&weights).arg(&perm).arg(&inverse);
        args.arg(&d_tokens)
            .arg(&masks)
            .arg(&d_offsets)
            .arg(&d_lengths);
        args.arg(&vocab).arg(&dim).arg(&stages).arg(&layers);
        args.arg(&branches)
            .arg(&heads)
            .arg(&sub_keys)
            .arg(&head_dim)
            .arg(&key_dim);
        args.arg(&loss_code).arg(&loss_param).arg(&reset_on_bos);
        // The stock kernel has the original ABI and identical record ranges.
        args.arg(&mut carry)
            .arg(&mut shift)
            .arg(&mut mass)
            .arg(&mut greedy);
        unsafe { args.launch(launch)? };
        let masses = stream.clone_dtoh(&mass)?;
        let winners = stream.clone_dtoh(&greedy)?;
        stream.synchronize()?;
        for (row, &boundary) in boundaries.iter().enumerate() {
            require(
                winners[boundary] == observed_winners[boundary],
                "candidate sentinel changed the winner",
            )?;
            candidate_masses[row][candidate] = masses[boundary];
        }
    }

    Ok(prompts
        .iter()
        .enumerate()
        .map(|(idx, row)| {
            let slice =
                |words: &[i32], width: usize| words[idx * width..(idx + 1) * width].to_vec();
            Observation {
                winner: observed_winners[boundaries[idx]],
                boundary: Boundary {
                    tokens_seen: row.prefix.len(),
                    carry_i32le_sha256: hash_words(
                        slice(&carry_words, word_count)
                            .iter()
                            .map(|word| word.to_le_bytes()),
                    ),
                    shift_hist_i32le_sha256: hash_words(
                        slice(&shift_words, shift_count)
                            .iter()
                            .map(|word| word.to_le_bytes()),
                    ),
                },
                hidden: slice(&hidden, cfg.dim),
                coarse: slice(&coarse, HEAD_WIDTH),
                fine: slice(&fine, fine_count),
                routes: slice(&routes, route_count),
                candidate_ids: *candidates,
                candidate_mass: candidate_masses[idx],
            }
        })
        .collect())
}

pub(super) fn join(
    model: &ButterflyV4Model,
    prompt: Prompt,
    capture: Capture,
    observed: Observation,
) -> Result<Row> {
    let boundary = capture
        .state_boundaries
        .first()
        .ok_or("missing canonical state boundary")?;
    require(
        capture.emitted.first() == Some(&observed.winner)
            && observed.boundary.tokens_seen == boundary.tokens_seen
            && observed.boundary.carry_i32le_sha256 == boundary.carry_i32le_sha256
            && observed.boundary.shift_hist_i32le_sha256 == boundary.shift_hist_i32le_sha256,
        &format!(
            "row {} observer and canonical first boundary differ",
            prompt.id
        ),
    )?;
    require(
        observed.winner != BOS && usize::from(observed.winner) < VOCAB,
        "ineligible original ID won observer",
    )?;

    let slot = |id: u16| usize::from(model.vocab_perm[usize::from(id)]);
    let cell = |id: u16| slot(id) / HEAD_WIDTH;
    let elected_cell = cell(observed.winner);
    let elected_fine_slot = slot(observed.winner) % HEAD_WIDTH;
    // In this pinned 4096-ID vocabulary every cell has an eligible ID.
    let coarse_winner = observed
        .coarse
        .iter()
        .enumerate()
        .max_by_key(|&(idx, &score)| (score, Reverse(idx)))
        .map(|(idx, _)| idx);
    require(
        coarse_winner == Some(elected_cell),
        "coarse trace contradicts stock election",
    )?;
    let elected_ids = &model.vocab_inv[elected_cell * HEAD_WIDTH..(elected_cell + 1) * HEAD_WIDTH];
    let fine_winner = elected_ids
        .iter()
        .enumerate()
        .filter(|&(_, &id)| id != BOS)
        .max_by_key(|&(idx, _)| (observed.fine[idx], Reverse(idx)))
        .map(|(_, &id)| id);
    require(
        fine_winner == Some(observed.winner),
        "fine trace contradicts stock election",
    )?;

    let mut scores = BTreeMap::new();
    let observed_cells = [
        elected_cell,
        cell(observed.candidate_ids[0]),
        cell(observed.candidate_ids[1]),
    ];
    for (i, &candidate) in observed.candidate_ids.iter().enumerate() {
        let mass = mass_from_trace(
            &model.vocab_perm,
            model.cfg.loss_kind,
            candidate,
            &observed.coarse,
            &observed.fine[(i + 1) * HEAD_WIDTH..(i + 2) * HEAD_WIDTH],
        )?;
        require(
            mass == observed.candidate_mass[i],
            &format!(
                "row {} candidate {} mass disagrees with canonical cubin",
                prompt.id, candidate
            ),
        )?;
    }
    for (cell, words) in observed_cells
        .into_iter()
        .zip(observed.fine.chunks_exact(HEAD_WIDTH))
    {
        let ids = &model.vocab_inv[cell * HEAD_WIDTH..(cell + 1) * HEAD_WIDTH];
        for (&id, &score) in ids.iter().zip(words) {
            if id != BOS {
                require(
                    scores
                        .insert(id, score)
                        .is_none_or(|previous| previous == score),
                    "repeated fine cell scores differ",
                )?;
            }
        }
    }

    Ok(Row {
        id: prompt.id,
        prefix_u16le_sha256: hash_words(prompt.prefix.iter().map(|id| id.to_le_bytes())),
        winner: observed.winner,
        carry_i32le_sha256: observed.boundary.carry_i32le_sha256,
        shift_hist_i32le_sha256: observed.boundary.shift_hist_i32le_sha256,
        h_last_i32: observed.hidden,
        coarse_q15: observed.coarse,
        fine_q15_by_original_id: scores,
        elected_cell,
        elected_fine_slot,
        pkm_cells_and_weights_q15: observed.routes,
        canonical_candidate_mass_q48: observed.candidate_mass,
        emitted: capture.emitted,
        stop: capture.stop,
        state_boundaries: capture.state_boundaries,
    })
}

fn mass_from_trace(
    permutation: &[u16],
    loss: LossKind,
    candidate: u16,
    coarse: &[i32],
    fine: &[i32],
) -> Result<u64> {
    let slot = usize::from(
        *permutation
            .get(usize::from(candidate))
            .ok_or("candidate missing from permutation")?,
    );
    require(slot < VOCAB, "invalid candidate permutation slot")?;
    let coarse = scores_64_to_q24_probs(coarse.try_into()?, loss);
    let fine = scores_64_to_q24_probs(fine.try_into()?, loss);
    Ok((u64::from(coarse[slot / HEAD_WIDTH]) * u64::from(fine[slot % HEAD_WIDTH])).max(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn candidate_mass_uses_both_parts_of_original_id_permutation() -> Result<()> {
        let mut permutation: Vec<_> = (0..VOCAB as u16).collect();
        let candidate = 677;
        let slot = 14 * HEAD_WIDTH + 23;
        let mut coarse = [0; HEAD_WIDTH];
        let mut fine = [0; HEAD_WIDTH];
        coarse[14] = 32768;
        fine[23] = 32768;
        permutation.swap(usize::from(candidate), slot);
        let mass = mass_from_trace(
            &permutation,
            LossKind::Sparsemax64,
            candidate,
            &coarse,
            &fine,
        )?;
        assert!(mass > (1u64 << 47));
        let wrong_cell =
            mass_from_trace(&permutation, LossKind::Sparsemax64, candidate, &fine, &fine)?;
        let wrong_slot = mass_from_trace(
            &permutation,
            LossKind::Sparsemax64,
            candidate,
            &coarse,
            &coarse,
        )?;
        let wrong_permutation = mass_from_trace(
            &permutation,
            LossKind::Sparsemax64,
            slot as u16,
            &coarse,
            &fine,
        )?;
        assert!(mass > wrong_cell && mass > wrong_slot && mass > wrong_permutation);
        Ok(())
    }
}
