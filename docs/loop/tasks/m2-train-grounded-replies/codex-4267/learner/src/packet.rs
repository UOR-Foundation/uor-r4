use std::{
    fs::{self, OpenOptions},
    io::Write,
    path::Path,
    process::Command,
    time::Instant,
};

use serde::{Deserialize, Serialize};
use uor_r4_integer::{
    discrete_d11::{spiralcore_orbit_roots, spiralcore_signed_axes},
    role_action::{
        instruction::{Bank, Feature, Features, Match, Mode, Policy, Prototype},
        Action, Reader, Turn, ABSENT,
    },
};

use crate::{sha, Result, CAP};

const MAGIC: u32 = 0x3153_4944;
const WINDOWS: usize = 128;
pub const WIDTHS: usize = 5;
pub const BANKS: usize = 5;
const SLOTS: usize = 1 + 4 * WINDOWS;
const LABELS: usize = 4;
const PROTOTYPE_BYTES: usize = 80;
pub const BANK_BYTES: usize = 16 + LABELS * PROTOTYPE_BYTES;
pub const SCORE_BYTES: usize = 28;
const MAX_CAP: usize = 64;
const REPLAY_BYTES: usize = (2 + MAX_CAP * 13) * 4;
pub const TRAJECTORY_BYTES: usize = REPLAY_BYTES + 3 * SCORE_BYTES + 11 * 4 + 64 * MAX_CAP;

#[derive(Clone, Debug)]
pub struct Frame {
    pub tokens: Vec<u32>,
    pub start: usize,
    pub end: usize,
    pub period: u32,
    pub question: u32,
    pub bang: u32,
    pub eos: u32,
}

impl Frame {
    pub fn turn(&self) -> Turn<'_> {
        Turn {
            prompt: &self.tokens,
            user_content: self.start..self.end,
            period: self.period,
            other_sentence_ends: [self.question, self.bang],
            eos: self.eos,
        }
    }

    pub fn validate(&self, vocabulary: usize) -> Result<()> {
        let special = [self.period, self.question, self.bang, self.eos];
        if self.start > self.end
            || self.end > self.tokens.len()
            || self
                .tokens
                .iter()
                .chain(&special)
                .any(|&v| v as usize >= vocabulary)
            || special
                .iter()
                .enumerate()
                .any(|(i, v)| special[..i].contains(v))
        {
            return Err("invalid framed integer token tape".into());
        }
        Ok(())
    }
}

pub struct Request<'a> {
    pub frame: &'a Frame,
    pub family: u32,
    pub category: u32,
    pub take: bool,
    pub weight: u32,
    pub active: u32,
    pub witnessed: bool,
}

impl<'a> Request<'a> {
    pub fn replay(frame: &'a Frame) -> Self {
        Self {
            frame,
            family: 0,
            category: ABSENT,
            take: false,
            weight: 0,
            active: 0,
            witnessed: false,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Anchor {
    pub key: Feature,
    pub first: [u32; 3],
}

pub struct Replay<'a> {
    pub reader: &'a Reader,
    pub policy: &'a Policy,
    pub anchors: &'a [Anchor; 4],
    pub teacher: bool,
}

pub fn put_u32(bytes: &mut Vec<u8>, values: impl IntoIterator<Item = u32>) {
    for v in values {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
}

fn put_feature(bytes: &mut Vec<u8>, coordinates: &Feature) {
    for &coordinate in coordinates {
        bytes.extend_from_slice(&coordinate.to_le_bytes());
    }
}

fn put_bank(bytes: &mut Vec<u8>, bank: &Bank) -> Result<()> {
    if bank.prototypes.len() > LABELS {
        return Err("device packet supports four prototypes per bank".into());
    }
    let original = bytes.len();
    put_u32(bytes, [bank.width, bank.prototypes.len() as u32, 0, 0]);
    for p in &bank.prototypes {
        put_feature(bytes, &p.feature);
        put_u32(bytes, [p.target, p.votes, 0, 0]);
    }
    bytes.resize(original + BANK_BYTES, 0);
    Ok(())
}

pub fn encode(
    roots: &[u32],
    signatures: &[[u32; 2]],
    requests: &[Request<'_>],
    active: &[u32],
    families: usize,
    replay: Option<Replay<'_>>,
) -> Result<Vec<u8>> {
    if requests.is_empty()
        || requests.len() > 4096
        || active.len() > 1024
        || signatures.is_empty()
        || signatures.len() > 16
        || !(2..=(1 << 20)).contains(&roots.len())
    {
        return Err("invalid instruction packet shape".into());
    }
    let tape_count = requests
        .iter()
        .map(|request| request.frame.tokens.len())
        .sum::<usize>();
    if tape_count == 0 || tape_count > 16 * 1024 * 1024 {
        return Err("invalid instruction packet tape size".into());
    }
    let mut bytes = Vec::new();
    let (rows, mode, admission) = replay.as_ref().map_or((0, 0, false), |r| {
        let mode = if r.teacher {
            3
        } else {
            match r.policy.mode {
                Mode::Legacy => 0,
                Mode::Whole => 1,
                Mode::Phased => 2,
            }
        };
        (r.reader.rows().len(), mode, r.policy.learned_admission)
    });
    put_u32(
        &mut bytes,
        [
            MAGIC,
            if replay.is_some() { 2 } else { 1 },
            requests.len() as u32,
            tape_count as u32,
            roots.len() as u32,
            signatures.len() as u32,
            active.len() as u32,
            families as u32,
            rows as u32,
            mode,
            u32::from(admission),
            CAP as u32,
        ],
    );
    let mut offset = 0u32;
    for e in requests {
        e.frame.validate(roots.len())?;
        let t = e.frame;
        put_u32(
            &mut bytes,
            [
                offset,
                t.tokens.len() as u32,
                t.start as u32,
                t.end as u32,
                t.period,
                t.question,
                t.bang,
                t.eos,
                e.family,
                e.category,
                u32::from(e.take),
                e.weight,
                e.active,
                u32::from(e.witnessed),
            ],
        );
        offset += t.tokens.len() as u32;
    }
    for e in requests {
        put_u32(&mut bytes, e.frame.tokens.iter().copied());
    }
    put_u32(&mut bytes, roots.iter().copied());
    put_u32(&mut bytes, signatures.iter().flatten().copied());
    put_u32(
        &mut bytes,
        spiralcore_signed_axes().iter().copied().map(u32::from),
    );
    put_u32(
        &mut bytes,
        spiralcore_orbit_roots()
            .iter()
            .flatten()
            .map(|&v| v as i32 as u32),
    );
    if let Some(replay) = replay {
        let p = replay.policy;
        let [left, right] = p.released.as_slice() else {
            return Err("authorized replay requires the two full release banks".into());
        };
        if left.opening != 0 || right.opening != 2 {
            return Err("replay route representatives must be the two yield keys".into());
        }
        for bank in [&p.admission, &p.whole, &p.opening, &left.bank, &right.bank] {
            put_bank(&mut bytes, bank)?;
        }
        for a in replay.anchors {
            put_u32(&mut bytes, a.key.map(|v| v as i32 as u32));
            put_u32(&mut bytes, a.first);
        }
        for r in replay.reader.rows() {
            put_u32(&mut bytes, r.key.instruction.map(|v| v as i32 as u32));
            put_u32(
                &mut bytes,
                [
                    r.key.completed,
                    r.key.recent[0],
                    r.key.recent[1],
                    r.action.kind,
                    r.action.a,
                    r.action.b,
                    r.votes,
                    r.votes,
                ],
            );
        }
    } else {
        put_u32(&mut bytes, active.iter().copied());
    }
    Ok(bytes)
}

pub struct Words<'a> {
    bytes: &'a [u8],
}
impl<'a> Words<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self { bytes }
    }
    pub fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let (first, rest) = self
            .bytes
            .split_at_checked(count)
            .ok_or("truncated device words")?;
        self.bytes = rest;
        Ok(first)
    }
    pub fn word(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.take(4)?.try_into()?))
    }
    pub fn feature(&mut self) -> Result<Feature> {
        let mut result = [0; 32];
        for value in &mut result {
            *value = i16::from_le_bytes(self.take(2)?.try_into()?);
        }
        Ok(result)
    }
    pub fn finish(self) -> Result<()> {
        if self.bytes.is_empty() {
            Ok(())
        } else {
            Err("unexpected device trailer".into())
        }
    }
}

pub fn compare_projections(raw: &[u8], projected: &[(&Features, usize)]) -> Result<()> {
    let mut words = Words::new(raw);
    for (row, &(expected, length)) in projected.iter().enumerate() {
        if words.word()? as usize != length {
            return Err(format!("device/Rust instruction length drift at case {row}").into());
        }
        for width in 0..WIDTHS as u32 {
            let features = expected.windows(width);
            let available = if width == 0 { 1 } else { WINDOWS };
            for i in 0..available {
                let device = words.feature()?;
                let target = features.get(i).copied().unwrap_or([0; 32]);
                if device != target {
                    return Err(format!(
                        "device/Rust drift at case {row}, window width {width}, start {i}"
                    )
                    .into());
                }
            }
        }
    }
    words.finish()?;
    if raw.len() != projected.len() * (4 + 64 * SLOTS) {
        return Err("invalid device geometry byte count".into());
    }
    Ok(())
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Score {
    pub chosen: Option<Match>,
    pub distances: [u32; 4],
}
impl Score {
    pub fn read(words: &mut Words<'_>) -> Result<Self> {
        let target = words.word()?;
        let distance = words.word()?;
        let votes = words.word()?;
        if target >= LABELS as u32 && target != ABSENT {
            return Err("device returned unknown target".into());
        }
        let chosen = if target != ABSENT {
            if distance == ABSENT || votes == 0 {
                return Err("device returned invalid winning score".into());
            }
            Some(Match {
                target,
                distance,
                votes,
            })
        } else {
            if distance != ABSENT || votes != 0 {
                return Err("device returned dirty abstention score".into());
            }
            None
        };
        let mut distances = [0; 4];
        for d in &mut distances {
            *d = words.word()?;
        }
        Ok(Self { chosen, distances })
    }
    pub fn oracle(bank: &Bank, features: &Features) -> Self {
        let distances = std::array::from_fn(|i| {
            bank.distance_by_target(features, i as u32)
                .map_or(ABSENT, |m| m.distance)
        });
        Self {
            chosen: bank.select(features),
            distances,
        }
    }
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct Fitted {
    pub bank: Bank,
    pub minimum_recall: u32,
    pub correct: u32,
    pub origins: Vec<[u32; 2]>,
}
impl Fitted {
    pub fn read(words: &mut Words<'_>) -> Result<Self> {
        let width = words.word()?;
        let count = words.word()? as usize;
        let minimum_recall = words.word()?;
        let correct = words.word()?;
        if width >= WIDTHS as u32 || count > LABELS || minimum_recall > 4096 {
            return Err("invalid CUDA fitting result".into());
        }
        let mut bank = Bank {
            width,
            prototypes: Vec::with_capacity(count),
        };
        let mut origins = Vec::with_capacity(count);
        for _ in 0..count {
            let feature = words.feature()?;
            let target = words.word()?;
            let votes = words.word()?;
            let row = words.word()?;
            let slot = words.word()?;
            bank.prototypes.push(Prototype {
                feature,
                target,
                votes,
            });
            origins.push([row, slot]);
        }
        words.take((LABELS - count) * PROTOTYPE_BYTES)?;
        Ok(Self {
            bank,
            minimum_recall,
            correct,
            origins,
        })
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Physical {
    pub action: [u32; 3],
    pub token: u32,
    pub source: u32,
    pub period: u32,
}
impl Physical {
    pub fn read(words: &mut Words<'_>) -> Result<Option<Self>> {
        let kind = words.word()?;
        let a = words.word()?;
        let b = words.word()?;
        let token = words.word()?;
        let source = words.word()?;
        let period = words.word()?;
        Ok((kind != 0).then_some(Self {
            action: [kind, a, b],
            token,
            source,
            period,
        }))
    }
}
impl From<Action> for Physical {
    fn from(action: Action) -> Self {
        Self {
            action: [action.kind, action.a, action.b],
            token: 0,
            source: ABSENT,
            period: ABSENT,
        }
    }
}

#[derive(Clone, Debug, Serialize)]
pub struct Trajectory {
    pub outcome: u32,
    pub steps: Vec<[u32; 13]>,
    pub admission: Score,
    pub opening: Score,
    pub release: Score,
    pub opening_route: u32,
    pub release_route: u32,
    pub release_reached: bool,
    pub admitted: bool,
    pub has_declaration: bool,
    pub verified_first: Option<Physical>,
    pub active_keys: Vec<Feature>,
}
impl Trajectory {
    pub fn read(words: &mut Words<'_>) -> Result<Self> {
        let outcome = words.word()?;
        let count = words.word()? as usize;
        if !(1..=3).contains(&outcome) || count > CAP {
            return Err(
                "device rejected the cursor or returned invalid trajectory dimensions".into(),
            );
        }
        let mut steps = vec![[0; 13]; count];
        for step in &mut steps {
            for word in step {
                *word = words.word()?;
            }
        }
        words.take((MAX_CAP - count) * 13 * 4)?;
        let admission = Score::read(words)?;
        let opening = Score::read(words)?;
        let release = Score::read(words)?;
        let opening_route = words.word()?;
        let release_route = words.word()?;
        let release_reached = words.word()? != 0;
        let admitted = words.word()? != 0;
        let has_declaration = words.word()? != 0;
        let verified_first = Physical::read(words)?;
        let mut active_keys = Vec::with_capacity(count);
        for _ in 0..count {
            active_keys.push(words.feature()?);
        }
        words.take((MAX_CAP - count) * 64)?;
        Ok(Self {
            outcome,
            steps,
            admission,
            opening,
            release,
            opening_route,
            release_route,
            release_reached,
            admitted,
            has_declaration,
            verified_first,
            active_keys,
        })
    }
}

pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut out = OpenOptions::new().write(true).create_new(true).open(path)?;
    out.write_all(bytes)?;
    out.sync_all()?;
    Ok(())
}

pub struct Run {
    pub output: Vec<u8>,
    pub projection: Vec<u8>,
    pub receipt: serde_json::Value,
}

pub fn execute(device: &Path, request: &[u8], out: &Path) -> Result<Run> {
    fs::create_dir(out)?;
    let input = out.join("request.words");
    let output = out.join("device.words");
    let projection = out.join("projection.words");
    write_new(&input, request)?;
    let start = Instant::now();
    let result = Command::new(device)
        .args([&input, &output, &projection])
        .output()?;
    let elapsed = start.elapsed().as_micros();
    write_new(&out.join("device.stdout"), &result.stdout)?;
    write_new(&out.join("device.stderr"), &result.stderr)?;
    if !result.status.success() {
        return Err(format!(
            "AOT CUDA device failed: {}",
            String::from_utf8_lossy(&result.stderr)
        )
        .into());
    }
    let output = fs::read(output)?;
    let projection = fs::read(projection)?;
    let receipt = serde_json::json!({
        "request_sha256": sha(request), "device_words_sha256": sha(&output),
        "projection_sha256": sha(&projection), "device_invocation_elapsed_us": elapsed,
        "device_executable_sha256": sha(&fs::read(device)?),
    });
    write_new(
        &out.join("receipt.json"),
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    Ok(Run {
        output,
        projection,
        receipt,
    })
}
