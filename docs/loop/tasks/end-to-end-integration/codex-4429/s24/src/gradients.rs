use super::*;
use uor_r4_native_vector::{
    butterfly_kvread::KvBackState,
    butterfly_rotor::ButterflyLinearGrad,
    source_credit::{kv_backward_step_with_source_credit, source_credit, SourceCredit},
};
pub(super) fn weight_hash(m: &ButterflyV4Model) -> Res<String> {
    let k = m.kv.as_ref().ok_or("missing reader")?;
    let mut h = Sha256::new();
    for l in [&k.wq, &k.wk] {
        for v in l
            .b_in
            .shears
            .iter()
            .chain(&l.diag_q12)
            .chain(&l.b_out.shears)
        {
            h.update(v.to_le_bytes());
        }
    }
    Ok(format!("{:x}", h.finalize()))
}
pub(super) fn other(m: &ButterflyV4Model) -> Res<String> {
    let mut c = m.clone();
    let k = c.kv.as_mut().ok_or("missing reader")?;
    for l in [&mut k.wq, &mut k.wk] {
        l.b_in.shears.fill(0);
        l.b_out.shears.fill(0);
        l.diag_q12.fill(0);
    }
    c.step = 0;
    Ok(sha(&c.to_bytes()))
}
fn words(g: &ButterflyLinearGrad) -> impl Iterator<Item = &i64> {
    g.b_in.iter().chain(&g.diag_q12).chain(&g.b_out)
}
fn stats(a: &ButterflyLinearGrad, b: &ButterflyLinearGrad) -> Value {
    let (mut aa, mut bb, mut ab) = (0i128, 0i128, 0i128);
    for (&x, &y) in words(a).zip(words(b)) {
        let (x, y) = (i128::from(x), i128::from(y));
        aa += x * x;
        bb += y * y;
        ab += x * y;
    }
    json!({"correct_sq":aa.to_string(),"exchanged_sq":bb.to_string(),"dot":ab.to_string(),"sum_sq":(aa+bb+2*ab).to_string(),"difference_sq":(aa+bb-2*ab).to_string()})
}
pub(super) fn accum(dest: &mut KvReadGrad, src: &KvReadGrad, sign: i64) {
    fn add(a: &mut ButterflyLinearGrad, b: &ButterflyLinearGrad, sign: i64) {
        for (x, &y) in a
            .b_in
            .iter_mut()
            .chain(&mut a.diag_q12)
            .chain(&mut a.b_out)
            .zip(words(b))
        {
            *x += sign * y;
        }
    }
    add(&mut dest.wq, &src.wq, sign);
    add(&mut dest.wk, &src.wk, sign);
}
pub(super) fn grad(
    m: &ButterflyV4Model,
    t: &Trace,
    target: usize,
    entries: &[usize],
) -> Res<(KvReadGrad, SourceCredit)> {
    let kv = m.kv.as_ref().ok_or("missing native reader")?;
    let c = source_credit(
        &t.mem,
        t.history.last().ok_or("empty history")?,
        target,
        entries,
    )?;
    let mut g = KvReadGrad::zeros_for(kv);
    let mut state = KvBackState::new(t.history.len(), m.cfg.dim);
    let mut dx = vec![0; m.cfg.dim];
    for (i, cache) in t.history.iter().enumerate().rev() {
        dx.fill(0);
        kv_backward_step_with_source_credit(
            kv,
            &t.mem,
            cache,
            &mut dx,
            None,
            &mut state,
            &mut g,
            if i + 1 == t.history.len() {
                Some(&c)
            } else {
                None
            },
        )?;
    }
    Ok((g, c))
}
pub(super) fn historical(
    orig: &ButterflyV4Model,
    rows: &[Record],
    out: &mut impl Write,
) -> Res<()> {
    let raw = include_str!("../../../ncq-001s/s21b/evidence/one-article.jsonl");
    let published = raw
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    for arm in ["correct", "exchanged", "disabled"] {
        let mut m = orig.clone();
        let mut adam = KvAdamStateV4::zeros(m.cfg.dim);
        for (step, row) in rows.iter().enumerate() {
            let p = ButterflyV4Prepared::from_model(&m)?;
            let t = replay(&p, row);
            let (g, c) = grad(&m, &t, t.gold, &t.source_entries)?;
            let (e, x) = grad(&m, &t, t.partner, &t.source_entries)?;
            emit(
                out,
                json!({"event":"historical_gradient","trajectory":arm,"step":step+1,"correct_rival_step":c.rival_step,"exchanged_rival_step":x.rival_step,"correct_rival_token":t.mem.tokens[c.rival_entry],"exchanged_rival_token":t.mem.tokens[x.rival_entry],"gold_step":c.gold_step,"partner_step":x.gold_step,"wq":stats(&g.wq,&e.wq),"wk":stats(&g.wk,&e.wk),"state":weight_hash(&m)?}),
            )?;
            if arm != "disabled" {
                m.apply_research_source_wq_wk_step(
                    if arm == "correct" { &g } else { &e },
                    &mut adam,
                    8192,
                    20,
                    16,
                    0x5342_0021 ^ step as u64,
                )?;
            }
            let (r, pairs) = inspect(&m, rows, arm, &format!("s21b-{}", step + 1), out)?;
            let v = published
                .iter()
                .find(|v| v["arm"] == arm && v["step"] == step + 1)
                .ok_or("missing historical receipt")?;
            let scores = margins(&m, rows)?;
            if v["next_parameter_sha"] != weight_hash(&m)?
                || v["grade"]["rank1"] != r
                || v["grade"]["reciprocal"] != usize::from(pairs == 2)
                || other(&m)? != other(orig)?
            {
                return Err(format!("S21b parity failed: {arm} {} {scores:?}", step + 1).into());
            }
        }
    }
    Ok(())
}
