use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs, io,
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

#[path = "../rating_gate.rs"]
mod gate;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const SCHEMA: &str = "uor-r4.4411-chat-rating/1";
const GUARD_MEMBERS: &str = "4dc83c1e73ffab6cf4196968fe92f2089417fdc97ff61ade1126def390689e0a";
const RUBRIC: &str = "a232e541950f46a538f078c8697ffa3876944c56221672efbd92aca0995fd55d";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CAP: usize = 128;
const ROWS: usize = 32;
const LABELS: [&str; 2] = ["left", "right"];
const OVERALL_CELLS: [&str; 5] = [
    "joint_win",
    "tie",
    "joint_loss",
    "both_unacceptable",
    "unavailable",
];
const UNAVAILABLE: &str = "[Reply unavailable or invalid UTF-8]";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct Prompt {
    case_id: String,
    messages: Vec<Turn>,
    prefix_ids: Vec<u16>,
    cap: usize,
}

#[derive(Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    response_bytes: Vec<u8>,
    emitted: Vec<u16>,
    stop: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CapturePin {
    directory: String,
    manifest_sha256: String,
    capture_sha256: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct KeyRow {
    case: usize,
    stratum: usize,
    left_is_joint: bool,
    unavailable: [bool; 2],
    raw_response_sha256: [String; 2],
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Key {
    schema: String,
    ballot_sha256: String,
    seed_hex: String,
    transfer_grade_sha256: String,
    rows: Vec<KeyRow>,
}

#[derive(Clone, Copy, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Overall {
    Left,
    Right,
    Tie,
    BothUnacceptable,
    Unavailable,
}

impl Overall {
    fn result(self, left_is_joint: bool) -> usize {
        match self {
            Self::Left if left_is_joint => 0,
            Self::Right if !left_is_joint => 0,
            Self::Left | Self::Right => 2,
            Self::Tie => 1,
            Self::BothUnacceptable => 3,
            Self::Unavailable => 4,
        }
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Axis {
    helpfulness: Option<u8>,
    grounding: Option<u8>,
    coherence: Option<u8>,
}

impl Axis {
    fn scores(&self) -> [Option<u8>; 3] {
        [self.helpfulness, self.grounding, self.coherence]
    }
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Annotation {
    case: usize,
    left: Axis,
    right: Axis,
    overall: Option<Overall>,
    unverified_claims: String,
    note: String,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Annotations {
    schema: String,
    ballot_sha256: String,
    rater: String,
    independent_human_rating: bool,
    rows: Vec<Annotation>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Reconciled {
    schema: String,
    ballot_sha256: String,
    rows: Vec<Resolution>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Resolution {
    case: usize,
    overall: Overall,
    note: String,
}

fn need(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(io::Error::new(io::ErrorKind::InvalidData, why).into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn is_sha(pin: &str) -> bool {
    pin.len() == 64
        && pin
            .bytes()
            .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(sha(&bytes) == pin, "input SHA-256 mismatch")?;
    Ok(bytes)
}

fn lines<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn json_bytes(value: &impl Serialize) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?
        .write_all(bytes)?;
    Ok(())
}

fn sealed_members(dir: &Path, pin: &str) -> Result<BTreeMap<String, String>> {
    let bytes = pinned(&dir.join("members.sha256"), pin)?;
    need(
        fs::read_to_string(dir.join("SEALED"))? == format!("{pin}  members.sha256\n"),
        "invalid directory seal",
    )?;
    let mut members = BTreeMap::new();
    for line in std::str::from_utf8(&bytes)?.lines() {
        let (digest, name) = line.split_once("  ").ok_or("invalid seal member")?;
        let name = name.strip_prefix("./").unwrap_or(name);
        need(
            is_sha(digest) && members.insert(name.to_owned(), digest.to_owned()).is_none(),
            "invalid or duplicate seal member",
        )?;
    }
    Ok(members)
}

fn member(dir: &Path, members: &BTreeMap<String, String>, name: &str) -> Result<Vec<u8>> {
    pinned(
        &dir.join(name),
        members.get(name).ok_or("required seal member is absent")?,
    )
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn guard(dir: &Path) -> Result<(Vec<Prompt>, Vec<u8>)> {
    let members = sealed_members(dir, GUARD_MEMBERS)?;
    let rubric = member(dir, &members, "RUBRIC.md")?;
    need(sha(&rubric) == RUBRIC, "registered rubric changed")?;
    let prompts = lines(&member(dir, &members, "prompts.jsonl")?)?;
    validate_prompts(&prompts)?;
    Ok((prompts, rubric))
}

fn validate_prompts(prompts: &[Prompt]) -> Result<()> {
    let mut seen = BTreeSet::new();
    let mut prefixes = BTreeSet::new();
    need(
        prompts.len() == ROWS && prompts.iter().filter(|p| p.messages.len() == 1).count() == 16,
        "guard requires 16 trees per stratum",
    )?;
    for prompt in prompts {
        let prefix = &prompt.prefix_ids;
        need(
            is_sha(&prompt.case_id)
                && seen.insert(&prompt.case_id)
                && (1..=5).contains(&prompt.messages.len())
                && prompt.messages.len() % 2 == 1
                && prompt
                    .messages
                    .iter()
                    .enumerate()
                    .all(|(i, t)| t.role == if i % 2 == 0 { "user" } else { "assistant" })
                && prompt.cap == CAP
                && (2..=384).contains(&prefix.len())
                && prefix[0] == 0
                && prefix[1..].iter().all(|id| (1..4096).contains(id))
                && prefix.iter().filter(|&&id| id == 1).count() == prompt.messages.len() / 2
                && prefixes.insert(prefix),
            "guard prompt differs from registered literal-role form",
        )?;
    }
    Ok(())
}

fn read_capture(spec: &CapturePin, checkpoint: &str) -> Result<Vec<Capture>> {
    let dir = Path::new(&spec.directory);
    let manifest: Value =
        serde_json::from_slice(&pinned(&dir.join("manifest.json"), &spec.manifest_sha256)?)?;
    need(
        manifest["schema"] == "uor-r4.butterfly-v4-chat/1"
            && manifest["checkpoint_sha256"] == checkpoint
            && manifest["tokenizer_sha256"] == TOKENIZER
            && manifest["dialogue_protocol"] == 2
            && manifest["bos_id"] == 0
            && manifest["eos_id"] == 1
            && manifest["vocab_size"] == 4096,
        "capture did not use the registered checkpoint and protocol",
    )?;
    lines(&pinned(&dir.join("capture.jsonl"), &spec.capture_sha256)?)
}

fn check_capture(tok: &ByteBpeTokenizer, p: &Prompt, id: usize, c: &Capture) -> Result<()> {
    let content: Vec<u32> = c
        .emitted
        .iter()
        .copied()
        .take_while(|&i| i > 1)
        .map(u32::from)
        .collect();
    let terminal = match c.stop.as_str() {
        "cap" => c.emitted.len() == CAP && content.len() == CAP,
        "eos" => c.emitted.last() == Some(&1) && c.emitted.len() == content.len() + 1,
        "invalid_bos" => c.emitted.last() == Some(&0) && c.emitted.len() == content.len() + 1,
        "client_error" => c.emitted.is_empty(),
        _ => false,
    };
    need(
        c.id == id
            && c.prefix_u16le_sha256 == ids_sha(&p.prefix_ids)
            && terminal
            && c.emitted.len() <= CAP
            && c.emitted.iter().all(|&i| i < 4096)
            && c.response_bytes == tok.decode_bytes(&content),
        "capture prefix, stop or raw response mismatch",
    )
}

// Per-case assignment follows the existing 4404 blind ballot. The seed, source IDs,
// capture digests and treatment assignment have no place in the rater-facing packet.
fn left_is_joint(seed: &[u8; 32], case: usize) -> bool {
    let mut hash = Sha256::new();
    hash.update(seed);
    hash.update((case as u64).to_le_bytes());
    hash.finalize()[0] & 1 == 1
}

fn display(row: &Capture) -> (&str, bool) {
    match std::str::from_utf8(&row.response_bytes) {
        Ok(text) if row.stop != "client_error" => (text, false),
        _ => (UNAVAILABLE, true),
    }
}

fn first_loop(ids: &[u16]) -> Option<usize> {
    let mut seen = BTreeMap::new();
    for (start, pattern) in ids.strip_suffix(&[1]).unwrap_or(ids).windows(4).enumerate() {
        let count = seen.entry(pattern).or_insert(0);
        *count += 1;
        if *count == 3 {
            return Some(start);
        }
    }
    None
}

#[derive(Default, Serialize)]
struct Diagnostics {
    replies: usize,
    natural_eos: usize,
    natural_eos_before_cap: usize,
    cap: usize,
    invalid_bos: usize,
    client_error: usize,
    display_empty: usize,
    invalid_utf8: usize,
    looped: usize,
    natural_eos_and_loop: usize,
}

impl Diagnostics {
    fn add(&mut self, row: &Capture, loop_at: Option<usize>) {
        let (text, _) = display(row);
        self.replies += 1;
        self.natural_eos += usize::from(row.stop == "eos");
        self.natural_eos_before_cap += usize::from(row.stop == "eos" && row.emitted.len() < CAP);
        self.cap += usize::from(row.stop == "cap");
        self.invalid_bos += usize::from(row.stop == "invalid_bos");
        self.client_error += usize::from(row.stop == "client_error");
        self.display_empty += usize::from(text.trim().is_empty());
        self.invalid_utf8 += usize::from(std::str::from_utf8(&row.response_bytes).is_err());
        self.looped += usize::from(loop_at.is_some());
        self.natural_eos_and_loop += usize::from(loop_at.is_some() && row.stop == "eos");
    }
}

fn template(case: usize) -> Annotation {
    let axis = || Axis {
        helpfulness: None,
        grounding: None,
        coherence: None,
    };
    Annotation {
        case,
        left: axis(),
        right: axis(),
        overall: None,
        unverified_claims: String::new(),
        note: String::new(),
    }
}

fn render(
    tok: &ByteBpeTokenizer,
    prompts: &[Prompt],
    captures: [&[Capture]; 2],
    seed: &[u8; 32],
    transfer: &str,
    output: &Path,
    rubric: &[u8],
) -> Result<()> {
    validate_prompts(prompts)?;
    need(
        captures.iter().all(|rows| rows.len() == ROWS),
        "incomplete ordinary capture",
    )?;
    let mut cases = Vec::new();
    let mut keys = Vec::new();
    let mut raw = Vec::new();
    let mut totals: [[Diagnostics; 2]; 2] = Default::default();
    for (i, prompt) in prompts.iter().enumerate() {
        let stratum = usize::from(prompt.messages.len() > 1);
        let rows = [&captures[0][i], &captures[1][i]];
        let loop_at = rows.map(|r| first_loop(&r.emitted));
        for (arm, row) in rows.iter().enumerate() {
            check_capture(tok, prompt, i, row)?;
            totals[stratum][arm].add(row, loop_at[arm]);
        }
        let case = i + 1;
        let left = left_is_joint(seed, case);
        let sides = if left { [1, 0] } else { [0, 1] };
        let shown = sides.map(|arm| display(rows[arm]));
        cases.push(json!({"case":case,"conversation":prompt.messages,
            "replies":[{"side":LABELS[0],"text":shown[0].0},{"side":LABELS[1],"text":shown[1].0}]}));
        keys.push(KeyRow {
            case,
            stratum,
            left_is_joint: left,
            unavailable: shown.map(|s| s.1),
            raw_response_sha256: sides.map(|arm| sha(&rows[arm].response_bytes)),
        });
        raw.push(json!({"case":case,"first_loop_position_by_arm":loop_at}));
    }
    fs::DirBuilder::new().mode(0o700).create(output)?;
    for child in ["for-raters", "restricted"] {
        fs::DirBuilder::new()
            .mode(0o700)
            .create(output.join(child))?;
    }
    let public = output.join("for-raters");
    let private = output.join("restricted");
    let ballot = json_bytes(&json!({"schema":SCHEMA,"cases":cases}))?;
    let ballot_sha = sha(&ballot);
    create(&public.join("ballot.json"), &ballot)?;
    create(&public.join("RUBRIC.md"), rubric)?;
    let annotations = Annotations {
        schema: SCHEMA.into(),
        ballot_sha256: ballot_sha.clone(),
        rater: String::new(),
        independent_human_rating: false,
        rows: (1..=ROWS).map(template).collect(),
    };
    create(
        &public.join("annotation-template.json"),
        &json_bytes(&annotations)?,
    )?;
    let key = Key {
        schema: SCHEMA.into(),
        ballot_sha256: ballot_sha,
        seed_hex: seed.iter().map(|b| format!("{b:02x}")).collect(),
        transfer_grade_sha256: transfer.into(),
        rows: keys,
    };
    create(&private.join("assignment.json"), &json_bytes(&key)?)?;
    create(
        &private.join("diagnostics.json"),
        &json_bytes(&json!({"schema":SCHEMA,
        "strata":["single_turn","genuine_history"],"arms":["frozen","joint"],"counts":totals,
        "first_loop_by_case":raw,"human_ratings_status":"NOT_RUN"}))?,
    )?;
    Ok(())
}

fn validate_rating(key: &Key, votes: &Annotations) -> Result<()> {
    need(
        votes.schema == SCHEMA
            && votes.ballot_sha256 == key.ballot_sha256
            && votes.independent_human_rating
            && !votes.rater.trim().is_empty()
            && votes.rows.len() == ROWS,
        "missing independent named human ballot or wrong receipt",
    )?;
    for (entry, row) in key.rows.iter().zip(&votes.rows) {
        let [left, right] = [row.left.scores(), row.right.scores()];
        let replies = [left, right];
        need(
            entry.case == row.case
                && row.overall.is_some()
                && replies.iter().flatten().flatten().all(|&n| n <= 2)
                && (!replies.iter().flatten().any(|&n| n == Some(0))
                    || !row.note.trim().is_empty())
                && entry
                    .unavailable
                    .iter()
                    .zip(replies)
                    .all(|(&unavailable, scores)| !unavailable || scores == [None; 3])
                && (!entry.unavailable.contains(&true)
                    || row.overall == Some(Overall::Unavailable)),
            "invalid rating join, score, notes or unavailable response",
        )?;
    }
    Ok(())
}

fn rating_result(key: &Key, votes: [&Annotations; 2]) -> Result<Value> {
    need(
        is_sha(&key.seed_hex),
        "invalid private side assignment seed",
    )?;
    let mut seed = [0_u8; 32];
    for (i, byte) in seed.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&key.seed_hex[i * 2..i * 2 + 2], 16)?;
    }
    need(
        key.schema == SCHEMA
            && key.rows.len() == ROWS
            && key.rows.iter().enumerate().all(|(i, r)| {
                r.case == i + 1
                    && r.stratum < 2
                    && r.left_is_joint == left_is_joint(&seed, r.case)
                    && r.raw_response_sha256.iter().all(|pin| is_sha(pin))
            })
            && key.rows.iter().filter(|r| r.stratum == 0).count() == 16
            && votes[0].rater.trim().to_lowercase() != votes[1].rater.trim().to_lowercase(),
        "wrong assignment roster or duplicate human rater",
    )?;
    for ballot in votes {
        validate_rating(key, ballot)?;
    }
    let mut axes = [[[[0usize; 4]; 3]; 2]; 2];
    let mut overall = [[[0usize; 5]; 2]; 2];
    let mut disagreement = [[0usize; 5]; 2];
    let mut score_disagreement = [[0usize; 3]; 2];
    for (i, entry) in key.rows.iter().enumerate() {
        let mut per_rater = [[0usize; 4]; 2];
        let [a, b] = votes.map(|v| &v.rows[i]);
        for (axis, count) in score_disagreement[entry.stratum].iter_mut().enumerate() {
            *count += usize::from(
                a.left.scores()[axis] != b.left.scores()[axis]
                    || a.right.scores()[axis] != b.right.scores()[axis],
            );
        }
        for (rater, ballot) in votes.iter().enumerate() {
            let row = &ballot.rows[i];
            let (joint, frozen) = if entry.left_is_joint {
                (row.left.scores(), row.right.scores())
            } else {
                (row.right.scores(), row.left.scores())
            };
            for (axis, (j, f)) in joint.into_iter().zip(frozen).enumerate() {
                let result = match (j, f) {
                    (Some(a), Some(b)) if a > b => 0,
                    (Some(a), Some(b)) if a < b => 2,
                    (Some(_), Some(_)) => 1,
                    _ => 3,
                };
                axes[entry.stratum][rater][axis][result] += 1;
                per_rater[rater][axis] = result;
            }
            let result = row
                .overall
                .ok_or("missing overall rating")?
                .result(entry.left_is_joint);
            overall[entry.stratum][rater][result] += 1;
            per_rater[rater][3] = result;
            disagreement[entry.stratum][4] += usize::from(!row.unverified_claims.trim().is_empty());
        }
        for (metric, count) in disagreement[entry.stratum][..4].iter_mut().enumerate() {
            *count += usize::from(per_rater[0][metric] != per_rater[1][metric]);
        }
    }
    Ok(json!({"schema":SCHEMA,"human_ratings_status":"COLLECTED",
       "strata":["single_turn","genuine_history"],"raters":votes.map(|r| &r.rater),
       "axis_order":["helpfulness","grounding","coherence"],"axis_cells":["joint_win","tie","joint_loss","unavailable"],
       "overall_cells":OVERALL_CELLS,
       "axis_counts_by_stratum_and_rater":axes,"overall_counts_by_stratum_and_rater":overall,
       "disagreement_columns":["helpfulness","grounding","coherence","overall","annotations_flagging_unverified_claims"],
       "paired_direction_disagreement_by_stratum":disagreement,
       "raw_score_disagreement_by_stratum_and_axis":score_disagreement,"reconciled_decision":"NOT_COLLECTED"}))
}

fn reconciliation(key: &Key, resolution: &Reconciled) -> Result<Value> {
    need(
        resolution.schema == SCHEMA
            && resolution.ballot_sha256 == key.ballot_sha256
            && !resolution.rows.is_empty(),
        "wrong or empty reconciliation",
    )?;
    let mut seen = BTreeSet::new();
    let mut rows = Vec::new();
    for row in &resolution.rows {
        let entry = key
            .rows
            .iter()
            .find(|r| r.case == row.case)
            .ok_or("unknown reconciled case")?;
        need(
            seen.insert(row.case)
                && !row.note.trim().is_empty()
                && (!entry.unavailable.contains(&true) || row.overall == Overall::Unavailable),
            "duplicate or unsupported reconciled outcome",
        )?;
        let outcome = OVERALL_CELLS[row.overall.result(entry.left_is_joint)];
        rows.push(
            json!({"case":row.case,"stratum":entry.stratum,"overall":outcome,"note":row.note}),
        );
    }
    Ok(json!({"status":"COLLECTED","rows":rows}))
}

fn main() -> Result<()> {
    const USAGE: &str = concat!(
        "usage: rate open TRANSFER_RUN SEAL_SHA CHAT_PACKET PROJECTION\n",
        "rate render TRANSFER_RUN SEAL_SHA CHAT_PACKET TOKENIZER CAPTURES_JSON CAPTURES_SHA NEW_PACKET\n",
        "rate score TRANSFER_RUN SEAL_SHA BALLOT_PACKET KEY_SHA RATER_A SHA RATER_B SHA NEW_REPORT ",
        "[RECONCILIATION SHA]"
    );
    let args: Vec<_> = env::args().skip(1).collect();
    let args: Vec<_> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["open", transfer, seal, guard_dir, out] => {
            gate::qualify(Path::new(transfer), seal)?;
            let (prompts, _) = guard(Path::new(guard_dir))?;
            let rows: Vec<_> = prompts
                .iter()
                .enumerate()
                .map(|(id, p)| json!({"id":id,"prefix":p.prefix_ids,"messages":p.messages}))
                .collect();
            create(
                Path::new(out),
                &json_bytes(
                    &json!({"schema":"uor-r4.4402-natural-prefixes/1","tokenizer_sha256":TOKENIZER,"rows":rows}),
                )?,
            )
        }
        ["render", transfer, seal, guard_dir, tokenizer, spec, spec_sha, out] => {
            let qualified = gate::qualify(Path::new(transfer), seal)?;
            let (prompts, rubric) = guard(Path::new(guard_dir))?;
            let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(
                Path::new(tokenizer),
                TOKENIZER,
            )?)
            .ok_or("invalid tokenizer")?;
            let pins: [CapturePin; 2] =
                serde_json::from_slice(&pinned(Path::new(spec), spec_sha)?)?;
            let frozen = read_capture(&pins[0], gate::PARENT)?;
            let joint = read_capture(&pins[1], &qualified.joint)?;
            let mut seed = [0; 32];
            fs::File::open("/dev/urandom")?.read_exact(&mut seed)?;
            let output = Path::new(out);
            render(
                &tok,
                &prompts,
                [&frozen, &joint],
                &seed,
                &qualified.grade_sha256,
                output,
                &rubric,
            )?;
            create(
                &output.join("restricted/origin.json"),
                &json_bytes(&json!({
                    "transfer_grade_sha256":qualified.grade_sha256,"guard_members_sha256":GUARD_MEMBERS,
                    "capture_spec_sha256":spec_sha,"rubric_sha256":RUBRIC,
                    "capture_sha256":[pins[0].capture_sha256,pins[1].capture_sha256],
                    "assignment_sha256":sha(&fs::read(output.join("restricted/assignment.json"))?)
                }))?,
            )
        }
        ["score", transfer, seal, packet, key_sha, a, a_sha, b, b_sha, out, optional @ ..] => {
            let qualified = gate::qualify(Path::new(transfer), seal)?;
            let packet = Path::new(packet);
            let key: Key = serde_json::from_slice(&pinned(
                &packet.join("restricted/assignment.json"),
                key_sha,
            )?)?;
            need(
                key.transfer_grade_sha256 == qualified.grade_sha256,
                "assignment belongs to another transfer grade",
            )?;
            pinned(&packet.join("for-raters/ballot.json"), &key.ballot_sha256)?;
            let a: Annotations = serde_json::from_slice(&pinned(Path::new(a), a_sha)?)?;
            let b: Annotations = serde_json::from_slice(&pinned(Path::new(b), b_sha)?)?;
            let mut result = rating_result(&key, [&a, &b])?;
            result["inputs_sha256"] = json!({"transfer_grade":qualified.grade_sha256,"ballot":key.ballot_sha256,
                "assignment":key_sha,"human_annotations":[a_sha,b_sha]});
            match optional {
                [] => {}
                [path, pin] => {
                    let adjudication = serde_json::from_slice(&pinned(Path::new(path), pin)?)?;
                    result["reconciled_decision"] = reconciliation(&key, &adjudication)?;
                    result["inputs_sha256"]["human_reconciliation"] = json!(pin);
                }
                _ => return Err("provide both the reconciliation path and its SHA-256".into()),
            }
            create(Path::new(out), &json_bytes(&result)?)
        }
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn prompts() -> Vec<Prompt> {
        (0_u16..32)
            .map(|i| {
                let mut messages = vec![Turn {
                    role: "user".into(),
                    content: format!("Question {i}"),
                }];
                let mut prefix_ids = vec![0, 30 + i];
                if i >= 16 {
                    messages.push(Turn {
                        role: "assistant".into(),
                        content: "A prior reply".into(),
                    });
                    messages.push(Turn {
                        role: "user".into(),
                        content: "A follow-up".into(),
                    });
                    prefix_ids.extend([1, 2]);
                }
                Prompt {
                    case_id: sha(&i.to_le_bytes()),
                    messages,
                    prefix_ids,
                    cap: CAP,
                }
            })
            .collect()
    }

    fn capture(
        tok: &ByteBpeTokenizer,
        id: usize,
        p: &Prompt,
        emitted: Vec<u16>,
        stop: &str,
    ) -> Capture {
        let content: Vec<_> = emitted
            .iter()
            .copied()
            .take_while(|&id| id > 1)
            .map(u32::from)
            .collect();
        Capture {
            id,
            prefix_u16le_sha256: ids_sha(&p.prefix_ids),
            response_bytes: tok.decode_bytes(&content),
            emitted,
            stop: stop.into(),
        }
    }

    #[test]
    fn complete_blind_render_and_score_join() {
        let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(
            br#"{
            "pre_tokenizer":{"type":"ByteLevel","add_prefix_space":false},
            "model":{"type":"BPE","vocab":{"a":0,"b":1,"c":2,"d":3},"merges":[]}}"#,
        )
        .unwrap();
        let prompts = prompts();
        let frozen: Vec<_> = prompts
            .iter()
            .enumerate()
            .map(|(i, p)| capture(&tok, i, p, vec![2, 1], "eos"))
            .collect();
        let mut joint: Vec<_> = prompts
            .iter()
            .enumerate()
            .map(|(i, p)| capture(&tok, i, p, vec![3, 1], "eos"))
            .collect();
        joint[0] = capture(&tok, 0, &prompts[0], vec![], "client_error");
        joint[1] = capture(&tok, 1, &prompts[1], vec![1], "eos");
        joint[2] = capture(&tok, 2, &prompts[2], vec![0], "invalid_bos");
        joint[16] = capture(&tok, 16, &prompts[16], vec![2; 128], "cap");
        let mut repeated = vec![2, 3, 2, 3, 2, 3, 2, 3, 2, 3];
        repeated.push(1);
        joint[17] = capture(&tok, 17, &prompts[17], repeated, "eos");
        let root = std::env::temp_dir().join(format!("uor-4411-rate-test-{}", std::process::id()));
        let seed = [7; 32];
        let transfer = "a".repeat(64);
        render(
            &tok,
            &prompts,
            [&frozen, &joint],
            &seed,
            &transfer,
            &root,
            b"Synthetic rubric",
        )
        .unwrap();
        let ballot = fs::read(root.join("for-raters/ballot.json")).unwrap();
        let display: Value = serde_json::from_slice(&ballot).unwrap();
        let key: Key =
            serde_json::from_slice(&fs::read(root.join("restricted/assignment.json")).unwrap())
                .unwrap();
        let diagnostics: Value =
            serde_json::from_slice(&fs::read(root.join("restricted/diagnostics.json")).unwrap())
                .unwrap();
        assert_eq!(sha(&ballot), key.ballot_sha256);
        assert_eq!(
            display["cases"][16]["conversation"]
                .as_array()
                .unwrap()
                .len(),
            3
        );
        assert_eq!(
            display["cases"][0]["replies"][usize::from(!key.rows[0].left_is_joint)]["text"],
            UNAVAILABLE
        );
        let ballot_text = std::str::from_utf8(&ballot).unwrap();
        for private in [
            "frozen",
            "joint",
            "stop",
            "prefix",
            "seed_hex",
            "response_bytes",
        ] {
            assert!(!ballot_text.contains(private));
        }
        assert!(
            key.rows.iter().any(|r| r.left_is_joint) && key.rows.iter().any(|r| !r.left_is_joint)
        );
        assert_eq!(diagnostics["counts"][0][1]["client_error"], 1);
        assert_eq!(diagnostics["counts"][0][1]["display_empty"], 2);
        assert_eq!(diagnostics["counts"][0][1]["invalid_bos"], 1);
        assert_eq!(diagnostics["counts"][1][1]["cap"], 1);
        assert_eq!(diagnostics["counts"][1][1]["natural_eos_and_loop"], 1);
        assert_eq!(
            diagnostics["first_loop_by_case"][17]["first_loop_position_by_arm"][1],
            4
        );
        let rating = |rater: &str, prefer_joint: bool| Annotations {
            schema: SCHEMA.into(),
            ballot_sha256: key.ballot_sha256.clone(),
            rater: rater.into(),
            independent_human_rating: true,
            rows: key
                .rows
                .iter()
                .map(|k| {
                    let mut row = template(k.case);
                    if k.unavailable.contains(&true) {
                        row.overall = Some(Overall::Unavailable);
                        return row;
                    }
                    let left = prefer_joint == k.left_is_joint;
                    row.overall = Some(if left { Overall::Left } else { Overall::Right });
                    let axis = |n| Axis {
                        helpfulness: Some(n),
                        grounding: Some(n),
                        coherence: Some(n),
                    };
                    row.left = axis(if left { 2 } else { 1 });
                    row.right = axis(if left { 1 } else { 2 });
                    row
                })
                .collect(),
        };
        let a = rating("A", true);
        let mut b = rating("B", false);
        let result = rating_result(&key, [&a, &b]).unwrap();
        assert_eq!(
            result["axis_counts_by_stratum_and_rater"][0][0][0],
            json!([15, 0, 0, 1])
        );
        assert_eq!(
            result["overall_counts_by_stratum_and_rater"][1][1],
            json!([0, 0, 16, 0, 0])
        );
        assert_eq!(
            result["paired_direction_disagreement_by_stratum"][1],
            json!([16, 16, 16, 16, 0])
        );
        let mut resolution = Reconciled {
            schema: SCHEMA.into(),
            ballot_sha256: key.ballot_sha256.clone(),
            rows: vec![Resolution {
                case: 3,
                overall: Overall::Tie,
                note: "same utility".into(),
            }],
        };
        assert_eq!(
            reconciliation(&key, &resolution).unwrap()["rows"][0]["overall"],
            "tie"
        );
        resolution.rows[0].case = 1;
        assert!(reconciliation(&key, &resolution).is_err());
        b.rater = " a ".into();
        assert!(rating_result(&key, [&a, &b]).is_err());
        b.rater = "B".into();
        b.rows[3].case = 99;
        assert!(rating_result(&key, [&a, &b]).is_err());
        b.rows[3].case = 4;
        b.rows[3].left.grounding = Some(0);
        assert!(rating_result(&key, [&a, &b]).is_err());
        joint[9].prefix_u16le_sha256.clear();
        assert!(check_capture(&tok, &prompts[9], 9, &joint[9]).is_err());
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn fixed_placeholder_for_invalid_utf8_preserves_raw_diagnostics() {
        let row = Capture {
            id: 0,
            prefix_u16le_sha256: String::new(),
            response_bytes: vec![0xff],
            emitted: vec![2, 1],
            stop: "eos".into(),
        };
        assert_eq!(display(&row), (UNAVAILABLE, true));
        let mut diagnostic = Diagnostics::default();
        diagnostic.add(&row, None);
        assert_eq!(diagnostic.invalid_utf8, 1);
        assert_eq!(diagnostic.natural_eos_before_cap, 1);
    }
}
