use super::*;
use std::cmp::Reverse;

const HEAD_WIDTH: usize = 64;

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

fn slot_winner(model: &ButterflyV4Model, coarse: &[i32], fine: &[i32]) -> Option<u16> {
    let (cell, _) = coarse
        .iter()
        .enumerate()
        .max_by_key(|&(cell, score)| (*score, Reverse(cell)))?;
    let start = cell * HEAD_WIDTH;
    (start..start + HEAD_WIDTH)
        .filter(|&slot| model.vocab_inv[slot] != BOS)
        .max_by_key(|&slot| (fine[slot], Reverse(slot)))
        .map(|slot| model.vocab_inv[slot])
}

pub(super) fn capture(
    model: &ButterflyV4Model,
    stock_cubin: &[u8],
    observer_cubin: &[u8],
    prompts: &[Prompt],
) -> Result<Vec<Row>> {
    let cfg = model.cfg;
    let ctx = CudaContext::new(0)?;
    let stream = ctx.default_stream();
    let stock = ctx.load_module(Ptx::from_binary(stock_cubin.to_vec()))?;
    let observer = ctx.load_module(Ptx::from_binary(observer_cubin.to_vec()))?;
    let stock_kernel = stock.load_function("bfy_v4_eval_records_kernel")?;
    let observer_kernel = observer.load_function("bfy_v4_observe_records_kernel")?;
    let packed = FlatV4AdamWBuffers::pack(model, &ButterflyV4AdamState::zeros(cfg));
    let weights = stream.clone_htod(&packed.weights)?;
    drop(packed);
    let perm = stream.clone_htod(&model.vocab_perm)?;
    let inverse = stream.clone_htod(&model.vocab_inv)?;

    let count = prompts.len();
    let mut tokens = Vec::new();
    let mut masks = Vec::new();
    let mut offsets = Vec::with_capacity(count);
    let mut lengths = Vec::with_capacity(count);
    let mut boundaries = Vec::with_capacity(count);
    for row in prompts {
        offsets.push(tokens.len() as u64);
        lengths.push((row.prefix.len() + 1) as u32);
        tokens.extend_from_slice(&row.prefix);
        boundaries.push(tokens.len());
        // The final token is a mass sentinel. It is never consumed by the forward transition.
        tokens.push(EOS);
        masks.resize(tokens.len(), 0u8);
        masks[tokens.len() - 1] = 1;
    }
    let mut d_tokens = stream.clone_htod(&tokens)?;
    let masks = stream.clone_htod(&masks)?;
    let offsets = stream.clone_htod(&offsets)?;
    let lengths = stream.clone_htod(&lengths)?;
    let width = cfg.layers * cfg.dim;
    let shift_width = width * (SHIFT_MIX_TAPS_V4 - 1);
    let mut carry = stream.alloc_zeros::<i32>(count * width)?;
    let mut shift = stream.alloc_zeros::<i32>(count * shift_width)?;
    let mut mass = stream.alloc_zeros::<u64>(tokens.len())?;
    let mut greedy = stream.alloc_zeros::<u16>(tokens.len())?;
    let mut coarse = stream.alloc_zeros::<i32>(count * HEAD_WIDTH)?;
    let mut fine = stream.alloc_zeros::<i32>(count * VOCAB)?;
    let mut all_mass = stream.alloc_zeros::<u64>(count * VOCAB)?;
    let mut stock_fine = stream.alloc_zeros::<i32>(count * 2 * HEAD_WIDTH)?;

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
    let launch = LaunchConfig {
        grid_dim: (count as u32, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };

    let mut run = |instrumented: bool, tokens: &[u16]| -> Result<_> {
        stream.memcpy_htod(tokens, &mut d_tokens)?;
        let kernel = if instrumented {
            &observer_kernel
        } else {
            &stock_kernel
        };
        let mut args = stream.launch_builder(kernel);
        args.arg(&weights).arg(&perm).arg(&inverse);
        args.arg(&d_tokens).arg(&masks).arg(&offsets).arg(&lengths);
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
        if instrumented {
            args.arg(&mut coarse)
                .arg(&mut fine)
                .arg(&mut all_mass)
                .arg(&mut stock_fine);
        }
        // The observer appends four output arrays to the stock ABI. Each block owns its
        // record's state and trace ranges. Both kernels reinitialize those ranges on entry.
        unsafe { args.launch(launch)? };
        Ok((
            stream.clone_dtoh(&carry)?,
            stream.clone_dtoh(&shift)?,
            stream.clone_dtoh(&mass)?,
            stream.clone_dtoh(&greedy)?,
        ))
    };
    let (observed_carry, observed_shift, _, observed_ids) = run(true, &tokens)?;
    // The losing-cell probe rotates through non-elected cells and fine slots by row.
    // The sentinel function only uses row order, the permutation, and the native winner.
    let sentinels = boundaries
        .iter()
        .enumerate()
        .map(|(row, &boundary)| {
            let winner = observed_ids[boundary];
            require(
                winner != BOS && usize::from(winner) < VOCAB,
                "ineligible first proposal",
            )?;
            let slot = usize::from(model.vocab_perm[usize::from(winner)]);
            let losing_cell = (slot / HEAD_WIDTH + 1 + row % (HEAD_WIDTH - 1)) % HEAD_WIDTH;
            let other = (0..HEAD_WIDTH)
                .map(|offset| {
                    model.vocab_inv[losing_cell * HEAD_WIDTH + (row + offset) % HEAD_WIDTH]
                })
                .find(|&id| id != BOS && id != EOS)
                .ok_or("missing losing-cell sentinel")?;
            Ok([EOS, winner, other])
        })
        .collect::<Result<Vec<_>>>()?;
    let mut sampled = vec![[0; 3]; count];
    for probe in 0..3 {
        for (row, &boundary) in boundaries.iter().enumerate() {
            tokens[boundary] = sentinels[row][probe];
        }
        let (stock_carry, stock_shift, stock_mass, stock_ids) = run(false, &tokens)?;
        require(
            stock_carry == observed_carry && stock_shift == observed_shift,
            "observer and stock physical state diverged",
        )?;
        for (row, &boundary) in boundaries.iter().enumerate() {
            require(
                stock_ids[boundary] == observed_ids[boundary],
                "observer and stock proposal diverged",
            )?;
            sampled[row][probe] = stock_mass[boundary];
        }
    }
    let coarse = stream.clone_dtoh(&coarse)?;
    let fine = stream.clone_dtoh(&fine)?;
    let all_mass = stream.clone_dtoh(&all_mass)?;
    let stock_fine = stream.clone_dtoh(&stock_fine)?;
    stream.synchronize()?;

    prompts
        .iter()
        .enumerate()
        .map(|(row, prompt)| {
            let at = |width| row * width..(row + 1) * width;
            let coarse_q15 = coarse[at(HEAD_WIDTH)].to_vec();
            let fine_q15_by_slot = fine[at(VOCAB)].to_vec();
            let mass_q48_by_original_id = all_mass[at(VOCAB)].to_vec();
            let winner = observed_ids[boundaries[row]];
            let cell = |id: u16| usize::from(model.vocab_perm[usize::from(id)]) / HEAD_WIDTH;
            for (index, id) in [EOS, winner].into_iter().enumerate() {
                let sweep = cell(id) * HEAD_WIDTH;
                let stock = (row * 2 + index) * HEAD_WIDTH;
                require(
                    fine_q15_by_slot[sweep..sweep + HEAD_WIDTH]
                        == stock_fine[stock..stock + HEAD_WIDTH],
                    &format!(
                        "row {row} swept fine scores differ from live stock cell {}",
                        cell(id)
                    ),
                )?;
            }
            require(
                slot_winner(model, &coarse_q15, &fine_q15_by_slot) == Some(winner),
                &format!("row {row} raw score election contradicts stock proposal"),
            )?;
            require(
                mass_q48_by_original_id[BOS as usize] == 0
                    && mass_q48_by_original_id[1..]
                        .iter()
                        .all(|&mass| (1..=1u64 << 48).contains(&mass)),
                &format!("row {row} has invalid or unwritten mass"),
            )?;
            let canonical_sentinels =
                std::array::from_fn(|probe| (sentinels[row][probe], sampled[row][probe]));
            for (id, mass) in canonical_sentinels {
                require(
                    mass_q48_by_original_id[usize::from(id)] == mass,
                    &format!("row {row} ID {id} mass differs from stock"),
                )?;
            }
            Ok(Row {
                id: row,
                prefix_u16le_sha256: hash_words(prompt.prefix.iter().map(|id| id.to_le_bytes())),
                winner,
                carry_i32le_sha256: hash_words(
                    observed_carry[at(width)]
                        .iter()
                        .map(|word| word.to_le_bytes()),
                ),
                shift_hist_i32le_sha256: hash_words(
                    observed_shift[at(shift_width)]
                        .iter()
                        .map(|word| word.to_le_bytes()),
                ),
                coarse_q15,
                fine_q15_by_slot,
                mass_q48_by_original_id,
                canonical_sentinels,
            })
        })
        .collect()
}
