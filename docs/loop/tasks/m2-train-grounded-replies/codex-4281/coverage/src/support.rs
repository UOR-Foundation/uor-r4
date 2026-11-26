use std::collections::{hash_map::Entry, HashMap, HashSet};

use serde_json::{json, Value};
use uor_r4_integer::role_action::instruction::learned::{point_distance, Point};

use crate::Result;

pub type Triple = [usize; 3];

#[derive(Clone, Debug, Eq, Hash, PartialEq)]
pub struct Signature {
    points: Vec<usize>,
    triples: Vec<Triple>,
    gold: usize,
}

/// Compact only unused occurrence indices, in first-candidate encounter order,
/// as the AOT fitter does. Equal coordinates keep separate compact indices.
pub fn signature(points: &[usize], candidates: &[Triple], gold: usize) -> Result<Signature> {
    if candidates.len() < 2 || gold >= candidates.len() {
        return Err("missing exact gold or rival".into());
    }
    let mut occurrences = HashMap::new();
    let mut distinct = HashSet::new();
    let mut compact = Vec::new();
    let mut triples = Vec::with_capacity(candidates.len());
    for &triple in candidates {
        let [a, e, r] = triple;
        if a == e || a == r || e == r || !distinct.insert(triple) {
            return Err("duplicate or internally repeated occurrence tuple".into());
        }
        let mut indices = [0; 3];
        for (out, index) in indices.iter_mut().zip(triple) {
            let point = *points.get(index).ok_or("invalid occurrence index")?;
            let next = compact.len();
            *out = *occurrences.entry(index).or_insert_with(|| {
                compact.push(point);
                next
            });
        }
        triples.push(indices);
    }
    Ok(Signature {
        points: compact,
        triples,
        gold,
    })
}

#[derive(Default)]
pub struct Coordinates {
    ids: HashMap<Point, usize>,
    pub values: Vec<Point>,
}

impl Coordinates {
    pub fn intern(&mut self, point: Point) -> usize {
        match self.ids.entry(point) {
            Entry::Occupied(hit) => *hit.get(),
            Entry::Vacant(slot) => {
                let id = self.values.len();
                self.values.push(point);
                slot.insert(id);
                id
            }
        }
    }
}

#[derive(Default)]
pub struct Support {
    pub pairs: HashSet<[Signature; 2]>,
    pub rows: usize,
    pub comparisons: HashSet<Signature>,
    pub gold: HashSet<Triple>,
    pub candidates: HashSet<Triple>,
    pub heads: [HashSet<usize>; 3],
    pub candidate_heads: [HashSet<usize>; 3],
}

impl Support {
    pub fn observe(&mut self, comparison: &Signature) {
        self.rows += 1;
        self.comparisons.insert(comparison.clone());
        for (ordinal, &indices) in comparison.triples.iter().enumerate() {
            let points = indices.map(|index| comparison.points[index]);
            self.candidates.insert(points);
            for (head, point) in points.into_iter().enumerate() {
                self.candidate_heads[head].insert(point);
            }
            if ordinal == comparison.gold {
                self.gold.insert(points);
                for (head, point) in points.into_iter().enumerate() {
                    self.heads[head].insert(point);
                }
            }
        }
    }

    pub fn counts(&self) -> Value {
        json!({
            "rows": self.rows,
            "pair_signatures": self.pairs.len(),
            "comparisons": self.comparisons.len(),
            "gold_triples": self.gold.len(),
            "candidate_triples": self.candidates.len(),
            "gold_points_by_head": self.heads.each_ref().map(HashSet::len),
            "candidate_points_by_head": self.candidate_heads.each_ref().map(HashSet::len)
        })
    }
}

#[derive(Default)]
pub struct Coverage {
    rows: usize,
    seen_exact_gold: usize,
    seen_any_candidate: usize,
    seen_gold_heads: [usize; 3],
    seen_candidate_heads: [usize; 3],
    novel_gold_head_count: [usize; 4],
    novel_candidate_head_count: [usize; 4],
    nearest_training_gold: [Vec<u32>; 3],
    baseline_prototype: [Vec<u32>; 3],
}

impl Coverage {
    pub fn observe(
        &mut self,
        points: Triple,
        baseline: [u32; 3],
        train: &Support,
        coordinates: &Coordinates,
    ) -> Result<()> {
        self.rows += 1;
        self.seen_exact_gold += usize::from(train.gold.contains(&points));
        self.seen_any_candidate += usize::from(train.candidates.contains(&points));
        let mut novel_gold = 0;
        let mut novel_candidate = 0;
        for (head, p) in points.into_iter().enumerate() {
            let seen_gold = train.heads[head].contains(&p);
            let seen_candidate = train.candidate_heads[head].contains(&p);
            self.seen_gold_heads[head] += usize::from(seen_gold);
            self.seen_candidate_heads[head] += usize::from(seen_candidate);
            novel_gold += usize::from(!seen_gold);
            novel_candidate += usize::from(!seen_candidate);
            let distance = train.heads[head]
                .iter()
                .map(|&other| point_distance(&coordinates.values[p], &coordinates.values[other]))
                .min()
                .ok_or("empty corresponding TRAIN head")?;
            if (distance == 0) != seen_gold {
                return Err(
                    "zero-distance TRAIN point differs from exact geometry membership".into(),
                );
            }
            self.nearest_training_gold[head].push(distance);
            self.baseline_prototype[head].push(baseline[head]);
        }
        self.novel_gold_head_count[novel_gold] += 1;
        self.novel_candidate_head_count[novel_candidate] += 1;
        Ok(())
    }

    pub fn report(&self) -> Value {
        json!({
            "rows": self.rows,
            "seen_as_ordered_train_gold_triple": self.seen_exact_gold,
            "seen_as_ordered_train_candidate_triple": self.seen_any_candidate,
            "seen_as_train_gold_point_by_head": self.seen_gold_heads,
            "seen_as_train_candidate_point_by_head": self.seen_candidate_heads,
            "rows_with_0_1_2_3_unseen_train_gold_heads": self.novel_gold_head_count,
            "rows_with_0_1_2_3_unseen_train_candidate_heads": self.novel_candidate_head_count,
            "nearest_train_gold_distance_by_head": self.nearest_training_gold.each_ref().map(stats),
            "nearest_baseline_prototype_distance_by_head": self.baseline_prototype.each_ref().map(stats)
        })
    }
}

fn stats(values: &Vec<u32>) -> Value {
    if values.is_empty() {
        return Value::Null;
    }
    let mut sorted = values.clone();
    sorted.sort_unstable();
    let middle = sorted.len() / 2;
    json!({
        "zero": sorted.iter().filter(|&&x| x == 0).count(),
        "min": sorted[0],
        "lower_median": sorted[(sorted.len() - 1) / 2],
        "upper_median": sorted[middle],
        "max": sorted[sorted.len() - 1]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_positive_reversed_and_duplicate_coordinates() {
        let mut keys = Coordinates::default();
        let [a, e, r] = [1, 2, 3].map(|i| keys.intern([[i; 32]; 3]));
        assert_eq!(keys.intern([[1; 32]; 3]), a);
        let points = [a, e, r, a];
        let ordered = [[0, 1, 2], [1, 0, 2], [3, 1, 2]];
        let actual = signature(&points, &ordered, 0).unwrap();
        let reversed = signature(&points, &ordered, 1).unwrap();
        let duplicate_geometry_wrong_address = signature(&points, &ordered, 2).unwrap();
        assert_ne!(actual, reversed);
        assert_ne!(actual, duplicate_geometry_wrong_address);
        assert_eq!(actual.points, [a, e, r, a]);
        assert!(signature(&points, &[ordered[0], ordered[0]], 0).is_err());
        let mut train = Support::default();
        train.observe(&actual);
        assert_eq!(train.gold, HashSet::from([[a, e, r]]));
        assert_eq!(train.candidates.len(), 2);
        assert!(train.candidates.contains(&[e, a, r]));
        let mut covered = Coverage::default();
        covered.observe([a, e, r], [0; 3], &train, &keys).unwrap();
        covered
            .observe([e, a, r], [1, 1, 0], &train, &keys)
            .unwrap();
        assert_eq!(covered.seen_exact_gold, 1);
        assert_eq!(covered.seen_any_candidate, 2);
        assert_eq!(covered.novel_gold_head_count, [1, 0, 1, 0]);
        assert_eq!(covered.novel_candidate_head_count, [2, 0, 0, 0]);
    }
}
