//! Membership checks on the retained keys of a packed exact-suffix table.

#[allow(dead_code)]
#[path = "../../../../../../../crates/uor-r4-discrete/src/exact_suffix_table.rs"]
mod format;

use format::{ids, width, Table, MAX_ORDER, ORDERS};

pub struct Keys {
    unconditional: bool,
    // Each positive-order tier stores consecutive sorted keys without winner fields.
    tiers: [Vec<u16>; ORDERS.len()],
}

pub struct Outcome {
    pub shared: usize,
    pub depth_a: usize,
    pub depth_b: usize,
    pub same_entry: bool,
    pub all_continuations: bool,
}

pub fn open(bytes: &[u8]) -> Result<Keys, Box<dyn std::error::Error>> {
    let table = Table::open(bytes, None)?;
    let tiers = std::array::from_fn(|index| {
        let order = ORDERS[index];
        table.tiers[index]
            .chunks_exact(width(order))
            .flat_map(|record| ids(&record[..2 * order]))
            .collect()
    });
    Ok(Keys {
        unconditional: !table.tiers[0].is_empty(),
        tiers,
    })
}

impl Keys {
    pub fn classify(&self, a: &[u16], b: &[u16]) -> Outcome {
        let shared = a
            .iter()
            .rev()
            .zip(b.iter().rev())
            .take_while(|(a, b)| a == b)
            .count();
        let depth_a = self.entry_depth(a);
        let depth_b = self.entry_depth(b);
        Outcome {
            shared,
            depth_a: depth_a.unwrap_or(0),
            depth_b: depth_b.unwrap_or(0),
            same_entry: depth_a.is_some_and(|depth| depth_b == Some(depth) && depth <= shared),
            // Any differing future key must retain more than `shared` IDs from the
            // original history. Everything appended to the histories is common.
            all_continuations: !self.has_reachable_differing_key(a, shared)
                && !self.has_reachable_differing_key(b, shared),
        }
    }

    fn entry_depth(&self, history: &[u16]) -> Option<usize> {
        for (index, &order) in ORDERS.iter().enumerate().skip(1).rev() {
            if order <= history.len()
                && self.tier_has_prefix(index, &history[history.len() - order..])
            {
                return Some(order);
            }
        }
        self.unconditional.then_some(0)
    }

    fn has_reachable_differing_key(&self, history: &[u16], shared: usize) -> bool {
        if shared >= MAX_ORDER {
            return false;
        }
        for (index, &order) in ORDERS.iter().enumerate().skip(1) {
            for len in shared + 1..=order.min(history.len()) {
                if self.tier_has_prefix(index, &history[history.len() - len..]) {
                    return true;
                }
            }
        }
        false
    }

    fn tier_has_prefix(&self, index: usize, prefix: &[u16]) -> bool {
        let order = ORDERS[index];
        let keys = &self.tiers[index];
        let mut low = 0;
        let mut high = keys.len() / order;
        while low < high {
            let mid = low + (high - low) / 2;
            let start = mid * order;
            match keys[start..start + prefix.len()].cmp(prefix) {
                std::cmp::Ordering::Less => low = mid + 1,
                std::cmp::Ordering::Greater => high = mid,
                std::cmp::Ordering::Equal => return true,
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use format::{HEADER_BYTES, MAGIC};

    fn packed(keys: &[Vec<u16>]) -> Vec<u8> {
        let mut bytes = MAGIC.to_vec();
        for order in ORDERS {
            let count = keys.iter().filter(|key| key.len() == order).count();
            bytes.extend_from_slice(&(count as u64).to_le_bytes());
        }
        for order in ORDERS {
            for key in keys.iter().filter(|key| key.len() == order) {
                for &id in key {
                    bytes.extend_from_slice(&id.to_le_bytes());
                }
                bytes.extend_from_slice(&1u16.to_le_bytes());
                bytes.extend_from_slice(&1u64.to_le_bytes());
            }
        }
        bytes
    }

    #[test]
    fn equal_first_read_can_reach_different_keys_on_the_next_append() {
        let keys = open(&packed(&[vec![], vec![3], vec![4, 7, 3, 2]])).unwrap();
        let entry = keys.classify(&[4, 7, 3], &[5, 7, 3]);
        assert_eq!((entry.shared, entry.depth_a, entry.depth_b), (2, 1, 1));
        assert!(entry.same_entry);
        assert!(!entry.all_continuations);

        let after_append = keys.classify(&[4, 7, 3, 2], &[5, 7, 3, 2]);
        assert_eq!((after_append.depth_a, after_append.depth_b), (4, 0));
        assert!(!after_append.same_entry);
    }

    fn words(max_len: usize) -> Vec<Vec<u16>> {
        (0..=max_len)
            .flat_map(|len| {
                (0..1 << len)
                    .map(move |bits| (0..len).map(|shift| ((bits >> shift) & 1) as u16).collect())
            })
            .collect()
    }

    fn longest_key<'a>(keys: &'a [Vec<u16>], history: &[u16]) -> Option<&'a [u16]> {
        keys.iter()
            .filter(|key| history.ends_with(key))
            .max_by_key(|key| key.len())
            .map(Vec::as_slice)
    }

    #[test]
    fn exhaustive_small_tables_agree_with_concrete_continuations() {
        let candidates = words(2);
        let histories = words(3);
        for mask in 0..1 << (candidates.len() - 1) {
            let mut retained = vec![vec![]];
            for (index, key) in candidates.iter().skip(1).enumerate() {
                if mask & (1 << index) != 0 {
                    retained.push(key.clone());
                }
            }
            retained.sort();
            let keys = open(&packed(&retained)).unwrap();
            for a in &histories {
                for b in &histories {
                    let outcome = keys.classify(a, b);
                    let a_key = longest_key(&retained, a);
                    let b_key = longest_key(&retained, b);
                    assert_eq!(outcome.depth_a, a_key.unwrap().len());
                    assert_eq!(outcome.depth_b, b_key.unwrap().len());
                    assert_eq!(outcome.same_entry, a_key == b_key);
                    let equal_for_all = candidates.iter().all(|common| {
                        longest_key(&retained, &[a.as_slice(), common].concat())
                            == longest_key(&retained, &[b.as_slice(), common].concat())
                    });
                    assert_eq!(
                        outcome.all_continuations, equal_for_all,
                        "{retained:?} {a:?} {b:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn handles_empty_and_beyond_max_order() {
        let empty = open(&packed(&[])).unwrap().classify(&[1], &[]);
        assert!(!empty.same_entry);
        assert!(empty.all_continuations);

        let tail = vec![256; MAX_ORDER];
        let keys = open(&packed(&[vec![], vec![255], vec![256], tail.clone()])).unwrap();
        let fallback = keys.classify(&[4], &[5]);
        assert_eq!(
            (fallback.shared, fallback.depth_a, fallback.depth_b),
            (0, 0, 0)
        );
        assert!(fallback.same_entry && fallback.all_continuations);
        let common = [tail.as_slice(), &[256]].concat();
        let long = keys.classify(
            &[&[1], common.as_slice()].concat(),
            &[&[2], common.as_slice()].concat(),
        );
        assert_eq!((long.shared, long.depth_a, long.depth_b), (65, 64, 64));
        assert!(long.same_entry && long.all_continuations);
        let different = keys.classify(&tail, &[&[255], &tail[1..]].concat());
        assert_eq!(
            (different.shared, different.depth_a, different.depth_b),
            (63, 64, 1)
        );
        assert!(!different.same_entry && !different.all_continuations);
    }

    #[test]
    fn rejects_invalid_headers_tiers_keys_and_extents() {
        let valid = packed(&[vec![], vec![255], vec![256]]);
        assert!(open(&valid).is_ok());
        let mut wrong_magic = valid.clone();
        wrong_magic[0] = b'X';
        let mut overrun = valid.clone();
        overrun[16..24].copy_from_slice(&u64::MAX.to_le_bytes());
        let mut trailing = valid.clone();
        trailing.push(0);
        let mut zero_support = valid.clone();
        zero_support[HEADER_BYTES + 2..HEADER_BYTES + 10].fill(0);
        for invalid in [
            wrong_magic,
            overrun,
            trailing,
            zero_support,
            valid[..HEADER_BYTES - 1].to_vec(),
            valid[..valid.len() - 1].to_vec(),
            packed(&[vec![1]]),
            packed(&[vec![], vec![]]),
            packed(&[vec![], vec![1], vec![1]]),
            packed(&[vec![], vec![256], vec![255]]),
        ] {
            assert!(open(&invalid).is_err());
        }
    }
}
