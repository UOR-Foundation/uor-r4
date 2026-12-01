use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const EPOCHS: usize = 32;

#[cfg(feature = "cuda")]
include!(concat!(env!("OUT_DIR"), "/stock.rs"));
#[cfg(feature = "cuda")]
mod device;

fn ensure(ok: bool, reason: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(reason.into())
    }
}
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn pinned(path: &str, pin: &str) -> Result<Vec<u8>> {
    let data = fs::read(path)?;
    ensure(sha(&data) == pin, "file digest mismatch")?;
    Ok(data)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    group_id: String,
    lanes: [Lane; 4],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lane {
    id: usize,
    input_ids: Vec<u16>,
    response_mask: Vec<u8>,
}

struct Batch {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    lens: Vec<u32>,
    stride: usize,
    supervised: usize,
}
impl Batch {
    fn pack(group: &Group) -> Result<Self> {
        let stride = group.lanes.iter().map(|l| l.input_ids.len()).max().unwrap();
        ensure((3..=2048).contains(&stride), "invalid group length")?;
        let mut b = Self {
            tokens: vec![0; 4 * stride],
            mask: vec![0; 4 * stride],
            lens: Vec::new(),
            stride,
            supervised: 0,
        };
        for (i, lane) in group.lanes.iter().enumerate() {
            let t = &lane.input_ids;
            let m = &lane.response_mask;
            ensure(
                t.len() >= 3
                    && t.len() == m.len()
                    && t[0] == 0
                    && t.last() == Some(&1)
                    && t[1..t.len() - 1].iter().all(|x| (2..4096).contains(x)),
                "invalid conversation IDs or EOS",
            )?;
            let start = m.iter().position(|x| *x != 0).ok_or("empty answer")?;
            ensure(
                start > 0
                    && (2..=32).contains(&(m.len() - start))
                    && m[start..].iter().all(|x| *x == 1),
                "invalid answer mask",
            )?;
            let dest = i * stride..i * stride + t.len();
            b.tokens[dest.clone()].copy_from_slice(t);
            b.mask[dest].copy_from_slice(m);
            b.lens.push(t.len() as u32);
            b.supervised += t.len() - start;
        }
        Ok(b)
    }
}
fn roster(file: &str, pin: &str) -> Result<Vec<Group>> {
    let raw = pinned(file, pin)?;
    let groups = std::str::from_utf8(&raw)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<Vec<Group>, _>>()?;
    ensure(
        groups.len() == 24 && groups.windows(2).all(|g| g[0].group_id < g[1].group_id),
        "expected 24 sorted distinct groups",
    )?;
    let mut ids = std::collections::BTreeSet::new();
    for group in &groups {
        Batch::pack(group)?;
        ensure(
            !group.group_id.is_empty() && group.lanes.iter().all(|l| ids.insert(l.id)),
            "duplicate row or empty group ID",
        )?;
    }
    Ok(groups)
}
fn match_tapes(aligned: &[Group], exchanged: &[Group]) -> Result<()> {
    for (a, b) in aligned.iter().zip(exchanged) {
        ensure(a.group_id == b.group_id, "article mismatch")?;
        for i in 0..4 {
            let own = &a.lanes[i];
            let other = &a.lanes[i ^ 1];
            let swap = &b.lanes[i];
            let start = |r: &Lane| r.response_mask.iter().position(|x| *x == 1).unwrap();
            ensure(
                own.id == swap.id
                    && own.input_ids[..start(own)] == swap.input_ids[..start(swap)]
                    && other.input_ids[start(other)..] == swap.input_ids[start(swap)..]
                    && own.input_ids[start(own)..] != other.input_ids[start(other)..],
                "invalid exchanged supervision",
            )?;
        }
    }
    Ok(())
}
fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [mode, a, ap, b, bp] if mode=="preflight" => {
            let g=roster(a,ap)?;
            match_tapes(&g,&roster(b,bp)?)?;
            let per_epoch = g.iter().map(Batch::pack).collect::<Result<Vec<_>>>()?.iter().map(|b|b.supervised).sum::<usize>();
            println!("{}",json!({"groups":g.len(),"checked_target_exchange":true,"epochs":EPOCHS,"steps":EPOCHS*g.len(),"supervised_ids_per_epoch":per_epoch}));
        }
        #[cfg(feature="cuda")]
        [mode, cp, arm, file, pin, out] if mode=="fit" => device::run(cp,arm,Some(roster(file,pin)?),out)?,
        #[cfg(feature="cuda")]
        [mode, cp, arm, out] if mode=="finite" => device::run(cp,arm,None,out)?,
        _ => return Err("expected preflight ALIGNED SHA EXCHANGED SHA | finite PARENT ARM NEW_DIR | fit PARENT ARM TAPE SHA NEW_DIR".into()),
    }
    Ok(())
}
