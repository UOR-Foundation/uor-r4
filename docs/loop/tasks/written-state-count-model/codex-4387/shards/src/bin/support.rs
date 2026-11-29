//! TRAIN-only capacity census. Stores distinct eligible contexts, never successors.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::HashSet, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const HEADER: usize = 80;
const BUDGET: usize = 20_395_534;
const WIDTHS: [usize; 9] = [10, 12, 14, 18, 26, 42, 58, 74, 138];

struct Census {
    keys: [HashSet<Box<[u16]>>; 9],
    limits: [usize; 9],
}

impl Census {
    fn new(limits: [usize; 9]) -> Self {
        Self {
            keys: Default::default(),
            limits,
        }
    }

    fn observe(&mut self, bytes: &[u8], halo: usize) -> Result<()> {
        if bytes.len() % 4 != 0 || bytes.len() < 4 || bytes[2] != 1 || halo >= bytes.len() / 4 {
            return Err("invalid shard framing".into());
        }
        let mut depth = 0;
        // Duplicating the ring gives each preceding suffix as a contiguous slice.
        let mut history = [0u16; 128];
        let mut open: Vec<usize> = (0..ORDERS.len())
            .filter(|&i| self.keys[i].len() < self.limits[i])
            .collect();
        for (index, row) in bytes.chunks_exact(4).enumerate() {
            let [lo, hi, reset, mask] = [row[0], row[1], row[2], row[3]];
            if reset > 1 || mask > 1 || (mask != 0 && (index < halo || reset != 0)) {
                return Err(format!("invalid reset or target mask at row {index}").into());
            }
            if reset == 1 {
                depth = 0;
            }
            let end = 64 + index % 64;
            if mask != 0 {
                open.retain(|&tier| {
                    let order = ORDERS[tier];
                    if order <= depth {
                        let key = &history[end - order..end];
                        if !self.keys[tier].contains(key) {
                            self.keys[tier].insert(key.into());
                        }
                    }
                    self.keys[tier].len() < self.limits[tier]
                });
            }
            let id = u16::from_le_bytes([lo, hi]);
            history[end] = id;
            history[end - 64] = id;
            depth = (depth + 1).min(64);
        }
        Ok(())
    }
}

// Physical codex-4380 merge/merge.cu Pack::offer and Pack::write.
fn tier_caps(budget: usize) -> [usize; 9] {
    let mut caps = WIDTHS.map(|width| (budget - HEADER) / width);
    caps[0] = 1;
    caps
}

fn pack(budget: usize, mut support: [usize; 9]) -> [usize; 9] {
    let caps = tier_caps(budget);
    for (n, cap) in support.iter_mut().zip(caps) {
        *n = (*n).min(cap);
    }
    let mut kept = [0; 9];
    kept[0] = support[0];
    let mut remaining = budget - HEADER - WIDTHS[0] * kept[0];
    let share = remaining / 8;
    for i in 1..ORDERS.len() {
        kept[i] = support[i].min(share / WIDTHS[i]);
        remaining -= kept[i] * WIDTHS[i];
    }
    for i in (1..ORDERS.len()).rev() {
        let added = (support[i] - kept[i]).min(remaining / WIDTHS[i]);
        kept[i] += added;
        remaining -= added * WIDTHS[i];
    }
    kept
}

fn size(kept: [usize; 9]) -> usize {
    HEADER
        + kept
            .into_iter()
            .zip(WIDTHS)
            .map(|(n, w)| n * w)
            .sum::<usize>()
}

fn exact_exchange(kept: [usize; 9], lower: [usize; 9], budget: usize) -> Option<[usize; 9]> {
    if size(kept) == budget {
        return Some(kept);
    }
    // First try one drop and one addition. If needed, allow two
    // additions. Preserve order-1 coverage and break ties by tier index.
    for added_count in [1, 2] {
        for drop in 2..ORDERS.len() {
            if kept[drop] == 0 {
                continue;
            }
            for first in 2..ORDERS.len() {
                let last = if added_count == 1 {
                    first + 1
                } else {
                    ORDERS.len()
                };
                for second in first..last {
                    let mut exact = kept;
                    exact[drop] -= 1;
                    exact[first] += 1;
                    if added_count == 2 {
                        exact[second] += 1;
                    }
                    if size(exact) == budget
                        && exact
                            .iter()
                            .zip(lower)
                            .all(|(n, available)| *n <= available)
                    {
                        return Some(exact);
                    }
                }
            }
        }
    }
    None
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn run(dir: &Path, inventory_pin: &str) -> Result<Value> {
    let complete: Value = serde_json::from_slice(&fs::read(dir.join("COMPLETE.json"))?)?;
    let tsv = fs::read(dir.join("shards.tsv"))?;
    let actual_pin = hash(&tsv);
    if actual_pin != inventory_pin || complete["inventory_sha256"].as_str() != Some(inventory_pin) {
        return Err(format!("inventory SHA-256 mismatch: {actual_pin}").into());
    }
    let share = (BUDGET - HEADER - WIDTHS[0]) / 8;
    // Twice the equal share is ample if it exceeds actual allocation. Test
    // that explicitly below. Order one stays uncensored throughout the scan.
    let mut limits = WIDTHS.map(|w| 2 * share / w + 1);
    limits[0] = 1;
    limits[1] = usize::MAX;
    let mut census = Census::new(limits);
    let mut names = HashSet::new();
    let mut rows = 0usize;
    for line in std::str::from_utf8(&tsv)?.lines().skip(1) {
        let mut fields = line.split('\t');
        let name = fields.next().ok_or("missing filename")?;
        let [_, _, halo, owned, end, sha] = std::array::from_fn(|_| fields.next().unwrap_or(""));
        let (halo, owned, end): (usize, usize, usize) =
            (halo.parse()?, owned.parse()?, end.parse()?);
        if name.contains('/')
            || !name.ends_with(".bin")
            || !names.insert(name)
            || halo > owned
            || owned >= end
        {
            return Err(format!("invalid shard inventory row: {name}").into());
        }
        let raw = fs::read(dir.join(name))?;
        let actual = hash(&raw);
        if raw.len() != 4 * (end - halo) || actual != sha {
            return Err(format!("{name}: size or SHA-256 mismatch ({actual})").into());
        }
        census
            .observe(&raw, owned - halo)
            .map_err(|e| format!("{name}: {e}"))?;
        rows += raw.len() / 4;
    }
    if names.len() != 1920
        || complete["shards"] != names.len()
        || complete["physical_rows_including_masked_prefixes"] != rows
    {
        return Err("verified shard count or row count disagrees with frozen inventory".into());
    }
    let observed = census.keys.each_ref().map(HashSet::len);
    let censored = std::array::from_fn::<_, 9, _>(|i| i > 1 && observed[i] == limits[i]);
    let kept = pack(BUDGET, observed);
    // Strict slack proves no censored tier binds either allocation pass. Hence
    // every possible unseen context count follows the same execution path.
    if (1..9).any(|i| censored[i] && observed[i] <= kept[i]) {
        return Err(
            format!("insufficient certified tier supply: {observed:?} for {kept:?}").into(),
        );
    }
    let exact = exact_exchange(kept, observed, BUDGET);
    Ok(json!({
        "method": "distinct eligible original-ID contexts, no successors",
        "inventory_sha256": actual_pin,
        "tape_sha256": complete["tape_sha256"],
        "shards_verified": names.len(),
        "bytes_verified": 4 * rows,
        "orders": ORDERS,
        "positive_contexts_observed": observed,
        "censored": censored,
        "physical_tier_caps": tier_caps(BUDGET),
        "widths": WIDTHS,
        "header_bytes": HEADER,
        "table_budget_bytes": BUDGET,
        "physical_fitter_rows": kept,
        "physical_fitter_table_bytes": size(kept),
        "physical_fitter_slack_bytes": BUDGET - size(kept),
        "exact_exchange_rows": exact,
        "exact_exchange_table_bytes": exact.map(size)
    }))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    let [dir, pin] = args.as_slice() else {
        return Err("usage: support VERIFIED_SHARD_DIRECTORY EXPECTED_INVENTORY_SHA256".into());
    };
    println!(
        "{}",
        serde_json::to_string_pretty(&run(Path::new(dir), pin.to_str().ok_or("invalid pin")?)?)?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn masked_halo_and_owned_history_enter_context_without_voting() {
        let rows = [
            [9, 0, 1, 0],
            [8, 0, 0, 0], // borrowed history
            [7, 0, 0, 1],
            [8, 0, 0, 0],
            [6, 0, 0, 1], // order 1 repeats key 8
            [0, 0, 1, 0],
            [5, 0, 0, 1], // reset cuts context, BOS enters history
        ];
        let mut census = Census::new([10; 9]);
        census.observe(rows.as_flattened(), 2).unwrap();
        assert_eq!(census.keys[0].len(), 1);
        assert_eq!(census.keys[1].len(), 2);
        assert!(census.keys[1].contains(&[0][..]));
        assert_eq!(census.keys[2].len(), 2);
        assert!(census.keys[2].contains(&[9, 8][..]));
        assert!(census.keys[2].contains(&[7, 8][..]));
        assert!(census.keys[3].contains(&[9, 8, 7, 8][..]));
    }
}
