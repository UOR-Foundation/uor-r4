fn require(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn observed(
    gpu: &mut CudaV4ButterflyEngine,
    observer: &CudaFunction,
    tokens: &[u16],
    mask: &[u8],
) -> Result<(u128, u64, Vec<i32>, Vec<i64>)> {
    let positions = tokens.len() - 1;
    let len = tokens.len() as u32;
    let d_tokens = gpu.stream.clone_htod(tokens)?;
    let d_mask = gpu.stream.clone_htod(mask)?;
    let d_lens = gpu.stream.clone_htod(&[len])?;
    let mut loss = gpu.stream.alloc_zeros::<u64>(1)?;
    let mut count = gpu.stream.alloc_zeros::<u64>(1)?;
    let mut adj = gpu.stream.alloc_zeros::<i32>(positions * ADJ_WORDS)?;
    let mut params = gpu.stream.alloc_zeros::<i64>(positions * PARAM_WORDS)?;
    let (loss_code, loss_param) = gpu.cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let dim = gpu.cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = gpu.cfg.layers as u32;
    let reglu_branches = gpu.cfg.reglu_branches as u32;
    let pkm_heads = gpu.cfg.pkm_heads as u32;
    let sub_keys = gpu.cfg.pkm_sub_keys as u32;
    let pkm_head_dim = gpu.cfg.pkm_head_dim() as u32;
    let pkm_key_dim = gpu.cfg.pkm_key_dim() as u32;
    let max_seq_len = gpu.max_seq_len as u32;
    let spec = LaunchConfig {
        grid_dim: (1, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };
    let mut launch = gpu.stream.launch_builder(observer);
    launch
        .arg(&gpu.d_weights)
        .arg(&gpu.d_vocab_perm)
        .arg(&d_tokens)
        .arg(&d_mask)
        .arg(&d_lens)
        .arg(&len)
        .arg(&dim)
        .arg(&stages)
        .arg(&layers)
        .arg(&reglu_branches)
        .arg(&pkm_heads)
        .arg(&sub_keys)
        .arg(&pkm_head_dim)
        .arg(&pkm_key_dim)
        .arg(&loss_code)
        .arg(&loss_param)
        .arg(&1u32)
        .arg(&0u32)
        .arg(&gpu.carry_band)
        .arg(&mut gpu.d_act_ws)
        .arg(&mut gpu.d_carry_state)
        .arg(&mut gpu.d_shift_state)
        .arg(&mut gpu.d_dh_carry_ws)
        .arg(&mut gpu.d_dshift_ws)
        .arg(&max_seq_len)
        .arg(&mut gpu.d_grads)
        .arg(&mut loss)
        .arg(&mut count)
        .arg(&mut adj)
        .arg(&mut params);
    // The ABI is the stock driver launch followed by the two sized observer outputs.
    unsafe { launch.launch(spec)? };
    Ok((
        u128::from(gpu.stream.clone_dtoh(&loss)?[0]),
        gpu.stream.clone_dtoh(&count)?[0],
        gpu.stream.clone_dtoh(&adj)?,
        gpu.stream.clone_dtoh(&params)?,
    ))
}

fn flat_bank_start(gpu: &CudaV4ButterflyEngine) -> Result<usize> {
    let table = &gpu.slices;
    let per_layer = 17 + 6 * gpu.cfg.reglu_branches;
    let start = 10 + LAYER * per_layer + 6;
    let offsets = &table.offsets[start..start + 6];
    let lens = &table.lens[start..start + 6];
    let expected_lens = [DIM, SHEARS, DIM, SHEARS, DIM, SHEARS].map(|n| n as u64);
    require(
        lens == expected_lens
            && table.is_q12[start..start + 6] == [true, false, true, false, true, false]
            && offsets
                .windows(2)
                .zip(lens)
                .all(|(pair, len)| pair[0] + len == pair[1]),
        "stock parameter pack mismatch",
    )?;
    Ok(offsets[0] as usize)
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

