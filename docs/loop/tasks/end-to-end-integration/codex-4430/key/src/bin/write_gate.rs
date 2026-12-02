//! Frozen endpoint intervention, trained using only causal predecessor trunk coordinates.
#[path = "../data.rs"]
#[allow(dead_code)]
mod data;
#[path = "../encoder.rs"]
#[allow(dead_code)]
mod encoder;
use data::{Case, Stream};
use encoder::{code, mix, Encoder};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::ByteBpeTokenizer;
type Res<T> = Result<T, Box<dyn std::error::Error>>;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
#[derive(Serialize, Deserialize, Clone)]
struct Stump {
    a: usize,
    b: usize,
    threshold: i64,
    above: bool,
}
impl Stump {
    fn diff(&self, x: &[i32]) -> i64 {
        i64::from(x[self.a]) - i64::from(x[self.b])
    }
    fn accepts(&self, x: &[i32]) -> bool {
        (self.diff(x) > self.threshold) == self.above
    }
}
#[derive(Serialize, Deserialize)]
struct Gate {
    rules: Vec<Stump>,
    votes: usize,
}
impl Gate {
    fn vote(&self, x: &[i32]) -> usize {
        self.rules.iter().filter(|r| r.accepts(x)).count()
    }
    fn entries(&self, s: &Stream) -> Vec<usize> {
        s.writes
            .iter()
            .copied()
            .filter(|&t| self.vote(&s.x[t - 1]) >= self.votes)
            .collect()
    }
}
fn fit(cases: &[Case]) -> Res<Gate> {
    let samples: Vec<_> = cases
        .iter()
        .flat_map(|c| {
            c.s.writes
                .iter()
                .map(move |&t| (&c.s.x[t - 1], c.row.value.contains(&t)))
        })
        .collect();
    let pos = samples.iter().filter(|v| v.1).count() as i64;
    let neg = samples.len() as i64 - pos;
    if pos == 0 || neg == 0 {
        return Err("missing gate training class".into());
    }
    let dim = samples[0].0.len();
    let mut candidates = Vec::new();
    for j in 0..512 {
        let seed = mix(0xa62b88 + j as u64);
        let a = seed as usize % dim;
        let b = (a + 1 + (mix(seed) as usize) % (dim - 1)) % dim;
        if candidates
            .iter()
            .any(|(_, _, s): &(i64, usize, Stump)| s.a == a && s.b == b)
        {
            continue;
        }
        let mut stump = Stump {
            a,
            b,
            threshold: i64::MIN,
            above: true,
        };
        let mut values: Vec<_> = samples.iter().map(|(x, v)| (stump.diff(x), *v)).collect();
        values.sort_unstable();
        let (mut p, mut n, mut best) = (0i64, 0i64, -1i64);
        for i in 0..values.len() {
            if values[i].1 {
                p += 1
            } else {
                n += 1
            }
            if i + 1 < values.len() && values[i].0 == values[i + 1].0 {
                continue;
            }
            let delta = p * neg - n * pos;
            if delta.abs() > best {
                best = delta.abs();
                stump.threshold = values[i].0;
                stump.above = delta < 0
            }
        }
        candidates.push((best, j, stump));
    }
    candidates.sort_by_key(|(score, i, _)| (std::cmp::Reverse(*score), *i));
    let mut gate = Gate {
        rules: candidates.into_iter().take(15).map(|v| v.2).collect(),
        votes: 16,
    };
    let votes: Vec<_> = samples.iter().map(|(x, v)| (gate.vote(x), *v)).collect();
    let (mut best_p, mut best_d, mut best_fp) = (0i64, 1i64, i64::MAX);
    for threshold in (0..=16).rev() {
        let mut tp = 0;
        let mut fp = 0;
        for &(count, positive) in &votes {
            if count >= threshold {
                if positive {
                    tp += 1
                } else {
                    fp += 1
                }
            }
        }
        let den = pos + tp + fp;
        if tp * best_d > best_p * den || (tp * best_d == best_p * den && fp < best_fp) {
            best_p = tp;
            best_d = den;
            best_fp = fp;
            gate.votes = threshold
        }
    }
    Ok(gate)
}
// Independent exact reference: scalar bipolar correlation with a superposition equals
// the sum of the Hamming correlations with its individual unbound summands.
fn check_decode(
    s: &Stream,
    entries: &[usize],
    obs: &encoder::Read,
    vocab: &[(u16, u64)],
) -> Res<()> {
    let words: Vec<_> = obs
        .keys
        .iter()
        .zip(entries)
        .map(|(&k, &t)| encoder::unbind(obs.q, encoder::bind(k, code(s.ids[t]))))
        .collect();
    let mut best = i64::MIN;
    let mut first = 0;
    let mut ties = 0;
    for &(id, v) in vocab {
        let score = words
            .iter()
            .map(|w| 64 - 2 * i64::from((w ^ v).count_ones()))
            .sum();
        if score > best {
            best = score;
            first = id;
            ties = 1
        } else if score == best {
            ties += 1
        }
    }
    if obs.decoded != first || obs.decoded_ties != ties {
        return Err("full vocabulary direct reference diverged".into());
    }
    Ok(())
}
fn main() -> Res<()> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 5 && a.len() != 6 {
        return Err("usage: write_gate TOKENIZER ORIGINAL PRIMARY_DIR NEW_DIRECTORY [PINNED_GATE_FOR_COLLISIONS]".into());
    }
    let primary = Path::new(&a[3]);
    let root = Path::new(&a[4]);
    fs::create_dir(root)?;
    let tb = fs::read(&a[1])?;
    let raw = fs::read(&a[2])?;
    if sha(&tb) != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
        || sha(&raw) != "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    {
        return Err("input pin".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).ok_or("tokenizer")?;
    let m = ButterflyV4Model::from_bytes(&raw)?;
    let p = ButterflyV4Prepared::from_model(&m)?;
    let primary_bytes = fs::read(primary.join("observations.jsonl"))?;
    if sha(&primary_bytes) != "c9fcccc1fc8e7d75f8b7be38a239c456154bb7e3800a3e1e8b2985ca9bc6918e" {
        return Err("primary receipt pin".into());
    }
    let records = std::str::from_utf8(&primary_bytes)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<Result<Vec<_>, _>>()?;
    let endpoint = |name: &str| -> Res<Encoder> {
        let bytes = fs::read(primary.join(format!("{name}.json")))?;
        let row = records
            .iter()
            .find(|v| v["event"] == "endpoint" && v["name"] == name)
            .ok_or("absent encoder receipt")?;
        if row["sha"] != sha(&bytes) {
            return Err("encoder digest".into());
        }
        Ok(serde_json::from_slice(&bytes)?)
    };
    let mut enc = Vec::new();
    for name in ["tapped", "direct", "tapped_exchanged", "constant"] {
        enc.push((name, endpoint(name)?));
    }
    let collision = a.len() == 6;
    let trained = if collision {
        let saved = fs::read(&a[5])?;
        if sha(&saved) != "8647a842aa6c20c2b95804b16a51f7a7b18493032f55753a7e34eff04a21b3a2" {
            return Err("collision read needs pinned gate".into());
        }
        serde_json::from_slice(&saved)?
    } else {
        let train = data::make(&tok, false)?
            .iter()
            .map(|r| data::observe(&p, r, None))
            .collect::<Res<Vec<_>>>()?;
        fit(&train)?
    };
    let bytes = serde_json::to_vec(&trained)?;
    fs::write(root.join("gate.json"), &bytes)?;
    let gate: Gate = serde_json::from_slice(&fs::read(root.join("gate.json"))?)?;
    if serde_json::to_vec(&gate)? != bytes {
        return Err("gate serialization drift".into());
    }
    let vocab = (1..m.cfg.vocab)
        .map(|i| u16::try_from(i).map(|id| (id, code(id))))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = BufWriter::new(fs::File::create_new(root.join("gate-observations.jsonl"))?);
    let (mut primary_checks, mut secondary_checks) = (0, 0);
    for (scope, wf, qf, decoy) in [
        ("train", 0, 0, false),
        ("familiar", 0, 0, false),
        ("changed", 1, 1, false),
        ("write_changed", 1, 0, false),
        ("question_changed", 0, 1, false),
        ("decoy", 0, 0, true),
        ("collision_familiar", 0, 0, false),
        ("collision_changed", 1, 1, false),
    ] {
        if collision != scope.starts_with("collision_") {
            continue;
        }
        let dev = scope != "train";
        let rows = if collision {
            data::collision(&tok, wf, qf)?
        } else {
            data::make_variant(&tok, dev, Some((wf, qf, decoy)))?
        };
        for row in rows {
            let c = data::observe(&p, &row, None)?;
            let allowed = gate.entries(&c.s);
            if allowed != trained.entries(&c.s) {
                return Err("gate read mismatch".into());
            }
            let gold = row.value[row.side];
            let other = row.value[1 - row.side];
            let f = if scope == "changed" || scope == "collision_changed" {
                1
            } else {
                0
            };
            let id = format!("{}-{f}-{}-{}-{}", row.pair, row.swap, row.rev, row.side);
            if collision {
                writeln!(
                    out,
                    "{}",
                    json!({"event":"collision_case","id":id,"scope":scope,"names":row.names,"source_name_end_tokens":[row.ids[row.actor[0]],row.ids[row.actor[1]]],"query_cue_token":row.ids[row.cue]})
                )?;
            }
            let book = tok.encode(" book");
            if book.len() != 1 {
                return Err("unexpected decoy tokenization".into());
            }
            let dpos = if decoy {
                Some(
                    c.s.writes
                        .iter()
                        .copied()
                        .find(|&t| u32::from(c.s.ids[t]) == book[0])
                        .ok_or("missing decoy")?,
                )
            } else {
                None
            };
            for (name, e) in &enc {
                let ungated = encoder::read(e, &c.s, &vocab)?;
                if matches!(scope, "train" | "familiar" | "changed") {
                    let old = records
                        .iter()
                        .find(|v| {
                            v["event"] == "read"
                                && v["split"] == if dev { "dev" } else { "train" }
                                && v["id"] == id
                                && v["encoder"] == *name
                        })
                        .ok_or("baseline missing")?;
                    if old["read"]["keys_sha"]
                        != sha(&ungated
                            .keys
                            .iter()
                            .flat_map(|x| x.to_le_bytes())
                            .collect::<Vec<_>>())
                        || old["read"]["q"] != format!("{:016x}", ungated.q)
                        || old["read"]["best_step"] != ungated.best_step
                        || old["read"]["entry_ties"] != ungated.ties
                        || old["read"]["decoded"] != ungated.decoded
                        || old["read"]["decode_ties"] != ungated.decoded_ties
                    {
                        return Err("ungated result differs from original".into());
                    }
                    primary_checks += 1;
                }
                let gated = encoder::read_entries(e, &c.s, &vocab, &allowed)?;
                if row.pair == 0 {
                    check_decode(&c.s, &allowed, &gated, &vocab)?;
                    check_decode(&c.s, &c.s.writes, &ungated, &vocab)?;
                    secondary_checks += 2;
                }
                let sim = |t| 64 - (ungated.q ^ e.key(&c.s, t - 1, false)).count_ones() as i32;
                writeln!(
                    out,
                    "{}",
                    json!({"event":"read","scope":scope,"id":id,"encoder":name,"visible":c.s.writes.len(),"gold":gold,"other":other,"value_id":c.s.ids[gold],"decoy":dpos,"admitted":allowed,"pair_margin":sim(gold)-sim(other),"ungated_full":ungated.best_step==gold && ungated.ties==1,"ungated_decode":ungated.decoded==c.s.ids[gold] && ungated.decoded_ties==1,"winner":if allowed.is_empty(){None}else{Some(gated.best_step)},"ties":gated.ties,"decoded":if allowed.is_empty(){None}else{Some(gated.decoded)},"decode_ties":gated.decoded_ties,"full":!allowed.is_empty() && gated.best_step==gold && gated.ties==1,"value":!allowed.is_empty() && gated.decoded==c.s.ids[gold] && gated.decoded_ties==1})
                )?;
            }
        }
    }
    if sha(&fs::read(&a[2])?) != sha(&raw) {
        return Err("original changed".into());
    }
    writeln!(
        out,
        "{}",
        json!({"event":"complete","gate_sha":sha(&bytes),"primary_checks":primary_checks,"independent_decodes":secondary_checks})
    )?;
    out.flush()?;
    Ok(())
}
