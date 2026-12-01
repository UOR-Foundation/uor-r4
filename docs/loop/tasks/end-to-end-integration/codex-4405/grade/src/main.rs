use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{cmp::Reverse, collections::BTreeMap, error::Error, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const VOCAB: usize = 4096;
const WIDTH: usize = 64;
const CAP: usize = 32;
const EOS: u16 = 1;
const PAIRS: usize = 8;

fn require(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(why.into())
    }
}
fn sha(data: &[u8]) -> String {
    format!("{:x}", Sha256::digest(data))
}
fn token_sha(tokens: &[u16]) -> String {
    sha(&tokens
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}
fn read(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let data = fs::read(path)?;
    require(
        sha(&data) == expected,
        &format!("digest mismatch at {}", path.display()),
    )?;
    Ok(data)
}
fn jsonl<T: DeserializeOwned>(data: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(data)?
        .lines()
        .map(|s| Ok(serde_json::from_str(s)?))
        .collect()
}
fn digest_format(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

#[derive(Deserialize)]
struct Request {
    id: usize,
    recipient_prefix: Vec<u16>,
    donor_prefix: Vec<u16>,
    prompt_len: usize,
    splice_after: usize,
    sham_after: usize,
}

#[derive(Deserialize)]
struct Truth {
    id: usize,
    recipient_history_id: usize,
    donor_history_id: usize,
    offset: usize,
    recipient_target: u16,
    donor_target: u16,
    recipient_answer: Vec<u16>,
    donor_answer: Vec<u16>,
}

#[derive(Deserialize)]
struct Set<T> {
    rows: Vec<T>,
}

#[derive(Deserialize)]
struct Probe {
    id: usize,
    pair: usize,
    history_id: usize,
    partner_id: usize,
    site: String,
    offset: usize,
    own: u16,
    rival: u16,
    prefix_u16le_sha256: String,
}

#[derive(Deserialize)]
struct PriorPrompt {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
struct PriorTruth {
    id: usize,
    original: Vec<u16>,
    exchanged: Vec<u16>,
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
struct State {
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

impl State {
    fn valid(&self) -> bool {
        digest_format(&self.carry_i32le_sha256) && digest_format(&self.shift_hist_i32le_sha256)
    }
}

#[derive(Clone, Deserialize, PartialEq, Eq)]
struct Election {
    #[serde(flatten)]
    state: State,
    winner: u16,
    coarse_q15: Vec<i32>,
    fine_q15_by_original_id: Vec<i32>,
    rank_by_original_id: Vec<usize>,
}

#[derive(Deserialize)]
struct PriorRow {
    id: usize,
    prefix_u16le_sha256: String,
    #[serde(flatten)]
    election: Election,
}

#[derive(Deserialize)]
struct Prior {
    condition: String,
    checkpoint_sha256: String,
    vocab_perm: Vec<usize>,
    rows: Vec<PriorRow>,
}

#[derive(Deserialize)]
struct Ordinary {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    state_boundaries: Vec<PriorState>,
    stop: String,
}

#[derive(Deserialize)]
struct PriorState {
    tokens_seen: usize,
    #[serde(flatten)]
    state: State,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Direction {
    Recipient,
    Donor,
}

#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
enum Arm {
    Identity,
    Carry,
    Shift,
    Full,
    Sham,
}

const ARMS: [Arm; 5] = [Arm::Identity, Arm::Carry, Arm::Shift, Arm::Full, Arm::Sham];
const DIRECTIONS: [Direction; 2] = [Direction::Recipient, Direction::Donor];

#[derive(Deserialize)]
struct Row {
    id: usize,
    direction: Direction,
    arm: Arm,
    initial: State,
    boundary: Election,
    generated: Vec<u16>,
    generated_states: Vec<State>,
}

#[derive(Deserialize)]
struct Capture {
    schema: String,
    condition: String,
    checkpoint_sha256: String,
    projection_sha256: String,
    vocab_perm: Vec<usize>,
    rows: Vec<Row>,
}

impl Election {
    fn validate(&self, perm: &[usize]) -> Result<()> {
        require(
            self.state.valid()
                && self.coarse_q15.len() == WIDTH
                && self.fine_q15_by_original_id.len() == VOCAB
                && self.rank_by_original_id.len() == VOCAB,
            "invalid boundary state or election shape",
        )?;
        let mut ids: Vec<_> = (1..VOCAB).collect();
        ids.sort_unstable_by_key(|&id| {
            let slot = perm[id];
            let cell = slot / WIDTH;
            (
                Reverse(self.coarse_q15[cell]),
                cell,
                Reverse(self.fine_q15_by_original_id[id]),
                slot,
            )
        });
        require(
            usize::from(self.winner) == ids[0]
                && self.rank_by_original_id[0] == 0
                && ids
                    .iter()
                    .enumerate()
                    .all(|(rank, &id)| self.rank_by_original_id[id] == rank + 1),
            "physical winner or rank disagrees with full original-ID election",
        )
    }

    fn margin(&self, own: u16, other: u16, perm: &[usize]) -> i64 {
        let own = usize::from(own);
        let other = usize::from(other);
        let a = perm[own] / WIDTH;
        let b = perm[other] / WIDTH;
        let (a, b) = if a == b {
            (
                self.fine_q15_by_original_id[own],
                self.fine_q15_by_original_id[other],
            )
        } else {
            (self.coarse_q15[a], self.coarse_q15[b])
        };
        i64::from(a) - i64::from(b)
    }

    fn strongest_third(&self, own: u16, partner: u16) -> u16 {
        [1, 2, 3]
            .into_iter()
            .find_map(|rank| {
                self.rank_by_original_id
                    .iter()
                    .position(|&r| r == rank)
                    .map(|id| id as u16)
                    .filter(|&id| id != own && id != partner)
            })
            .unwrap_or(self.winner)
    }
}

fn valid_id(id: u16) -> bool {
    usize::from(id) < VOCAB && id != 0
}

fn valid_reply(tokens: &[u16]) -> bool {
    let Some((&last, body)) = tokens.split_last() else {
        return false;
    };
    tokens.len() <= CAP
        && (last == EOS || tokens.len() == CAP)
        && tokens.iter().copied().all(valid_id)
        && !body.contains(&EOS)
}

fn same_rollout(a: &Row, b: &Row) -> bool {
    a.generated == b.generated && a.generated_states == b.generated_states
}

fn verify_splice(row: &Row, dest: &Row, source: &Row, peer_sham: &Row) -> Result<()> {
    let expected = match row.arm {
        Arm::Identity => (
            &dest.initial.carry_i32le_sha256,
            &dest.initial.shift_hist_i32le_sha256,
        ),
        Arm::Carry => (
            &source.initial.carry_i32le_sha256,
            &dest.initial.shift_hist_i32le_sha256,
        ),
        Arm::Shift => (
            &dest.initial.carry_i32le_sha256,
            &source.initial.shift_hist_i32le_sha256,
        ),
        Arm::Full => (
            &source.initial.carry_i32le_sha256,
            &source.initial.shift_hist_i32le_sha256,
        ),
        Arm::Sham => (
            &peer_sham.initial.carry_i32le_sha256,
            &peer_sham.initial.shift_hist_i32le_sha256,
        ),
    };
    require(
        row.initial.valid()
            && expected
                == (
                    &row.initial.carry_i32le_sha256,
                    &row.initial.shift_hist_i32le_sha256,
                ),
        "component provenance differs from registered splice",
    )?;
    match row.arm {
        Arm::Full => require(
            row.boundary == source.boundary && same_rollout(row, source),
            "full transplant fails donor replay",
        ),
        Arm::Sham => require(
            row.boundary == dest.boundary && same_rollout(row, dest),
            "sham fails same-state replay",
        ),
        _ => Ok(()),
    }
}

#[derive(Serialize, Default)]
struct Transitions {
    gained: usize,
    lost: usize,
    kept: usize,
    absent: usize,
}

impl Transitions {
    fn add(&mut self, before: bool, after: bool) {
        match (before, after) {
            (false, true) => self.gained += 1,
            (true, false) => self.lost += 1,
            (true, true) => self.kept += 1,
            (false, false) => self.absent += 1,
        }
    }
}

#[derive(Serialize, Default)]
struct Orientation {
    source_directed: usize,
    same_margin: usize,
    destination_directed: usize,
    any_winner_changed: usize,
    first_wrong_destination: ErrorOffsets,
    first_wrong_source: ErrorOffsets,
}

#[derive(Serialize, Default)]
struct ErrorOffsets {
    exact: usize,
    offsets: BTreeMap<usize, usize>,
}

impl ErrorOffsets {
    fn add(&mut self, emitted: &[u16], target: &[u16]) {
        if emitted == target {
            self.exact += 1;
        } else {
            let offset = emitted
                .iter()
                .zip(target)
                .take_while(|(a, b)| a == b)
                .count();
            *self.offsets.entry(offset).or_default() += 1;
        }
    }
}

#[derive(Serialize, Default)]
struct Counts {
    rows: usize,
    eligible_pairs: usize,
    any_winner_changed_rows: usize,
    recipient_direction: Orientation,
    donor_direction: Orientation,
    source_preference_pair_transition: Transitions,
    destination_preference_pair_transition: Transitions,
    source_full_vocab_pair_transition: Transitions,
    destination_full_vocab_pair_transition: Transitions,
    source_exact_pair_transition: Transitions,
    destination_exact_pair_transition: Transitions,
    same_cell_rows: usize,
    source_directed_rows: usize,
    source_directed_pairs: usize,
    destination_directed_rows: usize,
    unchanged_margin_rows: usize,
    crosses_zero_toward_source_rows: usize,
    crosses_zero_toward_source_pairs: usize,
    source_over_destination_rows: usize,
    source_over_destination_pairs: usize,
    tied_target_rows: usize,
    destination_full_vocab_wins: usize,
    destination_full_vocab_win_pairs: usize,
    source_full_vocab_wins: usize,
    source_full_vocab_win_pairs: usize,
    source_election_gain_rows: usize,
    third_full_vocab_wins: usize,
    source_exact_eos_rows: usize,
    source_exact_eos_pairs: usize,
    destination_exact_eos_rows: usize,
    destination_exact_eos_pairs: usize,
    actual_eos_rows: usize,
    cap_rows: usize,
    carry_differs_at_cut_rows: usize,
    shift_differs_at_cut_rows: usize,
    margins: Vec<Margins>,
}

#[derive(Serialize)]
struct Margins {
    same_cell: bool,
    identity_own_minus_partner_q15: i64,
    own_minus_partner_q15: i64,
    own_minus_strongest_third_q15: i64,
    partner_minus_strongest_third_q15: i64,
    own_rank: usize,
    partner_rank: usize,
    strongest_third_rank: usize,
}

impl Counts {
    fn add_pair(&mut self, rows: [&Row; 2], baselines: [&Row; 2], t: &Truth, perm: &[usize]) {
        self.eligible_pairs += 1;
        let targets = [t.recipient_target, t.donor_target];
        let answers = [&t.recipient_answer, &t.donor_answer];
        let mut directed = [false; 2];
        let mut crossed = [false; 2];
        let mut preferred = [false; 2];
        let mut source_wins = [false; 2];
        let mut destination_wins = [false; 2];
        let mut source_exact = [false; 2];
        let mut destination_exact = [false; 2];
        let mut identity_prefers = [[false; 2]; 2];
        let mut destination_prefers = [false; 2];
        let mut identity_wins = [[false; 2]; 2];
        let mut identity_exact = [[false; 2]; 2];
        let orientations = [&mut self.recipient_direction, &mut self.donor_direction];
        for (i, (row, orientation)) in rows.into_iter().zip(orientations).enumerate() {
            let own = targets[i];
            let partner = targets[1 - i];
            let prior = &baselines[i].boundary;
            let e = &row.boundary;
            let third = e.strongest_third(own, partner);
            let margin = e.margin(own, partner, perm);
            let original = prior.margin(own, partner, perm);
            let same_cell = perm[usize::from(own)] / WIDTH == perm[usize::from(partner)] / WIDTH;
            directed[i] = margin < original;
            destination_prefers[i] = margin > 0;
            identity_prefers[0][i] = original < 0;
            identity_prefers[1][i] = original > 0;
            identity_wins[0][i] = prior.winner == partner;
            identity_wins[1][i] = prior.winner == own;
            identity_exact[0][i] = baselines[i].generated == *answers[1 - i];
            identity_exact[1][i] = baselines[i].generated == *answers[i];
            let winner_changed = usize::from(e.winner != prior.winner);
            self.any_winner_changed_rows += winner_changed;
            orientation.any_winner_changed += winner_changed;
            orientation.source_directed += usize::from(directed[i]);
            orientation.same_margin += usize::from(margin == original);
            orientation.destination_directed += usize::from(margin > original);
            orientation
                .first_wrong_destination
                .add(&row.generated, answers[i]);
            orientation
                .first_wrong_source
                .add(&row.generated, answers[1 - i]);
            crossed[i] = original >= 0 && margin < 0;
            preferred[i] = margin < 0;
            source_wins[i] = e.winner == partner;
            destination_wins[i] = e.winner == own;
            source_exact[i] = row.generated == *answers[1 - i];
            destination_exact[i] = row.generated == *answers[i];
            self.rows += 1;
            self.same_cell_rows += usize::from(same_cell);
            self.source_directed_rows += usize::from(directed[i]);
            self.destination_directed_rows += usize::from(margin > original);
            self.unchanged_margin_rows += usize::from(margin == original);
            self.crosses_zero_toward_source_rows += usize::from(crossed[i]);
            self.source_over_destination_rows += usize::from(preferred[i]);
            self.tied_target_rows += usize::from(margin == 0);
            self.destination_full_vocab_wins += usize::from(destination_wins[i]);
            self.source_full_vocab_wins += usize::from(source_wins[i]);
            self.source_election_gain_rows +=
                usize::from(source_wins[i] && prior.winner != partner);
            self.third_full_vocab_wins += usize::from(e.winner == third);
            self.source_exact_eos_rows += usize::from(source_exact[i]);
            self.destination_exact_eos_rows += usize::from(destination_exact[i]);
            self.actual_eos_rows += usize::from(row.generated.last() == Some(&EOS));
            self.cap_rows += usize::from(row.generated.last() != Some(&EOS));
            self.carry_differs_at_cut_rows += usize::from(
                row.initial.carry_i32le_sha256 != baselines[i].initial.carry_i32le_sha256,
            );
            self.shift_differs_at_cut_rows += usize::from(
                row.initial.shift_hist_i32le_sha256 != baselines[i].initial.shift_hist_i32le_sha256,
            );
            self.margins.push(Margins {
                same_cell,
                identity_own_minus_partner_q15: original,
                own_minus_partner_q15: margin,
                own_minus_strongest_third_q15: e.margin(own, third, perm),
                partner_minus_strongest_third_q15: e.margin(partner, third, perm),
                own_rank: e.rank_by_original_id[usize::from(own)],
                partner_rank: e.rank_by_original_id[usize::from(partner)],
                strongest_third_rank: e.rank_by_original_id[usize::from(third)],
            });
        }
        let both = |s| s == [true; 2];
        self.source_preference_pair_transition
            .add(both(identity_prefers[0]), both(preferred));
        self.destination_preference_pair_transition
            .add(both(identity_prefers[1]), both(destination_prefers));
        self.source_full_vocab_pair_transition
            .add(both(identity_wins[0]), both(source_wins));
        self.destination_full_vocab_pair_transition
            .add(both(identity_wins[1]), both(destination_wins));
        self.source_exact_pair_transition
            .add(both(identity_exact[0]), both(source_exact));
        self.destination_exact_pair_transition
            .add(both(identity_exact[1]), both(destination_exact));
        self.source_directed_pairs += usize::from(directed == [true; 2]);
        self.crosses_zero_toward_source_pairs += usize::from(crossed == [true; 2]);
        self.source_over_destination_pairs += usize::from(preferred == [true; 2]);
        self.destination_full_vocab_win_pairs += usize::from(destination_wins == [true; 2]);
        self.source_full_vocab_win_pairs += usize::from(source_wins == [true; 2]);
        self.source_exact_eos_pairs += usize::from(source_exact == [true; 2]);
        self.destination_exact_eos_pairs += usize::from(destination_exact == [true; 2]);
    }
}

const CHECKPOINTS: [&str; 2] = [
    "e0100cc7b03bbeb7a39f9080816f03221ec13f87740ff7c0a5b32f18f8f5e871",
    "ae25575d9375a1c05a7c203d02c1c06a264368e3358702733f3f91aeffdcb1ad",
];
const PRIOR_OBSERVATIONS: [&str; 2] = [
    "ae97f100bb24f0ffc650786bf0539dcb77bac197f393407f4857e55f84682e9d",
    "8668705eb9efacabec084dd0e53e0a682de5c7e4fe633232e7e0e35b6e79bf9a",
];
const PRIOR_ORDINARY: [&str; 2] = [
    "f6155b6317fb7bbccb7807cf802c8fe163a8905abd5e57be5515629376f8bf53",
    "17419014ea98bd26120a9050fb8368ff432848fc51b8b33685ae695fafc7494c",
];
const PRIOR_PANEL: [&str; 3] = [
    "7a1bb25926c7e6b4fca04bdadc7e0c83b70e418c223d5378c4b807afa12745c6",
    "2a2a41c676ae99626caac89fb528ee9d13e696847b8171c4fb026b78be617bf6",
    "c03838b0ed55c7d0b3a819fcfe6c66c01d42458d49f102f3f373df59fbb0162d",
];

struct Panel {
    projection_sha256: String,
    truths: BTreeMap<usize, Truth>,
    requests: BTreeMap<usize, Request>,
    probes: BTreeMap<usize, Probe>,
}

impl Panel {
    fn read(prior: &Path, requests: &Path, truth: &Path, truth_pin: &str) -> Result<Self> {
        let request_bytes = fs::read(requests)?;
        let requests: Vec<Request> = jsonl(&request_bytes)?;
        let truths: Vec<Truth> = jsonl(&read(truth, truth_pin)?)?;
        let dir = prior.join("cross-panel");
        let old_projection: Set<PriorPrompt> =
            serde_json::from_slice(&read(&dir.join("projection.json"), PRIOR_PANEL[0])?)?;
        let old_truth: Set<PriorTruth> =
            serde_json::from_slice(&read(&dir.join("truth.json"), PRIOR_PANEL[1])?)?;
        let old_plan: Set<Probe> =
            serde_json::from_slice(&read(&dir.join("probes.json"), PRIOR_PANEL[2])?)?;
        let prompts: BTreeMap<_, _> = old_projection.rows.into_iter().map(|r| (r.id, r)).collect();
        let old_truth: BTreeMap<_, _> = old_truth.rows.into_iter().map(|r| (r.id, r)).collect();
        let probes: BTreeMap<_, _> = old_plan
            .rows
            .into_iter()
            .filter(|r| r.site == "divergence")
            .map(|r| (r.history_id, r))
            .collect();
        let requests: BTreeMap<_, _> = unique(requests, |r| r.id)?;
        let truths: BTreeMap<_, _> = unique(truths, |r| r.id)?;
        require(
            probes.len() == PAIRS * 2
                && requests.keys().copied().eq(0..PAIRS)
                && truths.keys().copied().eq(0..PAIRS),
            "wrong panel denominator",
        )?;
        for (id, t) in &truths {
            let request = &requests[id];
            require(
                t.recipient_history_id == 2 * id && t.donor_history_id == 2 * id + 1,
                "incorrect recipient/donor orientation",
            )?;
            let histories = [t.recipient_history_id, t.donor_history_id];
            let answers = [&t.recipient_answer, &t.donor_answer];
            let targets = [t.recipient_target, t.donor_target];
            let prefixes = [&request.recipient_prefix, &request.donor_prefix];
            require(
                request.prompt_len.checked_add(t.offset) == Some(prefixes[0].len())
                    && prefixes[0].len() == prefixes[1].len()
                    && prefixes[0] != prefixes[1]
                    && targets[0] != targets[1],
                "invalid matched-prefix or divergent target",
            )?;
            let mut differing = prefixes[0]
                .iter()
                .zip(prefixes[1])
                .enumerate()
                .filter_map(|(i, (a, b))| (a != b).then_some(i));
            let first = differing.next().ok_or("no changed prompt ID")?;
            let last = differing.next_back().unwrap_or(first);
            require(
                first == request.sham_after && first > 0
                    && last + 1 == request.splice_after && request.splice_after < request.prompt_len,
                "splice must use the exact first and last changed IDs, with a nonempty common suffix",
            )?;
            for i in 0..2 {
                let history = histories[i];
                let p = probes.get(&history).ok_or("no sealed divergence probe")?;
                let q = prompts.get(&history).ok_or("no sealed prompt")?;
                let old = old_truth.get(&history).ok_or("no sealed labels")?;
                let answer = answers[i];
                let prefix = prefixes[i];
                require(
                    p.pair == *id
                        && p.partner_id == histories[1 - i]
                        && p.offset == t.offset
                        && p.own == targets[i]
                        && p.rival == targets[1 - i]
                        && valid_reply(answer)
                        && answer.last() == Some(&EOS)
                        && answer.get(t.offset) == Some(&targets[i])
                        && answer.get(..t.offset) == answers[1 - i].get(..t.offset)
                        && *answer == old.original
                        && *answers[1 - i] == old.exchanged
                        && prefix[..request.prompt_len] == q.prefix
                        && prefix[request.prompt_len..] == answer[..t.offset]
                        && token_sha(prefix) == p.prefix_u16le_sha256,
                    "4405 panel differs from sealed 4404",
                )?;
            }
        }
        Ok(Self {
            projection_sha256: sha(&request_bytes),
            truths,
            requests,
            probes,
        })
    }
}

fn unique<K: Ord, V>(rows: Vec<V>, key: impl Fn(&V) -> K) -> Result<BTreeMap<K, V>> {
    let mut out = BTreeMap::new();
    for row in rows {
        require(
            out.insert(key(&row), row).is_none(),
            "duplicate keyed input row",
        )?;
    }
    Ok(out)
}

fn grade(root: &Path, panel: &Panel, index: usize, capture: &Capture) -> Result<[Counts; 5]> {
    let condition = format!("band{index}");
    let dir = root.join("measure-v1").join("crossover").join(&condition);
    let prior: Prior = serde_json::from_slice(&read(
        &dir.join("observation.json"),
        PRIOR_OBSERVATIONS[index],
    )?)?;
    let ordinary: Vec<Ordinary> = jsonl(&read(
        &dir.join("ordinary/capture.jsonl"),
        PRIOR_ORDINARY[index],
    )?)?;
    let prior_rows = unique(prior.rows, |r| r.id)?;
    let ordinary = unique(ordinary, |r| r.id)?;
    require(
        capture.schema == "uor-r4.4405-state-splice/1"
            && capture.condition == condition
            && prior.condition == condition
            && capture.checkpoint_sha256 == CHECKPOINTS[index]
            && prior.checkpoint_sha256 == CHECKPOINTS[index]
            && capture.projection_sha256 == panel.projection_sha256
            && capture.vocab_perm == prior.vocab_perm
            && capture.vocab_perm.len() == VOCAB,
        "wrong capture identity",
    )?;
    let perm = &capture.vocab_perm;
    let mut sorted = perm.clone();
    sorted.sort_unstable();
    require(
        sorted.into_iter().eq(0..VOCAB),
        "wrong vocabulary permutation",
    )?;
    require(
        capture.rows.len() == PAIRS * DIRECTIONS.len() * ARMS.len(),
        "wrong capture cardinality",
    )?;
    let mut records = BTreeMap::new();
    for r in &capture.rows {
        require(
            records.insert((r.id, r.direction, r.arm), r).is_none(),
            "duplicate capture row",
        )?;
        r.boundary.validate(perm)?;
        require(
            valid_reply(&r.generated)
                && r.generated.len() == r.generated_states.len()
                && r.generated_states.iter().all(State::valid),
            "invalid physical self-fed trace",
        )?;
    }
    let find = |id, direction, arm| {
        records
            .get(&(id, direction, arm))
            .copied()
            .ok_or("missing capture row")
    };
    let mut counts: [Counts; 5] = std::array::from_fn(|_| Counts::default());
    for (&id, truth) in &panel.truths {
        let prompt = &panel.requests[&id];
        let ids = [truth.recipient_history_id, truth.donor_history_id];
        let prefixes = [&prompt.recipient_prefix, &prompt.donor_prefix];
        let intact = [
            find(id, Direction::Recipient, Arm::Identity)?,
            find(id, Direction::Donor, Arm::Identity)?,
        ];
        for i in 0..2 {
            let probe = &panel.probes[&ids[i]];
            let old = prior_rows
                .get(&probe.id)
                .ok_or("missing sealed probe capture")?;
            let trace = ordinary
                .get(&ids[i])
                .ok_or("missing sealed ordinary capture")?;
            let r = intact[i];
            require(
                old.prefix_u16le_sha256 == probe.prefix_u16le_sha256 && old.election == r.boundary,
                "identity differs from sealed divergence capture",
            )?;
            let ended = trace.emitted.last() == Some(&EOS);
            require(
                trace.prefix_u16le_sha256 == token_sha(&prefixes[i][..prompt.prompt_len])
                    && trace.emitted == r.generated
                    && trace.stop == if ended { "eos" } else { "cap" },
                "identity differs from sealed ordinary response",
            )?;
            require(
                trace.state_boundaries.len() == r.generated_states.len() + usize::from(!ended)
                    && trace
                        .state_boundaries
                        .iter()
                        .zip(&r.generated_states)
                        .enumerate()
                        .all(|(step, (state, new))| {
                            state.tokens_seen == prompt.prompt_len + step && state.state == *new
                        }),
                "identity differs from sealed ordinary self-fed state",
            )?;
        }
        for (arm, counter) in ARMS.into_iter().zip(&mut counts) {
            let rows = [
                find(id, Direction::Recipient, arm)?,
                find(id, Direction::Donor, arm)?,
            ];
            for i in 0..2 {
                let peer_sham = find(id, DIRECTIONS[1 - i], Arm::Sham)?;
                verify_splice(rows[i], intact[i], intact[1 - i], peer_sham)?;
            }
            counter.add_pair(rows, intact, truth, perm);
        }
    }
    Ok(counts)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [root, requests, truth, pin, band0, band1] = args.as_slice() else {
        return Err("usage: carry-state-grade 4404_ROOT REQUEST.jsonl TRUTH.jsonl TRUTH_SHA256 BAND0.json BAND1.json".into());
    };
    let root = Path::new(root);
    let panel = Panel::read(root, Path::new(requests), Path::new(truth), pin)?;
    let mut result = BTreeMap::new();
    for (index, path) in [band0, band1].into_iter().enumerate() {
        let capture: Capture =
            serde_json::from_slice(&fs::read(path).map_err(|e| format!("capture {path}: {e}"))?)?;
        let [identity, carry, shift, full, sham] = grade(root, &panel, index, &capture)?;
        result.insert(
            format!("band{index}"),
            json!({
                "identity": identity, "carry": carry, "shift": shift, "full": full, "sham": sham,
            }),
        );
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4.4405-state-splice-grade/1",
            "panel": "opened_fixed_question_edited_year",
            "pairs": PAIRS,
            "intact_divergence_and_ordinary_4404_replay": true,
            "reciprocal_full_and_same_state_sham_replay": true,
            "checkpoint": result,
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn permutation() -> Vec<usize> {
        (0..VOCAB).collect()
    }

    fn state(carry: char, shift: char) -> State {
        State {
            carry_i32le_sha256: carry.to_string().repeat(64),
            shift_hist_i32le_sha256: shift.to_string().repeat(64),
        }
    }

    fn election(a: i32, b: i32, third: i32) -> Election {
        let mut fine = vec![-10; VOCAB];
        fine[2] = a;
        fine[3] = b;
        fine[4] = third;
        let mut eligible: Vec<_> = (1..VOCAB).collect();
        eligible.sort_unstable_by_key(|&id| (id / WIDTH, Reverse(fine[id]), id));
        let mut ranks = vec![0; VOCAB];
        for (rank, &id) in eligible.iter().enumerate() {
            ranks[id] = rank + 1;
        }
        Election {
            state: state('a', 'b'),
            winner: eligible[0] as u16,
            coarse_q15: vec![0; WIDTH],
            fine_q15_by_original_id: fine,
            rank_by_original_id: ranks,
        }
    }

    fn row(arm: Arm, initial: State, boundary: Election, answer: u16) -> Row {
        Row {
            id: 0,
            arm,
            direction: Direction::Recipient,
            initial,
            boundary,
            generated: vec![answer, EOS],
            generated_states: vec![state('c', 'd'), state('e', 'f')],
        }
    }

    fn truth() -> Truth {
        Truth {
            id: 0,
            recipient_history_id: 0,
            donor_history_id: 1,
            offset: 0,
            recipient_target: 2,
            donor_target: 3,
            recipient_answer: vec![2, EOS],
            donor_answer: vec![3, EOS],
        }
    }

    #[test]
    fn directed_preferences_and_actual_wins_have_separate_both_side_counts() {
        let left = row(Arm::Identity, state('a', 'a'), election(5, 2, 1), 2);
        let right = row(Arm::Identity, state('b', 'b'), election(2, 5, 1), 3);
        let carry_left = row(Arm::Carry, state('b', 'a'), election(2, 6, 9), 3);
        let carry_right = row(Arm::Carry, state('a', 'b'), election(6, 2, 9), 2);
        let mut score = Counts::default();
        score.add_pair(
            [&carry_left, &carry_right],
            [&left, &right],
            &truth(),
            &permutation(),
        );
        assert_eq!(score.source_directed_pairs, 1);
        assert_eq!(score.crosses_zero_toward_source_pairs, 1);
        assert_eq!(score.source_over_destination_pairs, 1);
        assert_eq!(score.source_full_vocab_win_pairs, 0);
        assert_eq!(score.third_full_vocab_wins, 2);
        assert_eq!(score.margins[0].own_minus_partner_q15, -4);
        assert_eq!(score.margins[0].own_minus_strongest_third_q15, -7);
        assert_eq!(score.margins[0].partner_minus_strongest_third_q15, -3);
        assert_eq!(score.source_exact_eos_pairs, 1);
        let mut partial = Counts::default();
        partial.add_pair(
            [&carry_left, &right],
            [&left, &right],
            &truth(),
            &permutation(),
        );
        assert_eq!(partial.source_directed_rows, 1);
        assert_eq!(partial.source_directed_pairs, 0);

        let mut swapped = Counts::default();
        swapped.add_pair([&right, &left], [&left, &right], &truth(), &permutation());
        assert_eq!(swapped.source_election_gain_rows, 2);
        assert_eq!(swapped.source_full_vocab_win_pairs, 1);
    }

    #[test]
    fn ties_do_not_get_strict_preference_even_if_election_breaks_tie() {
        let row = row(Arm::Identity, state('a', 'a'), election(5, 5, 1), 2);
        let mut score = Counts::default();
        score.add_pair([&row, &row], [&row, &row], &truth(), &permutation());
        assert_eq!(score.tied_target_rows, 2);
        assert_eq!(score.source_over_destination_rows, 0);
        assert_eq!(score.source_full_vocab_wins, 1);
        assert_eq!(score.source_full_vocab_win_pairs, 0);
    }

    #[test]
    fn independently_reconstructed_election_refuses_wrong_physical_winner() {
        let mut e = election(3, 5, 9);
        assert!(e.validate(&permutation()).is_ok());
        e.winner = 3;
        assert!(e.validate(&permutation()).is_err());
    }

    #[test]
    fn exact_full_and_sham_replay_refuse_wrong_component_and_self_fed_state() {
        let dest = row(Arm::Identity, state('a', 'a'), election(5, 2, 1), 2);
        let src = row(Arm::Identity, state('b', 'b'), election(2, 5, 1), 3);
        let sham = row(Arm::Sham, state('0', '0'), dest.boundary.clone(), 2);
        let peer_sham = row(Arm::Sham, state('0', '0'), src.boundary.clone(), 3);
        let mut full = row(Arm::Full, src.initial.clone(), src.boundary.clone(), 3);
        assert!(verify_splice(&sham, &dest, &src, &peer_sham).is_ok());
        assert!(verify_splice(&full, &dest, &src, &peer_sham).is_ok());
        full.generated_states[0] = state('0', '0');
        assert!(verify_splice(&full, &dest, &src, &peer_sham).is_err());
        let mut carry = row(Arm::Carry, state('b', 'a'), election(4, 2, 1), 2);
        assert!(verify_splice(&carry, &dest, &src, &peer_sham).is_ok());
        carry.initial = state('a', 'b');
        assert!(verify_splice(&carry, &dest, &src, &peer_sham).is_err());
        let bad_sham = row(Arm::Sham, state('0', '0'), src.boundary.clone(), 3);
        assert!(verify_splice(&bad_sham, &dest, &src, &peer_sham).is_err());
    }
}
