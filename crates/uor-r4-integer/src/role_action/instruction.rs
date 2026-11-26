//! Bounded Cl(0,6) instruction reads over the unchanged joint writer.
pub mod bound;
pub mod ending_locator;
pub mod learned;
use super::{
    clause_relation, window_pair,
    window_policy::{Entry, WindowPolicy},
};
use serde::{Deserialize, Serialize};

use super::{
    read_feature, read_u32, write_feature, write_u32, Action, Candidate, Key, Reader, State, Step,
    COPY,
};
use crate::{invalid, Result};

pub type Feature = [i16; 32];
pub const MAX_WIDTH: u32 = 4;
pub(super) const ALL_WIDTHS: u32 = (1 << (MAX_WIDTH + 1)) - 1;
pub const DEFER: u32 = 0;
pub const ADMIT: u32 = 1;
const MAX_PROTOTYPES: u32 = 64;
const MAX_ROUTES: u32 = 64;
pub(super) const RELEASED_SPANS: u32 = 3;
pub(super) const INSTRUCTION_LIMIT: usize = 128;

#[derive(Clone, Debug)]
pub struct Features {
    pub whole: Feature,
    len: usize,
    widths: u32,
    windows: [[Feature; INSTRUCTION_LIMIT]; MAX_WIDTH as usize],
}

impl Features {
    pub(super) fn new(len: usize, widths: u32, whole: Feature) -> Self {
        Self {
            whole,
            len,
            widths,
            windows: [[[0; 32]; INSTRUCTION_LIMIT]; MAX_WIDTH as usize],
        }
    }

    pub(super) fn set_window(&mut self, width: u32, offset: usize, feature: Feature) {
        self.windows[(width - 1) as usize][offset] = feature;
    }

    /// Width zero reads the whole instruction. Other widths index contiguous
    /// windows in left-to-right token order.
    pub fn windows(&self, width: u32) -> &[Feature] {
        match width {
            0 => std::slice::from_ref(&self.whole),
            1..=MAX_WIDTH if self.widths & (1 << width) != 0 => {
                let count = (self.len + 1).saturating_sub(width as usize);
                &self.windows[(width - 1) as usize][..count]
            }
            _ => &[],
        }
    }
}

pub fn feature_distance(left: &Feature, right: &Feature) -> u32 {
    left.iter()
        .zip(right)
        .map(|(&a, &b)| u32::from(a.abs_diff(b)))
        .sum()
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Match {
    pub target: u32,
    pub distance: u32,
    pub votes: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Prototype {
    pub feature: Feature,
    pub target: u32,
    pub votes: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Bank {
    pub width: u32,
    pub prototypes: Vec<Prototype>,
}

impl Bank {
    pub fn select(&self, features: &Features) -> Option<Match> {
        self.select_where(features, |_| true)
    }

    pub fn distance_by_target(&self, features: &Features, target: u32) -> Option<Match> {
        self.select_where(features, |candidate| candidate == target)
    }

    /// Ties across targets have no geometric winner. Support breaks ties only
    /// among prototypes for the same target, for reporting.
    pub fn select_where(
        &self,
        features: &Features,
        includes: impl Fn(u32) -> bool,
    ) -> Option<Match> {
        self.select_grouped(features, includes, |target| target)
    }

    fn select_grouped<L: Eq>(
        &self,
        features: &Features,
        includes: impl Fn(u32) -> bool,
        label: impl Fn(u32) -> L,
    ) -> Option<Match> {
        self.select_grouped_windows(features.windows(self.width), includes, label)
    }

    fn select_grouped_windows<L: Eq>(
        &self,
        windows: &[Feature],
        includes: impl Fn(u32) -> bool,
        label: impl Fn(u32) -> L,
    ) -> Option<Match> {
        let mut winner: Option<Match> = None;
        let mut tied = false;
        for prototype in &self.prototypes {
            if !includes(prototype.target) || prototype.votes == 0 {
                continue;
            }
            let Some(distance) = windows
                .iter()
                .map(|feature| feature_distance(feature, &prototype.feature))
                .min()
            else {
                continue;
            };
            let candidate = Match {
                target: prototype.target,
                distance,
                votes: prototype.votes,
            };
            match winner.as_mut() {
                Some(best) if distance >= best.distance => {
                    if distance == best.distance {
                        if label(best.target) != label(candidate.target) {
                            tied = true;
                        } else if candidate.target < best.target {
                            *best = candidate;
                        } else if best.target == candidate.target {
                            best.votes = best.votes.max(candidate.votes);
                        }
                    }
                }
                _ => {
                    winner = Some(candidate);
                    tied = false;
                }
            }
        }
        if tied {
            None
        } else {
            winner
        }
    }

    fn validate(&self, includes: impl Fn(u32) -> bool) -> Result<()> {
        let coordinate_bound = if self.width == 0 {
            2 * INSTRUCTION_LIMIT as u32
        } else {
            2 * self.width
        };
        if self.width > MAX_WIDTH
            || self.prototypes.is_empty()
            || self.prototypes.len() > MAX_PROTOTYPES as usize
            || self.prototypes.iter().any(|prototype| {
                prototype.votes == 0
                    || !includes(prototype.target)
                    || prototype
                        .feature
                        .iter()
                        .any(|coordinate| u32::from(coordinate.unsigned_abs()) > coordinate_bound)
            })
        {
            return Err(invalid("invalid role action instruction bank"));
        }
        Ok(())
    }

    fn write(&self, bytes: &mut Vec<u8>) {
        write_u32(bytes, [self.width, self.prototypes.len() as u32]);
        for prototype in &self.prototypes {
            write_feature(bytes, prototype.feature);
            write_u32(bytes, [prototype.target, prototype.votes]);
        }
    }

    fn read(bytes: &mut &[u8]) -> Result<Self> {
        let width = read_u32(bytes)?;
        let count = bounded_count(bytes, MAX_PROTOTYPES)?;
        let mut prototypes = Vec::with_capacity(count);
        for _ in 0..count {
            prototypes.push(Prototype {
                feature: read_feature(bytes)?,
                target: read_u32(bytes)?,
                votes: read_u32(bytes)?,
            });
        }
        Ok(Self { width, prototypes })
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    Legacy,
    Whole,
    Phased,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Route {
    pub key: Feature,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Phase {
    pub opening: u32,
    pub bank: Bank,
}

/// All arms carry identical learned state. The mode and admission switch are
/// fixed-width words, so toggling them has no effect on deployed size.
#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
pub struct Policy {
    pub mode: Mode,
    pub learned_admission: bool,
    pub admission: Bank,
    pub whole: Bank,
    pub opening: Bank,
    pub released: Vec<Phase>,
    pub routes: Vec<Route>,
}

impl Policy {
    pub(super) fn write(&self, bytes: &mut Vec<u8>) {
        let mode = match self.mode {
            Mode::Legacy => 0,
            Mode::Whole => 1,
            Mode::Phased => 2,
        };
        write_u32(bytes, [mode, u32::from(self.learned_admission)]);
        self.admission.write(bytes);
        self.whole.write(bytes);
        self.opening.write(bytes);
        write_u32(bytes, [self.released.len() as u32]);
        for phase in &self.released {
            write_u32(bytes, [phase.opening]);
            phase.bank.write(bytes);
        }
        write_u32(bytes, [self.routes.len() as u32]);
        for route in &self.routes {
            write_feature(bytes, route.key);
        }
    }

    pub(super) fn read(mut bytes: &[u8]) -> Result<Self> {
        let mode = match read_u32(&mut bytes)? {
            0 => Mode::Legacy,
            1 => Mode::Whole,
            2 => Mode::Phased,
            _ => return Err(invalid("unknown role action instruction mode")),
        };
        let learned_admission = match read_u32(&mut bytes)? {
            0 => false,
            1 => true,
            _ => return Err(invalid("invalid role action admission switch")),
        };
        let admission = Bank::read(&mut bytes)?;
        let whole = Bank::read(&mut bytes)?;
        let opening = Bank::read(&mut bytes)?;
        let phases = bounded_count(&mut bytes, MAX_ROUTES)?;
        let mut released = Vec::with_capacity(phases);
        for _ in 0..phases {
            released.push(Phase {
                opening: read_u32(&mut bytes)?,
                bank: Bank::read(&mut bytes)?,
            });
        }
        let route_count = bounded_count(&mut bytes, MAX_ROUTES)?;
        let mut routes = Vec::with_capacity(route_count);
        for _ in 0..route_count {
            routes.push(Route {
                key: read_feature(&mut bytes)?,
            });
        }
        if !bytes.is_empty() {
            return Err(invalid("trailing role action instruction policy bytes"));
        }
        Ok(Self {
            mode,
            learned_admission,
            admission,
            whole,
            opening,
            released,
            routes,
        })
    }
}

fn bounded_count(bytes: &mut &[u8], maximum: u32) -> Result<usize> {
    let count = read_u32(bytes)?;
    if count > maximum {
        return Err(invalid("role action instruction count exceeds bound"));
    }
    Ok(count as usize)
}

#[derive(Clone, Debug)]
pub(super) struct Routing {
    pub policy: Policy,
    pub windows: Option<WindowPolicy>,
    pub clause: Option<clause_relation::Policy>,
    first_actions: Vec<Action>,
    bound_compatible: bool,
}

impl Routing {
    pub fn new(reader: &Reader, policy: Policy) -> Result<Self> {
        if policy.routes.is_empty()
            || policy.routes.len() > MAX_ROUTES as usize
            || policy.released.len() > MAX_ROUTES as usize
            || policy.whole.width != 0
        {
            return Err(invalid("invalid role action instruction policy dimensions"));
        }
        let mut first_actions = Vec::with_capacity(policy.routes.len());
        for (index, route) in policy.routes.iter().enumerate() {
            if policy.routes[..index].contains(route) {
                return Err(invalid("duplicate role action route key"));
            }
            let mut first_actions_for_key = reader
                .rows()
                .iter()
                .filter(|row| {
                    row.votes > 0
                        && row.key.instruction == route.key
                        && row.key.completed == 0
                        && row.action.kind == super::COPY
                })
                .map(|row| row.action);
            let first = first_actions_for_key
                .next()
                .filter(|&first| first_actions_for_key.all(|other| other == first))
                .ok_or_else(|| invalid("role action route has no unique first copy"))?;
            first_actions.push(first);
            if !reader.rows().iter().any(|row| {
                row.votes > 0
                    && row.key
                        == (Key {
                            instruction: route.key,
                            completed: RELEASED_SPANS,
                            recent: [super::ABSENT; 2],
                        })
            }) {
                return Err(invalid(
                    "role action route has no authenticated release row",
                ));
            }
        }
        let in_routes = |target| policy.routes.get(target as usize).is_some();
        policy
            .admission
            .validate(|target| matches!(target, ADMIT | DEFER))?;
        policy.whole.validate(in_routes)?;
        policy.opening.validate(in_routes)?;
        for (index, phase) in policy.released.iter().enumerate() {
            let opening = first_actions.get(phase.opening as usize);
            if opening.is_none()
                || policy.released[..index]
                    .iter()
                    .any(|other| first_actions.get(other.opening as usize) == opening)
            {
                return Err(invalid("invalid or repeated first-copy release phase"));
            }
            phase
                .bank
                .validate(|target| first_actions.get(target as usize) == opening)?;
        }
        if policy.opening.prototypes.iter().any(|prototype| {
            !policy
                .released
                .iter()
                .any(|phase| phase.opening == prototype.target)
        }) {
            return Err(invalid("role action opening has no release phase"));
        }
        let mut routing = Self {
            policy,
            first_actions,
            windows: None,
            clause: None,
            bound_compatible: false,
        };
        routing.bound_compatible = bound::compatible(&routing, reader);
        Ok(routing)
    }

    pub(super) fn bound_compatible(&self) -> bool {
        self.bound_compatible
    }

    pub fn set_windows(&mut self, windows: WindowPolicy) -> Result<()> {
        let phases = &self.policy.released;
        if self.policy.mode != Mode::Legacy
            || !self.policy.learned_admission
            || !windows.admission.validate([DEFER, ADMIT])
            || !windows.role.validate([0, 2])
            || self.first_actions.len() != 4
            || phases.len() != 2
            || self.first_actions[0] != self.first_actions[1]
            || self.first_actions[2] != self.first_actions[3]
            || self.first_actions[0] == self.first_actions[2]
            || phases.iter().enumerate().any(|(i, p)| {
                p.opening != (2 * i) as u32
                    || p.bank.width != ending_locator::WIDTH
                    || (0..2).any(|j| {
                        !p.bank
                            .prototypes
                            .iter()
                            .any(|pt| pt.target == (2 * i + j) as u32)
                    })
            })
        {
            return Err(invalid(
                "paired instruction carrier has incompatible source or release rows",
            ));
        }
        self.windows = Some(windows);
        Ok(())
    }

    fn opening(&self, features: &Features) -> Option<Match> {
        match self.policy.mode {
            Mode::Legacy => None,
            // The opening chooses the first physical copy. Two routes can
            // begin with that same copy and differ only at the third release.
            Mode::Whole => self.policy.whole.select_grouped(
                features,
                |_| true,
                |target| self.first_actions[target as usize],
            ),
            Mode::Phased => self.policy.opening.select(features),
        }
    }

    pub fn widths(&self) -> u32 {
        if let Some(windows) = &self.windows {
            let entry_width = if windows.entry == Entry::Native {
                self.policy.admission.width
            } else {
                1
            };
            return (1 << entry_width) | (1 << ending_locator::WIDTH);
        }
        let admission = if self.policy.learned_admission {
            1 << self.policy.admission.width
        } else {
            0
        };
        let route = match self.policy.mode {
            Mode::Legacy | Mode::Whole => 1,
            Mode::Phased => self
                .policy
                .released
                .iter()
                .fold(1 << self.policy.opening.width, |widths, phase| {
                    widths | (1 << phase.bank.width)
                }),
        };
        admission | route
    }

    fn release(&self, features: &Features, opening: Match, first: Candidate) -> Option<Match> {
        match self.policy.mode {
            Mode::Legacy => None,
            Mode::Whole => self.policy.whole.select_where(features, |target| {
                self.first_actions.get(target as usize) == Some(&first.action)
            }),
            Mode::Phased => self
                .policy
                .released
                .iter()
                .find(|phase| phase.opening == opening.target)?
                .bank
                .select(features),
        }
    }

    pub fn key(&self, selected: Match) -> Feature {
        self.policy.routes[selected.target as usize].key
    }

    pub fn read<'a>(
        &'a self,
        features: Option<&'a Features>,
        has_source: bool,
        clause: Option<clause_relation::Read>,
    ) -> Read<'a> {
        let paired = self
            .windows
            .as_ref()
            .and_then(|w| Some((w, w.entry.pairs()?)));
        let query = |bank: &window_pair::Bank, mode| bank.select(features?.windows(1), mode);
        let convert = |m: window_pair::Match| Match {
            target: m.target,
            distance: m.distance,
            votes: m.votes,
        };
        let relation_score = clause.and_then(|read| read.score);
        let admission_pair = match relation_score {
            Some(score) => score.selected,
            None => paired.and_then(|(w, mode)| query(&w.admission, mode)),
        };
        let admission = if paired.is_some() || relation_score.is_some() {
            admission_pair.map(convert)
        } else {
            features
                .filter(|_| self.policy.learned_admission)
                .and_then(|f| self.policy.admission.select(f))
        };
        let admitted = !self.policy.learned_admission
            || admission.is_some_and(|selected| selected.target == ADMIT);
        let opening_pair = paired
            .filter(|_| admitted && has_source)
            .and_then(|(w, mode)| query(&w.role, mode));
        let opening = if paired.is_some() {
            opening_pair.map(convert)
        } else {
            features
                .filter(|_| admitted && has_source)
                .and_then(|f| self.opening(f))
        };
        Read {
            routing: self,
            features,
            first: None,
            decision: Decision {
                mode: self.policy.mode,
                learned_admission: self.policy.learned_admission,
                admission,
                admitted,
                opening,
                verified_first_copy: None,
                release_reached: false,
                released: None,
                window_entry: self.windows.as_ref().map(|w| w.entry),
                ending_locator: self.windows.as_ref().map(|w| w.ending),
                admission_slot: admission_pair.map(|m| m.slot),
                opening_slot: opening_pair.map(|m| m.slot),
                clause,
            },
        }
    }
}

pub(super) struct Read<'a> {
    routing: &'a Routing,
    features: Option<&'a Features>,
    first: Option<Candidate>,
    pub decision: Decision,
}

impl Read<'_> {
    pub fn initial_key(&self, original: Feature) -> Feature {
        self.decision
            .opening
            .map_or(original, |selected| self.routing.key(selected))
    }

    pub fn observe(&mut self, before: State, step: Step) -> Option<Feature> {
        if before.completed == 0 && step.candidate.action.kind == COPY {
            self.first = Some(step.candidate);
        }
        if step.state.completed == before.completed {
            return None;
        }
        if step.state.completed == 1 {
            self.decision.verified_first_copy = self.first;
        }
        if step.state.completed != RELEASED_SPANS {
            return None;
        }
        if let Some(windows) = &self.routing.windows {
            let first = self.decision.verified_first_copy?;
            let phase = self
                .routing
                .policy
                .released
                .iter()
                .find(|p| self.routing.first_actions[p.opening as usize] == first.action)?;
            self.decision.release_reached = true;
            let released = windows.ending.select(&phase.bank, self.features?);
            self.decision.released = released;
            return released.map(|matched| self.routing.key(matched));
        }
        let opening = self.decision.opening?;
        let first = self.decision.verified_first_copy?;
        if self.routing.first_actions.get(opening.target as usize) != Some(&first.action) {
            return None;
        }
        self.decision.release_reached = true;
        let released = self.routing.release(self.features?, opening, first);
        self.decision.released = released;
        released.map(|selected| self.routing.key(selected))
    }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Decision {
    pub mode: Mode,
    pub learned_admission: bool,
    pub admission: Option<Match>,
    pub admitted: bool,
    pub opening: Option<Match>,
    /// The first COPY gets published here only after its period is written.
    pub verified_first_copy: Option<Candidate>,
    /// A release can be reached with no unambiguous route match.
    pub release_reached: bool,
    pub released: Option<Match>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub window_entry: Option<Entry>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ending_locator: Option<ending_locator::Locator>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub admission_slot: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub opening_slot: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clause: Option<clause_relation::Read>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn opening_ties_compare_first_copies_and_release_ties_compare_routes() {
        let features = Features::new(1, 1, [0; 32]);
        let prototype = |target, coordinate| Prototype {
            target,
            feature: [coordinate; 32],
            votes: target + 1,
        };
        let mut bank = Bank {
            width: 0,
            prototypes: vec![prototype(1, 0), prototype(2, 1), prototype(0, 0)],
        };
        let first_copy = |target| target / 2;
        assert_eq!(
            bank.select_grouped(&features, |_| true, first_copy),
            Some(Match {
                target: 0,
                distance: 0,
                votes: 1,
            })
        );
        assert_eq!(bank.select(&features), None);
        bank.prototypes[1] = prototype(2, 0);
        assert_eq!(bank.select_grouped(&features, |_| true, first_copy), None);
    }
}
