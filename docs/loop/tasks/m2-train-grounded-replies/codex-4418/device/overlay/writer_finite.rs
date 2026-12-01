//! Separately authorized physical differential fixture for the 4418 writer.

use crate::{
    cuda_driver::CudaContext,
    device::{self, Mode},
    fail,
    source_device::SourceEntryGpu,
    writer_packet::{InputRow, InputTape},
    writer_trial::{authenticate_routes, load_engines, verify_stage, Pin},
    Result,
};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{
    fs::{self, OpenOptions},
    io::Write,
    ops::Range,
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
};
use uor_r4_integer::{
    discrete_d11::native_occurrence::lexical::{source_transport_carry, Carry, SCORE_UNIT_Q48},
    p4_source_entry::{Deck, Head},
    p4_source_writer::{Bundle, Mode as BundleMode},
};

const ARTIFACT: &str = "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776";
const SCOPE: &str = "source-writer-physical-finite-only";
const ORDER_SHA: &str = "c09344d9305791f044e5cacd0699dc86c50082d7557457a3aaf471ad637657e6";
const SHEET_SHA: &str = "c0f21e92a497431bb6b8f3c50ee724ffd0240acfc4f78da9f1c8f2c8657e6844";
const STATE: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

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
    gpu_uuid_hex: String,
    out: String,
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

fn need(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(fail(why))
    }
}
fn exact(path: &str, sha: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(
        hex::encode(Sha256::digest(&bytes)) == sha,
        "finite pin differs",
    )?;
    Ok(bytes)
}
fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}

pub fn released_finite(go_path: &str, go_sha: &str, fit_path: &str, fit_sha: &str) -> Result<()> {
    let go_bytes = exact(go_path, go_sha)?;
    let fit_bytes = exact(fit_path, fit_sha)?;
    let go: Go = serde_json::from_slice(&go_bytes)?;
    let fit: Fit = serde_json::from_slice(&fit_bytes)?;
    let go_pin = Pin {
        path: go_path.into(),
        sha256: go_sha.into(),
    };
    need(
        go.schema == "uor-r4.4418-source-writer-finite-go/1"
            && go.decision == "GO"
            && go.scope == SCOPE
            && go.order_sha256 == ORDER_SHA
            && go.sheet_sha256 == SHEET_SHA
            && go.p4.sha256 == ARTIFACT
            && go.gpu_uuid_hex.len() == 32
            && go
                .gpu_uuid_hex
                .bytes()
                .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase())
            && !go.author.trim().is_empty()
            && !go.issued_by.trim().is_empty()
            && fit.schema == "uor-r4.4418-source-writer-finite-fit/1"
            && fit.disposition == "PASS"
            && fit.scope == SCOPE
            && fit.go == go_pin
            && fit.stage_members == go.stage_members
            && !fit.reviewer.trim().is_empty()
            && !fit.reviewer.eq_ignore_ascii_case(&go.author)
            && !fit.reviewer.eq_ignore_ascii_case(&go.issued_by),
        "finite authorization or independence differs",
    )?;
    verify_stage(&go.stage_members)?;
    let out = Path::new(&go.out);
    need(
        out.parent() == Some(Path::new("/mnt/plexpool/uor-r4-corpus/runs"))
            && out
                .file_name()
                .is_some_and(|n| n.to_string_lossy().starts_with("codex-4418-writer-finite-"))
            && !out.exists(),
        "finite output root differs",
    )?;
    need(
        std::env::var_os("LD_PRELOAD").is_none() && std::env::var_os("LD_LIBRARY_PATH").is_none(),
        "library overrides forbidden",
    )?;

    let context = CudaContext::new(0)?;
    let (name, uuid, sm) = context.identity()?;
    need(
        name == "NVIDIA GeForce RTX 4090" && sm == (8, 9) && hex::encode(uuid) == go.gpu_uuid_hex,
        "finite device identity differs",
    )?;
    device::finite(&context)?;
    let (deploy, engines) = load_engines(&context, Path::new(&go.p4.path))?;
    let inner = &deploy.p4.as_ref().ok_or_else(|| fail("missing P4"))?.inner;
    let source_gpu = SourceEntryGpu::new(&context, uuid)?;

    // Repeated ID 43 at original positions 1 and 3; the planted reader elects
    // the second occurrence. The two appended IDs are self-fed history only.
    let original = vec![0, 43, 44, 43, 45];
    let input = InputTape {
        rows: vec![InputRow {
            id: "finite-repeated-source".into(),
            prefix: original.clone(),
            user: Range { start: 1, end: 4 },
        }],
    };
    let deck = Deck::new(&original, 1..4, &inner.codes)?;
    need(
        Deck::new(&original, 1..6, &inner.codes).is_err(),
        "outside-prompt candidate admitted",
    )?;
    let mut source = Head::zero();
    source.learn(deck.slots(), 2)?;
    let mut no_source = Head::zero();
    no_source.learn(deck.slots(), deck.slots().len() - 1)?;
    let inconclusive = Head::zero();
    let (source_carry, source_route, source_receipt) = authenticate_routes(
        &source_gpu,
        &engines,
        &deploy.model,
        &inner.codes,
        &source,
        &input,
    )?;
    let (_, no_source_route, no_source_receipt) = authenticate_routes(
        &source_gpu,
        &engines,
        &deploy.model,
        &inner.codes,
        &no_source,
        &input,
    )?;
    let (_, prior_route, prior_receipt) = authenticate_routes(
        &source_gpu,
        &engines,
        &deploy.model,
        &inner.codes,
        &inconclusive,
        &input,
    )?;
    need(
        source_route == [1]
            && no_source_route == [2]
            && prior_route == [0]
            && source_receipt[0].address == Some([3, 43, 1]),
        "planted physical routes differ",
    )?;

    let zero = [0i16; 256];
    let mut history = original.clone();
    let mut self_fed = Vec::new();
    let mut self_fed_trace = Vec::new();
    for offset in 0..2 {
        let batch = engines.batch(&[history.clone()])?;
        let row = engines
            .lexical
            .evaluate_source(
                &batch.capture,
                None,
                Mode::SourceExposed,
                &zero,
                &source_carry,
                &source_route,
            )?
            .remove(0);
        let emitted = u16::try_from(row.token)?;
        need(emitted != 1, "self-fed fixture stopped before two steps")?;
        self_fed_trace.push(
            json!({"offset":offset,"emitted":emitted,"current_carry":row.carry_code,
            "effective_carry":row.applied_carry,"winner_addresses":row.winner_addresses}),
        );
        self_fed.push(emitted);
        history.push(emitted);
    }

    // Keep the real self-fed carries while planting only a bounded prior pair,
    // so the signed update has an exact independent oracle.
    let mut planted_priors = vec![1u64; 4095];
    planted_priors[9] = 18 * SCORE_UNIT_Q48 as u64;
    planted_priors[10] = 17 * SCORE_UNIT_Q48 as u64;
    let capture = engines
        .lexical
        .capture(&[history.clone()], &planted_priors)?;
    let mut eos_priors = vec![1u64; 4095];
    eos_priors[0] = 18 * SCORE_UNIT_Q48 as u64;
    let eos_capture = engines.lexical.capture(&[history.clone()], &eos_priors)?;
    let eos = engines.lexical.evaluate_source(
        &eos_capture,
        None,
        Mode::SourceExposed,
        &zero,
        &source_carry,
        &source_route,
    )?;
    need(eos[0].token == 1, "planted self-fed EOS did not stop")?;
    let masked = engines.lexical.evaluate_source(
        &capture,
        Some(&[11]),
        Mode::SourceMasked,
        &zero,
        &source_carry,
        &source_route,
    )?;
    let exposed = engines.lexical.evaluate_source(
        &capture,
        Some(&[11]),
        Mode::SourceExposed,
        &zero,
        &source_carry,
        &source_route,
    )?;
    let trained = engines.lexical.fit_source(
        &capture,
        &[11],
        &[vec![0]],
        Mode::SourceExposed,
        &source_carry,
        &source_route,
    )?;
    let learned = engines.lexical.evaluate_source(
        &capture,
        Some(&[11]),
        Mode::SourceExposed,
        &trained.weights,
        &source_carry,
        &source_route,
    )?;
    let no_source_eval = engines.lexical.evaluate_source(
        &capture,
        Some(&[11]),
        Mode::SourceExposed,
        &zero,
        &[0],
        &[2],
    )?;
    let inconclusive_eval = engines.lexical.evaluate_source(
        &capture,
        Some(&[11]),
        Mode::SourceExposed,
        &zero,
        &[0],
        &[0],
    )?;
    let exact_effective = source_transport_carry(source_carry[0], exposed[0].carry_code as u16);
    let trunk = deploy.model.p4_lexical_trunk_words()?;
    let roots = |id: usize| {
        let packed = trunk[70 + 4096 + id] as u16;
        [
            (packed & 15) as u8,
            ((packed >> 4) & 15) as u8,
            ((packed >> 8) & 15) as u8,
            ((packed >> 12) & 15) as u8,
        ]
    };
    let oracle = Carry::from_packed(exact_effective);
    let gold_addresses = oracle.addresses(roots(11))?.map(u32::from);
    let rival_addresses = oracle.addresses(roots(10))?.map(u32::from);
    need(
        exposed[0].gold_addresses == gold_addresses
            && exposed[0].rival_addresses == rival_addresses,
        "device source-conditioned slots differ from typed carry oracle",
    )?;
    let mut expected = [0i16; 256];
    let mut changed_slots = 0i64;
    for bank in 0..4 {
        let gold = exposed[0].gold_addresses[bank] as usize;
        let rival = exposed[0].rival_addresses[bank] as usize;
        if gold != rival {
            changed_slots += 1;
            expected[gold] += 1;
            expected[rival] -= 1;
        }
    }
    let state: [u8; 32] = hex::decode(STATE)?
        .try_into()
        .map_err(|_| fail("state digest"))?;
    let tokenizer: [u8; 32] = hex::decode(TOKENIZER)?
        .try_into()
        .map_err(|_| fail("tokenizer digest"))?;
    let bytes = Bundle::new(
        Head::from_words(Box::new(*source.words())),
        trained.weights,
        BundleMode::Exposed,
    )
    .encode_bound(&state, &tokenizer);
    let rebound = Bundle::decode_bound(&bytes, &state, &tokenizer)?;
    let rebound_eval = engines.lexical.evaluate_source(
        &capture,
        Some(&[11]),
        Mode::SourceExposed,
        rebound.writer_words(),
        &source_carry,
        &source_route,
    )?;
    need(
        source_carry[0] != 0
            && masked[0].source_carry == u32::from(source_carry[0])
            && masked[0].applied_carry == masked[0].carry_code
            && exposed[0].source_carry == u32::from(source_carry[0])
            && exposed[0].applied_carry == u32::from(exact_effective)
            && exposed[0].applied_carry != exposed[0].carry_code
            && no_source_eval[0].applied_carry == no_source_eval[0].carry_code
            && inconclusive_eval[0].applied_carry == inconclusive_eval[0].carry_code
            && exposed[0].token == 10
            && exposed[0].rival == 10
            && exposed[0].prior_q48 == 18 * SCORE_UNIT_Q48 as u64
            && exposed[0].gold_prior_q48 == 17 * SCORE_UNIT_Q48 as u64
            && exposed[0].rival_prior_q48 == 18 * SCORE_UNIT_Q48 as u64
            && learned[0].token == 11
            && learned[0].rival == 10
            && learned[0].gold_rank == 1
            && learned[0].gold_score_q48 == (17 + changed_slots) * SCORE_UNIT_Q48
            && learned[0].rival_score_q48 == (18 - changed_slots) * SCORE_UNIT_Q48
            && trained.weights == expected
            && rebound_eval == learned,
        "physical route, transport, signed update or rebound control failed",
    )?;

    fs::DirBuilder::new().mode(0o700).create(out)?;
    write(&out.join("GO.json"), &go_bytes)?;
    write(&out.join("FIT.json"), &fit_bytes)?;
    let receipt = json!({"schema":"uor-r4.4418-source-writer-finite/1","disposition":"PASS",
        "stage_members":go.stage_members,"gpu_uuid_hex":hex::encode(uuid),
        "lexical_cubin_sha256":device::CUBIN_SHA,"source_cubin_sha256":crate::source_device::CUBIN_SHA,
        "p4_cubin_sha256":engines.p4.cubin_sha256,
        "source":source_receipt,"no_source":no_source_receipt,"inconclusive":prior_receipt,
        "history":original,"self_fed":self_fed,"self_fed_trace":self_fed_trace,"target":11,
        "masked":masked,"exposed":exposed,"no_source_lexical":no_source_eval,
        "inconclusive_lexical":inconclusive_eval,"eos":eos,"learned":learned,"rebound":rebound_eval,
        "writer_words":trained.weights.as_slice()});
    let receipt_bytes = serde_json::to_vec_pretty(&receipt)?;
    write(&out.join("finite.json"), &receipt_bytes)?;
    let manifest = format!(
        "{}  FIT.json\n{}  GO.json\n{}  finite.json\n",
        hex::encode(Sha256::digest(&fit_bytes)),
        hex::encode(Sha256::digest(&go_bytes)),
        hex::encode(Sha256::digest(&receipt_bytes))
    );
    write(&out.join("members.sha256"), manifest.as_bytes())?;
    println!("{}", hex::encode(Sha256::digest(manifest.as_bytes())));
    Ok(())
}
