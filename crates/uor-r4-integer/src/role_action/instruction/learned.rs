//! Source-addressed integer instruction induction. The frozen heads contain
//! only observed Cl(0,6) coordinates and class slots.
mod query;

pub use query::{ActionPoint, Occurrence, Query, ScopePoint, TokenSpan};

use super::{
    bound::{Fields, FirstRole, Pending, Scope, Span},
    feature_distance, Feature,
};
use crate::{
    invalid,
    role_action::{read_feature, read_u32, write_feature, write_u32, Turn},
    Result,
};
use serde::Serialize;
use uor_r4_tokenizer::ByteBpeTokenizer;

pub type Point = [Feature; 3];
pub const HEADS: usize = 7;
pub const MAX_PROTOTYPES: usize = 32;
const DISTANCE_NONE: u32 = u32::MAX;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SelectionStatus {
    Supplied,
    Chosen,
    Tied,
    NoWitness,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Selection {
    pub status: SelectionStatus,
    pub distance: Option<u32>,
    pub margin: Option<u32>,
    pub witnesses: [Option<Occurrence>; 3],
}

impl Selection {
    pub fn supplied() -> Self {
        Self::empty(SelectionStatus::Supplied)
    }

    pub fn missing() -> Self {
        Self::empty(SelectionStatus::NoWitness)
    }

    fn empty(status: SelectionStatus) -> Self {
        Self {
            status,
            distance: None,
            margin: None,
            witnesses: [None; 3],
        }
    }

    fn of<T: Copy>(rank: &Rank<T>, witness: impl Fn(T) -> [Option<Occurrence>; 3]) -> Self {
        let Some((best, distance)) = rank.best else {
            return Self::missing();
        };
        let chosen = distance != rank.rival;
        Self {
            status: if chosen {
                SelectionStatus::Chosen
            } else {
                SelectionStatus::Tied
            },
            distance: Some(distance),
            margin: (rank.rival != DISTANCE_NONE).then(|| rank.rival - distance),
            witnesses: if chosen { witness(best) } else { [None; 3] },
        }
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Controls {
    pub scope: Option<Scope>,
    pub first_role: Option<FirstRole>,
    pub pending: Option<Pending>,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
pub struct Inquiry {
    pub fields: Option<Fields>,
    pub scope: Option<Scope>,
    pub first_role: Option<FirstRole>,
    pub pending: Option<Pending>,
    pub structurally_present: bool,
    pub selections: [Selection; 3],
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Learned {
    banks: [Vec<Point>; HEADS],
}

impl Learned {
    pub fn new(banks: [Vec<Point>; HEADS]) -> Result<Self> {
        let result = Self { banks };
        result.validate()?;
        Ok(result)
    }

    pub fn validate(&self) -> Result<()> {
        for (head, bank) in self.banks.iter().enumerate() {
            let maximum = if head < 3 { 24 } else { 64 };
            if bank.is_empty()
                || bank.len() > MAX_PROTOTYPES
                || bank
                    .iter()
                    .flatten()
                    .flatten()
                    .any(|v| v.unsigned_abs() > maximum)
                || bank
                    .iter()
                    .enumerate()
                    .any(|(i, point)| bank[..i].contains(point))
            {
                return Err(invalid("invalid instruction induction bank"));
            }
        }
        Ok(())
    }

    pub fn write(&self, bytes: &mut Vec<u8>) {
        for bank in &self.banks {
            write_u32(bytes, [bank.len() as u32]);
            for point in bank {
                for &projection in point {
                    write_feature(bytes, projection);
                }
            }
        }
    }

    pub fn read(bytes: &mut &[u8]) -> Result<Self> {
        let mut banks = std::array::from_fn(|_| Vec::new());
        for bank in &mut banks {
            let count = read_u32(bytes)? as usize;
            if !(1..=MAX_PROTOTYPES).contains(&count) {
                return Err(invalid("instruction induction bank exceeds bounds"));
            }
            bank.reserve_exact(count);
            for _ in 0..count {
                bank.push([
                    read_feature(bytes)?,
                    read_feature(bytes)?,
                    read_feature(bytes)?,
                ]);
            }
        }
        Self::new(banks)
    }

    pub fn infer(
        &self,
        turn: &Turn<'_>,
        signatures: &[[u32; 2]],
        roots: &[u32],
        tokenizer: &ByteBpeTokenizer,
        controls: Controls,
    ) -> Result<Inquiry> {
        let Some(query) = Query::new(turn, signatures, roots, tokenizer)? else {
            return Ok(Inquiry {
                fields: None,
                scope: controls.scope,
                first_role: controls.first_role,
                pending: controls.pending,
                structurally_present: controls.scope.is_some(),
                selections: [
                    supplied_or_missing(controls.scope),
                    supplied_or_missing(controls.first_role),
                    supplied_or_missing(controls.pending),
                ],
            });
        };
        self.infer_query(&query, controls)
    }

    pub fn infer_query(&self, query: &Query<'_>, controls: Controls) -> Result<Inquiry> {
        let (scope, scope_selection, structurally_present) = match controls.scope {
            Some(scope) => (Some(scope), Selection::supplied(), true),
            None => self.select_scope(query),
        };
        let Some(scope) = scope else {
            return Ok(Inquiry {
                fields: None,
                scope: None,
                first_role: controls.first_role,
                pending: controls.pending,
                structurally_present,
                selections: [
                    scope_selection,
                    supplied_or_missing(controls.first_role),
                    supplied_or_missing(controls.pending),
                ],
            });
        };
        let actions = query.action_candidates(scope.referenced)?;
        let (first_role, role_selection) = match controls.first_role {
            Some(role) => (Some(role), Selection::supplied()),
            None => {
                let (index, selection) = self.select_action(&actions, 3);
                (
                    index.map(|index| {
                        if index == 0 {
                            FirstRole::Home
                        } else {
                            FirstRole::Job
                        }
                    }),
                    selection,
                )
            }
        };
        let (pending, pending_selection) = match controls.pending {
            Some(pending) => (Some(pending), Selection::supplied()),
            None => {
                let (index, selection) = self.select_action(&actions, 5);
                (
                    index.map(|index| {
                        if index == 0 {
                            Pending::Stop
                        } else {
                            Pending::Continue
                        }
                    }),
                    selection,
                )
            }
        };
        Ok(Inquiry {
            scope: Some(scope),
            first_role,
            pending,
            fields: first_role.zip(pending).map(|(first_role, pending)| Fields {
                scope,
                first_role,
                pending,
            }),
            structurally_present,
            selections: [scope_selection, role_selection, pending_selection],
        })
    }

    pub fn distance(&self, head: usize, point: &Point) -> Option<u32> {
        self.banks
            .get(head)?
            .iter()
            .map(|p| point_distance(point, p))
            .min()
    }

    fn select_scope(&self, query: &Query<'_>) -> (Option<Scope>, Selection, bool) {
        let points = query.scope_candidates();
        let distances: Vec<[u32; 3]> = points
            .iter()
            .map(|candidate| {
                std::array::from_fn(|head| {
                    self.distance(head, &candidate.point)
                        .unwrap_or(DISTANCE_NONE)
                })
            })
            .collect();
        let mut ranking = Rank::new();
        query.scope_triples(|a, e, r| {
            let distance = distances[a][0] + distances[e][1] + distances[r][2];
            ranking.observe([a, e, r], distance);
        });
        let picked = ranking
            .choice()
            .map(|[affirmed, excluded, referenced]| Scope {
                affirmed: points[affirmed].source.bytes,
                excluded: points[excluded].source.bytes,
                referenced: points[referenced].source.bytes,
            });
        let selection = Selection::of(&ranking, |indices| indices.map(|i| Some(points[i].source)));
        (picked, selection, ranking.best.is_some())
    }

    fn select_action(&self, candidates: &[ActionPoint], head: usize) -> (Option<usize>, Selection) {
        let mut ranking = Rank::new();
        for target in 0..2 {
            if let Some((index, distance)) = candidates
                .iter()
                .enumerate()
                .filter_map(|(index, candidate)| {
                    self.distance(head + target, &candidate.point)
                        .map(|d| (index, d))
                })
                .min_by_key(|&(_, distance)| distance)
            {
                ranking.observe((target, index), distance);
            }
        }
        (
            ranking.choice().map(|(target, _)| target),
            Selection::of(&ranking, |(_, index)| {
                [Some(candidates[index].source), None, None]
            }),
        )
    }
}

fn supplied_or_missing<T>(supplied: Option<T>) -> Selection {
    if supplied.is_some() {
        Selection::supplied()
    } else {
        Selection::missing()
    }
}

pub fn point_distance(left: &Point, right: &Point) -> u32 {
    // Give each of the three sparse projections one equally weighted distance.
    left.iter()
        .zip(right)
        .map(|(a, b)| feature_distance(a, b))
        .sum()
}

struct Rank<T> {
    best: Option<(T, u32)>,
    rival: u32,
}

impl<T: Copy> Rank<T> {
    fn new() -> Self {
        Self {
            best: None,
            rival: DISTANCE_NONE,
        }
    }

    fn observe(&mut self, candidate: T, distance: u32) {
        if let Some((_, current)) = self.best {
            if distance >= current {
                self.rival = self.rival.min(distance);
                return;
            }
            self.rival = current;
        }
        self.best = Some((candidate, distance));
    }

    fn choice(&self) -> Option<T> {
        let (value, distance) = self.best?;
        (distance < self.rival).then_some(value)
    }
}
