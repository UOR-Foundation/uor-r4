use super::*;
use cudarc::driver::{CudaContext, LaunchConfig, Ptx, PushKernelArg};

pub fn execute(
    cubin: &[u8],
    uuid: &str,
    calibration: &[i32],
    challenge: &[i32],
) -> Result<Reading> {
    require(
        std::env::var("CUDA_VISIBLE_DEVICES")? == uuid && CudaContext::device_count()? == 1,
        "expected exactly the pinned visible GPU",
    )?;
    let ctx = CudaContext::new(0)?;
    let actual: String = ctx
        .uuid()?
        .bytes
        .iter()
        .map(|b| format!("{:02x}", *b as u8))
        .collect();
    require(
        uuid.strip_prefix("GPU-")
            .is_some_and(|hex| actual.eq_ignore_ascii_case(&hex.replace('-', "")))
            && ctx.compute_capability()? == (8, 9),
        "reader needs the pinned physical SM89 device",
    )?;
    let stream = ctx.default_stream();
    let module = ctx.load_module(Ptx::from_binary(cubin.to_vec()))?;
    let fit = module.load_function("fit_reader")?;
    let predict = module.load_function("predict_reader")?;
    let calibration = stream.clone_htod(calibration)?;
    let challenge = stream.clone_htod(challenge)?;
    let mut prototypes = stream.alloc_zeros::<i32>(2 * DIM)?;
    let mut distances = stream.alloc_zeros::<u64>(3 * ROWS)?;
    let mut winners = stream.alloc_zeros::<u16>(3 * ROWS)?;
    let dim = DIM as u32;

    // SAFETY: arguments follow the cubin ABI and every allocation covers its kernel's bounds.
    unsafe {
        stream
            .launch_builder(&fit)
            .arg(&calibration)
            .arg(&mut prototypes)
            .launch(LaunchConfig::for_num_elems(2 * dim))?;
        stream
            .launch_builder(&predict)
            .arg(&challenge)
            .arg(&prototypes)
            .arg(&mut distances)
            .arg(&mut winners)
            .launch(LaunchConfig::for_num_elems(ROWS as u32))?;
    }
    stream.synchronize()?;
    let distances = stream.clone_dtoh(&distances)?;
    let winners = stream.clone_dtoh(&winners)?;
    let rows = distances
        .chunks_exact(3)
        .zip(winners.chunks_exact(3))
        .enumerate()
        .map(|(id, (d, w))| Prediction {
            id,
            distances: [d[0], d[1]],
            zero_distance: d[2],
            winner: present(w[0]),
            swapped_winner: present(w[1]),
            zero_winner: present(w[2]),
        })
        .collect();
    Ok(Reading {
        prototypes: stream.clone_dtoh(&prototypes)?,
        rows,
    })
}

fn present(id: u16) -> Option<u16> {
    (id != 0).then_some(id)
}
