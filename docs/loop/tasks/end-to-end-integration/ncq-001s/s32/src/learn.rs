use super::{panel::Row, Res};
use serde::{Deserialize, Serialize};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Prepared;

pub const F: usize = 128;
pub type Obs = [i32; F];

// Sample fixed coordinates across the complete original normalized trunk.
pub fn observe(n: &[i32]) -> Obs {
    assert_eq!(n.len(), 1024);
    std::array::from_fn(|i| n[(37 + 397 * i) % 1024])
}
pub struct Example {
    pub x: Vec<Obs>,
    pub row: Row,
}

pub fn examples(p: &ButterflyV4Prepared, rows: Vec<Row>) -> Res<Vec<Example>> {
    rows.into_iter()
        .map(|row| {
            let mut s = p.new_session();
            let mut x = Vec::new();
            for &id in &row.ids {
                p.step_greedy(id, &mut s)?;
                x.push(observe(&s.kv_last.as_ref().ok_or("no original read")?.n));
            }
            Ok(Example { x, row })
        })
        .collect()
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
struct Axis {
    a: usize,
    b: usize,
}
impl Axis {
    fn at(self, x: &Obs) -> i64 {
        i64::from(x[self.a]) - i64::from(x[self.b])
    }
}
fn axes() -> impl Iterator<Item = Axis> {
    (0..F * 3).map(|i| Axis {
        a: i % F,
        b: (i % F + [1, 37, 91][i / F]) % F,
    })
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
struct Rule {
    axis: Axis,
    threshold: i64,
    high: bool,
}
impl Rule {
    fn accepts(&self, x: &Obs) -> bool {
        (self.axis.at(x) > self.threshold) == self.high
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Gate {
    rules: Vec<Rule>,
    threshold: usize,
}
impl Gate {
    pub fn fires(&self, x: &Obs) -> bool {
        self.rules.iter().filter(|r| r.accepts(x)).count() >= self.threshold
    }
    fn fit(samples: &[(&Obs, bool)]) -> Res<Self> {
        let pos = samples.iter().filter(|s| s.1).count() as i64;
        let neg = samples.len() as i64 - pos;
        if pos == 0 || neg == 0 {
            return Err("empty gate class".into());
        }
        let mut ranked = Vec::new();
        for (j, axis) in axes().enumerate() {
            let mut v: Vec<_> = samples
                .iter()
                .map(|(x, label)| (axis.at(x), *label))
                .collect();
            v.sort_unstable();
            let (mut p, mut n, mut best) = (0, 0, -1);
            let mut rule = Rule {
                axis,
                threshold: 0,
                high: true,
            };
            for (i, &(at, label)) in v.iter().enumerate() {
                if label {
                    p += 1
                } else {
                    n += 1
                }
                if v.get(i + 1).is_some_and(|s| s.0 == at) {
                    continue;
                }
                let edge: i64 = p * neg - n * pos;
                if edge.abs() > best {
                    best = edge.abs();
                    rule.threshold = at;
                    rule.high = edge < 0;
                }
            }
            ranked.push((best, j, rule));
        }
        ranked.sort_by_key(|(v, j, _)| (std::cmp::Reverse(*v), *j));
        let rules: Vec<_> = ranked.into_iter().take(15).map(|r| r.2).collect();
        let votes: Vec<_> = samples
            .iter()
            .map(|(x, y)| (rules.iter().filter(|r| r.accepts(x)).count(), y))
            .collect();
        let (mut best_tp, mut best_den, mut best_fp, mut threshold) = (0i64, 1i64, i64::MAX, 16);
        for t in (0..=16).rev() {
            let mut tp = 0;
            let mut fp = 0;
            for &(v, &y) in &votes {
                if v >= t {
                    if y {
                        tp += 1
                    } else {
                        fp += 1
                    }
                }
            }
            let den = pos + tp + fp;
            if tp * best_den > best_tp * den || (tp * best_den == best_tp * den && fp < best_fp) {
                best_tp = tp;
                best_den = den;
                best_fp = fp;
                threshold = t;
            }
        }
        Ok(Self { rules, threshold })
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Basis {
    rules: Vec<Rule>,
    invert: u64,
}
impl Basis {
    pub fn code(&self, x: &Obs, query: bool) -> u64 {
        let bits = self
            .rules
            .iter()
            .enumerate()
            .fold(0, |s, (i, r)| s | ((r.accepts(x) as u64) << i));
        if query {
            bits ^ self.invert
        } else {
            bits
        }
    }
    fn fit(train: &[Example], exchanged: bool) -> Self {
        let mut ranked = Vec::new();
        for (j, axis) in axes().enumerate() {
            // One shared decision boundary for both roles. Exchange changes only the target.
            let mut values: Vec<_> = train
                .iter()
                .flat_map(|e| e.row.actor_end.map(|t| axis.at(&e.x[t])))
                .collect();
            values.sort_unstable();
            let rule = Rule {
                axis,
                threshold: values[values.len() / 2],
                high: true,
            };
            let mut edge = 0i32;
            for e in train {
                let gold = e.row.target ^ usize::from(exchanged);
                let [a, b, q] = e.row.actor_end.map(|t| rule.accepts(&e.x[t]));
                let w = [a, b];
                edge += i32::from(q == w[gold]) - i32::from(q == w[1 - gold]);
            }
            ranked.push((edge.abs(), j, edge < 0, rule));
        }
        ranked.sort_by_key(|(v, j, _, _)| (std::cmp::Reverse(*v), *j));
        let mut invert = 0;
        let mut rules = Vec::new();
        for (_, _, flip, rule) in ranked.into_iter().take(64) {
            if flip {
                invert |= 1u64 << rules.len()
            }
            rules.push(rule);
        }
        Self { rules, invert }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct Model {
    pub capture: Gate,
    pub protect: Gate,
    pub emit: Gate,
    pub basis: Basis,
    pub exchanged: Basis,
    pub gain: i32,
}
pub fn fit(train: &[Example]) -> Res<Model> {
    let mut captures = Vec::new();
    let mut protections = Vec::new();
    let mut emits = Vec::new();
    for e in train {
        for (t, x) in e.x.iter().enumerate() {
            let capture = e.row.actor_end.iter().any(|&end| end + 1 == t);
            let hold = (0..2).any(|i| t > e.row.actor_end[i] + 1 && t < e.row.values[i])
                || t > e.row.actor_end[2] + 1;
            captures.push((x, capture));
            if capture || hold {
                protections.push((x, hold && !capture))
            }
            emits.push((x, e.row.values.contains(&(t + 1))));
        }
    }
    Ok(Model {
        capture: Gate::fit(&captures)?,
        protect: Gate::fit(&protections)?,
        emit: Gate::fit(&emits)?,
        basis: Basis::fit(train, false),
        exchanged: Basis::fit(train, true),
        gain: 4096,
    })
}
