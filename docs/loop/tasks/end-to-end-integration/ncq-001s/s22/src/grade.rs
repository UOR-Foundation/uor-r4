use super::*;
use std::time::Instant;
use uor_r4_native_vector::butterfly_kvread::KV_SCORE_SHIFT;

fn raw_score(q: &[i32; D], k: &[i32; D], native: i32) -> RunResult<i64> {
    let raw: i128 = q
        .iter()
        .zip(k)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum();
    let rounded = (raw + (1_i128 << (KV_SCORE_SHIFT - 1))) >> KV_SCORE_SHIFT;
    if i32::try_from(rounded)? != native {
        return Err("unclipped diagnostic score differs from native score".into());
    }
    Ok(i64::try_from(raw)?)
}

pub(super) fn grade(
    prep: &ButterflyV4Prepared,
    rows: &[Record],
    arm: &str,
    seed: u64,
    stage: &str,
    ph: &str,
    mh: &str,
    evidence: &mut File,
) -> RunResult<usize> {
    if rows.is_empty() || rows.len() % 4 != 0 {
        return Err("incomplete evaluation roster".into());
    }
    let clock = Instant::now();
    let mut reciprocal = 0;
    let mut rank1 = 0;
    let mut top8 = 0;
    let mut full_rank1 = 0;
    for article in rows.chunks_exact(4) {
        if split(article[0].article) != stage {
            return Err("evaluation split mismatch".into());
        }
        let mut strict_article = true;
        for pair in article.chunks_exact(2) {
            if pair[0].side != 0
                || pair[1].side != 1
                || pair[0].article != pair[1].article
                || pair[0].reversed != pair[1].reversed
            {
                return Err("misaligned question pair".into());
            }
            let mut qs = [[0; D]; 2];
            let mut keys = [[0; D]; 2];
            let mut margins = [0i64; 2];
            let mut raw = [0i64; 2];
            for (side, row) in pair.iter().enumerate() {
                let t = replay(prep, row);
                let c = t.history.last().ok_or("empty evaluation history")?;
                let q: &[i32; D] = c.q_out[..D].try_into()?;
                qs[side] = *q;
                if side == 0 {
                    keys = [t.mem.keys[t.gold], t.mem.keys[t.partner]];
                } else if keys[0] != t.mem.keys[t.partner] || keys[1] != t.mem.keys[t.gold] {
                    return Err("source keys changed across counterfactual questions".into());
                }
                let own_score = kv_score(q, &t.mem.keys[t.gold]);
                let partner_score = kv_score(q, &t.mem.keys[t.partner]);
                let precedes = |e: usize| {
                    let score = kv_score(q, &t.mem.keys[e]);
                    score > own_score || (score == own_score && e < t.gold)
                };
                let passage_rank = 1 + t.source_entries.iter().filter(|&&e| precedes(e)).count();
                let full_rank = 1
                    + (t.mem.start..t.mem.keys.len())
                        .filter(|&e| precedes(e))
                        .count();
                let picked = c.picked.iter().position(|&e| e == t.gold);
                let sparse_weight = picked.map_or(0, |i| c.p[i]);
                margins[side] = i64::from(own_score) - i64::from(partner_score);
                raw[side] = raw_score(q, &keys[side], own_score)?
                    - raw_score(q, &keys[1 - side], partner_score)?;
                rank1 += usize::from(passage_rank == 1);
                top8 += usize::from(passage_rank <= 8);
                full_rank1 += usize::from(full_rank == 1);
                emit(
                    evidence,
                    json!({"event":"grade","arm":arm,"seed":seed,"split":stage,
                    "article":row.article,"reversed":row.reversed,"side":row.side,
                    "own_score":own_score,"partner_score":partner_score,"margin":margins[side],
                    "passage_rank":passage_rank,"full_rank":full_rank,"passage_count":t.source_entries.len(),
                    "visible_count":t.mem.keys.len()-t.mem.start,"sparse_weight":sparse_weight,
                    "selected_in_native_top8":picked.is_some(),"query_step":c.step,
                    "own_entry":t.gold,"partner_entry":t.partner,"raw_margin_dot":raw[side],
                    "residual_q18":margins[side]*(1_i64<<KV_SCORE_SHIFT)-raw[side],"parameter_sha":ph}),
                )?;
            }
            let d_twice = margins[0] + margins[1];
            let b_twice = margins[0] - margins[1];
            let strict = margins[0] > 0 && margins[1] > 0;
            let alignment_raw: i128 = (0..D)
                .map(|j| {
                    (i128::from(qs[0][j]) - i128::from(qs[1][j]))
                        * (i128::from(keys[0][j]) - i128::from(keys[1][j]))
                })
                .sum();
            let alignment_raw = i64::try_from(alignment_raw)?;
            if alignment_raw != raw[0] + raw[1] || strict != (d_twice > b_twice.abs()) {
                return Err("pair identity failure".into());
            }
            let mut key_hash = Sha256::new();
            for word in keys.iter().flatten() {
                key_hash.update(word.to_le_bytes());
            }
            emit(
                evidence,
                json!({"event":"pair","arm":arm,"seed":seed,"split":stage,
                "article":pair[0].article,"reversed":pair[0].reversed,"m_a":margins[0],"m_b":margins[1],
                "d_twice":d_twice,"b_twice":b_twice,"alignment_raw":alignment_raw,
                "residual_q18":d_twice*(1_i64<<KV_SCORE_SHIFT)-alignment_raw,"strict":strict,
                "keys_sha":format!("{:x}",key_hash.finalize())}),
            )?;
            strict_article &= strict;
        }
        reciprocal += usize::from(strict_article);
        eprintln!(
            "seed {seed} {arm} {stage} article {}: reciprocal={strict_article}",
            article[0].article
        );
    }
    emit(
        evidence,
        json!({"event":"endpoint","arm":arm,"seed":seed,"split":stage,
        "articles":rows.len()/4,"questions":rows.len(),"reciprocal":reciprocal,"rank1":rank1,
        "top8":top8,"full_rank1":full_rank1,"model_sha":mh,"parameter_sha":ph,
        "eval_us":clock.elapsed().as_micros() as u64}),
    )?;
    Ok(reciprocal)
}
