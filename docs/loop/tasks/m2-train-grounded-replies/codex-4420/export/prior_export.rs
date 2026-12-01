//! Read-only projection of the shared native CUDA writer's frozen input.
use crate::{
    cuda_driver::CudaContext,
    device::{Mode, PRIOR_WORDS},
    fail,
    writer_packet::{self, PacketReader, Pin as PacketPin},
    writer_trial::{load_engines, verify_stage, Pin},
    Result,
};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    time::Instant,
};
use uor_r4_integer::p4_source_writer::{Bundle, Mode as BundleMode};

const RUNS: &str = "/mnt/plexpool/uor-r4-corpus/runs";
const P4_SHA: &str = "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776";
const STATE_SHA: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const BLIND_SHA: &str = "a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6";
const PARENT_SHA: &str = "e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07";
const GPU_UUID: &str = "7c813ad02151bb1d5efba3340b9a6a41";
const ROWS: usize = 141;
const ARMS: [&str; 4] = [
    "441600-masked",
    "441600-exposed",
    "441601-masked",
    "441601-exposed",
];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Go {
    schema: String,
    author: String,
    stage_members: Pin,
    order: Pin,
    sheet: Pin,
    p4: Pin,
    tokenizer: Pin,
    fit_input: Pin,
    fit_truth: Pin,
    registered_blind: Pin,
    parent_members: Pin,
    gpu_uuid_hex: String,
    out: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fit {
    schema: String,
    verdict: String,
    reviewer: String,
    go_sha256: String,
}

#[derive(Deserialize)]
struct Blind {
    id: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Teacher {
    step: usize,
    turn: usize,
    turn_id: String,
    target: u16,
    prefix_len: usize,
    source_route: u8,
    source_carry: u16,
    evaluation: Value,
}

struct Row {
    step: usize,
    turn: usize,
    id: String,
    offset: usize,
    prefix: Vec<u16>,
    target: u16,
}

struct Arm {
    name: &'static str,
    bundle: Bundle,
    mode: Mode,
    teacher: Vec<Teacher>,
}

fn check(ok: bool, why: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(fail(why))
    }
}

fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn exact(path: &Path, sha: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    check(
        digest(&bytes) == sha,
        format!("digest differs for {}", path.display()),
    )?;
    Ok(bytes)
}

fn pinned(pin: &Pin) -> Result<Vec<u8>> {
    exact(Path::new(&pin.path), &pin.sha256)
}

fn json_lines<T: for<'de> Deserialize<'de>>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| serde_json::from_str(line).map_err(Into::into))
        .collect()
}

fn bound(path: &str, sha: &str) -> Result<(Go, Vec<u8>)> {
    let bytes = exact(Path::new(path), sha)?;
    let go: Go = serde_json::from_slice(&bytes)?;
    let out = Path::new(&go.out);
    check(
        go.schema == "uor-r4.4420-full-prior-go/1"
            && go.author == "codex"
            && go.p4.sha256 == P4_SHA
            && go.registered_blind.sha256 == BLIND_SHA
            && go.parent_members.sha256 == PARENT_SHA
            && go.gpu_uuid_hex == GPU_UUID
            && out.parent() == Some(Path::new(RUNS))
            && out
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.starts_with("codex-4420-full-prior-"))
            && !out.try_exists()?
            && std::env::var_os("LD_PRELOAD").is_none()
            && std::env::var_os("LD_LIBRARY_PATH").is_none(),
        "GO scope, output path, device or loader differs",
    )?;
    verify_stage(&go.stage_members)?;
    for pin in [&go.order, &go.sheet] {
        pinned(pin)?;
    }
    Ok((go, bytes))
}

fn packet(go: &Go) -> Result<Vec<Row>> {
    let registered: BTreeSet<_> = json_lines::<Blind>(&pinned(&go.registered_blind)?)?
        .into_iter()
        .map(|row| row.id)
        .collect();
    check(
        registered.len() == 16,
        "expected 16 distinct registered blind IDs",
    )?;
    check(
        go.tokenizer.sha256 == writer_packet::TOKENIZER_SHA256,
        "wrong tokenizer pin",
    )?;
    let tokenizer = writer_packet::load_tokenizer(Path::new(&go.tokenizer.path))?;
    let tape = PacketReader::new(&tokenizer)?.load_fit(
        PacketPin {
            path: Path::new(&go.fit_input.path),
            sha256: &go.fit_input.sha256,
        },
        PacketPin {
            path: Path::new(&go.fit_truth.path),
            sha256: &go.fit_truth.sha256,
        },
    )?;
    let mut rows = Vec::with_capacity(ROWS);
    for (step_index, step) in tape.steps.into_iter().enumerate() {
        let input = &tape.input.rows[step.row_index];
        if registered.contains(&input.id) {
            rows.push(Row {
                step: step_index,
                turn: step.row_index,
                id: input.id.clone(),
                offset: step.prefix.len() - input.prefix.len(),
                prefix: step.prefix,
                target: step.target,
            });
        }
    }
    check(
        rows.len() == ROWS
            && rows.iter().filter(|row| row.offset == 0).count() == 8
            && rows.iter().filter(|row| row.target == 1).count() == 8,
        "wrong registered fit subset",
    )?;
    Ok(rows)
}

fn witnesses(go: &Go, rows: &[Row]) -> Result<Vec<Arm>> {
    let members = pinned(&go.parent_members)?;
    let root = Path::new(&go.parent_members.path)
        .parent()
        .ok_or_else(|| fail("parent root absent"))?;
    let mut files = BTreeMap::new();
    for line in std::str::from_utf8(&members)?.lines() {
        let (sha, name) = line
            .split_once("  ")
            .ok_or_else(|| fail("parent manifest line invalid"))?;
        check(
            !name.contains('/') && !matches!(name, "" | "." | ".."),
            "parent member path invalid",
        )?;
        check(
            files.insert(name, exact(&root.join(name), sha)?).is_none(),
            "duplicate parent member",
        )?;
    }
    let state = hex::decode(STATE_SHA)?
        .try_into()
        .map_err(|_| fail("state digest length"))?;
    let tokenizer = hex::decode(&go.tokenizer.sha256)?
        .try_into()
        .map_err(|_| fail("tokenizer digest length"))?;
    ARMS.into_iter()
        .map(|name| {
            let (mode, bundle_mode) = if name.ends_with("-masked") {
                (Mode::SourceMasked, BundleMode::Masked)
            } else {
                (Mode::SourceExposed, BundleMode::Exposed)
            };
            let member = |suffix: &str| {
                files
                    .get(format!("{name}{suffix}").as_str())
                    .ok_or_else(|| fail(format!("missing parent {name}{suffix}")))
            };
            let bundle = Bundle::decode_bound(member(".uorpw")?, &state, &tokenizer)?;
            check(bundle.mode() == bundle_mode, "parent bundle mode differs")?;
            let all = json_lines::<Teacher>(member("-teacher.jsonl")?)?;
            check(
                all.len() == 670 && all.iter().enumerate().all(|(i, row)| i == row.step),
                "parent teacher ordering differs",
            )?;
            let indices: BTreeSet<_> = rows.iter().map(|row| row.step).collect();
            let teacher: Vec<_> = all
                .into_iter()
                .filter(|row| indices.contains(&row.step))
                .collect();
            check(teacher.len() == ROWS, "wrong teacher subset length")?;
            for (row, archived) in rows.iter().zip(&teacher) {
                check(
                    row.step == archived.step
                        && row.turn == archived.turn
                        && row.id == archived.turn_id
                        && row.target == archived.target
                        && row.prefix.len() == archived.prefix_len,
                    "teacher prefix identity differs",
                )?;
            }
            Ok(Arm {
                name,
                bundle,
                mode,
                teacher,
            })
        })
        .collect()
}

pub fn preflight(path: &str, sha: &str) -> Result<()> {
    let (go, _) = bound(path, sha)?;
    let rows = packet(&go)?;
    let arms = witnesses(&go, &rows)?;
    println!(
        "{}",
        json!({"rows": rows.len(), "arms": arms.len(), "physical_cuda": false})
    );
    Ok(())
}

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn seal(root: &Path, names: &[&str]) -> Result<()> {
    let mut manifest = String::new();
    for name in names {
        let mut sha = Sha256::new();
        io::copy(&mut File::open(root.join(name))?, &mut sha)?;
        manifest.push_str(&format!("{}  {name}\n", hex::encode(sha.finalize())));
    }
    write(&root.join("members.sha256"), manifest.as_bytes())?;
    File::open(root)?.sync_all()?;
    Ok(())
}

pub fn run(path: &str, sha: &str, fit: &str, fit_sha: &str) -> Result<()> {
    let fit_bytes = exact(Path::new(fit), fit_sha)?;
    let fit: Fit = serde_json::from_slice(&fit_bytes)?;
    check(
        fit.schema == "uor-r4.4420-full-prior-fit/1"
            && fit.verdict == "FIT"
            && !fit.reviewer.trim().is_empty()
            && !fit.reviewer.trim().eq_ignore_ascii_case("codex")
            && fit.go_sha256 == sha,
        "independent FIT differs",
    )?;
    let (go, go_bytes) = bound(path, sha)?;
    let rows = packet(&go)?;
    let arms = witnesses(&go, &rows)?;
    let start = Instant::now();
    let context = CudaContext::new(0)?;
    let (name, uuid, capability) = context.identity()?;
    check(
        name == "NVIDIA GeForce RTX 4090"
            && capability == (8, 9)
            && hex::encode(uuid) == go.gpu_uuid_hex,
        "physical device differs",
    )?;
    let (deploy, engines) = load_engines(&context, Path::new(&go.p4.path))?;
    let trunk = deploy.model.p4_lexical_trunk_words()?;
    let root_start = 70 + PRIOR_WORDS + 1;
    check(
        trunk.len() == root_start + PRIOR_WORDS + 1,
        "original ID root ABI differs",
    )?;
    let mut roots = Vec::with_capacity((PRIOR_WORDS + 1) * 4);
    for &packed in &trunk[root_start..] {
        check(
            packed <= u32::from(u16::MAX),
            "root word exceeds four nibbles",
        )?;
        roots.extend((0..4).map(|bank| ((packed >> (4 * bank)) & 15) as u8));
    }

    const CHUNK: usize = 64;
    let mut index = Vec::new();
    let mut priors = Vec::with_capacity(ROWS * PRIOR_WORDS * 8);
    for (chunk_index, batch) in rows.chunks(CHUNK).enumerate() {
        let begin = chunk_index * CHUNK;
        let prefixes: Vec<_> = batch.iter().map(|row| row.prefix.clone()).collect();
        let targets: Vec<_> = batch.iter().map(|row| row.target).collect();
        let captured = engines.batch(&prefixes)?;
        for arm in &arms {
            let teacher = &arm.teacher[begin..begin + batch.len()];
            let carries: Vec<_> = teacher.iter().map(|row| row.source_carry).collect();
            let routes: Vec<_> = teacher.iter().map(|row| row.source_route).collect();
            let replay = engines.lexical.evaluate_source(
                &captured.capture,
                Some(&targets),
                arm.mode,
                arm.bundle.writer_words(),
                &carries,
                &routes,
            )?;
            check(
                replay.len() == teacher.len(),
                "teacher replay row count differs",
            )?;
            for (actual, archived) in replay.iter().zip(teacher) {
                check(
                    serde_json::to_value(actual)? == archived.evaluation,
                    format!(
                        "teacher replay differs at {} step {}",
                        arm.name, archived.step
                    ),
                )?;
            }
        }
        for (local, ((row, masses), feature)) in batch
            .iter()
            .zip(captured.masses.chunks_exact(PRIOR_WORDS))
            .zip(captured.capture.features())
            .enumerate()
        {
            let max = masses
                .iter()
                .copied()
                .max()
                .ok_or_else(|| fail("missing Q48 row"))?;
            let prior_winner = masses
                .iter()
                .position(|&mass| mass == max)
                .ok_or_else(|| fail("missing frozen winner"))?
                + 1;
            check(
                arms.iter().all(|arm| {
                    arm.teacher[begin + local].evaluation["frozen_token"].as_u64()
                        == Some(prior_winner as u64)
                }),
                "frozen winner differs",
            )?;
            let mut prefix_sha = Sha256::new();
            for id in &row.prefix {
                prefix_sha.update(id.to_le_bytes());
            }
            serde_json::to_writer(
                &mut index,
                &json!({
                    "split": "fit", "fit_step": row.step, "id": row.id, "offset": row.offset, "target": row.target,
                    "prefix_len": row.prefix.len(), "prefix_sha256": hex::encode(prefix_sha.finalize()),
                    "carry": feature.carry_code, "prior_winner": prior_winner,
                    "prior_ties": masses.iter().filter(|&&mass| mass == max).count(),
                    "prior_winner_mass_q48": max,
                }),
            )?;
            index.push(b'\n');
            priors.extend(masses.iter().flat_map(|word| word.to_le_bytes()));
        }
    }
    check(
        priors.len() == ROWS * PRIOR_WORDS * 8,
        "wrong raw prior byte length",
    )?;

    let out = Path::new(&go.out);
    fs::DirBuilder::new().mode(0o700).create(out)?;
    write(&out.join("authorization.go.json"), &go_bytes)?;
    write(&out.join("authorization.fit.json"), &fit_bytes)?;
    write(&out.join("prior-q48-le.bin"), &priors)?;
    write(&out.join("roots.bin"), &roots)?;
    write(&out.join("rows.jsonl"), &index)?;
    write(
        &out.join("receipt.json"),
        &serde_json::to_vec_pretty(&json!({
            "schema": "uor-r4.4420-full-prior/1", "rows": ROWS, "words_per_row": PRIOR_WORDS,
            "prior_ids": [1, PRIOR_WORDS], "root_ids": [0, PRIOR_WORDS],
            "teacher_rows_exact": ROWS * ARMS.len(), "physical_cuda": true,
            "gpu": name, "gpu_uuid_hex": hex::encode(uuid), "capability": capability,
            "elapsed_ms": start.elapsed().as_millis(), "artifact_sha256": go.p4.sha256,
            "tokenizer_sha256": go.tokenizer.sha256, "stage_members_sha256": go.stage_members.sha256,
            "parent_members_sha256": go.parent_members.sha256,
        }))?,
    )?;
    seal(
        out,
        &[
            "authorization.go.json",
            "authorization.fit.json",
            "prior-q48-le.bin",
            "roots.bin",
            "rows.jsonl",
            "receipt.json",
        ],
    )
}
