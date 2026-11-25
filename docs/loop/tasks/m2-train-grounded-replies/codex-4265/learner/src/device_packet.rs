use std::{
    fs::{self, File},
    io::Write,
    path::Path,
    process::Command,
    time::Instant,
};

use serde::Deserialize;
use uor_r4_integer::{
    discrete_d11::{spiralcore_orbit_roots, spiralcore_signed_axes},
    role_action::{Action, Candidate, Key, Row, Turn, ABSENT, MAX_ROWS, MAX_SIGNATURES},
};

use crate::Result;

const MAGIC: u32 = 0x3141_4352;
const FIT: u32 = 1;
const REPLAY: u32 = 2;
const HEADER_WORDS: usize = 8;
const KEY_WORDS: usize = 35;
const ROW_WORDS: usize = 40;
const CASE_WORDS: usize = 49;
const GEOMETRY_WORDS: usize = 64 * 8 + 16 * 8;
const MAX_CASES: usize = 65_536;
const MAX_TAPE: usize = 16 * 1024 * 1024;
const REPLAY_WORDS: usize = 2 + 13 * MAX_CAP;
pub const MAX_CAP: usize = 64;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
pub struct Frame {
    pub user_start: usize,
    pub user_end: usize,
    pub period: u32,
    pub other_sentence_ends: [u32; 2],
}

#[derive(Clone, Debug)]
pub struct Tape {
    pub ids: Vec<u32>,
    pub frame: Frame,
    pub eos: u32,
}

impl Tape {
    pub fn check(&self, vocabulary: u32) -> Result<()> {
        let Frame {
            user_start,
            user_end,
            period,
            other_sentence_ends,
        } = self.frame;
        if user_start > user_end || user_end > self.ids.len() || self.ids.len() > MAX_TAPE {
            return Err("invalid user-content tape bounds".into());
        }
        let special = [
            self.eos,
            period,
            other_sentence_ends[0],
            other_sentence_ends[1],
        ];
        if self.ids.iter().chain(&special).any(|&id| id >= vocabulary)
            || (0..special.len()).any(|i| special[..i].contains(&special[i]))
            || self.ids[user_start..user_end].contains(&self.eos)
        {
            return Err("invalid literal dialogue tape IDs or boundaries".into());
        }
        Ok(())
    }

    pub fn turn(&self) -> Turn<'_> {
        Turn {
            prompt: &self.ids,
            user_content: self.frame.user_start..self.frame.user_end,
            period: self.frame.period,
            other_sentence_ends: self.frame.other_sentence_ends,
            eos: self.eos,
        }
    }
}

#[derive(Copy, Clone)]
pub struct Case<'a> {
    pub tape: &'a Tape,
    pub key: Key,
    pub target: Option<Candidate>,
}

#[derive(Copy, Clone, Debug)]
pub struct DeviceRow {
    pub key: Key,
    pub action: Action,
    pub votes: [u32; 2],
}

impl DeviceRow {
    pub fn arm(&self, arm: usize) -> Row {
        Row {
            key: self.key,
            action: self.action,
            votes: self.votes[arm],
        }
    }
}

#[derive(Clone, Debug)]
pub struct DeviceReplay {
    pub outcome: u32,
    pub steps: Vec<[u32; 13]>,
}

fn put(bytes: &mut Vec<u8>, words: impl IntoIterator<Item = u32>) {
    for word in words {
        bytes.extend_from_slice(&word.to_le_bytes());
    }
}

fn put_key(bytes: &mut Vec<u8>, key: &Key) {
    put(bytes, key.instruction.map(|word| word as i32 as u32));
    put(bytes, [key.completed, key.recent[0], key.recent[1]]);
}

fn action_words(action: Action) -> [u32; 3] {
    [action.kind, action.a, action.b]
}

fn load_action(words: &[u32]) -> Action {
    Action {
        kind: words[0],
        a: words[1],
        b: words[2],
    }
}

pub fn fit_request(
    rows: &[DeviceRow],
    cases: &[Case<'_>],
    roots: &[u32],
    signatures: &[[u32; 2]],
) -> Result<Vec<u8>> {
    encode(FIT, rows, cases, 1, roots, signatures)
}

pub fn replay_request(
    rows: &[DeviceRow],
    cases: &[Case<'_>],
    cap: usize,
    roots: &[u32],
    signatures: &[[u32; 2]],
) -> Result<Vec<u8>> {
    encode(REPLAY, rows, cases, cap, roots, signatures)
}

fn encode(
    mode: u32,
    rows: &[DeviceRow],
    cases: &[Case<'_>],
    cap: usize,
    roots: &[u32],
    signatures: &[[u32; 2]],
) -> Result<Vec<u8>> {
    let tape_count: usize = cases
        .iter()
        .try_fold(0usize, |count, case| count.checked_add(case.tape.ids.len()))
        .ok_or("device tape counter overflow")?;
    if rows.is_empty()
        || rows.len() > MAX_ROWS
        || cases.is_empty()
        || cases.len() > MAX_CASES
        || tape_count == 0
        || tape_count > MAX_TAPE
        || cap == 0
        || cap > MAX_CAP
        || !(2..=1 << 20).contains(&roots.len())
        || !(1..=MAX_SIGNATURES).contains(&signatures.len())
    {
        return Err("device packet dimensions out of bounds".into());
    }
    let dimensions = HEADER_WORDS
        + ROW_WORDS * rows.len()
        + CASE_WORDS * cases.len()
        + tape_count
        + roots.len()
        + 2 * signatures.len()
        + GEOMETRY_WORDS;
    let mut bytes = Vec::with_capacity(4 * dimensions);
    put(
        &mut bytes,
        [
            MAGIC,
            mode,
            rows.len() as u32,
            cases.len() as u32,
            tape_count as u32,
            cap as u32,
            roots.len() as u32,
            signatures.len() as u32,
        ],
    );
    for row in rows {
        if mode == FIT && row.votes != [0; 2] {
            return Err("fit requires a zero initial state for both arms".into());
        }
        put_key(&mut bytes, &row.key);
        put(&mut bytes, action_words(row.action));
        put(&mut bytes, row.votes);
    }
    let mut offset = 0;
    for case in cases {
        let Tape { ids, frame, eos } = case.tape;
        put_key(&mut bytes, &case.key);
        put(
            &mut bytes,
            [
                offset,
                ids.len() as u32,
                frame.user_start as u32,
                frame.user_end as u32,
                frame.period,
                frame.other_sentence_ends[0],
                frame.other_sentence_ends[1],
                *eos,
            ],
        );
        if let Some(target) = case.target.filter(|_| mode == FIT) {
            put(&mut bytes, action_words(target.action));
            put(&mut bytes, [target.token, target.source, target.period]);
        } else if case.target.is_none() && mode == REPLAY {
            put(&mut bytes, [ABSENT; 6]);
        } else {
            return Err("targets belong only to fit packets".into());
        }
        offset += ids.len() as u32;
    }
    for case in cases {
        put(&mut bytes, case.tape.ids.iter().copied());
    }
    put(&mut bytes, roots.iter().copied());
    put(&mut bytes, signatures.iter().flatten().copied());
    put(
        &mut bytes,
        spiralcore_signed_axes().iter().copied().map(u32::from),
    );
    put(
        &mut bytes,
        spiralcore_orbit_roots()
            .iter()
            .flatten()
            .map(|&value| value as i32 as u32),
    );
    Ok(bytes)
}

fn words(bytes: &[u8]) -> Result<Vec<u32>> {
    if bytes.len() % 4 != 0 {
        return Err("truncated device integer word".into());
    }
    Ok(bytes
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().expect("word width")))
        .collect())
}

pub fn load_fit_rows(bytes: &[u8]) -> Result<(Vec<DeviceRow>, usize)> {
    let packet = words(bytes)?;
    let header = packet
        .get(..HEADER_WORDS)
        .ok_or("truncated fit packet header")?;
    let [magic, mode, rows, cases, tapes, cap, roots, signatures]: [u32; HEADER_WORDS] =
        header.try_into()?;
    let (rows, cases, tapes) = (rows as usize, cases as usize, tapes as usize);
    if magic != MAGIC
        || mode != FIT
        || cap != 1
        || rows == 0
        || rows > MAX_ROWS
        || cases == 0
        || cases > MAX_CASES
        || tapes == 0
        || tapes > MAX_TAPE
        || roots < 2
        || roots > 1 << 20
        || signatures == 0
        || signatures as usize > MAX_SIGNATURES
        || packet.len()
            != HEADER_WORDS
                + ROW_WORDS * rows
                + CASE_WORDS * cases
                + tapes
                + roots as usize
                + 2 * signatures as usize
                + GEOMETRY_WORDS
    {
        return Err("invalid fit request dimensions".into());
    }
    let mut result = Vec::with_capacity(rows);
    for row in packet[HEADER_WORDS..HEADER_WORDS + ROW_WORDS * rows].chunks_exact(ROW_WORDS) {
        let mut instruction = [0; 32];
        for (value, &word) in instruction.iter_mut().zip(row) {
            *value = i16::try_from(word as i32)?;
        }
        let key = Key {
            instruction,
            completed: row[32],
            recent: [row[33], row[34]],
        };
        result.push(DeviceRow {
            key,
            action: load_action(&row[35..38]),
            votes: [row[38], row[39]],
        });
    }
    if result.iter().any(|row| row.votes != [0; 2]) {
        return Err("nonzero initial fit state".into());
    }
    Ok((result, cases))
}

pub fn fit_votes(bytes: &[u8], rows: usize, cases: usize) -> Result<Vec<[u32; 2]>> {
    let votes = words(bytes)?;
    if votes.len() != 2 * rows {
        return Err("incomplete device fit word stream".into());
    }
    let votes: Vec<[u32; 2]> = votes
        .chunks_exact(2)
        .map(|credit| [credit[0], credit[1]])
        .collect();
    if votes
        .iter()
        .any(|&[token, joint]| joint > token || token as usize > cases)
        || !votes.iter().any(|&[token, joint]| token > joint)
        || !votes.iter().any(|&[_, joint]| joint != 0)
    {
        return Err(
            "device fit rejected invalid, all-zero or indistinguishable arm credits".into(),
        );
    }
    Ok(votes)
}

pub fn replays(bytes: &[u8], cases: usize, cap: usize) -> Result<Vec<[DeviceReplay; 2]>> {
    let tape = words(bytes)?;
    if tape.len() != 2 * cases * REPLAY_WORDS {
        return Err("incomplete device closed-loop word stream".into());
    }
    let parse = |row: &[u32]| -> Result<DeviceReplay> {
        let outcome = row[0];
        let steps = row[1] as usize;
        if ![1, 2, 3].contains(&outcome)
            || steps > cap
            || (outcome == 3 && steps != cap)
            || (outcome == 1 && steps == 0)
        {
            return Err("invalid device replay length or outcome".into());
        }
        let (active, tail) = row[2..].split_at(steps * 13);
        if tail.iter().any(|&padding| padding != 0) {
            return Err("nonzero device replay padding".into());
        }
        let steps = active
            .chunks_exact(13)
            .map(|step| step.try_into().expect("step width"))
            .collect();
        Ok(DeviceReplay { outcome, steps })
    };
    tape.chunks_exact(2 * REPLAY_WORDS)
        .map(|row| Ok([parse(&row[..REPLAY_WORDS])?, parse(&row[REPLAY_WORDS..])?]))
        .collect()
}

pub fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = File::options().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

/// Only the ahead-of-time device executable can produce these words. The
/// Rust process neither substitutes for nor retries a failed device launch.
pub fn run(device: &Path, request: &Path, output: &Path) -> Result<(Vec<u8>, u128, String)> {
    let start = Instant::now();
    let projection = output.with_extension("project.words");
    let status = Command::new(device)
        .arg(request)
        .arg(output)
        .arg(&projection)
        .status()?;
    let elapsed = start.elapsed().as_micros();
    if !status.success() {
        return Err(format!("CUDA executable failed: {status}").into());
    }
    let packet = fs::read(request)?;
    let expect = &packet[0..4 * HEADER_WORDS];
    let rows = u32::from_le_bytes(expect[8..12].try_into()?) as usize;
    let cases = u32::from_le_bytes(expect[12..16].try_into()?) as usize;
    let start = 4 * (HEADER_WORDS + rows * ROW_WORDS);
    let projected = fs::read(projection)?;
    let reference = packet[start..start + 4 * cases * CASE_WORDS]
        .chunks_exact(4 * CASE_WORDS)
        .flat_map(|case| case[..4 * KEY_WORDS].iter().copied());
    if projected.iter().copied().ne(reference) {
        return Err(
            "CUDA instruction/state key words disagree with shared typed projection".into(),
        );
    }
    Ok((fs::read(output)?, elapsed, crate::sha(&projected)))
}
