//! Word vectors trained by a cosine margin on pointer pairs of the word stream.
//!
//! A pointer pair is a position `t` whose word `x` is a content word that last occurred at `j`,
//! `min_gap <= t - j <= max_gap`. The query is the content-bearing words in the `window` words
//! before `t`; the positive key is the words within `window` on both sides of `j` (never `x`);
//! negative keys are the same windows around random stream positions. One vector per word, a
//! window is the sum of its word vectors, the score is the cosine. Loss (default):
//! `max(0, margin - cos(q, k+) + max_i cos(q, k-_i))`, the triplet hinge of Wieting et al. 2016.
//! The only loss is the hinge (CHARTER 3.2: a normalised-exponential reference loss that an
//! earlier commit carried was removed before it was ever run on the stream).
//! The M2 wording tables are never read by the trainer.

use super::*;

pub struct Params {
    pub dim: usize,
    pub epochs: usize,
    pub seed: u64,
    pub threads: usize,
    pub min_count: u32,
    /// Words of frequency rank below `top` are left out of every window.
    pub top: u32,
    /// A pointer target is a word of frequency rank at least `content`.
    pub content: u32,
    pub window: usize,
    pub min_gap: usize,
    pub max_gap: usize,
    pub negs: usize,
    pub margin: f32,
    pub lr: f32,
}

impl Params {
    pub fn defaults() -> Self {
        Self { dim: 256, epochs: 1, seed: 528, threads: 8, min_count: 16, top: 256, content: 2048, window: 8, min_gap: 16, max_gap: 512, negs: 8, margin: 0.4, lr: 0.05 }
    }
}

const OOV: u32 = u32::MAX;

pub struct Vocab {
    /// The stream as frequency ranks (`OOV` for a word seen fewer than `min_count` times).
    pub ids: Vec<u32>,
    pub hash_of: Vec<u64>,
    pub id_of: HashMap<u64, u32>,
}

pub fn build_vocab(stream: &[u64], min_count: u32) -> Vocab {
    let mut count: HashMap<u64, u32> = HashMap::new();
    for &h in stream {
        *count.entry(h).or_default() += 1;
    }
    let mut kept: Vec<(u64, u32)> = count.into_iter().filter(|&(_, c)| c >= min_count).collect();
    kept.sort_unstable_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let hash_of: Vec<u64> = kept.iter().map(|&(h, _)| h).collect();
    let id_of: HashMap<u64, u32> = hash_of.iter().enumerate().map(|(i, &h)| (h, i as u32)).collect();
    let ids = stream.iter().map(|h| id_of.get(h).copied().unwrap_or(OOV)).collect();
    Vocab { ids, hash_of, id_of }
}

/// (t, j) for every pointer pair, in stream order.
pub fn pointer_pairs(ids: &[u32], vocab: usize, p: &Params) -> Vec<(u32, u32)> {
    let mut last = vec![u32::MAX; vocab];
    let mut out = Vec::new();
    for (t, &x) in ids.iter().enumerate() {
        if x == OOV || x < p.content {
            continue;
        }
        let j = last[x as usize];
        last[x as usize] = t as u32;
        // The query (before t) and the key (around j) never share a position.
        let min_gap = p.min_gap.max(2 * p.window + 1);
        if j != u32::MAX && t - j as usize >= min_gap && t - j as usize <= p.max_gap {
            out.push((t as u32, j));
        }
    }
    out
}

fn gather(ids: &[u32], lo: usize, hi: usize, not: u32, top: u32, buf: &mut Vec<u32>) {
    buf.clear();
    buf.extend(ids[lo..hi.min(ids.len())].iter().copied().filter(|&w| w != OOV && w >= top && w != not));
}

fn query(ids: &[u32], t: usize, p: &Params, buf: &mut Vec<u32>) {
    gather(ids, t.saturating_sub(p.window), t, OOV, p.top, buf);
}

fn key(ids: &[u32], j: usize, not: u32, p: &Params, buf: &mut Vec<u32>) {
    gather(ids, j.saturating_sub(p.window), j + p.window + 1, not, p.top, buf);
}

struct Table {
    ptr: *mut f32,
    dim: usize,
}
// Hogwild: threads update rows without a lock (Recht et al. 2011). A lost update is noise.
unsafe impl Sync for Table {}
impl Table {
    #[allow(clippy::mut_from_ref)]
    fn row(&self, w: u32) -> &mut [f32] {
        // SAFETY: `w` is below the vocabulary size by construction of `ids`; rows do not overlap.
        unsafe { std::slice::from_raw_parts_mut(self.ptr.add(w as usize * self.dim), self.dim) }
    }
    /// Unit sum of the rows of `words` into `out`; returns the norm of the sum.
    fn sum(&self, words: &[u32], out: &mut [f32]) -> f32 {
        out.fill(0.0);
        for &w in words {
            for (o, x) in out.iter_mut().zip(self.row(w).iter()) {
                *o += *x;
            }
        }
        let n = out.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        for o in out.iter_mut() {
            *o /= n;
        }
        n
    }
}

fn dot(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

struct Scratch {
    q: Vec<u32>,
    keys: Vec<Vec<u32>>,
    qv: Vec<f32>,
    kv: Vec<Vec<f32>>,
    gq: Vec<f32>,
    cos: Vec<f32>,
    g: Vec<f32>,
    kn: Vec<f32>,
}

impl Scratch {
    fn new(p: &Params) -> Self {
        let c = p.negs + 1;
        Self { q: Vec::new(), keys: vec![Vec::new(); c], qv: vec![0.0; p.dim], kv: vec![vec![0.0; p.dim]; c], gq: vec![0.0; p.dim], cos: vec![0.0; c], g: vec![0.0; c], kn: vec![0.0; c] }
    }
}

/// Scores one pair against fresh negatives; with `lr > 0` also applies the update.
/// Returns (loss, positive ranked first), or None when the query or the positive key is empty.
fn step(table: &Table, ids: &[u32], pair: (u32, u32), p: &Params, rng: &mut Rng, s: &mut Scratch, lr: f32) -> Option<(f32, bool)> {
    let (t, j) = (pair.0 as usize, pair.1 as usize);
    query(ids, t, p, &mut s.q);
    key(ids, j, ids[t], p, &mut s.keys[0]);
    if s.q.is_empty() || s.keys[0].is_empty() {
        return None;
    }
    for i in 1..=p.negs {
        loop {
            let r = rng.below(ids.len());
            key(ids, r, OOV, p, &mut s.keys[i]);
            if !s.keys[i].is_empty() {
                break;
            }
        }
    }
    let qn = table.sum(&s.q, &mut s.qv);
    for i in 0..=p.negs {
        s.kn[i] = table.sum(&s.keys[i], &mut s.kv[i]);
        s.cos[i] = dot(&s.qv, &s.kv[i]);
    }
    let hard = (1..=p.negs).max_by(|&a, &b| s.cos[a].total_cmp(&s.cos[b])).unwrap_or(1);
    let first = s.cos[0] > s.cos[hard];
    s.g.fill(0.0);
    let loss = {
        let l = p.margin - s.cos[0] + s.cos[hard];
        if l > 0.0 {
            s.g[0] = -1.0;
            s.g[hard] = 1.0;
        }
        l.max(0.0)
    };
    if lr > 0.0 {
        s.gq.fill(0.0);
        for i in 0..=p.negs {
            let g = s.g[i];
            if g == 0.0 {
                continue;
            }
            // d cos / d (query sum) and d cos / d (key sum), both from the unit vectors.
            for d in 0..p.dim {
                s.gq[d] += g * (s.kv[i][d] - s.cos[i] * s.qv[d]) / qn;
            }
            let scale = lr * g / s.kn[i];
            for &w in &s.keys[i] {
                let row = table.row(w);
                for d in 0..p.dim {
                    row[d] -= scale * (s.qv[d] - s.cos[i] * s.kv[i][d]);
                }
            }
        }
        for &w in &s.q {
            let row = table.row(w);
            for d in 0..p.dim {
                row[d] -= lr * s.gq[d];
            }
        }
    }
    Some((loss, first))
}

pub struct Trained {
    pub table: Vec<f32>,
    pub vocab: Vocab,
    pub pairs: usize,
    pub held: usize,
    /// Held-out pairs (the last 1% of the stream): positive ranked first among `negs` negatives.
    pub held_before: f64,
    pub held_after: f64,
    /// Mean training loss per epoch.
    pub loss: Vec<f64>,
}

fn held_rate(table: &Table, ids: &[u32], held: &[(u32, u32)], p: &Params) -> f64 {
    let mut rng = Rng(p.seed ^ 0x4E1D);
    let mut s = Scratch::new(p);
    let (mut c, mut n) = (0usize, 0usize);
    for &pair in held {
        if let Some((_, first)) = step(table, ids, pair, p, &mut rng, &mut s, 0.0) {
            c += first as usize;
            n += 1;
        }
    }
    c as f64 / n.max(1) as f64
}

pub fn train(stream: &[u64], p: &Params) -> Trained {
    let vocab = build_vocab(stream, p.min_count);
    let v = vocab.hash_of.len();
    let mut pairs = pointer_pairs(&vocab.ids, v, p);
    let cut = (vocab.ids.len() as f64 * 0.99) as u32;
    let split = pairs.partition_point(|&(t, _)| t < cut);
    let held: Vec<(u32, u32)> = pairs.split_off(split).into_iter().take(200_000).collect();
    let mut rng = Rng(p.seed);
    let mut table: Vec<f32> = (0..v * p.dim).map(|_| ((rng.next() >> 40) as f32 / (1u64 << 24) as f32 - 0.5) * (12.0 / p.dim as f32).sqrt()).collect();
    let shared = Table { ptr: table.as_mut_ptr(), dim: p.dim };
    let ids = &vocab.ids;
    let held_before = held_rate(&shared, ids, &held, p);
    eprintln!("train: vocab {v} pairs {} held {} held-out first before {:.3}", pairs.len(), held.len(), held_before);
    let mut loss = Vec::new();
    let total = (pairs.len() * p.epochs).max(1);
    for epoch in 0..p.epochs {
        for i in (1..pairs.len()).rev() {
            pairs.swap(i, rng.below(i + 1));
        }
        let threads = p.threads.max(1);
        let chunk = pairs.len().div_ceil(threads).max(1);
        let sums: Vec<(f64, usize)> = std::thread::scope(|sc| {
            let handles: Vec<_> = pairs
                .chunks(chunk)
                .enumerate()
                .map(|(th, part)| {
                    let shared = &shared;
                    let done0 = epoch * pairs.len();
                    sc.spawn(move || {
                        let mut rng = Rng(mix(p.seed, (epoch * 1000 + th) as u64 + 1));
                        let mut s = Scratch::new(p);
                        let (mut sum, mut n) = (0.0f64, 0usize);
                        for (i, &pair) in part.iter().enumerate() {
                            let progress = (done0 + i * threads) as f32 / total as f32;
                            let lr = p.lr * (1.0 - 0.9 * progress.min(1.0));
                            if let Some((l, _)) = step(shared, ids, pair, p, &mut rng, &mut s, lr) {
                                sum += l as f64;
                                n += 1;
                            }
                        }
                        (sum, n)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().expect("training thread")).collect()
        });
        let (sum, n) = sums.iter().fold((0.0, 0usize), |a, b| (a.0 + b.0, a.1 + b.1));
        loss.push(sum / n.max(1) as f64);
        eprintln!("train: epoch {epoch} mean loss {:.4} over {n} pairs", sum / n.max(1) as f64);
    }
    let held_after = held_rate(&shared, ids, &held, p);
    eprintln!("train: held-out first after {held_after:.3}");
    Trained { table, pairs: pairs.len(), held: held.len(), held_before, held_after, loss, vocab }
}

impl Trained {
    fn row(&self, id: u32, dim: usize) -> &[f32] {
        &self.table[id as usize * dim..(id as usize + 1) * dim]
    }
    /// The vectors of the given words that were trained: in the vocabulary and not among the
    /// `top` most frequent, which never enter a window and so keep their random start.
    pub fn vectors(&self, words: &[String], dim: usize, top: u32) -> HashMap<String, Vec<f32>> {
        words.iter().filter_map(|w| self.vocab.id_of.get(&word_hash(w.as_bytes())).filter(|&&id| id >= top).map(|&id| (w.clone(), self.row(id, dim).to_vec()))).collect()
    }
}

fn params(args: &Args) -> Res<Params> {
    let d = Params::defaults();
    let f = |k: &str, dflt: f32| -> Res<f32> { args.get(k).map_or(Ok(dflt), |v| v.parse().map_err(|_| format!("--{k}: not a number"))) };
    Ok(Params {
        dim: args.num("dim", d.dim)?,
        epochs: args.num("epochs", d.epochs)?,
        seed: args.num("seed", d.seed as usize)? as u64,
        threads: args.num("threads", d.threads)?,
        min_count: args.num("min-count", d.min_count as usize)? as u32,
        top: args.num("top", d.top as usize)? as u32,
        content: args.num("content", d.content as usize)? as u32,
        window: args.num("window", d.window)?,
        min_gap: args.num("min-gap", d.min_gap)?,
        max_gap: args.num("max-gap", d.max_gap)?,
        negs: args.num("negs", d.negs)?,
        margin: f("margin", d.margin)?,
        lr: f("lr", d.lr)?,
    })
}

pub fn cmd_train(args: &Args) -> Res<()> {
    let p = params(args)?;
    if args.get("loss").is_some_and(|l| l != "hinge") {
        return Err("--loss: only hinge exists".into());
    }
    if p.negs == 0 || p.dim == 0 || p.window == 0 {
        return Err("--negs, --dim and --window must be positive".into());
    }
    let mut dict: HashMap<u64, String> = HashMap::new();
    let (mut stream, head) = load_stream(args, Some(&mut dict))?;
    let shuffled = args.get("shuffle-stream").map(|s| s.parse::<u64>().map_err(|_| "--shuffle-stream")).transpose()?;
    if let Some(seed) = shuffled {
        shuffle(&mut stream, seed);
    }
    let out_path = args.need("out-vectors")?;
    let mut file = std::fs::OpenOptions::new().write(true).create_new(true).open(out_path).map_err(|e| format!("{out_path}: {e}"))?;
    let started = std::time::Instant::now();
    let tr = train(&stream, &p);
    let setup = build_setup();
    let vectors = tr.vectors(&setup.words, p.dim, p.top);
    let frequent = setup.words.iter().filter(|w| tr.vocab.id_of.get(&word_hash(w.as_bytes())).is_some_and(|&id| id < p.top)).count();
    let mut text = String::new();
    for w in &setup.words {
        if let Some(v) = vectors.get(w) {
            text.push_str(w);
            for x in v {
                let _ = write!(text, " {x:.6}");
            }
            text.push('\n');
        }
    }
    file.write_all(text.as_bytes()).and_then(|()| file.flush()).map_err(|e| e.to_string())?;
    // Nearest words of a few probes, for a reader to judge by eye (stderr only).
    let scan = tr.vocab.hash_of.len().min(50_000) as u32;
    let unit = |id: u32| -> Vec<f32> {
        let r = tr.row(id, p.dim);
        let n = dot(r, r).sqrt().max(1e-6);
        r.iter().map(|x| x / n).collect()
    };
    for probe in args.get("probe").unwrap_or("").split(',').filter(|s| !s.is_empty()) {
        let Some(&id) = tr.vocab.id_of.get(&word_hash(probe.as_bytes())) else {
            eprintln!("probe {probe}: not in the vocabulary");
            continue;
        };
        let q = unit(id);
        let mut best: Vec<(f32, u32)> = (p.top..scan).filter(|&o| o != id).map(|o| (dot(&q, &unit(o)), o)).collect();
        best.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        let names: Vec<String> = best.iter().take(8).map(|(c, o)| format!("{} {c:.2}", dict.get(&tr.vocab.hash_of[*o as usize]).map_or("?", String::as_str))).collect();
        eprintln!("probe {probe} (rank {id}): {}", names.join(", "));
    }
    println!(
        "{{\"kind\":\"train\",{head},\"shuffled\":{},\"loss\":\"{}\",\"dim\":{},\"epochs\":{},\"seed\":{},\"threads\":{},\"min_count\":{},\"top\":{},\"content\":{},\"window\":{},\"min_gap\":{},\"max_gap\":{},\"negs\":{},\"margin\":{},\"lr\":{},\"vocab\":{},\"pairs\":{},\"held_pairs\":{},\"held_first_before\":{:.4},\"held_first_after\":{:.4},\"epoch_loss\":{:?},\"target_words\":{},\"target_words_with_vector\":{},\"target_words_too_frequent\":{frequent},\"vectors_sha256\":\"{}\",\"seconds\":{:.1}}}",
        shuffled.map_or("null".to_owned(), |s| s.to_string()),
        "hinge",
        p.dim, p.epochs, p.seed, p.threads, p.min_count, p.top, p.content, p.window, p.min_gap, p.max_gap, p.negs, p.margin, p.lr,
        tr.vocab.hash_of.len(), tr.pairs, tr.held, tr.held_before, tr.held_after, tr.loss,
        setup.words.len(), vectors.len(), sha256_hex(text.as_bytes()), started.elapsed().as_secs_f64()
    );
    Ok(())
}

/// Looks for the test's own sentences in the stream: the trainer must not be fed them.
pub fn cmd_leak(args: &Args) -> Res<()> {
    let (stream, head) = load_stream(args, None)?;
    println!("{}", leak_report(&stream, &head));
    Ok(())
}

/// Every statement frame of an attribute with `{V}` kept.
fn raw_statements(a: usize) -> Vec<String> {
    let at = &ATTRS_V4[a];
    let mut out = Vec::new();
    for f in FACT_FRAMES_V4.iter().chain(UPDATE_FRAMES_V4) {
        for n in at.nouns {
            out.push(f.replace("{N}", n));
        }
    }
    out.extend(at.facts.iter().chain(std::iter::once(&at.update)).map(|f| (*f).to_owned()));
    out
}

struct Pattern {
    attr: usize,
    is_ask: bool,
    text: String,
    /// Words before and after the value; a statement matches with 1 to 4 words between them.
    pre: Vec<u64>,
    post: Vec<u64>,
}

impl Pattern {
    fn first(&self) -> u64 {
        *self.pre.first().or(self.post.first()).expect("non-empty pattern")
    }
    /// The end of a match starting at `t`, if any.
    fn end(&self, stream: &[u64], t: usize) -> Option<usize> {
        let at = |seq: &[u64], t: usize| t + seq.len() <= stream.len() && stream[t..t + seq.len()] == *seq;
        if self.pre.is_empty() {
            return at(&self.post, t).then_some(t + self.post.len());
        }
        if !at(&self.pre, t) {
            return None;
        }
        let e = t + self.pre.len();
        if self.post.is_empty() {
            return Some(e);
        }
        (1..=4).find(|g| at(&self.post, e + g)).map(|g| e + g + self.post.len())
    }
}

/// Counts occurrences in the stream of every ask wording and every statement frame (the value
/// replaced by any 1 to 4 words) of three or more words, and how often an ask and a statement
/// of the same attribute lie within 512 words of each other, in either order.
pub fn leak_report(stream: &[u64], head: &str) -> String {
    let hashes = |t: &str| -> Vec<u64> { split_words(t).iter().map(|x| word_hash(x.as_bytes())).collect() };
    let mut pats: Vec<Pattern> = Vec::new();
    let mut short = 0usize;
    for a in 0..ATTRS_V4.len() {
        for text in raw_statements(a) {
            let (pre, post) = text.split_once("{V}").map_or((hashes(&text), Vec::new()), |(x, y)| (hashes(x), hashes(y)));
            pats.push(Pattern { attr: a, is_ask: false, text, pre, post });
        }
        for (_, _, text) in asks(a) {
            pats.push(Pattern { attr: a, is_ask: true, pre: hashes(&text), post: Vec::new(), text });
        }
    }
    pats.retain(|p| {
        let keep = p.pre.len() + p.post.len() >= 3;
        short += !keep as usize;
        keep
    });
    let mut by_first: HashMap<u64, Vec<usize>> = HashMap::new();
    for (i, p) in pats.iter().enumerate() {
        by_first.entry(p.first()).or_default().push(i);
    }
    let mut hits = vec![0u64; pats.len()];
    // A statement frame that starts inside an ask wording ("is my job" in "What is my job?")
    // is not a statement.
    let mut ask_end = 0usize;
    let mut last = [vec![usize::MAX; ATTRS_V4.len()], vec![usize::MAX; ATTRS_V4.len()]];
    let mut paired = vec![0u64; ATTRS_V4.len()];
    for t in 0..stream.len() {
        let Some(c) = by_first.get(&stream[t]) else { continue };
        let mut now = [vec![false; ATTRS_V4.len()], vec![false; ATTRS_V4.len()]];
        for is_ask in [true, false] {
            for &i in c.iter().filter(|&&i| pats[i].is_ask == is_ask) {
                let Some(end) = pats[i].end(stream, t) else { continue };
                if is_ask {
                    ask_end = ask_end.max(end);
                } else if t < ask_end {
                    continue;
                }
                hits[i] += 1;
                now[is_ask as usize][pats[i].attr] = true;
            }
        }
        for a in 0..ATTRS_V4.len() {
            for side in 0..2 {
                if now[side][a] {
                    let other = last[1 - side][a];
                    paired[a] += (other != usize::MAX && t - other <= 512) as u64;
                }
            }
            for side in 0..2 {
                if now[side][a] {
                    last[side][a] = t;
                }
            }
        }
    }
    let mut out = format!("{{\"kind\":\"leak\",{head},\"patterns_checked\":{},\"patterns_under_three_words\":{short}", pats.len());
    for (name, is_ask) in [("statements", false), ("asks", true)] {
        for (pool, lo, hi) in [("dev", 0usize, 12usize), ("rec", 12, usize::MAX)] {
            let sel: Vec<usize> = (0..pats.len()).filter(|&i| pats[i].is_ask == is_ask && pats[i].attr >= lo && pats[i].attr < hi).collect();
            let found = sel.iter().filter(|&&i| hits[i] > 0).count();
            let total: u64 = sel.iter().map(|&i| hits[i]).sum();
            let _ = write!(out, ",\"{name}_{pool}\":{{\"checked\":{},\"found\":{found},\"occurrences\":{total}}}", sel.len());
        }
    }
    let _ = write!(out, ",\"paired_dev\":{},\"paired_rec\":{},\"paired_by_attr\":{paired:?}", paired[..12].iter().sum::<u64>(), paired[12..].iter().sum::<u64>());
    let mut top: Vec<usize> = (0..pats.len()).filter(|&i| hits[i] > 0).collect();
    top.sort_unstable_by(|&a, &b| hits[b].cmp(&hits[a]).then(a.cmp(&b)));
    let shown: Vec<String> = top.iter().take(40).map(|&i| format!("{{\"attr\":{},\"ask\":{},\"text\":\"{}\",\"n\":{}}}", pats[i].attr, pats[i].is_ask, pats[i].text.replace('"', "'"), hits[i])).collect();
    let _ = write!(out, ",\"top\":[{}]}}", shown.join(","));
    out
}

/// Bootstrap over attributes of a census file's per-attribute lines: for every reader, k and
/// gated cell, the pooled rate, the 2.5 and 97.5 percentiles over 2,000 resamples of the
/// attributes, and how many attributes are at 80% or more and at 20% or less.
pub fn cmd_boot(args: &Args) -> Res<()> {
    let path = args.need("in")?;
    let text = std::fs::read_to_string(path).map_err(|e| format!("{path}: {e}"))?;
    println!("{}", boot_report(&text, args.num("seed", 528)? as u64)?);
    Ok(())
}

fn field<'a>(line: &'a str, key: &str) -> Option<&'a str> {
    let at = line.find(&format!("\"{key}\":"))? + key.len() + 3;
    let rest = &line[at..];
    let rest = rest.strip_prefix('"').unwrap_or(rest);
    Some(&rest[..rest.find(['"', ',', '}'])?])
}

pub fn boot_report(text: &str, seed: u64) -> Res<String> {
    let mut rows: BTreeMap<(String, usize, String), BTreeMap<usize, (u64, u64)>> = BTreeMap::new();
    for line in text.lines().filter(|l| l.contains("\"kind\":\"attr\"")) {
        let get = |k: &str| field(line, k).ok_or(format!("attr line without {k}: {line}"));
        let num = |k: &str| -> Res<u64> { get(k)?.parse().map_err(|_| format!("attr line: bad {k}: {line}")) };
        let cell = get("cell")?;
        if cell != "C2" && cell != "C3" {
            continue;
        }
        rows.entry((get("reader")?.to_owned(), num("k")? as usize, cell.to_owned())).or_default().insert(num("attr")? as usize, (num("correct")?, num("n")?));
    }
    let mut out = String::new();
    for ((reader, k, cell), d) in &rows {
        let v: Vec<(u64, u64)> = d.values().copied().collect();
        let pooled = |pick: &[(u64, u64)]| pick.iter().map(|x| x.0).sum::<u64>() as f64 / pick.iter().map(|x| x.1).sum::<u64>().max(1) as f64;
        let mut rng = Rng(mix(seed, word_hash(format!("{reader} {k} {cell}").as_bytes())));
        let mut bs: Vec<f64> = (0..2000).map(|_| pooled(&(0..v.len()).map(|_| v[rng.below(v.len())]).collect::<Vec<_>>())).collect();
        bs.sort_unstable_by(f64::total_cmp);
        let hi = v.iter().filter(|x| x.0 * 5 >= x.1 * 4).count();
        let lo = v.iter().filter(|x| x.0 * 5 <= x.1).count();
        let _ = writeln!(out, "{reader:12} k={k:2} {cell}: pooled {:.3} boot95 {:.3} {:.3} attrs {} at>=0.8 {hi} at<=0.2 {lo}", pooled(&v), bs[49], bs[1949], v.len());
    }
    Ok(out)
}

// ---------------------------------------------------------------- self-test

/// Episodes `[statement core word of a] filler VALUE [filler x16..40] [ask core word of a]
/// filler VALUE [filler x9]`, the value drawn from 64 for every episode. The words next to a
/// core word are fillers only, so counting at window 1 sees nothing; the repeated value pairs
/// the two words. (At a window that reaches the value, counting sees a little of the pairing
/// through the values two words happened to share: measured 30% against 9% at window 8.)
fn paired_stream(seed: u64, len: usize) -> Vec<u64> {
    let setup = build_setup();
    let mut sw: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); ATTRS_V4.len()];
    let mut aw = sw.clone();
    for w in &setup.stmts {
        sw[w.attr].extend(w.core.iter().copied());
    }
    for w in &setup.asks {
        aw[w.attr].extend(w.core.iter().copied());
    }
    let pick = |set: &BTreeSet<usize>, rng: &mut Rng| -> u64 { word_hash(setup.words[*set.iter().nth(rng.below(set.len())).expect("non-empty")].as_bytes()) };
    let h = |s: String| word_hash(s.as_bytes());
    let mut rng = Rng(seed);
    let mut s = Vec::with_capacity(len + 64);
    while s.len() < len {
        let a = rng.below(ATTRS_V4.len());
        if sw[a].is_empty() || aw[a].is_empty() {
            continue;
        }
        let value = h(format!("value{}", rng.below(64)));
        s.push(pick(&sw[a], &mut rng));
        s.push(h(format!("filler{}", rng.below(256))));
        s.push(value);
        for _ in 0..16 + rng.below(25) {
            s.push(h(format!("filler{}", rng.below(256))));
        }
        s.push(pick(&aw[a], &mut rng));
        s.push(h(format!("filler{}", rng.below(256))));
        s.push(value);
        for _ in 0..9 {
            s.push(h(format!("filler{}", rng.below(256))));
        }
    }
    s
}

pub fn selftest() -> Res<()> {
    let setup = build_setup();
    let cfg = Config { window: 1, top: 256, words: 16, min_cell: 300, ks: vec![8], seeds: vec![7], pool: (0..12).collect() };
    let mut results = Vec::new();
    for shuffled in [false, true] {
        let mut stream = paired_stream(11, 3_000_000);
        if shuffled {
            shuffle(&mut stream, 99);
        }
        // The 256 fillers are the most frequent words; the 64 values come next.
        let p = Params { dim: 64, epochs: 3, threads: 2, min_count: 8, content: 256, ..Params::defaults() };
        let tr = train(&stream, &p);
        let external: External = vec![("M".to_owned(), tr.vectors(&setup.words, p.dim, p.top))];
        results.push((census(&stream, &cfg, "\"selftest\":true", &external, &mut std::io::sink())?, tr.held_before, tr.held_after));
    }
    let (planted, before, after) = &results[0];
    let (shuf, _, shuf_after) = &results[1];
    println!("pairing: held-out first {before:.3} -> {after:.3}; shuffled stream {shuf_after:.3}");
    for cell in ["C2", "C3"] {
        let (k0, k2, m, ms) = (rate(planted, "K0", cell), rate(planted, "K2", cell), rate(planted, "M", cell), rate(shuf, "M", cell));
        println!("{cell}: K0 {k0:.3}  K2 {k2:.3}  M {m:.3}  M shuffled {ms:.3}");
        if m < 0.9 {
            return Err(format!("pairing not learned on {cell}: M {m:.3}"));
        }
        if k2 > k0 + 0.1 {
            return Err(format!("counting sees the planted pairing on {cell}: K2 {k2:.3} against K0 {k0:.3}"));
        }
        if ms > k0 + 0.1 {
            return Err(format!("trained on a shuffled stream and still above K0 on {cell}: {ms:.3} against {k0:.3}"));
        }
    }
    println!("pairing selftest ok");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pointer_pairs_respect_gaps_and_content_rank() {
        let p = Params { content: 2, window: 0, min_gap: 2, max_gap: 4, ..Params::defaults() };
        //        t: 0  1  2  3  4  5  6  7  8  9
        let ids = [5, 0, 5, 1, 1, 5, 9, 0, 0, 9];
        // 5@2: gap 2 from 0 (pair). 5@5: gap 3 from 2 (pair). 9@9: gap 3 (pair). 1 and 0 are not content.
        assert_eq!(pointer_pairs(&ids, 10, &p), vec![(2, 0), (5, 2), (9, 6)]);
    }

    #[test]
    fn boot_report_pools_and_brackets() {
        let mut text = String::from("{\"kind\":\"setup\"}\n");
        for a in 0..10 {
            text.push_str(&format!("{{\"kind\":\"attr\",\"reader\":\"M\",\"k\":8,\"cell\":\"C2\",\"attr\":{a},\"correct\":{},\"n\":100}}\n", if a < 5 { 100 } else { 0 }));
            text.push_str(&format!("{{\"kind\":\"attr\",\"reader\":\"M\",\"k\":8,\"cell\":\"C1\",\"attr\":{a},\"correct\":1,\"n\":100}}\n"));
        }
        let r = boot_report(&text, 1).unwrap();
        assert_eq!(r.lines().count(), 1, "{r}");
        assert!(r.contains("C2: pooled 0.500") && r.contains("attrs 10 at>=0.8 5 at<=0.2 5"), "{r}");
        let lo: f64 = r.split_whitespace().nth(7).unwrap().parse().unwrap();
        let hi: f64 = r.split_whitespace().nth(8).unwrap().parse().unwrap();
        assert!(lo < 0.35 && hi > 0.65 && lo >= 0.0 && hi <= 1.0, "{r}");
    }

    #[test]
    fn leak_report_finds_wordings_frames_and_pairs_in_both_orders() {
        let run = |t: &str| leak_report(&hash_words(t.bytes()), "\"t\":1");
        let r = run("x y What is my job? z What is my job w");
        assert!(r.contains("\"text\":\"What is my job?\",\"n\":2"), "{r}");
        assert!(r.contains("\"paired_dev\":0,\"paired_rec\":0"), "{r}");
        // Statement first, value at the end.
        let r = run("My job is nurse. filler filler What is my job? and so on");
        assert!(r.contains("\"paired_dev\":1,\"paired_rec\":0"), "{r}");
        // Ask first; the statement frame has its value in the middle.
        let frame = raw_statements(0).into_iter().find(|f| !f.starts_with("{V}") && !f.trim_end_matches('.').ends_with("{V}")).expect("a mid-value frame");
        let r = run(&format!("What is my job? filler filler {} and so on", frame.replace("{V}", "head nurse")));
        assert!(r.contains(&format!("\"text\":\"{frame}\",\"n\":1")) && !r.contains("\"paired_dev\":0") && r.contains("\"paired_rec\":0"), "{frame}: {r}");
    }
}
