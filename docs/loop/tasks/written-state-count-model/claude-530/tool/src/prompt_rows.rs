//! claude-531, main arm: prompt rows.
//!
//! The model's prediction reads four tokens, so at the start of a reply it cannot depend on the
//! prompt. Prompt rows give it that path inside the model: one counted row per (prompt token,
//! reply position bin), holding how often each token followed in replies to prompts with that
//! token. At every reply step the rows of the prompt's distinct tokens are added with counted
//! integer weights and mixed into the model's distribution at the mass level, exactly as the copy
//! read is. Rows are addressed by token identity; nothing is trained by gradient, and no stored
//! text is replayed.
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
}

impl Rows {
    pub(crate) fn new() -> Self {
        Rows { c: (0..BINS * VOCAB * VOCAB).map(|_| AtomicU32::new(0)).collect(), n: vec![0; BINS * VOCAB] }
    }
    pub(crate) fn add(&self, b: usize, u: u16, y: u16) {
        self.c[(b * VOCAB + usize::from(u)) * VOCAB + usize::from(y)].fetch_add(1, Ordering::Relaxed);
    }
    pub(crate) fn seal(&mut self) {
        for r in 0..BINS * VOCAB {
            self.n[r] = self.c[r * VOCAB..(r + 1) * VOCAB].iter().map(|x| u64::from(x.load(Ordering::Relaxed))).sum();
        }
    }
    fn get(&self, b: usize, u: u16, y: usize) -> u64 {
        u64::from(self.c[(b * VOCAB + usize::from(u)) * VOCAB + y].load(Ordering::Relaxed))
    }
    /// Q48 mass the prompt rows give token `y` in bin `b`: the weighted mean over the bag's tokens
    /// of count(u, b, y) / count(u, b). None where no token of the bag has a row.
    pub(crate) fn mass(&self, bag: &[(u16, u64)], b: usize, y: usize) -> Option<u64> {
        let (mut s, mut wsum) = (0u64, 0u64);
        for &(u, w) in bag {
            let n = self.n[b * VOCAB + usize::from(u)];
            if n > 0 {
                s += w * ((self.get(b, u, y) << 30) / n);
                wsum += w;
            }
        }
        (wsum > 0).then(|| (s / wsum) << 18)
    }
    fn all(&self, bag: &[(u16, u64)], b: usize) -> Option<Vec<u64>> {
        self.mass(bag, b, 0)?;
        Some((0..VOCAB).map(|y| self.mass(bag, b, y).unwrap_or(0)).collect())
    }
}

/// The bag of a turn: its distinct tokens with a non-zero counted weight.
pub(crate) fn bag(w: &[i64], turn: &[u16]) -> Vec<(u16, u64)> {
    let mut seen = turn.to_vec();
    seen.sort_unstable();
    seen.dedup();
    seen.into_iter().filter(|&t| w[usize::from(t)] > 0).map(|t| (t, w[usize::from(t)] as u64)).collect()
}

pub(crate) fn mix(m: u64, t: u64, g: u64) -> u64 {
    (((DEN - g) as u128 * u128::from(m) + g as u128 * u128::from(t)) / DEN as u128) as u64
}

fn argmax(v: &[u64]) -> u16 {
    let mut best = 2usize;
    for y in 1..v.len() {
        if v[y] > v[best] || (y == 1 && v[1] >= v[best]) {
            best = y;
        }
    }
    best as u16
}

pub(crate) fn cmd_prompt_rows(a: &Args) -> R<()> {
    let threads: usize = a.num("threads", 8)?;
    let cap: usize = a.num("cap", 48)?;
    let hold: usize = a.num("holdout-every", 250)?;
    let turn_cap: usize = a.num("turn-tokens", 64)?;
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
    std::thread::scope(|s| {
        for _ in 0..threads.max(1) {
            s.spawn(|| loop {
                let lo = next.fetch_add(1024, Ordering::Relaxed);
                if lo >= store.len() {
                    break;
                }
                let mut local = 0usize;
                for i in (lo..store.len().min(lo + 1024)).filter(|&i| !held(i)) {
                    let b = bag(&w, turn(i));
                    for (p, &y) in reply(i).iter().enumerate() {
                        for &(u, _) in &b {
                            rows.add(pbin(p), u, y);
                        }
                        local += b.len();
                    }
                }
                pairs.fetch_add(local, Ordering::Relaxed);
            });
        }
    });
    rows.seal();
    let count_secs = started.elapsed().as_secs();

    // Held-out records: weights on one half, the score on the other.
    let held_ids: Vec<usize> = (0..store.len()).filter(|&i| held(i) && !reply(i).is_empty()).collect();
    let per = par_map(held_ids.len(), threads, "held", |n| -> R<Vec<(usize, u64, Option<u64>, bool, Option<Vec<u64>>)>> {
        let i = held_ids[n];
        let (s, _, tl) = store[i];
        let rep = reply(i);
        let rec = &stream[s..s + 4 + tl + MARK_LEN + rep.len()];
        let b = bag(&w, turn(i));
        let eval = (i / hold) % 2 == 1;
        let mut sess = h.prep.new_session();
        let mut dist = Dist::new();
        let mut out = Vec::new();
        for j in 0..rec.len() - 1 {
            let served = h.prep.step_greedy(rec[j], &mut sess).map_err(er)?;
            if j + 1 < 4 + tl + MARK_LEN {
                continue;
            }
            let p = j + 1 - (4 + tl + MARK_LEN);
            let y = rec[j + 1];
            dist.fill(&h, &sess)?;
            let m = dist.mass(h.slot(y)).max(1);
            let t = rows.mass(&b, pbin(p), usize::from(y));
            // On the scoring half keep the whole model distribution of every 32nd target, to
            // count how often the mixed top choice is right.
            let full = (eval && p % 32 == 0).then(|| (0..VOCAB).map(|v| dist.mass(h.slot(v as u16))).collect());
            out.push((p, m, t, served == y, full));
        }
        Ok(out)
    });
    let mut fit: Vec<Vec<(u64, u64)>> = vec![Vec::new(); BINS];
    let mut evals = Vec::new();
    for (n, r) in per.into_iter().enumerate() {
        let i = held_ids[n];
        let eval = (i / hold) % 2 == 1;
        for (p, m, t, right, full) in r? {
            if eval {
                evals.push((i, p, m, t, right, full));
            } else if let Some(t) = t {
                fit[pbin(p)].push((m, t));
            }
        }
    }
    let mut g = [0u64; BINS];
    for b in 0..BINS {
        let mut best = u128::MAX;
        for cand in grid() {
            let masses: Vec<u64> = fit[b].iter().map(|&(m, t)| mix(m, t, cand).max(1)).collect();
            let bits = bits_sum(&masses)?;
            if bits < best {
                (best, g[b]) = (bits, cand);
            }
        }
    }
    let (mut bm, mut bx) = (vec![0u128; BINS], vec![0u128; BINS]);
    let (mut nb, mut top_m, mut top_x, mut top_n) = (vec![0u64; BINS], 0u64, 0u64, 0u64);
    for (i, p, m, t, right, full) in &evals {
        let b = pbin(*p);
        let x = t.map_or(*m, |t| mix(*m, t, g[b]).max(1));
        bm[b] += u128::from(bits_q12(*m).map_err(er)?);
        bx[b] += u128::from(bits_q12(x).map_err(er)?);
        nb[b] += 1;
        if let Some(full) = full {
            let bg = bag(&w, turn(*i));
            let y = stream[store[*i].0 + 4 + store[*i].2 + MARK_LEN + p];
            let mixed: Vec<u64> = match rows.all(&bg, b) {
                Some(t) => (0..VOCAB).map(|v| mix(full[v], t[v], g[b])).collect(),
                None => full.clone(),
            };
            top_n += 1;
            top_m += u64::from(*right);
            top_x += u64::from(argmax(&mixed) == y);
        }
    }
    let mut text = format!(
        "claude-531 prompt rows. model sha256 {model_sha}; read sha256 {read_sha}; copy-read weights sha256 {weights_sha}; tokenizer sha256 {}.\n\
         Stream tokens {count}; {} records open with a user turn; every {hold}th is held out ({} with a reply); rows counted on the rest in {count_secs} s, {} (prompt token, reply token) pairs.\n\
         Rows: {BINS} reply position bins x {VOCAB} prompt tokens x {VOCAB} next tokens, counts. Mixed at the mass level, weight g/512 per bin counted on half of the held-out records.\n\
         HELD-OUT SCORING HALF (reply tokens, bits_q12 sums; lower is better):\n",
        sha256_hex(&tok_bytes),
        store.len(),
        held_ids.len(),
        pairs.load(Ordering::Relaxed)
    );
    let names = ["0", "1", "2-3", "4-7", "8-15", "16-31", "32-63", "64+"];
    for b in 0..BINS {
        text += &format!("bin {} g={} targets={} model={} with_prompt_rows={}\n", names[b], g[b], nb[b], bm[b], bx[b]);
    }
    text += &format!(
        "all bins: targets={} model={} with_prompt_rows={}\ntop choice right on {top_n} sampled targets: model {top_m}, with prompt rows {top_x}\n\
         Arms: model = stock decoder; P = model with prompt rows; P+D = P with the copy read (claude-530 constants).\n\
         {{..}} marks tokens the prompt rows changed, [..] tokens taken from the copy read.\n",
        nb.iter().sum::<u64>(),
        bm.iter().sum::<u128>(),
        bx.iter().sum::<u128>()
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
        let trig: Vec<Option<Vec<u64>>> = (0..BINS).map(|b| rows.all(&bg, b)).collect();
        text += &format!("=== {id}\nPROMPT (messages): {}\nBAG: {}\n", line["messages"], bg.iter().map(|&(u, wt)| format!("{}:{wt}", show(&[u]))).collect::<Vec<_>>().join("|"));
        if let Some(t0) = &trig[0] {
            let mut idx: Vec<usize> = (0..VOCAB).collect();
            idx.sort_by(|&x, &y| t0[y].cmp(&t0[x]).then(x.cmp(&y)));
            let tops: Vec<String> = idx[..8].iter().map(|&y| format!("{:?} {}", show(&[y as u16]), t0[y] * 1000 >> 48)).collect();
            text += &format!("FIRST REPLY TOKEN BY PROMPT ROWS (per mille): {}\n", tops.join(", "));
        }
        for (name, use_p, table) in [("model", false, None), ("P", true, None), ("P+D", true, Some(&tables[0]))] {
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
                let mut mixed: Vec<u64> = (0..VOCAB).map(|v| dist.mass(h.slot(v as u16))).collect();
                let mut next = served;
                let mut src = 0u8;
                if let (true, Some(t)) = (use_p, &trig[pbin(p)]) {
                    for v in 0..VOCAB {
                        mixed[v] = mix(mixed[v], t[v], g[pbin(p)]);
                    }
                    next = argmax(&mixed);
                    src = u8::from(next != served);
                }
                if let Some(tb) = table {
                    keys.query(&ctx, ctx.len(), &mut sc, &mut qi);
                    let v = vote_at(&ctx, ctx.len(), &k8, d, &qi, &mut best);
                    let (tok, g2) = tb.pick_served(&v);
                    if g2 != 0 && tok != NOVOTE && tok != BOS && usize::from(tok) < VOCAB && tok != next {
                        let mv = mix_mass(mixed[usize::from(tok)], u64::from(g2), true);
                        let ms = mix_mass(mixed[usize::from(next)], u64::from(g2), false);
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
                if next == BOS {
                    stop = "invalid_bos";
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
                "ARM {name}: stop={stop} tokens={} changed_by_prompt_rows={} taken_from_read={}\nREPLY:\n{plain}\n<<END>>\nMARKED:\n{marked}\n<<END>>\n",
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
    fn rows_give_the_counted_share_and_the_mix_is_the_formula() {
        let mut r = Rows::new();
        for _ in 0..3 {
            r.add(0, 10, 500);
        }
        r.add(0, 10, 600);
        r.add(0, 11, 600);
        r.seal();
        let half = 1u64 << 47;
        // Token 10 alone: 3 of 4 on 500.
        assert_eq!(r.mass(&[(10, 1)], 0, 500), Some(3 * (1 << 46)));
        // Tokens 10 and 11 with equal weight: (1/4 + 1) / 2 on 600.
        assert_eq!(r.mass(&[(10, 2), (11, 2)], 0, 600), Some(half + (1 << 45)));
        // A token with no row in the bin is left out; a bag with none gives nothing.
        assert_eq!(r.mass(&[(10, 1), (12, 5)], 0, 500), Some(3 * (1 << 46)));
        assert_eq!(r.mass(&[(12, 5)], 0, 500), None);
        assert_eq!(r.mass(&[(10, 1)], 1, 500), None);
        let total: u64 = (0..VOCAB).map(|y| r.mass(&[(10, 2), (11, 3)], 0, y).unwrap()).sum();
        // Each share is floored at 2^-30, so the sum can fall short by up to 4096 * 2^18.
        assert!(Q48 - total <= 4096 << 18, "{total}");
        assert_eq!(mix(100, 612, 0), 100);
        assert_eq!(mix(100, 612, 256), 356);
        assert_eq!(argmax(&[9, 1, 5, 7, 7]), 3);
        assert_eq!(argmax(&[9, 7, 5, 7, 6]), 1);
    }
}
