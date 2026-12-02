use super::*;
fn dist(a: &[i32], b: &[i32]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i64::from(x) - i64::from(y)).abs())
        .sum()
}
fn projected(c: &KvStepCache, write: bool) -> Res<&[i32; D]> {
    range64(if write { &c.c_out } else { &c.q_out })
}
fn patched_grade(c: &Case, write: bool, actor: usize, new: &[i32; D]) -> Res<Grade> {
    let f = c.final_point()?;
    let mem = &f.s.kv_mem;
    let mut ks = [&mem.keys[c.entries[0]], &mem.keys[c.entries[1]]];
    let mut q = range64(&f.c()?.q_out)?;
    if write {
        ks[actor] = new
    } else {
        q = new
    }
    grade(mem, c.entries, ks, q)
}
pub(super) fn intervene(
    prep: &ButterflyV4Prepared,
    c: &Case,
    all: &Cases,
    out: &mut impl Write,
) -> Res<()> {
    let (a, rev, swap, side) = c.id();
    // Write the two query-independent source traces once; score them with each actual question.
    for (write, actor) in [(true, 0), (true, 1), (false, side)] {
        let (early, late) = c.steps(write, actor);
        let same = get(all, (a, rev, !swap, side))?;
        let other = if write {
            get(all, (a, !rev, !swap, side))?
        } else {
            get(all, (a, rev, swap, 1 - side))?
        };
        let mut donors = vec![
            ("noop", c, actor),
            ("same_actor", same, actor),
            ("other_actor", other, 1 - actor),
        ];
        let ordinal = actor ^ usize::from(rev);
        let mut unrelated = None;
        let mut priority = false;
        for cand in all.values().filter(|t| t.r.article != a) {
            let ca = ordinal ^ usize::from(cand.r.reversed);
            if !write && cand.r.side != ca {
                continue;
            }
            let (de, dl) = cand.steps(write, ca);
            if early != de || c.ids[early + 1..=late] != cand.ids[de + 1..=dl] {
                continue;
            }
            let same_last = c.ids[early] == cand.ids[de];
            if unrelated.is_none() || (same_last && !priority) {
                unrelated = Some(("unrelated", cand, ca));
                priority = same_last;
            }
        }
        if let Some(d) = unrelated {
            donors.push(d)
        } else {
            log(
                out,
                json!({"event":"missing_unrelated","id":c.id(),"write":write,"actor":actor}),
            )?
        }
        let own = c.point(late)?;
        for (kind, d, da) in donors {
            let (de, dl) = d.steps(write, da);
            let donor = d.point(de)?;
            let target = d.point(dl)?;
            let suffix = c.ids[early + 1..=late] == d.ids[de + 1..=dl];
            if !suffix {
                return Err("donor continuation mismatch".into());
            }
            for mode in ["carry", "shift", "both"] {
                let mut trial = c.point(early)?.s.clone();
                if mode != "shift" {
                    trial.carry.clone_from(&donor.s.carry)
                }
                if mode != "carry" {
                    trial.shift_hist.clone_from(&donor.s.shift_hist)
                }
                let mut next = 0;
                for &id in &c.ids[early + 1..=late] {
                    next = prep.step_greedy(id, &mut trial)?;
                }
                let seen = trial.kv_last.as_ref().ok_or("missing patched last cache")?;
                if kind == "noop"
                    && (trial.carry != own.s.carry
                        || trial.shift_hist != own.s.shift_hist
                        || trial.kv_mem != own.s.kv_mem
                        || Some(seen) != own.s.kv_last.as_ref()
                        || next != own.next)
                {
                    return Err("ordinary no-op diverged".into());
                }
                let o = own.c()?;
                let t = target.c()?;
                let z = projected(seen, write)?;
                let g = patched_grade(c, write, actor, z)?;
                log(
                    out,
                    json!({"event":"causal","id":c.id(),"write":write,"actor":actor,"kind":kind,"mode":mode,"donor":d.id(),"donor_actor":da,"early":early,"donor_early":de,"late":late,"donor_late":dl,"same_ordinal":ordinal==(da^usize::from(d.r.reversed)),"same_last_token":c.ids[early]==d.ids[de],"identical_suffix":suffix,"normalized_donor_distance":dist(&seen.n,&t.n),"normalized_own_distance":dist(&seen.n,&o.n),"donor_vs_own":dist(&t.n,&o.n),"projected_donor_distance":dist(z,projected(t,write)?),"projected_own_distance":dist(z,projected(o,write)?),"projected_donor_vs_own":dist(projected(t,write)?,projected(o,write)?),"scores":g.scores,"margin":g.margin(side),"rank":g.ranks[side],"mass":g.masses[side],"source_token_unchanged":true}),
                )?;
            }
        }
    }
    Ok(())
}
fn view<'a>(c: &'a KvStepCache, which: &str, write: bool) -> Res<&'a [i32]> {
    match which {
        "n_full" => Ok(&c.n),
        "n64" => Ok(range64(&c.n)?),
        "native64" => Ok(projected(c, write)?),
        _ => Err("unknown recoverability view".into()),
    }
}
pub(super) fn recover(c: &Case, all: &Cases, out: &mut impl Write) -> Res<()> {
    let (art, rev, swap, side) = c.id();
    for write in [true, false] {
        // Score one actor on each ordinary question. Both sides yield one strict reciprocal condition.
        let refs = |g: usize| -> Res<&Case> {
            if write {
                let pos = side ^ usize::from(rev);
                let orig_value = side ^ usize::from(swap);
                get(
                    all,
                    (art, (g ^ (1 - pos)) == 1, (g ^ (1 - orig_value)) == 1, g),
                )
            } else {
                get(all, (art, !rev, !swap, g))
            }
        };
        let a = refs(side)?;
        let b = refs(1 - side)?;
        for late in [false, true] {
            let at = |c: &Case, s: usize| {
                let (x, y) = c.steps(write, s);
                if late {
                    y
                } else {
                    x
                }
            };
            let own = c.point(at(c, side))?.c()?;
            let correct = a.point(at(a, side))?.c()?;
            let wrong = b.point(at(b, 1 - side))?.c()?;
            for v in ["n_full", "n64", "native64"] {
                let x = view(own, v, write)?;
                let plus = dist(x, view(correct, v, write)?);
                let minus = dist(x, view(wrong, v, write)?);
                log(
                    out,
                    json!({"event":"recover","id":c.id(),"write":write,"late":late,"view":v,"target_ref":a.id(),"other_ref":b.id(),"same_distance":plus,"other_distance":minus,"margin":minus-plus}),
                )?;
            }
        }
    }
    Ok(())
}
struct Patch {
    v: Vec<i32>,
    max_error: i64,
    outside: usize,
}
fn substitute(
    x: &KvStepCache,
    opp: &KvStepCache,
    early: &KvStepCache,
    alt: &KvStepCache,
    sign: i64,
) -> Res<Patch> {
    let mut v = Vec::with_capacity(x.n.len());
    let mut max_error = 0;
    let mut outside = 0;
    let min =
        *x.n.iter()
            .min()
            .ok_or("empty normalization")?
            .min(opp.n.iter().min().ok_or("empty donor")?);
    let max =
        *x.n.iter()
            .max()
            .ok_or("empty normalization")?
            .max(opp.n.iter().max().ok_or("empty donor")?);
    for j in 0..x.n.len() {
        let before = i64::from(x.n[j]) - i64::from(opp.n[j]);
        let wanted = if sign == 0 {
            before
        } else {
            sign * (i64::from(early.n[j]) - i64::from(alt.n[j]))
        };
        let delta = (wanted - before) / 2;
        max_error = i64::max(max_error, (before + 2 * delta - wanted).abs());
        let w = i32::try_from(i64::from(x.n[j]) + delta)?;
        outside += usize::from(w < min || w > max);
        v.push(w);
    }
    if max_error > 1 || (sign == 0 && v != x.n) {
        return Err("midpoint or no-op invariant".into());
    }
    Ok(Patch {
        v,
        max_error,
        outside,
    })
}
pub(super) fn contrast(
    m: &ButterflyV4Model,
    c: &Case,
    all: &Cases,
    out: &mut impl Write,
) -> Res<()> {
    let (art, rev, swap, side) = c.id();
    let wd = get(all, (art, !rev, !swap, side))?;
    let qd = get(all, (art, rev, swap, 1 - side))?;
    let kv = m.kv.as_ref().ok_or("missing native reader")?;
    let f = c.final_point()?;
    let mem = &f.s.kv_mem;
    let source_patch = |actor: usize, sign: i64| -> Res<Patch> {
        let (e, l) = c.steps(true, actor);
        let (de, dl) = wd.steps(true, 1 - actor);
        substitute(
            c.point(l)?.c()?,
            wd.point(dl)?.c()?,
            c.point(e)?.c()?,
            wd.point(de)?.c()?,
            sign,
        )
    };
    for ws in [0, 1, -1] {
        let wa = source_patch(0, ws)?;
        let wb = source_patch(1, ws)?;
        let ka = kv.wk.forward(&wa.v)?.0;
        let kb = kv.wk.forward(&wb.v)?.0;
        let keys = [range64(&ka)?, range64(&kb)?];
        if ws == 0 && (keys[0] != &mem.keys[c.entries[0]] || keys[1] != &mem.keys[c.entries[1]]) {
            return Err("native writer no-op".into());
        }
        for qs in [0, 1, -1] {
            let qpatch = substitute(
                f.c()?,
                qd.final_point()?.c()?,
                c.point(c.r.query_actor_end_step)?.c()?,
                qd.point(qd.r.query_actor_end_step)?.c()?,
                qs,
            )?;
            let q = kv.wq.forward(&qpatch.v)?.0;
            let q = range64(&q)?;
            if qs == 0 && q != range64(&f.c()?.q_out)? {
                return Err("native query no-op".into());
            }
            let g = grade(mem, c.entries, keys, q)?;
            if ws == 0
                && qs == 0
                && (g.picked != f.c()?.picked
                    || g.z != f.c()?.z
                    || g.mass != f.c()?.p
                    || g.margin(side) != c.r.native_gold_margin)
            {
                return Err("native full interface no-op".into());
            }
            log(
                out,
                json!({"event":"contrast","id":c.id(),"write_sign":ws,"query_sign":qs,"scores":g.scores,"margin":g.margin(side),"rank":g.ranks[side],"mass":g.masses[side],"selected":g.picked,"selected_scores":g.z,"selected_mass":g.mass,"max_integer_residual":[wa.max_error,wb.max_error,qpatch.max_error],"outside_late_global_range":[wa.outside,wb.outside,qpatch.outside]}),
            )?;
        }
    }
    Ok(())
}
