fn layers(model: &Model) -> Vec<&[i16]> {
    let l = &model.layers[4];
    [&l.key_out, &l.value_out, &l.query_out]
        .into_iter()
        .flat_map(|x| [x.diag_q12.as_slice(), x.b_out.shears.as_slice()])
        .collect()
}
struct Update {
    indices: Range<usize>,
    words: Range<usize>,
    typed: Range<usize>,
}
impl Update {
    fn identify(model: &Model, adam: &Adam, arm: &str) -> Result<Self> {
        let flat = Flat::pack(model, adam);
        let typed = match arm {
            "write" => 0..4,
            "query" => 4..6,
            "joint" => 0..6,
            _ => return Err("unknown update arm".into()),
        };
        let slices = layers(model);
        let all: Vec<_> = slices.iter().flat_map(|s| s.iter().copied()).collect();
        let table = &flat.slices;
        let matches: Vec<_> = table
            .offsets
            .iter()
            .enumerate()
            .filter(|(_, o)| {
                flat.weights.get(**o as usize..**o as usize + all.len()) == Some(&all[..])
            })
            .collect();
        ensure(matches.len() == 1, "ambiguous typed slices")?;
        let first = matches[0].0;
        for (i, s) in slices.iter().enumerate() {
            let ix = first + i;
            ensure(
                table.lens[ix] as usize == s.len()
                    && table.is_q12[ix] == (i % 2 == 0)
                    && !table.is_sparse[ix]
                    && !table.no_wd[ix],
                "unexpected stock slice type",
            )?;
            if i > 0 {
                ensure(
                    table.offsets[ix] == table.offsets[ix - 1] + table.lens[ix - 1],
                    "nonadjacent recurrent slices",
                )?;
            }
        }
        let indices = first + typed.start..first + typed.end;
        let words = table.offsets[indices.start] as usize
            ..(table.offsets[indices.end - 1] + table.lens[indices.end - 1]) as usize;
        Ok(Self {
            indices,
            words,
            typed,
        })
    }

    fn step(&self, gpu: &mut Engine, seed: u64, lr: i32) -> Result<()> {
        let t = &gpu.slices;
        let rates: Vec<_> = t
            .is_q12
            .iter()
            .enumerate()
            .map(|(i, &q)| {
                if !self.indices.contains(&i) {
                    0
                } else if q {
                    lr / 8
                } else {
                    lr
                }
            })
            .collect();
        let clamps: Vec<i32> = t
            .is_q12
            .iter()
            .map(|q| if *q { 16384 } else { 32767 })
            .collect();
        let flags: Vec<_> = t
            .is_q12
            .iter()
            .zip(&t.no_wd)
            .map(|(&q, &n)| u32::from(q) | (u32::from(n) << 2))
            .collect();
        let dr = gpu.stream.clone_htod(&rates)?;
        let dc = gpu.stream.clone_htod(&clamps)?;
        let df = gpu.stream.clone_htod(&flags)?;
        let wd = 0u32;
        let eps = 16u64;
        let mut call = gpu.stream.launch_builder(&gpu.fn_adamw);
        call.arg(&mut gpu.d_weights)
            .arg(&gpu.d_grads)
            .arg(&mut gpu.d_adam_m)
            .arg(&mut gpu.d_adam_v)
            .arg(&gpu.d_slice_offsets)
            .arg(&gpu.d_slice_lens)
            .arg(&gpu.d_slice_cursors)
            .arg(&dr)
            .arg(&dc)
            .arg(&df)
            .arg(&wd)
            .arg(&eps)
            .arg(&seed);
        // The stock kernel takes one block per stock slice. Zero rates return before any write.
        unsafe {
            call.launch(LaunchConfig {
                grid_dim: (rates.len() as u32, 1, 1),
                block_dim: (256, 1, 1),
                shared_mem_bytes: 0,
            })?;
        }
        gpu.stream.synchronize()?;
        Ok(())
    }
}
fn verify_mask(parent: &Model, saved: &Model, adam: &Adam, update: &Update) -> Result<Vec<usize>> {
    let mut expected = parent.clone();
    let dst = &mut expected.layers[4];
    let src = &saved.layers[4];
    if update.typed.contains(&0) {
        dst.key_out = src.key_out.clone();
        dst.value_out = src.value_out.clone();
    }
    if update.typed.contains(&4) {
        dst.query_out = src.query_out.clone();
    }
    ensure(
        expected.to_bytes() == saved.to_bytes(),
        "protected checkpoint bytes changed",
    )?;
    let flat = Flat::pack(saved, adam);
    ensure(
        flat.adam_m
            .iter()
            .zip(&flat.adam_v)
            .enumerate()
            .all(|(i, (&m, &v))| update.words.contains(&i) || (m == 0 && v == 0)),
        "protected optimizer moments changed",
    )?;
    Ok(layers(parent)
        .iter()
        .zip(layers(saved))
        .map(|(a, b)| a.iter().zip(b).filter(|(x, y)| x != y).count())
        .collect())
}
