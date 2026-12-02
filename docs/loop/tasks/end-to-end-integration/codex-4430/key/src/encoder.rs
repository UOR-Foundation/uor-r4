use super::*;
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct View {
    pub lag: usize,
    pub a: usize,
    pub b: usize,
    pub center: i64,
}
impl View {
    fn raw(&self, s: &Stream, t: usize) -> i64 {
        let Some(v) = t.checked_sub(self.lag).and_then(|i| s.x.get(i)) else {
            return 0;
        };
        i64::from(v[self.a]) - i64::from(v[self.b])
    }
    fn bit(&self, s: &Stream, t: usize) -> bool {
        self.raw(s, t) > self.center
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Bit {
    pub w: View,
    pub q: View,
    pub flip: bool,
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Encoder {
    pub bits: Vec<Bit>,
}
fn axis(x: u64, d: usize, lag: usize) -> View {
    let a = (x as usize) % d;
    let b = (a + 1 + (mix(x) as usize) % (d - 1)) % d;
    View {
        lag,
        a,
        b,
        center: 0,
    }
}
impl Encoder {
    pub fn key(&self, s: &Stream, t: usize, read: bool) -> u64 {
        self.bits.iter().enumerate().fold(0, |mask, (j, b)| {
            let set = if read {
                b.q.bit(s, t) ^ b.flip
            } else {
                b.w.bit(s, t)
            };
            mask | (u64::from(set) << j)
        })
    }
    pub fn frozen(d: usize) -> Self {
        Self {
            bits: (0..64)
                .map(|j| {
                    let w = axis(mix(0x5310 + j), d, 0);
                    Bit {
                        q: w.clone(),
                        w,
                        flip: false,
                    }
                })
                .collect(),
        }
    }
}
struct Candidate {
    bit: Bit,
    score: i32,
    pattern: u128,
    origin: usize,
    penalty: i32,
}
fn median(v: &mut [i64]) -> i64 {
    let n = v.len() / 2;
    *v.select_nth_unstable(n).1
}
/// Fit integer thresholds and select sparse signed coordinate comparisons. Only the
/// learning loop sees annotated write positions. Each candidate costs O(rows).
pub fn fit(train: &[Case], history: bool, exchanged: bool) -> Res<Encoder> {
    let n = train.len();
    if n == 0 || n > 128 {
        return Err("training pattern exceeds 128 bits".into());
    }
    let d = train[0].s.x[0].len();
    let mut candidates = Vec::new();
    let count = if history { 16384 } else { 2048 };
    for j in 0..count {
        let x = mix(0x52e1f121_u64 + j as u64);
        let y = mix(x);
        let wl = if history { (mix(y) as usize) % 8 } else { 0 };
        let ql = if history {
            (mix(mix(y)) as usize) % 13
        } else {
            0
        };
        let mut w = axis(x, d, wl);
        let mut q = axis(if j % 4 == 3 { y } else { x }, d, ql);
        let mut ws = Vec::with_capacity(n * 2);
        let mut qs = Vec::with_capacity(n);
        let mut obs = Vec::with_capacity(n);
        for c in train {
            let g = c.row.side ^ usize::from(exchanged);
            let a = w.raw(&c.s, c.row.value[g] - 1);
            let b = w.raw(&c.s, c.row.value[1 - g] - 1);
            let v = q.raw(&c.s, c.s.x.len() - 1);
            ws.extend([a, b]);
            qs.push(v);
            obs.push((a, b, v));
        }
        w.center = median(&mut ws);
        q.center = median(&mut qs);
        let mut contrast = 0;
        let mut positives = 0;
        let mut pattern = 0u128;
        for (i, (a, b, v)) in obs.into_iter().enumerate() {
            let query = v > q.center;
            let pos = (a > w.center) == query;
            let neg = (b > w.center) == query;
            positives += i32::from(pos);
            contrast += i32::from(pos) - i32::from(neg);
            pattern |= u128::from(query) << i;
        }
        let score = 3 * contrast + 2 * positives - n as i32;
        candidates.push(Candidate {
            bit: Bit {
                w,
                q,
                flip: score < 0,
            },
            score: score.abs(),
            pattern,
            origin: j,
            penalty: 0,
        });
    }
    candidates.sort_by_key(|c| (std::cmp::Reverse(c.score), c.origin));
    candidates.truncate(1024);
    let mut bits = Vec::new();
    while bits.len() < 64 {
        let idx = (0..candidates.len())
            .max_by_key(|&i| {
                (
                    candidates[i].score - candidates[i].penalty,
                    std::cmp::Reverse(candidates[i].origin),
                )
            })
            .ok_or("no candidates")?;
        let c = candidates.swap_remove(idx);
        for p in &mut candidates {
            let dist = (c.pattern ^ p.pattern).count_ones() as usize;
            // Near-duplicate and complementary query partitions carry the same information.
            if dist.min(n - dist) * 8 < n {
                p.penalty += n as i32 / 2;
            }
        }
        bits.push(c.bit);
    }
    Ok(Encoder { bits })
}
/// Bipolar values are determined by native token ID, independent of all actor labels.
pub fn mix(mut x: u64) -> u64 {
    x = x.wrapping_add(0x9e3779b97f4a7c15);
    x = (x ^ (x >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
    x = (x ^ (x >> 27)).wrapping_mul(0x94d049bb133111eb);
    x ^ (x >> 31)
}
pub fn code(id: u16) -> u64 {
    mix(0xce71b53 ^ u64::from(id))
}
/// B_k(v) is a signed permutation. Its inverse on a single bound value is exact.
pub fn bind(k: u64, v: u64) -> u64 {
    (k ^ v).rotate_left(17)
}
pub fn unbind(k: u64, y: u64) -> u64 {
    y.rotate_right(17) ^ k
}
pub struct Read {
    pub keys: Vec<u64>,
    pub q: u64,
    pub best_step: usize,
    pub ties: usize,
    pub decoded: u16,
    pub decoded_ties: usize,
    pub action_check: bool,
}
/// There are no annotation inputs. Every native-visible entry participates. Bit planes
/// compute the exact signed dot with each vocabulary code using scalar popcounts.
pub fn read(e: &Encoder, s: &Stream, vocab: &[(u16, u64)]) -> Res<Read> {
    read_entries(e, s, vocab, &s.writes)
}
pub fn read_entries(e: &Encoder, s: &Stream, vocab: &[(u16, u64)], writes: &[usize]) -> Res<Read> {
    let q = e.key(s, s.x.len() - 1, true);
    let mut keys = Vec::with_capacity(writes.len());
    let mut best = -1;
    let mut ties = 0;
    let mut best_step = 0;
    let mut mem = [0i32; 64];
    let mut action_check = true;
    for &t in writes {
        let k = e.key(s, t - 1, false);
        keys.push(k);
        let sim = 64 - (q ^ k).count_ones() as i32;
        if sim > best {
            best = sim;
            best_step = t;
            ties = 1
        } else if sim == best {
            ties += 1
        }
        let value = code(s.ids[t]);
        let bound = bind(k, value);
        action_check &= unbind(k, bound) == value;
        for (j, x) in mem.iter_mut().enumerate() {
            *x += if bound >> j & 1 == 0 { 1 } else { -1 };
        }
    }
    let mut signs = 0u64;
    let mut planes = [0u64; 32];
    let mut used = 0;
    for j in 0..64 {
        let entry = mem[(j + 17) % 64];
        let x = if q >> j & 1 == 0 { entry } else { -entry };
        if x < 0 {
            signs |= 1 << j
        }
        let mag = x.unsigned_abs();
        used = used.max((32 - mag.leading_zeros()) as usize);
        for (b, p) in planes.iter_mut().enumerate().take(used) {
            if mag >> b & 1 != 0 {
                *p |= 1 << j
            }
        }
    }
    let mut cost = i64::MAX;
    let mut decoded = 0;
    let mut decoded_ties = 0;
    for &(id, v) in vocab {
        let diff = v ^ signs;
        let mut dist = 0i64;
        for (b, mask) in planes[..used].iter().enumerate() {
            dist += i64::from((diff & mask).count_ones()) << b
        }
        if dist < cost {
            cost = dist;
            decoded = id;
            decoded_ties = 1
        } else if dist == cost {
            decoded_ties += 1
        }
    }
    Ok(Read {
        keys,
        q,
        best_step,
        ties,
        decoded,
        decoded_ties,
        action_check,
    })
}
