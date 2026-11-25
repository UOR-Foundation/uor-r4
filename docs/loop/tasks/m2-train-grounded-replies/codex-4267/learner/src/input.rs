use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    path::Path,
};

use serde::Deserialize;
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{
        instruction::{Bank, Feature, Mode, Phase, Policy, Route},
        Action, Reader, Turn, ABSENT, COPY, LITERAL,
    },
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

use crate::{
    packet::{Anchor, Frame},
    sha, Result,
};

pub const SIGNED_PARENT: &str = "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302";
pub const PRIOR_JOINT: &str = "0cb1cfa3560f20b5b02a4421dbc125bb15701897ed1cacaa9c1e1549e4743cd1";
pub const PRIOR_MAP: &str = "8d8f02b3fc146421743857175f1ebd4dd3e98958dc13f66d4c3c723e760c8f4a";

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Home,
    Job,
}
impl Role {
    pub const fn index(self) -> u32 {
        match self {
            Self::Home => 0,
            Self::Job => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Remaining {
    Yield,
    Copy,
}
impl Remaining {
    const fn index(self) -> u32 {
        match self {
            Self::Yield => 0,
            Self::Copy => 1,
        }
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Admission {
    Defer,
    Take,
}

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Span {
    pub role: Role,
    pub fact: String,
    pub value: String,
    pub source: u32,
    pub period: u32,
    pub rival: u32,
    pub source_start: usize,
    pub source_period: usize,
    pub rival_offset: usize,
    pub decoy_offsets: Vec<usize>,
    pub rival_next_id: u32,
    pub output_start: usize,
    pub opener: Vec<u32>,
    pub body: Vec<u32>,
}

#[derive(Deserialize)]
pub struct Row {
    pub id: String,
    pub family: String,
    pub cohort: String,
    pub pair: Option<String>,
    pub role_pair: Option<String>,
    pub admission_pair: Option<String>,
    pub kind: String,
    pub admission: Admission,
    pub first: Option<Role>,
    pub remaining: Option<Remaining>,
    pub prompt: String,
    pub prompt_ids: Vec<u32>,
    pub first_prompt: Vec<u32>,
    pub second_suffix: Vec<u32>,
    pub user_start: usize,
    pub user_end: usize,
    pub turns: [String; 2],
    pub prefix: String,
    pub command: Option<String>,
    pub expected: Vec<u32>,
    pub units: Vec<Span>,
    pub fact_spans: Vec<Span>,
}

impl Row {
    pub fn category(&self) -> u32 {
        self.first
            .zip(self.remaining)
            .map_or(ABSENT, |(role, remaining)| {
                2 * role.index() + remaining.index()
            })
    }

    pub fn is_take(&self) -> bool {
        self.admission == Admission::Take
    }
}

#[derive(Clone, Copy)]
pub struct Delimiters {
    pub period: u32,
    pub question: u32,
    pub bang: u32,
    pub eos: u32,
}
impl Delimiters {
    pub fn new(tokenizer: &ByteBpeTokenizer, protocol: &DialogueProtocol) -> Result<Self> {
        let punctuation = |text: &str| -> Result<u32> {
            match tokenizer.encode(text).as_slice() {
                [id] if tokenizer.decode_bytes(&[*id]) == text.as_bytes() => Ok(*id),
                _ => Err(format!("{text:?} is not an atomic bound delimiter").into()),
            }
        };
        Ok(Self {
            period: punctuation(".")?,
            question: punctuation("?")?,
            bang: punctuation("!")?,
            eos: protocol.eos_id,
        })
    }

    pub fn frame(self, tokens: Vec<u32>, start: usize, end: usize) -> Frame {
        Frame {
            tokens,
            start,
            end,
            period: self.period,
            question: self.question,
            bang: self.bang,
            eos: self.eos,
        }
    }
}

pub struct Source {
    pub parent_bytes: Vec<u8>,
    pub joint: IntegerDiscreteModel,
    pub codec: ByteBpeTokenizer,
    pub delimiters: Delimiters,
    pub anchors: [Anchor; 4],
    pub roots: Vec<u32>,
    pub codec_sha: String,
    pub path_map_sha: String,
}

impl Source {
    pub fn load(parent: &Path, joint: &Path, tokenizer: &Path, map: &Path) -> Result<Self> {
        let parent_bytes = fs::read(parent)?;
        let joint_bytes = fs::read(joint)?;
        let map_bytes = fs::read(map)?;
        let tokenizer_bytes = fs::read(tokenizer)?;
        let codec_sha = sha(&tokenizer_bytes);
        let path_map_sha = sha(&map_bytes);
        if sha(&parent_bytes) != SIGNED_PARENT
            || sha(&joint_bytes) != PRIOR_JOINT
            || path_map_sha != PRIOR_MAP
        {
            return Err(
                "frozen signed parent, original joint or exact prior TRAIN map digest differs"
                    .into(),
            );
        }
        let joint = IntegerDiscreteModel::from_bytes(&joint_bytes)?;
        let reader = joint.role_action().ok_or("signed joint lacks reader")?;
        if joint.tokenizer_sha256() != Some(&codec_sha) || reader.instruction_policy().is_some() {
            return Err(
                "joint must be the frozen unmodified reader with matching tokenizer".into(),
            );
        }
        let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes)
            .ok_or("invalid signed tokenizer")?;
        let protocol = DialogueProtocol::literal_roles_version(&codec, 2)?;
        let delimiters = Delimiters::new(&codec, &protocol)?;
        let prior: Prior = serde_json::from_slice(&map_bytes)?;
        let binding = joint
            .role_action_binding()
            .ok_or("joint training binding absent")?;
        if prior.teacher_sha256 != binding.train_sha256 {
            return Err("prior route map and saved joint disagree about TRAIN identity".into());
        }
        let anchors = anchors(prior, reader)?;
        let roots = joint.packed_codebook_roots();
        Ok(Self {
            parent_bytes,
            joint,
            codec,
            delimiters,
            anchors,
            roots,
            codec_sha,
            path_map_sha,
        })
    }

    pub fn reader(&self) -> Result<&Reader> {
        self.joint
            .role_action()
            .ok_or_else(|| "joint has no action reader".into())
    }

    pub fn frames(&self, rows: &[Row]) -> Result<Vec<Frame>> {
        let protocol = DialogueProtocol::literal_roles_version(&self.codec, 2)?;
        let encoder = protocol.bind(&self.codec)?;
        let (hello, _) = encoder.encode_user_prefix_with_range("Hello.", false);
        let mut first_prompt = vec![protocol.bos_id];
        first_prompt.extend(hello.tokens);
        let mut history_baseline = None;
        let mut frames = Vec::with_capacity(rows.len());
        for row in rows {
            let (suffix, bounds) = encoder.encode_user_prefix_with_range(&row.prompt, true);
            let bounds =
                bounds.ok_or("literal second-turn framing is missing current user bounds")?;
            let second_start = row
                .prompt_ids
                .len()
                .checked_sub(suffix.tokens.len())
                .ok_or("second turn exceeds recorded tape")?;
            let history = row
                .prompt_ids
                .get(first_prompt.len()..second_start)
                .ok_or("missing first-turn reply IDs")?;
            if row.turns[0] != "Hello."
                || row.turns[1] != row.prompt
                || history.last() != Some(&protocol.eos_id)
                || row.first_prompt != first_prompt
                || !row.prompt_ids.starts_with(&first_prompt)
                || row.second_suffix != suffix.tokens
                || row.prompt_ids[second_start..] != suffix.tokens
                || (row.user_start, row.user_end)
                    != (second_start + bounds.start, second_start + bounds.end)
                || history_baseline
                    .as_ref()
                    .is_some_and(|baseline: &Vec<u32>| history != baseline)
            {
                return Err(format!(
                    "{} does not reconstruct one seed signed two-turn V2 transcript",
                    row.id
                )
                .into());
            }
            if history_baseline.is_none() {
                history_baseline = Some(history.to_vec());
            }
            let frame = self
                .delimiters
                .frame(row.prompt_ids.clone(), row.user_start, row.user_end);
            frame.validate(self.roots.len())?;
            validate_source(row, &frame.turn(), &self.codec, second_start)?;
            frames.push(frame);
        }
        Ok(frames)
    }
}

fn validate_origin(
    turn: &Turn<'_>,
    second_start: usize,
    unit: &Span,
    rival: &Span,
    assertion: &[u32],
    body: &[u32],
) -> bool {
    let start = unit.source as usize;
    let end = unit.period as usize + 1;
    let Some(assertion_start) = end.checked_sub(assertion.len()) else {
        return false;
    };
    let Some(suffix) = turn.prompt.get(second_start..) else {
        return false;
    };
    if body.len() < 3
        || rival.body.len() < 3
        || assertion.len() <= body.len()
        || !assertion.ends_with(body)
        || body != unit.body
        || unit.opener.len() != 3
        || start < turn.user_content.start
        || start >= end
        || end > turn.user_content.end
        || assertion_start < turn.user_content.start
        || turn.prompt.get(assertion_start..end) != Some(assertion)
        || turn.prompt.get(start..end) != Some(body)
        || body.last() != Some(&turn.period)
        || body[..body.len() - 1].iter().any(|&id| {
            id == turn.period || id == turn.eos || turn.other_sentence_ends.contains(&id)
        })
        || second_start.checked_add(unit.source_start) != Some(start)
        || second_start.checked_add(unit.source_period) != Some(end - 1)
        || second_start.checked_add(unit.rival_offset) != Some(unit.rival as usize)
        || unit.rival != rival.source
        || body[0] != rival.body[0]
        || unit.rival_next_id != rival.body[1]
        || body[1] == rival.body[1]
        || unit.decoy_offsets != [unit.rival_offset]
    {
        return false;
    }
    let matching_facts = suffix
        .windows(assertion.len())
        .filter(|&ids| ids == assertion)
        .count();
    let actual_rivals = suffix
        .iter()
        .enumerate()
        .filter(|&(offset, id)| *id == body[0] && offset != unit.source_start)
        .map(|(offset, _)| offset);
    matching_facts == 1 && actual_rivals.eq(unit.decoy_offsets.iter().copied())
}

fn validate_source(
    row: &Row,
    turn: &Turn<'_>,
    codec: &ByteBpeTokenizer,
    second_start: usize,
) -> Result<()> {
    let [first, second] = row.fact_spans.as_slice() else {
        return Err("new TRAIN requires two labelled declaration origins".into());
    };
    if first.role == second.role || (first.period >= second.source && second.period >= first.source)
    {
        return Err("new TRAIN declarations alias roles or physical spans".into());
    }
    for (unit, rival) in [(first, second), (second, first)] {
        let assertion = codec.encode(&format!(" {}", unit.fact));
        let body = codec.encode(&format!(" {}.", unit.value));
        // The CUDA witness measures whether the frozen reader can acquire the
        // labelled source. A valid literal declaration may have a repeated
        // native signature elsewhere in the same user turn.
        if !validate_origin(turn, second_start, unit, rival, &assertion, &body) {
            return Err(format!(
                "{} does not contain the predeclared physical same-ID rival",
                row.id
            )
            .into());
        }
    }
    let first_role = if row.is_take() {
        let role = row.first.ok_or("TAKE missing first role")?;
        let category = row.category();
        if category == ABSENT || row.units.len() != 3 + (category % 2) as usize {
            return Err(format!(
                "{} does not contain complete labelled writer targets",
                row.id
            )
            .into());
        }
        Some(role)
    } else {
        if row.first.is_some() || row.remaining.is_some() {
            return Err("DEFER cannot supply supervised route or horizon".into());
        }
        None
    };
    let mut expected = Vec::new();
    for (index, unit) in row.units.iter().enumerate() {
        let mut facts = if unit.role == first.role {
            first
        } else {
            second
        }
        .clone();
        facts.output_start = expected.len();
        if first_role.is_some_and(|role| unit.role.index() != (role.index() + index as u32) % 2)
            || unit != &facts
        {
            return Err(format!("{} supplied mismatched phase output units", row.id).into());
        }
        expected.extend(&unit.opener);
        expected.extend(&unit.body);
    }
    if !row.units.is_empty() {
        expected.push(turn.eos);
    }
    if row.expected != expected {
        return Err(format!(
            "{} complete expected stream disagrees with copy units",
            row.id
        )
        .into());
    }
    Ok(())
}

pub struct Census {
    pub families: Vec<String>,
    pub family_ids: Vec<u32>,
    pub horizon: BTreeMap<String, [usize; 2]>,
    pub roles: BTreeMap<String, [usize; 2]>,
    pub admission: BTreeMap<String, [usize; 2]>,
}

pub fn census(rows: &[Row]) -> Result<Census> {
    let names: BTreeSet<_> = rows.iter().map(|row| row.family.clone()).collect();
    let families: Vec<_> = names.into_iter().collect();
    if !(2..=32).contains(&families.len()) {
        return Err(
            "TRAIN needs at least two and at most 32 sealed independent wording families".into(),
        );
    }
    let mut family_ids = Vec::with_capacity(rows.len());
    let mut counts = vec![[0u32; 9]; families.len()];
    let mut ids = BTreeSet::new();
    for r in rows {
        if r.cohort != "train" || r.id.is_empty() || !ids.insert(&r.id) {
            return Err("TRAIN parser only accepts unique rows explicitly marked train".into());
        }
        let f = families
            .binary_search(&r.family)
            .map_err(|_| "TRAIN family omitted from census")?;
        family_ids.push(f as u32);
        let c = if r.is_take() {
            usize::try_from(r.category())?
        } else {
            match r.kind.as_str() {
                "fact-only" => 4,
                "single-role" => 5,
                "quoted" => 6,
                "negated" => 7,
                _ => return Err(format!("unknown admission-negative subtype {}", r.kind).into()),
            }
        };
        if c >= 8 || (r.is_take() && !matches!(r.kind.as_str(), "ordinary" | "contrast-positive")) {
            return Err("invalid composition of TRAIN labels".into());
        }
        counts[f][c] += 1;
        if r.kind == "ordinary" {
            counts[f][8] += 1;
        }
    }
    if counts.iter().any(|classes| classes.contains(&0)) {
        return Err(
            "each excluded family must cover all positive cells and negative subtypes".into(),
        );
    }
    Ok(Census {
        families,
        family_ids,
        roles: paired(rows, |r| r.role_pair.as_deref(), Pair::Role)?,
        horizon: paired(rows, |r| r.pair.as_deref(), Pair::Horizon)?,
        admission: paired(rows, |r| r.admission_pair.as_deref(), Pair::Admission)?,
    })
}

enum Pair {
    Role,
    Horizon,
    Admission,
}
fn paired(
    rows: &[Row],
    key: impl Fn(&Row) -> Option<&str>,
    axis: Pair,
) -> Result<BTreeMap<String, [usize; 2]>> {
    let mut collected = BTreeMap::<String, Vec<usize>>::new();
    for (i, r) in rows.iter().enumerate() {
        if let Some(key) = key(r) {
            collected.entry(key.to_owned()).or_default().push(i);
        } else if matches!(axis, Pair::Role | Pair::Horizon) && r.is_take() {
            return Err("positive row lacks its exact opposite-pair key".into());
        }
    }
    let mut pairs = BTreeMap::new();
    for (key, members) in collected {
        let [i, j] = members.as_slice() else {
            return Err(format!("pair {key} must have two members").into());
        };
        let (a, b) = (&rows[*i], &rows[*j]);
        let aligned = a.family == b.family && a.prefix == b.prefix && a.fact_spans == b.fact_spans;
        let contrast = match axis {
            Pair::Role => {
                a.is_take() && b.is_take() && a.first != b.first && a.remaining == b.remaining
            }
            Pair::Horizon => {
                a.is_take() && b.is_take() && a.first == b.first && a.remaining != b.remaining
            }
            Pair::Admission => {
                a.is_take() != b.is_take()
                    && a.command.is_some()
                    && a.command == b.command
                    && matches!(a.kind.as_str(), "contrast-positive" | "quoted" | "negated")
                    && matches!(b.kind.as_str(), "contrast-positive" | "quoted" | "negated")
            }
        };
        if !aligned || !contrast {
            return Err(format!(
                "pair {key} does not reverse only its declared treatment on matched facts"
            )
            .into());
        }
        pairs.insert(key, [*i, *j]);
    }
    if pairs.is_empty() {
        return Err("missing adversarial matched pair axis".into());
    }
    Ok(pairs)
}

#[derive(Deserialize)]
struct Prior {
    teacher_sha256: String,
    map: Vec<PriorKey>,
}
#[derive(Deserialize)]
struct PriorKey {
    key: Feature,
    wording: String,
    first_role: Role,
    horizon: u32,
    opening_action: [u32; 3],
    third_action: [u32; 3],
    examples: u32,
}

pub fn anchored_action(reader: &Reader, key: Feature) -> Result<Action> {
    let mut copies = reader
        .rows()
        .iter()
        .filter(|r| {
            r.votes != 0
                && r.key.instruction == key
                && r.key.completed == 0
                && r.action.kind == COPY
        })
        .map(|r| r.action);
    let first = copies
        .next()
        .ok_or("prior key has no positively trained first source")?;
    if copies.any(|a| a != first) {
        return Err("prior key does not have a unique initial source signature".into());
    }
    Ok(first)
}

pub fn anchor_for(reader: &Reader, key: Feature) -> Result<Anchor> {
    let first = anchored_action(reader, key)?;
    Ok(Anchor {
        key,
        first: [first.kind, first.a, first.b],
    })
}

fn anchors(prior: Prior, reader: &Reader) -> Result<[Anchor; 4]> {
    let mut keys = prior.map;
    keys.sort_by(|a, b| (&a.wording, a.key).cmp(&(&b.wording, b.key)));
    let mut routes = Vec::with_capacity(4);
    for category in 0..4 {
        let prior = keys
            .iter()
            .find(|key| {
                key.first_role.index() == category / 2
                    && key.horizon == 3 + category % 2
                    && key.examples != 0
            })
            .ok_or("prior TRAIN lacks representative for one opening/release category")?;
        let [kind, id, zero] = prior.opening_action;
        if kind != LITERAL
            || zero != 0
            || !reader.rows().iter().any(|r| {
                r.votes > 0
                    && r.key.instruction == prior.key
                    && r.key.completed == 0
                    && r.key.recent == [ABSENT; 2]
                    && r.action == Action::literal(id)
            })
        {
            return Err("prior representative lacks exact trained opening token".into());
        }
        let [kind, a, b] = prior.third_action;
        if !reader.rows().iter().any(|r| {
            r.votes > 0
                && r.key.instruction == prior.key
                && r.key.completed == 3
                && r.key.recent == [ABSENT; 2]
                && r.action == (Action { kind, a, b })
        }) {
            return Err("prior representative lacks exact trained third-period action".into());
        }
        routes.push(anchor_for(reader, prior.key)?);
    }
    let [a, b, c, d] = routes
        .try_into()
        .map_err(|_| "incorrect fixed route count")?;
    if a.first != b.first || c.first != d.first || a.first == c.first {
        return Err(
            "frozen representative categories do not bind opposite physical first sources".into(),
        );
    }
    Ok([a, b, c, d])
}

pub fn policy(anchors: &[Anchor; 4], banks: [Bank; 5]) -> Policy {
    let [admission, whole, opening, first, second] = banks;
    Policy {
        mode: Mode::Legacy,
        learned_admission: false,
        admission,
        whole,
        opening,
        released: vec![
            Phase {
                opening: 0,
                bank: first,
            },
            Phase {
                opening: 2,
                bank: second,
            },
        ],
        routes: anchors.iter().map(|a| Route { key: a.key }).collect(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn literal_declarations_survive_a_repeated_native_signature() {
        let turn = Turn {
            prompt: &[99, 2, 3, 6, 7, 9, 4, 5, 6, 8, 9, 2, 3, 10, 9],
            user_content: 1..15,
            period: 9,
            other_sentence_ends: [13, 14],
            eos: 1,
        };
        let job = Span {
            role: Role::Job,
            fact: String::new(),
            value: String::new(),
            source: 3,
            period: 5,
            rival: 8,
            source_start: 2,
            source_period: 4,
            rival_offset: 7,
            decoy_offsets: vec![7],
            rival_next_id: 8,
            output_start: 0,
            opener: vec![11, 2, 3],
            body: vec![6, 7, 9],
        };
        let home = Span {
            role: Role::Home,
            source: 8,
            period: 10,
            rival: 3,
            source_start: 7,
            source_period: 9,
            rival_offset: 2,
            decoy_offsets: vec![2],
            rival_next_id: 7,
            opener: vec![12, 4, 5],
            body: vec![6, 8, 9],
            ..job.clone()
        };
        assert!(turn.resolve(Action::copy([2, 3])).is_none());
        assert!(validate_origin(
            &turn,
            1,
            &job,
            &home,
            &[2, 3, 6, 7, 9],
            &job.body
        ));
        assert!(validate_origin(
            &turn,
            1,
            &home,
            &job,
            &[4, 5, 6, 8, 9],
            &home.body
        ));

        let forged = Span {
            rival: 13,
            rival_offset: 12,
            ..job.clone()
        };
        assert!(!validate_origin(
            &turn,
            1,
            &forged,
            &home,
            &[2, 3, 6, 7, 9],
            &job.body
        ));
        let outside = Turn {
            user_content: 2..15,
            ..turn
        };
        assert!(!validate_origin(
            &outside,
            1,
            &job,
            &home,
            &[2, 3, 6, 7, 9],
            &job.body
        ));
    }
}
