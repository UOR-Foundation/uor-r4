//! claude-531, main arm: prompt rows.
//!
//! The model's prediction reads four tokens, so at the start of a reply it cannot depend on the
//! prompt. Prompt rows give it that path inside the model: one counted row per (prompt token,
//! reply position bin), holding how often each token followed in replies to prompts with that
//! token. Amendment 1 mixed the rows into the model's distribution linearly (0.09% of the reply
//! bits, bar missed). Amendment 2, here: the rows act as a gate. Each token's mass is multiplied by
//! the weighted mean, over the prompt's distinct tokens, of how much more often that token follows
//! such a prompt than it follows any prompt (its lift), and the masses are divided by their sum.
//! Rows are addressed by token identity; nothing is trained by gradient, there is no exponential,
//! and no stored text is replayed.
use super::recall::{first_turn, last_turn, weights};
use super::*;
use std::sync::atomic::AtomicU32;

const MARK_LEN: usize = 6;
const BINS: usize = 8;

/// Reply position bin: 0, 1, 2-3, 4-7, 8-15, 16-31, 32-63, 64 and later.
pub(crate) fn pbin(p: usize) -> usize {
    if p < 2 {
        p
    } else {
        ((usize::BITS - p.leading_zeros()) as usize).min(BINS - 1)
    }
}

pub(crate) struct Rows {
    c: Vec<AtomicU32>,
    n: Vec<u64>,
    /// Per bin: pairs holding each next token, and all pairs.
    col: Vec<u64>,
    tot: [u64; BINS],
}

/// A lift of one, the cap on a lift, and the count of prior pairs every row is smoothed with.
pub(crate) const ONE: u64 = 1 << 16;
const LIFT_CAP: u64 = 64 * ONE;
const PRIOR_PAIRS: u128 = 16;
/// Gate strengths tried, in 512ths: gate = ((512 - a) + a * lift) / 512.
pub(crate) const STRENGTHS: [u64; 9] = [0, 64, 128, 192, 256, 320, 384, 448, 512];

impl Rows {
    pub(crate) fn new() -> Self {
        Rows { c: (0..BINS * VOCAB * VOCAB).map(|_| AtomicU32::new(0)).collect(), n: vec![0; BINS * VOCAB], col: vec![0; BINS * VOCAB], tot: [0; BINS] }
    }
    pub(crate) fn add(&self, b: usize, u: u16, y: u16) {
        self.c[(b * VOCAB + usize::from(u)) * VOCAB + usize::from(y)].fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn seal(&mut self) {
        for r in 0..BINS * VOCAB {
            let b = r / VOCAB;
            for y in 0..VOCAB {
                let c = u64::from(self.c[r * VOCAB + y].load(Ordering::Relaxed));
                self.n[r] += c;
                self.col[b * VOCAB + y] += c;
                self.tot[b] += c;
            }
        }
    }
    /// Lift of every token in bin `b` for a bag, at scale 2^16: the weighted mean over the bag's
    /// tokens of (count(u,b,y) + k p0(y)) / ((count(u,b) + k) p0(y)), p0 the bin's share of y over
    /// all prompts, k = 16, capped at 64. A token never seen in the bin keeps lift one. None where
    /// no token of the bag has a row.
    pub(crate) fn lift(&self, bag: &[(u16, u64)], b: usize) -> Option<Vec<u64>> {
        let live: Vec<(u16, u64, u128)> = bag.iter().map(|&(u, w)| (u, w, u128::from(self.n[b * VOCAB + usize::from(u)]))).filter(|x| x.2 > 0).collect();
        let wsum: u64 = live.iter().map(|x| x.1).sum();
        if wsum == 0 {
            return None;
        }
        let tot = u128::from(self.tot[b]);
        Some(
            (0..VOCAB)
                .map(|y| {
                    let c0 = u128::from(self.col[b * VOCAB + y]);
                    if c0 == 0 {
                        return ONE;
                    }
                    let mut s = 0u64;
                    for &(u, w, n) in &live {
                        let l = ((u128::from(self.get(b, u, y)) * tot + PRIOR_PAIRS * c0) << 16) / ((n + PRIOR_PAIRS) * c0);
                        s += w * (l as u64).min(LIFT_CAP);
                    }
                    s / wsum
                })
                .collect(),
        )
    }
    fn get(&self, b: usize, u: u16, y: usize) -> u64 {
        u64::from(self.c[(b * VOCAB + usize::from(u)) * VOCAB + y].load(Ordering::Relaxed))
    }
}

/// The bag of a turn: its distinct tokens with a non-zero counted weight.
pub(crate) fn bag(w: &[i64], turn: &[u16]) -> Vec<(u16, u64)> {
    let mut seen = turn.to_vec();
    seen.sort_unstable();
    seen.dedup();
    seen.into_iter().filter(|&t| w[usize::from(t)] > 0).map(|t| (t, w[usize::from(t)] as u64)).collect()
}

/// Gated scores of every token: model mass times ((512 - a) + a * lift) / 512, unnormalised.
pub(crate) fn gated(m: &[u64], lift: &[u64], a: u64) -> Vec<u128> {
    m.iter().zip(lift).map(|(&m, &l)| u128::from(m) * u128::from(((DEN - a) * ONE + a * l) / DEN)).collect()
}

/// Q48 mass of token `y` after dividing the gated scores by their sum; at least 1.
pub(crate) fn share(g: &[u128], y: usize) -> u64 {
    let sum: u128 = g.iter().sum();
    if sum == 0 {
        return 1;
    }
    (((g[y] << 48) / sum) as u64).clamp(1, Q48)
}

fn argmax(v: &[u128]) -> u16 {
    let mut best = 1usize;
    for y in 2..v.len() {
        if v[y] > v[best] {
            best = y;
        }
    }
    best as u16
}

struct Held {
    bin: usize,
    eval: bool,
    mass: [u64; 9],
    right: [bool; 9],
}

pub(crate) fn cmd_prompt_rows(a: &Args) -> R<()> {
    let threads: usize = a.num("threads", 8)?;
    let cap: usize = a.num("cap", 48)?;
    let hold: usize = a.num("holdout-every", 250)?;
    let turn_cap: usize = a.num("turn-tokens", 256)?;
    let reply_cap: usize = a.num("reply-tokens", 256)?;
    let (model, model_sha) = load_model(a.get("model")?)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = Head::new(&model, &prep);
    let (rf, read_sha) = load_read(a.get("read")?)?;
    let ri = ReadI::from_float(&rf);
    let keys = Keys::I(&ri);
    let (tables, weights_sha) = load_tables(a.get("weights")?)?;
    let tok_bytes = read_file(a.get("tokenizer")?)?;
    let tokenizer = uor_r4_tokenizer::ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("not a byte-level BPE tokenizer")?;
    let show = |ids: &[u16]| String::from_utf8_lossy(&tokenizer.decode_bytes(&ids.iter().map(|&t| u32::from(t)).collect::<Vec<_>>())).into_owned();
    let conv = String::from_utf8(read_file(a.get("conversations")?)?).map_err(er)?;
    let want: Vec<&str> = a.get("ids")?.split(',').collect();

    let (stream, _, count) = read_uort_tail(a.get("stream")?, usize::MAX)?;
    let recs = records(&stream);
    let store: Vec<(usize, usize, usize)> = recs.iter().filter_map(|&(s, e)| first_turn(&stream[s..e], turn_cap).map(|t| (s, e, t.len()))).collect();
    let held = |i: usize| i % hold == hold / 2;
    let turn = |i: usize| &stream[store[i].0 + 4..store[i].0 + 4 + store[i].2];
    // The reply of record i: tokens after the first assistant marker, `reply_cap` at most. A turn
    // cut at `turn_cap` has no marker right after it; such records are left out.
    let reply = |i: usize| -> &[u16] {
        let (s, e, tl) = store[i];
        let at = s + 4 + tl + MARK_LEN;
        if tl == turn_cap || at >= e {
            &[]
        } else {
            &stream[at..e.min(at + reply_cap)]
        }
    };
    let mut df = vec![0u32; VOCAB];
    for i in (0..store.len()).filter(|&i| !held(i)) {
        let mut seen = turn(i).to_vec();
        seen.sort_unstable();
        seen.dedup();
        for t in seen {
            df[usize::from(t)] += 1;
        }
    }
    let w = weights(&df, store.len() as u32);
    let started = std::time::Instant::now();
    let mut rows = Rows::new();
    let next = AtomicUsize::new(0);
    let pairs = AtomicUsize::new(0);
    let counted = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let lo = next.fetch_add(1024, Ordering::Relaxed);
                if lo >= store.len() {
                    break;
                }
                let (mut local, mut used) = (0usize, 0usize);
                for i in (lo..store.len().min(lo + 1024)).filter(|&i| !held(i)) {
                    let b = bag(&w, turn(i));
                    let rep = reply(i);
                    used += usize::from(!rep.is_empty());
                    for (p, &y) in rep.iter().enumerate() {
                        for &(u, _) in &b {
                            rows.add(pbin(p), u, y);
                        }
                        local += b.len();
                    }
                }
                pairs.fetch_add(local, Ordering::Relaxed);
                counted.fetch_add(used, Ordering::Relaxed);
            });
        }
    });
    rows.seal();
    let count_ms = started.elapsed().as_millis();

    // Held-out records: the gate strength per bin on one half, the score on the other.
    let held_ids: Vec<usize> = (0..store.len()).filter(|&i| held(i) && !reply(i).is_empty()).collect();
    let per = par_map(held_ids.len(), threads, "held", |n| -> R<Vec<Held>> {
        let i = held_ids[n];
        let (s, _, tl) = store[i];
        let rep = reply(i);
        let rec = &stream[s..s + 4 + tl + MARK_LEN + rep.len()];
        let bg = bag(&w, turn(i));
        let lifts: Vec<Option<Vec<u64>>> = (0..BINS).map(|b| rows.lift(&bg, b)).collect();
        let eval = (i / hold) % 2 == 1;
        let mut sess = h.prep.new_session();
        let mut dist = Dist::new();
        let mut out = Vec::new();
        for j in 0..rec.len() - 1 {
            h.prep.step_greedy(rec[j], &mut sess).map_err(er)?;
            if j + 1 < 4 + tl + MARK_LEN {
                continue;
            }
            let p = j + 1 - (4 + tl + MARK_LEN);
            let y = usize::from(rec[j + 1]);
            dist.fill(&h, &sess)?;
            let m: Vec<u64> = (0..VOCAB).map(|v| dist.mass(h.slot(v as u16))).collect();
            let mut one = Held { bin: pbin(p), eval, mass: [0; 9], right: [false; 9] };
            for (k, &st) in STRENGTHS.iter().enumerate() {
                let g = match (&lifts[pbin(p)], st) {
                    (Some(l), st) if st > 0 => gated(&m, l, st),
                    _ => m.iter().map(|&x| u128::from(x) * u128::from(ONE)).collect(),
                };
                one.mass[k] = share(&g, y);
                one.right[k] = usize::from(argmax(&g)) == y;
            }
            out.push(one);
        }
        Ok(out)
    });
    let mut all = Vec::new();
    for r in per {
        all.extend(r?);
    }
    let bits = |sel: &dyn Fn(&Held) -> bool, k: usize| -> R<u128> {
        let mut s = 0u128;
        for x in all.iter().filter(|x| sel(x)) {
            s += u128::from(bits_q12(x.mass[k]).map_err(er)?);
        }
        Ok(s)
    };
    let mut st = [0usize; BINS];
    for b in 0..BINS {
        let mut best = u128::MAX;
        for k in 0..STRENGTHS.len() {
            let v = bits(&|x: &Held| !x.eval && x.bin == b, k)?;
            if v < best {
                (best, st[b]) = (v, k);
            }
        }
    }
    let mut text = format!(
        "claude-531 prompt rows as a gate. model sha256 {model_sha}; read sha256 {read_sha}; copy-read weights sha256 {weights_sha}; tokenizer sha256 {}.\n\
         Stream tokens {count}; {} records open with a user turn; every {hold}th is held out ({} with a reply); rows counted on {} of the rest in {count_ms} ms, {} (prompt token, reply token) pairs.\n\
         Rows: {BINS} reply position bins x {VOCAB} prompt tokens x {VOCAB} next tokens, counts. Gate: mass x ((512 - a) + a x lift)/512, divided by the sum; a per bin picked on half of the held-out records.\n\
         HELD-OUT SCORING HALF (reply tokens, bits_q12 sums; lower is better):\n",
        sha256_hex(&tok_bytes),
        store.len(),
        held_ids.len(),
        counted.load(Ordering::Relaxed),
        pairs.load(Ordering::Relaxed)
    );
    let names = ["0", "1", "2-3", "4-7", "8-15", "16-31", "32-63", "64+"];
    let (mut tm, mut tg, mut tn, mut rm, mut rg) = (0u128, 0u128, 0usize, 0usize, 0usize);
    for b in 0..BINS {
        let sel = |x: &Held| x.eval && x.bin == b;
        let (m, g) = (bits(&sel, 0)?, bits(&sel, st[b])?);
        let n = all.iter().filter(|x| sel(x)).count();
        let (r0, r1) = (all.iter().filter(|x| sel(x) && x.right[0]).count(), all.iter().filter(|x| sel(x) && x.right[st[b]]).count());
        text += &format!("bin {} a={} targets={n} model={m} gated={g} top_right_model={r0} top_right_gated={r1}\n", names[b], STRENGTHS[st[b]]);
        tm += m;
        tg += g;
        tn += n;
        rm += r0;
        rg += r1;
    }
    text += &format!(
        "all bins: targets={tn} model={tm} gated={tg} top_right_model={rm} top_right_gated={rg}\n\
         Arms: model = stock decoder; G = model with the prompt-row gate; G+D = G with the copy read (claude-530 constants).\n\
         {{..}} marks tokens the gate changed, [..] tokens taken from the copy read.\n"
    );
    let mut trace = Vec::new();
    for id in want {
        let line = conv
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).map_err(er))
            .collect::<R<Vec<_>>>()?
            .into_iter()
            .find(|v| v["id"].as_str() == Some(id))
            .ok_or_else(|| format!("no conversation {id}"))?;
        let prefix: Vec<u16> = line["prefix"]
            .as_array()
            .ok_or("conversation without prefix ids")?
            .iter()
            .map(|x| x.as_u64().and_then(|x| u16::try_from(x).ok()).ok_or("bad prefix id".to_string()))
            .collect::<R<_>>()?;
        let q = last_turn(&prefix).ok_or_else(|| format!("{id}: prefix has no closing user turn"))?;
        let bg = bag(&w, &q[..q.len().min(turn_cap)]);
        let lifts: Vec<Option<Vec<u64>>> = (0..BINS).map(|b| rows.lift(&bg, b)).collect();
        text += &format!("=== {id}\nPROMPT (messages): {}\nBAG: {}\n", line["messages"], bg.iter().map(|&(u, wt)| format!("{}:{wt}", show(&[u]))).collect::<Vec<_>>().join("|"));
        for b in [0usize, 3] {
            if let Some(l) = &lifts[b] {
                let mut idx: Vec<usize> = (2..VOCAB).filter(|&y| rows.col[b * VOCAB + y] >= 200).collect();
                idx.sort_by(|&x, &y| l[y].cmp(&l[x]).then(x.cmp(&y)));
                let tops: Vec<String> = idx.iter().take(10).map(|&y| format!("{:?} {}", show(&[y as u16]), l[y] * 10 / ONE)).collect();
                text += &format!("HIGHEST LIFT, bin {} (tenths; tokens seen 200+ times in the bin): {}\n", names[b], tops.join(", "));
            }
        }
        for (name, use_g, table) in [("model", false, None), ("G", true, None), ("G+D", true, Some(&tables[0]))] {
            let d = keys.d();
            let mut ctx = prefix.clone();
            let mut k8 = all_keys(&keys, &ctx);
            let mut sc = keys.scratch();
            let mut qi = vec![0i8; d];
            let mut best = Best::new();
            let mut dist = Dist::new();
            let mut sess = h.prep.new_session();
            let mut served = BOS;
            for &t in &prefix {
                served = h.prep.step_greedy(t, &mut sess).map_err(er)?;
            }
            let (mut ids, mut source, mut stop) = (Vec::new(), Vec::new(), "cap");
            for p in 0..cap {
                dist.fill(&h, &sess)?;
                let m: Vec<u64> = (0..VOCAB).map(|v| dist.mass(h.slot(v as u16))).collect();
                let b = pbin(p);
                let g: Vec<u128> = match (use_g, &lifts[b]) {
                    (true, Some(l)) if STRENGTHS[st[b]] > 0 => gated(&m, l, STRENGTHS[st[b]]),
                    _ => m.iter().map(|&x| u128::from(x) * u128::from(ONE)).collect(),
                };
                let mut next = if use_g { argmax(&g) } else { served };
                let mut src = u8::from(next != served);
                if let Some(tb) = table {
                    keys.query(&ctx, ctx.len(), &mut sc, &mut qi);
                    let v = vote_at(&ctx, ctx.len(), &k8, d, &qi, &mut best);
                    let (tok, g2) = tb.pick_served(&v);
                    if g2 != 0 && tok != NOVOTE && tok != BOS && usize::from(tok) < VOCAB && tok != next {
                        let mv = mix_mass(share(&g, usize::from(tok)), u64::from(g2), true);
                        let ms = mix_mass(share(&g, usize::from(next)), u64::from(g2), false);
                        if mv > ms {
                            next = tok;
                            src = 2;
                        }
                    }
                }
                if next == EOS {
                    stop = "eos";
                    break;
                }
                ids.push(next);
                source.push(src);
                ctx.push(next);
                k8.resize(ctx.len() * d, 0);
                let j = ctx.len() - 1;
                keys.key(&ctx, j, &mut sc, &mut k8[j * d..(j + 1) * d]);
                served = h.prep.step_greedy(next, &mut sess).map_err(er)?;
            }
            let plain = show(&ids);
            let mut marked = String::new();
            for (i, &t) in ids.iter().enumerate() {
                let piece = show(&[t]);
                marked += &match source[i] {
                    1 => format!("{{{piece}}}"),
                    2 => format!("[{piece}]"),
                    _ => piece,
                };
            }
            text += &format!(
                "ARM {name}: stop={stop} tokens={} changed_by_gate={} taken_from_read={}\nREPLY:\n{plain}\n<<END>>\nMARKED:\n{marked}\n<<END>>\n",
                ids.len(),
                source.iter().filter(|&&s| s == 1).count(),
                source.iter().filter(|&&s| s == 2).count()
            );
            trace.push(serde_json::json!({"id": id, "arm": name, "stop": stop, "ids": ids, "source": source, "reply": plain}));
        }
    }
    std::fs::write(a.get("out")?, &text).map_err(er)?;
    if let Some(p) = a.opt("trace") {
        let lines: Vec<String> = trace.iter().map(|t| t.to_string()).collect();
        std::fs::write(p, lines.join("\n") + "\n").map_err(er)?;
    }
    print!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn position_bins() {
        let b: Vec<usize> = [0, 1, 2, 3, 4, 7, 8, 15, 16, 31, 32, 63, 64, 5000].iter().map(|&p| pbin(p)).collect();
        assert_eq!(b, [0, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]);
    }

    #[test]
    fn the_lift_is_the_counted_ratio_and_the_gate_moves_the_choice() {
        let mut r = Rows::new();
        // Prompt token 10 is followed by 500 three times in four; token 11 by 600 always. Token 12
        // stands for all other prompts: 600 and 700, 480 times each.
        for _ in 0..30 {
            r.add(0, 10, 500);
        }
        for _ in 0..10 {
            r.add(0, 10, 600);
        }
        for _ in 0..40 {
            r.add(0, 11, 600);
        }
        for _ in 0..480 {
            r.add(0, 12, 600);
            r.add(0, 12, 700);
        }
        r.seal();
        assert_eq!(r.tot[0], 1040);
        let l = r.lift(&[(10, 1)], 0).unwrap();
        // (30 * 1040 + 16 * 30) * 2^16 / ((40 + 16) * 30), floored.
        assert_eq!(l[500], ((30u128 * 1040 + 16 * 30) << 16) as u64 / (56 * 30));
        assert!(l[500] > 18 * ONE && l[600] < ONE && l[700] < ONE / 2);
        assert_eq!(l[900], ONE);
        assert!(r.lift(&[(13, 5)], 0).is_none() && r.lift(&[(10, 1)], 1).is_none());
        // The model prefers 700; the gate at full strength moves the choice to 500.
        let mut m = vec![0u64; VOCAB];
        (m[500], m[600], m[700]) = (Q48 / 10, Q48 / 10, Q48 * 8 / 10);
        let plain = gated(&m, &l, 0);
        assert_eq!(argmax(&plain), 700);
        assert!(share(&plain, 700).abs_diff(Q48 * 8 / 10) <= 2);
        let g = gated(&m, &l, 512);
        assert_eq!(argmax(&g), 500);
        let total: u64 = (0..VOCAB).map(|y| share(&g, y)).sum();
        assert!(total <= Q48 + 4096 && Q48 - total.min(Q48) <= 4096, "{total}");
        // Half strength is the mean of one and the lift.
        assert_eq!(gated(&m, &l, 256)[500], u128::from(m[500]) * u128::from((256 * ONE + 256 * l[500]) / 512));
    }
}
