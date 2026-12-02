use super::*;
use gradients::{accum, grad};
fn oriented(mut margins: Vec<i64>, sign: i64) -> Vec<i64> {
    for z in &mut margins {
        *z *= sign;
    }
    margins.sort_unstable();
    margins
}
// Try an update without changing live parameters or Adam moments; the full ordinary forward
// determines acceptance. Ties between duplicate proposals retain their fixed iteration order.
pub(super) fn run(
    orig: &ButterflyV4Model,
    rows: &[Record],
    sign: i64,
    arm: &str,
    out: &mut impl Write,
) -> Res<(ButterflyV4Model, usize)> {
    let mut m = orig.clone();
    let mut adam = KvAdamStateV4::zeros(m.cfg.dim);
    let mut accepted = 0;
    for iteration in 0..24 {
        let raw = margins(&m, rows)?;
        let before = oriented(raw.clone(), sign);
        if before[0] >= 1024 {
            break;
        }
        let Some((worst, _)) = raw.iter().enumerate().min_by_key(|(_, z)| sign * **z) else {
            return Err("empty training factor".into());
        };
        let prep = ButterflyV4Prepared::from_model(&m)?;
        let kv = m.kv.as_ref().ok_or("missing native reader")?;
        let mut interaction = KvReadGrad::zeros_for(kv);
        let mut weak = KvReadGrad::zeros_for(kv);
        for (i, r) in rows.iter().enumerate() {
            let t = replay(&prep, r);
            let (target, other) = if sign == 1 {
                (t.gold, t.partner)
            } else {
                (t.partner, t.gold)
            };
            let mut entries = [target, other];
            entries.sort_unstable();
            // Unclipped signed margin for the interaction proposal. Where the target
            // hinge is inactive, the opposite hinge is active; negate that surrogate.
            let (g, c) = grad(&m, &t, target, &entries)?;
            if i == worst {
                if c.loss <= 0 {
                    return Err("inactive hinge on worst violating row".into());
                }
                accum(&mut weak, &g, 1);
            }
            if c.loss > 0 {
                accum(&mut interaction, &g, 1)
            } else {
                let (opposite, oc) = grad(&m, &t, other, &entries)?;
                if oc.loss <= 0 {
                    return Err("both pair hinges inactive".into());
                }
                accum(&mut interaction, &opposite, -1);
            }
        }
        let mut best = before.clone();
        let mut chosen = None;
        let mut proposals = Vec::new();
        for (direction, g) in [("worst", &weak), ("interaction", &interaction)] {
            for lr in [128, 1024, 8192] {
                let mut candidate = m.clone();
                let mut moments = adam.clone();
                candidate.apply_research_source_wq_wk_step(
                    g,
                    &mut moments,
                    lr,
                    0,
                    16,
                    0x5324_0000 ^ iteration as u64,
                )?;
                let actual = margins(&candidate, rows)?;
                let score = oriented(actual.clone(), sign);
                proposals.push(json!({"direction":direction,"lr_q8":lr,"true_signed":actual}));
                if score > best {
                    best = score;
                    chosen = Some((candidate, moments, direction, lr));
                }
            }
        }
        let selection = chosen
            .as_ref()
            .map(|(_, _, d, lr)| json!({"direction":d,"lr_q8":lr}));
        emit(
            out,
            json!({"event":"proposal","arm":arm,"iteration":iteration+1,"weight_before":gradients::weight_hash(&m)?,"weight_after":gradients::weight_hash(chosen.as_ref().map_or(&m,|v|&v.0))?,"moments_before":gradients::moments(&adam),"moments_after":gradients::moments(chosen.as_ref().map_or(&adam,|v|&v.1)),"true_before":raw,"worst_row":worst,"chosen":selection,"oriented_min_after":best[0],"proposals":proposals}),
        )?;
        out.flush()?;
        let Some((next, moments, _, _)) = chosen else {
            break;
        };
        m = next;
        adam = moments;
        accepted += 1;
    }
    Ok((m, accepted))
}
