fn launch_omission(
    gpu: &mut Engine,
    function: &CudaFunction,
    batch: &Batch,
    omission: &[u8],
) -> Result<(Vec<u64>, Vec<u64>, Vec<i64>)> {
    let d_tokens = gpu.stream.clone_htod(&batch.tokens)?;
    let d_response = gpu.stream.clone_htod(&batch.mask)?;
    let d_lens = gpu.stream.clone_htod(&batch.lens)?;
    let d_omission = gpu.stream.clone_htod(omission)?;
    let mut loss = gpu.stream.alloc_zeros::<u64>(LANES)?;
    let mut count = gpu.stream.alloc_zeros::<u64>(LANES)?;
    let mut sinks = gpu.stream.alloc_zeros::<i64>(LANES * 2 * BANK)?;
    let stride = batch.stride as u32;
    let (loss_code, loss_param) = gpu.cfg.loss_kind.code();
    let loss_code = u32::from(loss_code);
    let dim = gpu.cfg.dim as u32;
    let stages = dim.trailing_zeros();
    let layers = gpu.cfg.layers as u32;
    let reglu_branches = gpu.cfg.reglu_branches as u32;
    let heads = gpu.cfg.pkm_heads as u32;
    let sub_keys = gpu.cfg.pkm_sub_keys as u32;
    let head_dim = gpu.cfg.pkm_head_dim() as u32;
    let key_dim = gpu.cfg.pkm_key_dim() as u32;
    let workspace = gpu.max_seq_len as u32;
    let mut launch = gpu.stream.launch_builder(function);
    launch
        .arg(&gpu.d_weights)
        .arg(&gpu.d_vocab_perm)
        .arg(&d_tokens)
        .arg(&d_response)
        .arg(&d_lens)
        .arg(&stride)
        .arg(&dim)
        .arg(&stages)
        .arg(&layers)
        .arg(&reglu_branches)
        .arg(&heads)
        .arg(&sub_keys)
        .arg(&head_dim)
        .arg(&key_dim)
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
        .arg(&workspace)
        .arg(&mut gpu.d_grads)
        .arg(&mut loss)
        .arg(&mut count)
        .arg(&d_omission)
        .arg(&mut sinks);
    let config = LaunchConfig {
        grid_dim: (LANES as u32, 1, 1),
        block_dim: (dim.min(256), 1, 1),
        shared_mem_bytes: 0,
    };
    unsafe { launch.launch(config)? };
    Ok((
        gpu.stream.clone_dtoh(&loss)?,
        gpu.stream.clone_dtoh(&count)?,
        gpu.stream.clone_dtoh(&sinks)?,
    ))
}

fn reset(gpu: &mut Engine) -> Result<()> {
    gpu.zero_grads()?;
    gpu.reset_stream_states()?;
    Ok(())
}

