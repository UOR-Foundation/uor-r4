use super::*;
use std::time::Instant;

pub(super) fn weights(m: &ButterflyV4Model) -> Vec<i16> {
    let kv = m.kv.as_ref().expect("pinned checkpoint has KV");
    [&kv.wq, &kv.wk]
        .into_iter()
        .flat_map(|l| {
            l.b_in
                .shears
                .iter()
                .chain(&l.diag_q12)
                .chain(&l.b_out.shears)
                .copied()
        })
        .collect()
}

pub(super) fn parameter_sha(m: &ButterflyV4Model) -> String {
    let mut hash = Sha256::new();
    for w in weights(m) {
        hash.update(w.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

pub(super) fn other_sha(m: &ButterflyV4Model) -> String {
    let mut clone = m.clone();
    let kv = clone.kv.as_mut().expect("pinned checkpoint has KV");
    for l in [&mut kv.wq, &mut kv.wk] {
        l.b_in.shears.fill(0);
        l.b_out.shears.fill(0);
        l.diag_q12.fill(0);
    }
    clone.step = 0;
    sha(&clone.to_bytes())
}

fn gradient_words(g: &KvReadGrad) -> Vec<i64> {
    [&g.wq, &g.wk]
        .into_iter()
        .flat_map(|l| l.b_in.iter().chain(&l.diag_q12).chain(&l.b_out).copied())
        .collect()
}

pub(super) fn training_step(
    model: &mut ButterflyV4Model,
    adam: &mut KvAdamStateV4,
    pair: &[Record],
    arm: &str,
    seed: u64,
    step: usize,
    expected_other: &str,
    evidence: &mut File,
) -> RunResult<(Vec<i64>, Vec<i64>)> {
    let kv = model.kv.as_ref().ok_or("model missing native read")?;
    let mut grad = KvReadGrad::zeros_for(kv);
    let start = Instant::now();
    let prep = ButterflyV4Prepared::from_model(model)?;
    let prepare_us = start.elapsed().as_micros() as u64;
    let mut loss = 0;
    let mut replay_us = 0;
    let mut backward_us = 0;
    for row in pair {
        let start = Instant::now();
        let t = replay(&prep, row);
        replay_us += start.elapsed().as_micros() as u64;
        let start = Instant::now();
        let last = t.history.last().ok_or("empty replay")?;
        let mut pair_entries = [t.gold, t.partner];
        pair_entries.sort_unstable();
        let credit = match arm {
            "s20" => Some(source_credit(&t.mem, last, t.gold, &t.source_entries)?),
            "paired" => Some(source_credit(&t.mem, last, t.gold, &pair_entries)?),
            "exchanged" => Some(source_credit(&t.mem, last, t.partner, &pair_entries)?),
            "disabled" => None,
            _ => return Err("unknown training arm".into()),
        };
        loss += credit.as_ref().map_or(0, |c| c.loss);
        let mut back = KvBackState::new(t.history.len(), model.cfg.dim);
        let mut dx = vec![0; model.cfg.dim];
        for (index, cache) in t.history.iter().enumerate().rev() {
            dx.fill(0);
            kv_backward_step_with_source_credit(
                kv,
                &t.mem,
                cache,
                &mut dx,
                None,
                &mut back,
                &mut grad,
                if index + 1 == t.history.len() {
                    credit.as_ref()
                } else {
                    None
                },
            )?;
        }
        backward_us += start.elapsed().as_micros() as u64;
    }
    drop(prep);
    let words = gradient_words(&grad);
    let grad_l1: u128 = words.iter().map(|v| u128::from(v.unsigned_abs())).sum();
    if arm == "disabled" && grad_l1 != 0 {
        return Err("disabled gradient was nonzero".into());
    }
    let grad_norm_sq: i128 = words.iter().map(|&x| i128::from(x) * i128::from(x)).sum();
    let mut h = Sha256::new();
    for &v in &words {
        h.update(v.to_le_bytes());
    }
    let gradient_sha = format!("{:x}", h.finalize());
    let prev_sha = parameter_sha(model);
    let before = weights(model);
    let start = Instant::now();
    model.apply_research_source_wq_wk_step(&grad, adam, 8192, 20, 16, seed ^ step as u64)?;
    let optimizer_us = start.elapsed().as_micros() as u64;
    let start = Instant::now();
    let next_sha = parameter_sha(model);
    let delta: Vec<i64> = weights(model)
        .iter()
        .zip(&before)
        .map(|(&a, &b)| i64::from(a) - i64::from(b))
        .collect();
    let parameter_delta_l1: u64 = delta.iter().map(|v| v.unsigned_abs()).sum();
    if other_sha(model) != expected_other {
        return Err("non-WQ/WK parameter change".into());
    }
    let hashes_us = start.elapsed().as_micros() as u64;
    emit(
        evidence,
        json!({"event":"step","arm":arm,"seed":seed,"step":step,
        "article":pair[0].article,"reversed":pair[0].reversed,"loss":loss,
        "prev_sha":prev_sha,"next_sha":next_sha,"gradient_sha":gradient_sha,
        "gradient_l1":grad_l1.to_string(),"gradient_norm_sq":grad_norm_sq.to_string(),
        "parameter_delta_l1":parameter_delta_l1,"other_unchanged":true,
        "prepare_us":prepare_us,"replay_us":replay_us,"backward_us":backward_us,
        "optimizer_us":optimizer_us,"postupdate_hashes_us":hashes_us}),
    )?;
    eprintln!(
        "seed {seed} {arm} step {step}/{}: loss={loss}, weight_delta_l1={parameter_delta_l1}",
        2 * TRAIN
    );
    Ok((words, delta))
}

// Store the exact operands for norms and cosine; offline analysis chooses its precision.
pub(super) fn compare(a: &[i64], b: &[i64]) -> Value {
    let dot: i128 = a
        .iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum();
    let aa: i128 = a.iter().map(|&v| i128::from(v) * i128::from(v)).sum();
    let bb: i128 = b.iter().map(|&v| i128::from(v) * i128::from(v)).sum();
    json!({"dot":dot.to_string(),"norm_a_sq":aa.to_string(),"norm_b_sq":bb.to_string(),
        "common_twice_norm_sq":(aa+bb+2*dot).to_string(),"difference_norm_sq":(aa+bb-2*dot).to_string()})
}
