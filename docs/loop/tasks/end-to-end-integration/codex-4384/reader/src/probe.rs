use serde::Serialize;
use uor_r4_native_vector::{
    q31_coordinate_admitted, q31_read_address, Q31FirstPickRead, Q31ReadOutput,
    MAX_Q31_BATCH_ITEMS, MAX_Q31_READ_WIDTH,
};

use crate::contract::Result;

pub const ADDRESS_WORDS: usize = 16;
// Each lane includes at most width / 16 saturated Q31 values. The maximum
// distance across 16 lanes is therefore width * 2^32, safely exact in JSON.
const MAX_DISTANCE: u64 = (MAX_Q31_READ_WIDTH as u64) << 32;

#[derive(Clone, Copy)]
pub struct Occurrence {
    pub prefix_index: usize,
    pub token_id: u16,
}

pub struct Probe {
    pub query_prefix_index: usize,
    pub sites: Vec<Occurrence>,
    pub stream: Vec<i64>,
    pub width: usize,
}

#[derive(Debug, PartialEq, Eq)]
pub struct Replay {
    pub query_words: Vec<i64>,
    pub key_words: Vec<i64>,
    pub distances: Vec<u64>,
    pub read: Q31ReadOutput,
}

impl Probe {
    pub fn new(
        query_prefix_index: usize,
        sites: Vec<Occurrence>,
        stream: Vec<i64>,
        width: usize,
    ) -> Result<Self> {
        let rows = sites
            .len()
            .checked_add(1)
            .ok_or("read row count overflow")?;
        if sites.is_empty()
            || rows > MAX_Q31_BATCH_ITEMS
            || width == 0
            || width > MAX_Q31_READ_WIDTH
            || !width.is_multiple_of(ADDRESS_WORDS)
            || rows.checked_mul(width) != Some(stream.len())
            || !stream.iter().copied().all(q31_coordinate_admitted)
            || sites
                .iter()
                .any(|site| site.prefix_index >= query_prefix_index)
            || !sites
                .windows(2)
                .all(|pair| pair[0].prefix_index < pair[1].prefix_index)
        {
            return Err("invalid positive-only read window, chronology or state range".into());
        }
        Ok(Self {
            query_prefix_index,
            sites,
            stream,
            width,
        })
    }

    pub fn validate_read(&self, read: &Q31FirstPickRead) -> Result<()> {
        if read.width() != self.width
            || read.gain_shift() != 0
            || read.weights().iter().any(|&value| value != 0)
        {
            return Err("expected the frozen positive-only zero-payload reader".into());
        }
        Ok(())
    }

    pub fn portable(&self, read: &Q31FirstPickRead) -> Result<Replay> {
        self.validate_read(read)?;
        let query = self.fold(read.query_gates())?;
        let key = self.fold(read.key_gates())?;
        let distances = key
            .iter()
            .take(self.sites.len())
            .map(|address| distance(&query[self.sites.len()], address))
            .collect();
        let rows = self.sites.len() + 1;
        Ok(Replay {
            query_words: query.into_flattened(),
            key_words: key.into_flattened(),
            distances,
            read: read.apply(&self.stream, &vec![0; rows], &vec![0; self.width], 1, rows)?,
        })
    }

    fn fold(&self, gates: &[[i64; 4]]) -> Result<Vec<[i64; ADDRESS_WORDS]>> {
        self.stream
            .chunks_exact(self.width)
            .map(|row| Ok(q31_read_address(gates, row)?))
            .collect()
    }

    pub fn check(&self, device: &Replay, portable: &Replay) -> Result<u32> {
        if device.query_words != portable.query_words || device.key_words != portable.key_words {
            return Err("physical and portable folded address words differ".into());
        }
        if device.distances != portable.distances {
            return Err("physical and portable candidate distances differ".into());
        }
        if device.read != portable.read || device.read.out != self.stream {
            return Err("stock physical and portable pick/output words differ".into());
        }
        if device.distances.len() != self.sites.len() {
            return Err("incomplete distance output".into());
        }
        let pick = latest_pick(&device.distances)?;
        if device.read.picks.last().copied() != Some(pick) {
            return Err("distance rank disagrees with the stock latest-position election".into());
        }
        Ok(pick)
    }

    pub fn scored(&self, replay: &Replay) -> Vec<Candidate> {
        self.sites
            .iter()
            .zip(&replay.distances)
            .enumerate()
            .map(|(index, (site, &distance))| Candidate {
                ordinal: index + 1,
                prefix_index: site.prefix_index,
                role: "user",
                token_id: site.token_id,
                distance,
            })
            .collect()
    }
}

fn distance(a: &[i64; ADDRESS_WORDS], b: &[i64; ADDRESS_WORDS]) -> u64 {
    a.iter().zip(b).map(|(&x, &y)| x.abs_diff(y)).sum()
}

pub fn latest_pick(distances: &[u64]) -> Result<u32> {
    let mut best = None;
    let mut limit = MAX_DISTANCE;
    for (index, &distance) in distances.iter().enumerate() {
        if distance > MAX_DISTANCE {
            return Err("candidate distance exceeds the native coordinate bound".into());
        }
        if distance <= limit {
            best = Some(index + 1);
            limit = distance;
        }
    }
    Ok(u32::try_from(
        best.ok_or("no physical candidate distance")?,
    )?)
}

#[derive(Serialize)]
pub struct Candidate {
    pub ordinal: usize,
    pub prefix_index: usize,
    pub role: &'static str,
    pub token_id: u16,
    pub distance: u64,
}
