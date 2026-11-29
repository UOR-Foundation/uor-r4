//! Gated physical fit for the 4418 source-conditioned native writer.
//! Internal truth is deliberately absent from this command surface.

use crate::{
    cuda_driver::CudaContext,
    device::{self, Capture, Gpu, Mode as DeviceMode},
    fail,
    p4_cuda::{split_uorp4a01_sections, P4GpuEngine},
    source_device::{Candidate, SourceEntryGpu, ELECTION_WORDS, INACTIVE},
    writer_packet::{self, PacketReader, Pin as PacketPin},
    Result,
};
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
    time::Instant,
};
use uor_r4_integer::{
    discrete_d11::{
        count_deployment::{load_client_artifact, ClientArtifactFile, DiscreteCountModel},
        p4_lexical_bfs,
    },
    p4_source_entry::{Deck, Head},
    p4_source_writer::{select, Bundle, Mode as BundleMode, Route},
};

const WICK: &str = "/mnt/plexpool/uor-r4-corpus/runs";
const SCOPE: &str = "opened-train-source-writer-fit-only";
const ORDER_SHA: &str = "c09344d9305791f044e5cacd0699dc86c50082d7557457a3aaf471ad637657e6";
const SHEET_SHA: &str = "c0f21e92a497431bb6b8f3c50ee724ffd0240acfc4f78da9f1c8f2c8657e6844";
const P4_BYTES: u64 = 3_987_940_843;
const ARTIFACT: &str = "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776";
const STATE: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const TOKENIZER: &str = writer_packet::TOKENIZER_SHA256;
const P4_CUBIN_SHA: &str = "7b12da42688cdd704ca042d1a0d928683ca21178eca124e011b2f58afeffaa74";
const BATCH: usize = 64;

#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Pin {
    pub(crate) path: String,
    pub(crate) sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ReaderPin {
    seed: u32,
    attachment: Pin,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Go {
    schema: String,
    decision: String,
    scope: String,
    author: String,
    issued_by: String,
    order_sha256: String,
    sheet_sha256: String,
    stage_members: Pin,
    p4: Pin,
    tokenizer: Pin,
    fit_input: Pin,
    fit_truth: Pin,
    internal_input: Pin,
    readers: [ReaderPin; 2],
    physical_finite: Pin,
    out: String,
    gpu_uuid_hex: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Fit {
    schema: String,
    disposition: String,
    scope: String,
    reviewer: String,
    go: Pin,
    stage_members: Pin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FiniteReceipt {
    schema: String,
    disposition: String,
    stage_members: Pin,
    gpu_uuid_hex: String,
    lexical_cubin_sha256: String,
    source_cubin_sha256: String,
    p4_cubin_sha256: String,
    source: serde_json::Value,
    no_source: serde_json::Value,
    inconclusive: serde_json::Value,
    history: Vec<u16>,
    self_fed: Vec<u16>,
    self_fed_trace: serde_json::Value,
    target: u16,
    masked: serde_json::Value,
    exposed: serde_json::Value,
    no_source_lexical: serde_json::Value,
    inconclusive_lexical: serde_json::Value,
    eos: serde_json::Value,
    learned: serde_json::Value,
    rebound: serde_json::Value,
    writer_words: Vec<i16>,
}

fn parse_finite(bytes: &[u8]) -> Result<FiniteReceipt> {
    let receipt: FiniteReceipt = serde_json::from_slice(bytes)?;
    check(
        receipt.schema == "uor-r4.4418-source-writer-finite/1"
            && receipt.disposition == "PASS"
            && receipt.lexical_cubin_sha256 == device::CUBIN_SHA
            && receipt.source_cubin_sha256 == crate::source_device::CUBIN_SHA
            && receipt.p4_cubin_sha256 == P4_CUBIN_SHA
            && receipt.history == [0, 43, 44, 43, 45]
            && receipt.self_fed.len() == 2
            && receipt.self_fed.iter().all(|&id| (3..4096).contains(&id))
            && receipt.target == 11
            && receipt.writer_words.len() == 256
            && !receipt.source.is_null()
            && !receipt.no_source.is_null()
            && !receipt.inconclusive.is_null()
            && !receipt.self_fed_trace.is_null()
            && !receipt.masked.is_null()
            && !receipt.exposed.is_null()
            && !receipt.no_source_lexical.is_null()
            && !receipt.inconclusive_lexical.is_null()
            && !receipt.eos.is_null()
            && !receipt.learned.is_null()
            && !receipt.rebound.is_null(),
        "physical finite receipt fields or controls differ",
    )?;
    Ok(receipt)
}

fn check(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(fail(why))
    }
}
fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn exact(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    check(digest(&bytes) == expected, "member digest differs")?;
    Ok(bytes)
}
fn sha_file(path: &Path) -> Result<String> {
    let mut sha = Sha256::new();
    io::copy(&mut File::open(path)?, &mut sha)?;
    Ok(hex::encode(sha.finalize()))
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
fn write_json(path: &Path, value: &impl Serialize) -> Result<()> {
    write(path, &serde_json::to_vec_pretty(value)?)
}

pub(crate) fn verify_stage(pin: &Pin) -> Result<()> {
    let manifest = exact(&pin.path, &pin.sha256)?;
    let root = Path::new(&pin.path)
        .parent()
        .ok_or_else(|| fail("unanchored stage manifest"))?;
    let current = std::env::current_exe()?.canonicalize()?;
    let mut found_current = false;
    for line in std::str::from_utf8(&manifest)?.lines() {
        let (sha, relative) = line
            .split_once("  ")
            .ok_or_else(|| fail("malformed stage manifest"))?;
        let relative = relative.strip_prefix("./").unwrap_or(relative);
        let rel = Path::new(relative);
        check(
            !rel.is_absolute()
                && !relative
                    .split('/')
                    .any(|part| part == ".." || part.is_empty()),
            "unsafe stage manifest member",
        )?;
        let member = root.join(rel);
        exact(
            member.to_str().ok_or_else(|| fail("stage path encoding"))?,
            sha,
        )?;
        found_current |= member.canonicalize()? == current;
    }
    check(
        found_current,
        "running executable is absent from the verified stage",
    )
}

fn gate(go: &Go, fit: &Fit, go_pin: &Pin) -> Result<()> {
    check(
        go.schema == "uor-r4.4418-source-writer-go/1"
            && go.decision == "GO"
            && go.scope == SCOPE
            && go.order_sha256 == ORDER_SHA
            && go.sheet_sha256 == SHEET_SHA
            && go.p4.sha256 == ARTIFACT
            && go.tokenizer.sha256 == TOKENIZER
            && go.fit_input.sha256 == writer_packet::FIT_INPUT_SHA256
            && go.fit_truth.sha256 == writer_packet::FIT_TRUTH_SHA256
            && go.internal_input.sha256 == writer_packet::INTERNAL_INPUT_SHA256
            && go.readers.iter().map(|r| r.seed).eq(writer_packet::SEEDS)
            && go.gpu_uuid_hex.len() == 32
            && go
                .gpu_uuid_hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            && !go.author.trim().is_empty()
            && !go.issued_by.trim().is_empty()
            && fit.schema == "uor-r4.4418-source-writer-fit/1"
            && fit.disposition == "PASS"
            && fit.scope == SCOPE
            && !fit.reviewer.trim().is_empty()
            && !fit.reviewer.eq_ignore_ascii_case(&go.author)
            && !fit.reviewer.eq_ignore_ascii_case(&go.issued_by)
            && fit.go == *go_pin
            && fit.stage_members == go.stage_members,
        "missing, stale, or non-independent 4418 authorization",
    )?;
    let out = Path::new(&go.out);
    check(
        out.parent() == Some(Path::new(WICK))
            && out
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("codex-4418-writer-run-"))
            && !out.exists(),
        "output is not a fresh private Wick run root",
    )
}

fn candidates(deck: &Deck) -> Vec<Candidate> {
    let mut rows: Vec<_> = deck
        .addresses()
        .iter()
        .zip(deck.slots())
        .map(|(a, s)| Candidate {
            slots: *s,
            address: [a.position, a.token_id, a.same_id_ordinal],
        })
        .collect();
    rows.push(Candidate {
        slots: deck.slots()[rows.len()],
        address: [INACTIVE; 3],
    });
    rows
}

pub(crate) struct Batch {
    pub(crate) capture: Capture,
    pub(crate) masses: Vec<u64>,
}
pub(crate) struct Engines {
    pub(crate) lexical: Gpu,
    pub(crate) p4: P4GpuEngine,
}
impl Engines {
    pub(crate) fn batch(&self, prefixes: &[Vec<u16>]) -> Result<Batch> {
        check(
            !prefixes.is_empty()
                && prefixes.len() <= BATCH
                && prefixes
                    .iter()
                    .all(|p| p.first() == Some(&0) && p.len() <= 2048),
            "invalid causal P4 batch",
        )?;
        let (rows, masses) = self.p4.run_parity_batch(
            prefixes,
            &vec![1; prefixes.len()],
            &vec![true; prefixes.len()],
        )?;
        check(
            rows.len() == prefixes.len()
                && rows.iter().zip(prefixes).all(|(r, p)| {
                    r.status == 0
                        && r.context_tokens as usize == p.len()
                        && (1..4096).contains(&r.token_id)
                        && r.top_ties > 0
                }),
            "P4 refused a causal prefix",
        )?;
        Ok(Batch {
            capture: self.lexical.capture(prefixes, &masses)?,
            masses,
        })
    }
}

#[derive(Serialize)]
pub(crate) struct RouteReceipt {
    pub(crate) row: usize,
    pub(crate) id: String,
    pub(crate) decision: String,
    pub(crate) best_score: i32,
    pub(crate) top_ties: u16,
    pub(crate) best_index: u16,
    pub(crate) address: Option<[u16; 3]>,
    pub(crate) source_carry: Option<u16>,
}

pub(crate) fn authenticate_routes(
    source_gpu: &SourceEntryGpu,
    engines: &Engines,
    model: &uor_r4_integer::discrete_d11::IntegerDiscreteModel,
    codes: &[[u16; 4]],
    reader: &Head,
    input: &writer_packet::InputTape,
) -> Result<(Vec<u16>, Vec<u8>, Vec<RouteReceipt>)> {
    let decks = input
        .rows
        .iter()
        .map(|row| Deck::new(&row.prefix, row.user.clone(), codes))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let physical = source_gpu.evaluate(
        reader.words(),
        &decks.iter().map(candidates).collect::<Vec<_>>(),
    )?;
    check(
        physical.elections.len() == input.rows.len() * ELECTION_WORDS,
        "source election extent differs",
    )?;
    let mut selections = Vec::with_capacity(input.rows.len());
    let mut source_prefixes = Vec::with_capacity(input.rows.len());
    for row in &input.rows {
        let selected = select(model, reader, &row.prefix, row.user.clone(), codes)?;
        let source_prefix = selected.route.address().map_or_else(
            || row.prefix.clone(),
            |a| row.prefix[..=usize::from(a.position)].to_vec(),
        );
        selections.push(selected);
        source_prefixes.push(source_prefix);
    }
    let mut gpu_carries = Vec::with_capacity(input.rows.len());
    for chunk in source_prefixes.chunks(BATCH) {
        gpu_carries.extend(
            engines
                .batch(chunk)?
                .capture
                .features()
                .iter()
                .map(|f| f.carry_code as u16),
        );
    }
    let mut carries = Vec::with_capacity(input.rows.len());
    let mut routes = Vec::with_capacity(input.rows.len());
    let mut receipt = Vec::with_capacity(input.rows.len());
    for index in 0..input.rows.len() {
        let row = &input.rows[index];
        let selected = &selections[index];
        let words = &physical.elections[index * ELECTION_WORDS..(index + 1) * ELECTION_WORDS];
        let address = selected
            .route
            .address()
            .map(|a| [a.position, a.token_id, a.same_id_ordinal]);
        let gpu_address =
            (words[3] == 1).then(|| [words[4] as u16, words[5] as u16, words[6] as u16]);
        check(
            words[0] == selected.election.best_score
                && words[1] == i32::from(selected.election.top_ties)
                && words[2] == i32::from(selected.election.best_index)
                && words[3] == i32::from(selected.election.decision as u8)
                && gpu_address == address,
            "GPU source election differs from typed host selection",
        )?;
        if let Route::Source { carry, .. } = selected.route {
            check(
                carry == gpu_carries[index],
                "inclusive source carry differs",
            )?;
        }
        // After the typed host parity oracle passes, the physical decision and
        // physical inclusive carry are the authoritative writer inputs.
        let route = u8::try_from(words[3])?;
        let carry = if route == 1 { gpu_carries[index] } else { 0 };
        carries.push(carry);
        routes.push(route);
        receipt.push(RouteReceipt {
            row: index,
            id: row.id.clone(),
            decision: selected.route.label().into(),
            best_score: selected.election.best_score,
            top_ties: selected.election.top_ties,
            best_index: selected.election.best_index,
            address,
            source_carry: selected.route.carry(),
        });
    }
    Ok((carries, routes, receipt))
}

pub(crate) fn load_engines(
    context: &std::sync::Arc<CudaContext>,
    p4_path: &Path,
) -> Result<(DiscreteCountModel<'static>, Engines)> {
    check(
        p4_path.canonicalize()? == p4_path && p4_path.metadata()?.len() == P4_BYTES,
        "P4 artifact path or size differs",
    )?;
    let ClientArtifactFile::Embedded {
        model,
        state_bytes,
        expected_state_sha256,
        identity,
    } = load_client_artifact(p4_path, false)?
    else {
        return Err(fail("expected embedded P4 artifact"));
    };
    check(
        identity.artifact_sha256 == ARTIFACT
            && expected_state_sha256 == STATE
            && model.tokenizer_sha256() == Some(TOKENIZER),
        "P4 state or tokenizer binding differs",
    )?;
    // P4 tables borrow the artifact bytes.  This command needs them until
    // process exit for both source selection and device replay, so give that
    // one loaded buffer process lifetime instead of copying or reloading it.
    let state_bytes: &'static [u8] = Box::leak(state_bytes.into_boxed_slice());
    let deploy =
        DiscreteCountModel::bind_embedded(model, state_bytes, &expected_state_sha256, identity)?;
    let inner = &deploy.p4.as_ref().ok_or_else(|| fail("missing P4"))?.inner;
    let raw = split_uorp4a01_sections(&state_bytes)?;
    let engines = Engines {
        lexical: Gpu::new(
            context,
            &deploy.model.p4_lexical_trunk_words()?,
            p4_lexical_bfs(),
        )?,
        p4: P4GpuEngine::new(
            context,
            raw.counts_v3,
            raw.s3_compact,
            raw.s2_skip_compact,
            raw.s4_table,
            &inner.s6.weights_q32,
            &inner.codes,
        )?,
    };
    Ok((deploy, engines))
}

fn preflight(
    go_path: &str,
    go_sha: &str,
    fit_path: &str,
    fit_sha: &str,
) -> Result<serde_json::Value> {
    let go_bytes = exact(go_path, go_sha)?;
    let fit_bytes = exact(fit_path, fit_sha)?;
    let go: Go = serde_json::from_slice(&go_bytes)?;
    let fit: Fit = serde_json::from_slice(&fit_bytes)?;
    gate(
        &go,
        &fit,
        &Pin {
            path: go_path.into(),
            sha256: go_sha.into(),
        },
    )?;
    verify_stage(&go.stage_members)?;
    let finite_bytes = exact(&go.physical_finite.path, &go.physical_finite.sha256)?;
    let finite = parse_finite(&finite_bytes)?;
    check(
        finite.stage_members == go.stage_members && finite.gpu_uuid_hex == go.gpu_uuid_hex,
        "physical finite receipt is detached from the fit release",
    )?;
    check(
        std::env::var_os("LD_PRELOAD").is_none() && std::env::var_os("LD_LIBRARY_PATH").is_none(),
        "library overrides are forbidden",
    )?;
    let p4 = Path::new(&go.p4.path);
    check(
        p4.canonicalize()? == p4 && p4.metadata()?.len() == P4_BYTES,
        "P4 artifact path or size differs",
    )?;
    let tokenizer = writer_packet::load_tokenizer(Path::new(&go.tokenizer.path))?;
    let packet = PacketReader::new(&tokenizer)?;
    let tape = packet.load_fit(
        PacketPin {
            path: Path::new(&go.fit_input.path),
            sha256: &go.fit_input.sha256,
        },
        PacketPin {
            path: Path::new(&go.fit_truth.path),
            sha256: &go.fit_truth.sha256,
        },
    )?;
    let internal = packet.load_internal_input(PacketPin {
        path: Path::new(&go.internal_input.path),
        sha256: &go.internal_input.sha256,
    })?;
    let state: [u8; 32] = hex::decode(STATE)?
        .try_into()
        .map_err(|_| fail("state digest size"))?;
    let tokenizer_id: [u8; 32] = hex::decode(TOKENIZER)?
        .try_into()
        .map_err(|_| fail("tokenizer digest size"))?;
    for reader in &go.readers {
        Head::decode_bound(
            &exact(&reader.attachment.path, &reader.attachment.sha256)?,
            &state,
            &tokenizer_id,
        )?;
    }
    Ok(
        json!({"schema":"uor-r4.4418-source-writer-preflight/1","status":"PASS",
        "fit_rows":tape.input.rows.len(),"fit_steps":tape.steps.len(),
        "internal_blind_rows":internal.rows.len(),"finite_sha256":go.physical_finite.sha256,
        "stage_members_sha256":go.stage_members.sha256,"gpu_uuid_hex":go.gpu_uuid_hex}),
    )
}

pub fn preflight_fit(go_path: &str, go_sha: &str, fit_path: &str, fit_sha: &str) -> Result<()> {
    println!(
        "{}",
        serde_json::to_string(&preflight(go_path, go_sha, fit_path, fit_sha)?)?
    );
    Ok(())
}

pub fn released_fit(go_path: &str, go_sha: &str, fit_path: &str, fit_sha: &str) -> Result<()> {
    preflight(go_path, go_sha, fit_path, fit_sha)?;
    let started = Instant::now();
    let go_bytes = exact(go_path, go_sha)?;
    let fit_bytes = exact(fit_path, fit_sha)?;
    let go: Go = serde_json::from_slice(&go_bytes)?;
    let fit: Fit = serde_json::from_slice(&fit_bytes)?;
    gate(
        &go,
        &fit,
        &Pin {
            path: go_path.into(),
            sha256: go_sha.into(),
        },
    )?;
    verify_stage(&go.stage_members)?;
    let finite_bytes = exact(&go.physical_finite.path, &go.physical_finite.sha256)?;
    let finite = parse_finite(&finite_bytes)?;
    check(
        finite.schema == "uor-r4.4418-source-writer-finite/1"
            && finite.disposition == "PASS"
            && finite.stage_members == go.stage_members
            && finite.gpu_uuid_hex == go.gpu_uuid_hex
            && finite.lexical_cubin_sha256 == device::CUBIN_SHA
            && finite.source_cubin_sha256 == crate::source_device::CUBIN_SHA,
        "physical finite receipt is detached from this build or device",
    )?;
    check(
        std::env::var_os("LD_PRELOAD").is_none() && std::env::var_os("LD_LIBRARY_PATH").is_none(),
        "library overrides are forbidden",
    )?;

    // Identity precedes every module load and device allocation.
    let context = CudaContext::new(0)?;
    let (name, uuid, capability) = context.identity()?;
    check(
        name == "NVIDIA GeForce RTX 4090"
            && capability == (8, 9)
            && hex::encode(uuid) == go.gpu_uuid_hex,
        "physical device differs from release",
    )?;

    let tokenizer = writer_packet::load_tokenizer(Path::new(&go.tokenizer.path))?;
    let packet = PacketReader::new(&tokenizer)?;
    let tape = packet.load_fit(
        PacketPin {
            path: Path::new(&go.fit_input.path),
            sha256: &go.fit_input.sha256,
        },
        PacketPin {
            path: Path::new(&go.fit_truth.path),
            sha256: &go.fit_truth.sha256,
        },
    )?;
    // The reserve has no truth argument and is authenticated only as blind input.
    let internal = packet.load_internal_input(PacketPin {
        path: Path::new(&go.internal_input.path),
        sha256: &go.internal_input.sha256,
    })?;
    let (deploy, engines) = load_engines(&context, Path::new(&go.p4.path))?;
    let inner = &deploy
        .p4
        .as_ref()
        .ok_or_else(|| fail("missing bound P4"))?
        .inner;
    let source_gpu = SourceEntryGpu::new(&context, uuid)?;

    let step_prefixes: Vec<_> = tape.steps.iter().map(|step| step.prefix.clone()).collect();
    let targets: Vec<_> = tape.steps.iter().map(|step| step.target).collect();
    let mut priors = Vec::with_capacity(step_prefixes.len() * 4095);
    for chunk in step_prefixes.chunks(BATCH) {
        priors.extend(engines.batch(chunk)?.masses);
    }
    let train = engines.lexical.capture(&step_prefixes, &priors)?;

    let output = Path::new(&go.out);
    fs::DirBuilder::new().mode(0o700).create(output)?;
    write(&output.join("authorization.go.json"), &go_bytes)?;
    write(&output.join("authorization.fit.json"), &fit_bytes)?;
    write_json(
        &output.join("gpu-identity.json"),
        &json!({
        "name":name,"uuid_hex":hex::encode(uuid),"compute_capability":capability}),
    )?;
    write(&output.join("physical-finite.json"), &finite_bytes)?;

    let state: [u8; 32] = hex::decode(STATE)?
        .try_into()
        .map_err(|_| fail("state digest size"))?;
    let tokenizer_id: [u8; 32] = hex::decode(TOKENIZER)?
        .try_into()
        .map_err(|_| fail("tokenizer digest size"))?;
    let mut bundle_names = Vec::new();
    let mut ledgers = Vec::new();
    let mut route_receipts = Vec::new();
    for reader_pin in &go.readers {
        let reader = Head::decode_bound(
            &exact(&reader_pin.attachment.path, &reader_pin.attachment.sha256)?,
            &state,
            &tokenizer_id,
        )?;
        let (turn_carries, turn_routes, receipts) = authenticate_routes(
            &source_gpu,
            &engines,
            &deploy.model,
            &inner.codes,
            &reader,
            &tape.input,
        )?;
        route_receipts.push(json!({"seed":reader_pin.seed,"rows":receipts}));
        let carries: Vec<_> = tape
            .steps
            .iter()
            .map(|s| turn_carries[s.row_index])
            .collect();
        let routes: Vec<_> = tape
            .steps
            .iter()
            .map(|s| turn_routes[s.row_index])
            .collect();
        let orders = tape.orders(reader_pin.seed)?;
        for (label, device_mode, bundle_mode) in [
            ("masked", DeviceMode::SourceMasked, BundleMode::Masked),
            ("exposed", DeviceMode::SourceExposed, BundleMode::Exposed),
        ] {
            let arm_started = Instant::now();
            let result = engines.lexical.fit_source(
                &train,
                &targets,
                &orders,
                device_mode,
                &carries,
                &routes,
            )?;
            check(
                result.epochs.len() == writer_packet::EPOCHS as usize,
                "wrong epoch count",
            )?;
            let bundle = Bundle::new(
                Head::from_words(Box::new(*reader.words())),
                result.weights,
                bundle_mode,
            );
            let bytes = bundle.encode_bound(&state, &tokenizer_id);
            let reopened = Bundle::decode_bound(&bytes, &state, &tokenizer_id)?;
            check(
                reopened.reader().words() == reader.words()
                    && reopened.writer_words() == &result.weights,
                "bound bundle readback differs",
            )?;
            let file = format!("{}-{label}.uorpw", reader_pin.seed);
            write(&output.join(&file), &bytes)?;
            let replay = engines.lexical.evaluate_source(
                &train,
                Some(&targets),
                device_mode,
                reopened.writer_words(),
                &carries,
                &routes,
            )?;
            let teacher_file = format!("{}-{label}-teacher.jsonl", reader_pin.seed);
            let mut teacher = Vec::new();
            for (step_index, evaluation) in replay.iter().enumerate() {
                let step = &tape.steps[step_index];
                serde_json::to_writer(
                    &mut teacher,
                    &json!({"step":step_index,"turn":step.row_index,
                        "turn_id":tape.input.rows[step.row_index].id,"target":step.target,
                        "prefix_len":step.prefix.len(),"source_route":routes[step_index],
                        "source_carry":carries[step_index],"evaluation":evaluation}),
                )?;
                teacher.push(b'\n');
            }
            write(&output.join(&teacher_file), &teacher)?;
            let schedule_bytes: Vec<u8> = orders
                .iter()
                .flatten()
                .flat_map(|i| i.to_le_bytes())
                .collect();
            ledgers.push(
                json!({"seed":reader_pin.seed,"arm":label,"mode":bundle_mode.label(),
                "schedule_sha256":digest(&schedule_bytes),"epochs":result.epochs,
                "target_exposures":targets.len()*orders.len(),
                "eos_exposures":targets.iter().filter(|&&id| id==1).count()*orders.len(),
                "route_turns":{"source":turn_routes.iter().filter(|&&r|r==1).count(),
                    "no_source":turn_routes.iter().filter(|&&r|r==2).count(),
                    "inconclusive":turn_routes.iter().filter(|&&r|r==0).count()},
                "nonzero_words":result.weights.iter().filter(|&&w|w!=0).count(),
                "fit_ms":arm_started.elapsed().as_millis(),"bundle":file,
                "bundle_sha256":digest(&bytes),"bundle_bytes":bytes.len(),
                "teacher_forced":teacher_file,"teacher_forced_sha256":digest(&teacher)}),
            );
            bundle_names.push(file);
            bundle_names.push(teacher_file);
        }
    }
    write_json(&output.join("routes.json"), &route_receipts)?;
    write_json(
        &output.join("fit.json"),
        &json!({
        "schema":"uor-r4.4418-source-writer-fit-result/1","physical_cuda":true,
        "artifact_sha256":ARTIFACT,"p4_state_sha256":STATE,"tokenizer_sha256":TOKENIZER,
        "fit_input_sha256":writer_packet::FIT_INPUT_SHA256,"fit_truth_sha256":writer_packet::FIT_TRUTH_SHA256,
        "internal_input_sha256":writer_packet::INTERNAL_INPUT_SHA256,
        "fit_rows":tape.input.rows.len(),"fit_steps":targets.len(),"internal_blind_rows":internal.rows.len(),
        "arms":ledgers,"elapsed_ms":started.elapsed().as_millis()}),
    )?;
    let mut names = vec![
        "authorization.fit.json".to_string(),
        "authorization.go.json".into(),
        "physical-finite.json".into(),
        "fit.json".into(),
        "gpu-identity.json".into(),
        "routes.json".into(),
    ];
    names.extend(bundle_names);
    names.sort();
    let manifest = names
        .iter()
        .map(|name| Ok(format!("{}  {name}\n", sha_file(&output.join(name))?)))
        .collect::<Result<String>>()?;
    write(&output.join("members.sha256"), manifest.as_bytes())?;
    println!("{}", digest(manifest.as_bytes()));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_the_exact_saved_v5_finite_receipt_and_rejects_schema_drift() -> Result<()> {
        let bytes = include_bytes!("v5-finite.json");
        let receipt = parse_finite(bytes)?;
        assert_eq!(receipt.writer_words.len(), 256);
        let mut value: serde_json::Value = serde_json::from_slice(bytes)?;
        value
            .as_object_mut()
            .unwrap()
            .insert("unexpected".into(), 1.into());
        assert!(parse_finite(&serde_json::to_vec(&value)?).is_err());
        value.as_object_mut().unwrap().remove("unexpected");
        value.as_object_mut().unwrap().remove("eos");
        assert!(parse_finite(&serde_json::to_vec(&value)?).is_err());
        Ok(())
    }
}
