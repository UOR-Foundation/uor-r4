use super::*;
use std::collections::BTreeSet;
fn l1(a: &[i32], b: &[i32]) -> i64 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| (i64::from(x) - i64::from(y)).abs())
        .sum()
}
fn measure(c: &Case, write: bool, actor: usize) -> &[i32] {
    if write {
        &c.s.x[c.row.value[actor] - 1]
    } else {
        &c.s.x[c.s.x.len() - 1]
    }
}
fn h(a: u64, b: u64) -> i32 {
    (a ^ b).count_ones() as i32
}
pub fn run(
    p: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    dev: &[Case],
    enc: &[(&str, Encoder, Encoder)],
    vocab: &[(u16, u64)],
    out: &mut impl Write,
) -> Res<()> {
    let names: Vec<_> = dev
        .iter()
        .flat_map(|c| c.row.names.clone())
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let pairs = names
        .into_iter()
        .map(|s| [s, "Morgan".to_string()])
        .collect();
    let gallery = data::gallery(tok, pairs)?
        .iter()
        .map(|r| data::observe(p, r, None))
        .collect::<Res<Vec<_>>>()?;
    let pieces = |s: &str| tok.encode(&format!(" {s}")).len();
    for c in dev {
        let side = c.row.side;
        let pos = side ^ c.row.rev;
        // All gallery names have the same foil and values. Restrict the gallery to the
        // recipient name's token length and equalize the ordinal of every candidate.
        let group: Vec<_> = gallery
            .iter()
            .filter(|g| {
                g.row.form != c.row.form && pieces(&g.row.names[0]) == pieces(&c.row.names[side])
            })
            .collect();
        for gallery_pos in 0..2 {
            let at: Vec<_> = group
                .iter()
                .copied()
                .filter(|g| g.row.rev == gallery_pos)
                .collect();
            let true_g = *at
                .iter()
                .find(|g| g.row.names[0] == c.row.names[side])
                .ok_or("true gallery name missing")?;
            for write in [true, false] {
                let vector = measure(c, write, side);
                let direct = l1(vector, measure(true_g, write, 0));
                let nearest_other = at
                    .iter()
                    .filter(|g| g.row.names[0] != c.row.names[side])
                    .map(|g| l1(vector, measure(g, write, 0)))
                    .min()
                    .ok_or("gallery lacks contrast")?;
                log(
                    out,
                    json!({"event":"gallery","id":rowid(&c.row),"write":write,"ordinal":gallery_pos,"candidates":at.len(),"distance":direct,"rival":nearest_other,"strict":direct<nearest_other}),
                )?;
            }
        }
        for write in [true, false] {
            let at = if write { c.row.actor[side] } else { c.row.cue };
            let self_state = &c.snapshots[if write { side } else { 2 }];
            let self_patch = data::observe(p, &c.row, Some((at, self_state)))?;
            if c.s.x != self_patch.s.x
                || c.s.ids != self_patch.s.ids
                || c.s.writes != self_patch.s.writes
                || c.s.next != self_patch.s.next
            {
                return Err("self-transplant mismatch".into());
            }
            for (kind, name, ordinal) in [
                ("same_actor_same_position", &c.row.names[side], pos),
                (
                    "other_actor_other_position",
                    &c.row.names[1 - side],
                    1 - pos,
                ),
                ("same_actor_other_position", &c.row.names[side], 1 - pos),
                ("other_actor_same_position", &c.row.names[1 - side], pos),
            ] {
                let donor = group
                    .iter()
                    .find(|g| &g.row.names[0] == name && g.row.rev == ordinal)
                    .ok_or("missing causal donor")?;
                let patch = data::observe(
                    p,
                    &c.row,
                    Some((at, &donor.snapshots[if write { 0 } else { 2 }])),
                )?;
                for (label, e, _) in enc
                    .iter()
                    .filter(|(n, _, _)| *n == "direct" || *n == "tapped")
                {
                    let query = e.key(&c.s, c.s.x.len() - 1, true);
                    let target = e.key(&c.s, c.row.value[side] - 1, false);
                    let rival = e.key(&c.s, c.row.value[1 - side] - 1, false);
                    // Localize the effect: hold recipient question & other entries fixed during
                    // a write intervention, or all recipient keys fixed during a query intervention.
                    let new_q = if write {
                        query
                    } else {
                        e.key(&patch.s, patch.s.x.len() - 1, true)
                    };
                    let new_target = if write {
                        e.key(&patch.s, c.row.value[side] - 1, false)
                    } else {
                        target
                    };
                    let normal = h(query, rival) - h(query, target);
                    let changed = h(new_q, rival) - h(new_q, new_target);
                    let base = encoder::read(e, &patch.s, vocab)?;
                    log(
                        out,
                        json!({"event":"transplant","id":rowid(&c.row),"boundary":if write{"write"}else{"question"},"encoder":label,"donor":kind,"donor_name":name,"donor_value_id":donor.s.ids[donor.row.value[0]],"recipient_value_id":c.s.ids[c.row.value[side]],"donor_position":ordinal,"recipient_position":pos,"isolated_before":normal,"isolated_after":changed,"changed_key_bits":if write{h(target,new_target)}else{h(query,new_q)},"raw_l1":l1(measure(c,write,side),measure(&patch,write,side)),"whole_replay":score(&base,&patch)?}),
                    )?;
                }
            }
        }
    }
    Ok(())
}
