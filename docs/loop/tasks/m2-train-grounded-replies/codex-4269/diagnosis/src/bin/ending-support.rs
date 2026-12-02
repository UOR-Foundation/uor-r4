//! Compare archived native width-three windows within matched horizon pairs.
use std::{
    collections::{BTreeMap, BTreeSet},
    error::Error,
    fs,
    io::{Cursor, Read},
};

use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Window = [u8; 64];

fn word(input: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn main() -> Result<()> {
    let [packet, ids, reference]: [String; 3] = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: ending-support ENDING_PACKET ROW_IDS REFERENCE")?;
    let ids: Vec<String> = serde_json::from_slice(&fs::read(ids)?)?;
    let reference: Vec<Value> = serde_json::from_slice(&fs::read(reference)?)?;
    let bytes = fs::read(packet)?;
    let mut packet = Cursor::new(&bytes);
    if word(&mut packet)? as usize != ids.len() {
        return Err("ending projection and ID counts differ".into());
    }
    let mut windows = BTreeMap::new();
    for id in &ids {
        if [word(&mut packet)?, word(&mut packet)?, word(&mut packet)?] != [u32::MAX, u32::MAX, 0] {
            return Err("expected label-masked ending row".into());
        }
        let count = word(&mut packet)? as usize;
        if count > 126 {
            return Err("invalid width-three native projection length".into());
        }
        let mut row = vec![[0_u8; 64]; count];
        for window in &mut row {
            packet.read_exact(window)?;
        }
        if windows.insert(id.as_str(), row).is_some() {
            return Err("duplicate projection ID".into());
        }
    }
    if packet.position() as usize != bytes.len() {
        return Err("trailing projection bytes".into());
    }
    let mut pairs = BTreeMap::<&str, Vec<(&str, &str, &[Window])>>::new();
    for row in &reference {
        let Some(pair) = row["pair"].as_str() else {
            continue;
        };
        let id = row["id"].as_str().ok_or("missing reference ID")?;
        let family = row["family"].as_str().ok_or("missing family")?;
        let label = row["completion"].as_str().ok_or("missing ending label")?;
        let windows = windows
            .get(id)
            .ok_or("paired row absent from masked packet")?;
        pairs
            .entry(pair)
            .or_default()
            .push((family, label, windows));
    }
    let mut summary = BTreeMap::<&str, [[usize; 4]; 4]>::new();
    for rows in pairs.values() {
        let [(family, label_a, a), (other, label_b, b)] = rows.as_slice() else {
            return Err("expected exactly two horizon members".into());
        };
        if family != other
            || !matches!(
                (*label_a, *label_b),
                ("stop", "home" | "job") | ("home" | "job", "stop")
            )
        {
            return Err("expected opposite horizons within one family".into());
        }
        let family_counts = summary.entry(family).or_default();
        family_counts[3][0] += 1;
        if a.len() != b.len() {
            continue;
        }
        family_counts[3][1] += 1;
        let n = a.len();
        let k = (n / 2).min(8);
        for (counts, range) in family_counts.iter_mut().zip([n - k..n, 0..k, 0..n]) {
            counts[0] += usize::from(a[range.clone()] != b[range.clone()]);
            let mut sorted_a = a[range.clone()].to_vec();
            let mut sorted_b = b[range].to_vec();
            sorted_a.sort_unstable();
            sorted_b.sort_unstable();
            counts[1] += usize::from(sorted_a != sorted_b);
            let set_a = sorted_a.iter().collect::<BTreeSet<_>>();
            let set_b = sorted_b.iter().collect::<BTreeSet<_>>();
            counts[2] += usize::from(set_a != set_b);
        }
    }
    let render = |stats: [[usize; 4]; 4]| {
        let [right, left, all, pairs] = stats;
        let scope = |[positions, multiset, unique_set, _]: [usize; 4]| {
            json!({
                "differing_at_same_offset":positions,
                "different_multiset":multiset,
                "permutation_only":positions-multiset,
                "different_unique_set":unique_set,
                "multiplicity_only":multiset-unique_set
            })
        };
        json!({"pairs":pairs[0], "equal_length":pairs[1], "right":scope(right), "left":scope(left), "all":scope(all)})
    };
    let mut all = [[0; 4]; 4];
    for stats in summary.values() {
        for (total, values) in all.iter_mut().flatten().zip(stats.iter().flatten()) {
            *total += values;
        }
    }
    let families = summary
        .into_iter()
        .map(|(family, stats)| (family, render(stats)))
        .collect::<BTreeMap<_, _>>();
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"aggregate":render(all),"families":families}))?
    );
    Ok(())
}
