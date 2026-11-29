//! Cold physical replay. The command accepts literal user messages and saved
//! bundles. Only the last emitted original ID extends a reply's next prefix.
use crate::{
    cuda_driver::CudaContext,
    device::Mode,
    fail,
    source_device::SourceEntryGpu,
    writer_packet::{load_tokenizer, InputRow, InputTape},
    writer_trial::{authenticate_routes, load_engines},
    Result,
};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeSet,
    env,
    fs::{self, File, OpenOptions},
    io::{self, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::{Path, PathBuf},
};
use uor_r4_integer::p4_source_writer::Bundle;
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const PACKET: &str = "a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6";
const FROZEN: &str = "ba07b6357662ead6f3b08d892646e262ed7c136ed831fb4796b69790ed5b90a2";
const STATE: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const ARTIFACT: &str = "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776";
const CAP: usize = 32;
#[derive(Deserialize, Serialize, PartialEq, Eq)]
#[serde(deny_unknown_fields)]
struct Pin {
    path: PathBuf,
    sha256: String,
}
impl Pin {
    fn verify(&self) -> Result<()> {
        let mut hash = Sha256::new();
        io::copy(&mut File::open(&self.path)?, &mut hash)?;
        need(
            hex::encode(hash.finalize()) == self.sha256,
            "file hash mismatch",
        )
    }
    fn read(&self) -> Result<Vec<u8>> {
        let data = fs::read(&self.path)?;
        need(
            hex::encode(Sha256::digest(&data)) == self.sha256,
            "file hash mismatch",
        )?;
        Ok(data)
    }
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Arm {
    seed: u32,
    arm: String,
    bundle: Pin,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Go {
    schema: String,
    decision: String,
    author: String,
    binary: Pin,
    stage_members: Pin,
    p4: Pin,
    tokenizer: Pin,
    fit_result: Pin,
    fit_members: Pin,
    blind: Pin,
    bundles: Vec<Arm>,
    gpu_uuid_hex: String,
    out: PathBuf,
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
#[serde(deny_unknown_fields)]
struct Blind {
    id: String,
    messages: [User; 1],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct User {
    role: String,
    content: String,
}

fn need(ok: bool, why: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(fail(why))
    }
}
fn tape(bytes: &[u8], tokenizer: &ByteBpeTokenizer) -> Result<InputTape> {
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let mut rows = Vec::new();
    let mut ids = BTreeSet::new();
    for line in std::str::from_utf8(bytes)?.lines() {
        let Blind { id, messages: [m] } = serde_json::from_str(line)?;
        need(
            m.role == "user" && ids.insert(id.clone()),
            "invalid or duplicate user turn",
        )?;
        let message = Message {
            role: "user",
            content: &m.content,
        };
        let prefix = encoder.encode_assistant_prefix(&[message]);
        let opening = encoder
            .encode_single_user_opening(&m.content)
            .ok_or("missing opening")?;
        need(
            prefix.emitted_turns == 1
                && prefix.special_token_occurrences == 0
                && prefix.tokens == opening.tokens()
                && prefix.tokens.len() + CAP <= 2048,
            "ordinary literal opening differs",
        )?;
        rows.push(InputRow {
            id,
            user: opening.user_range(),
            prefix: prefix
                .tokens
                .into_iter()
                .map(u16::try_from)
                .collect::<std::result::Result<_, _>>()?,
        });
    }
    need(rows.len() == 16, "need the fixed 16 conversation sample")?;
    Ok(InputTape { rows })
}
fn write_new(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut f = OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?;
    f.write_all(bytes)?;
    f.sync_all()?;
    Ok(())
}
fn prefix_digest(ids: &[u16]) -> String {
    let mut h = Sha256::new();
    for &id in ids {
        h.update(id.to_le_bytes());
    }
    hex::encode(h.finalize())
}
pub fn released_cold(go_path: &str, go_sha: &str, fit_path: &str, fit_sha: &str) -> Result<()> {
    let go_bytes = Pin {
        path: go_path.into(),
        sha256: go_sha.into(),
    }
    .read()?;
    let review_bytes = Pin {
        path: fit_path.into(),
        sha256: fit_sha.into(),
    }
    .read()?;
    let go: Go = serde_json::from_slice(&go_bytes)?;
    let review: Fit = serde_json::from_slice(&review_bytes)?;
    need(
        go.schema == "uor-r4.4418-physical-cold-go/1"
            && go.decision == "GO"
            && review.schema == "uor-r4.4418-physical-cold-fit/1"
            && review.verdict == "FIT"
            && review.go_sha256 == go_sha
            && !go.author.trim().is_empty()
            && !review.reviewer.trim().is_empty()
            && !review.reviewer.eq_ignore_ascii_case(&go.author),
        "cold scope or independent review differs",
    )?;
    let parent = Path::new("/mnt/plexpool/uor-r4-corpus/runs");
    need(
        go.out.parent() == Some(parent)
            && go
                .out
                .file_name()
                .and_then(|s| s.to_str())
                .is_some_and(|s| s.starts_with("codex-4418-writer-cold-gpu-"))
            && !go.out.exists(),
        "expected a new cold replay root",
    )?;
    need(
        go.blind.sha256 == PACKET
            && go.p4.sha256 == ARTIFACT
            && go.tokenizer.sha256 == crate::writer_packet::TOKENIZER_SHA256
            && go.binary.path.canonicalize()? == env::current_exe()?.canonicalize()?,
        "input or executable identity differs",
    )?;
    need(
        env::var_os("LD_PRELOAD").is_none() && env::var_os("LD_LIBRARY_PATH").is_none(),
        "library overrides forbidden",
    )?;
    go.binary.verify()?;
    crate::writer_trial::verify_stage(&crate::writer_trial::Pin {
        path: go
            .stage_members
            .path
            .to_str()
            .ok_or("non-UTF8 stage path")?
            .into(),
        sha256: go.stage_members.sha256.clone(),
    })?;
    go.p4.verify()?;
    let tokenizer = load_tokenizer(&go.tokenizer.path)?;
    let input = tape(&go.blind.read()?, &tokenizer)?;
    let fit_root = go
        .fit_result
        .path
        .parent()
        .ok_or("fit result has no parent")?;
    need(
        go.fit_members.path == fit_root.join("members.sha256")
            && go.fit_result.path == fit_root.join("fit.json"),
        "fit result and member manifest are not from one run",
    )?;
    let manifest = String::from_utf8(go.fit_members.read()?)?;
    let mut recorded = std::collections::BTreeMap::new();
    for line in manifest.lines() {
        let (hash, member) = line.split_once("  ").ok_or("invalid fit member")?;
        need(
            Path::new(member).file_name().and_then(|x| x.to_str()) == Some(member)
                && recorded.insert(member, hash).is_none(),
            "invalid or duplicate fit member",
        )?;
        Pin {
            path: fit_root.join(member),
            sha256: hash.into(),
        }
        .verify()?;
    }
    need(
        recorded.get("fit.json") == Some(&go.fit_result.sha256.as_str())
            && recorded.contains_key("gpu-identity.json"),
        "unbound fit or GPU identity",
    )?;
    let fit_gpu: Value = serde_json::from_slice(&fs::read(fit_root.join("gpu-identity.json"))?)?;
    need(
        fit_gpu["uuid_hex"] == go.gpu_uuid_hex
            && fit_gpu["name"] == "NVIDIA GeForce RTX 4090"
            && fit_gpu["compute_capability"] == json!([8, 9]),
        "fit and cold devices differ",
    )?;
    let fitted: Value = serde_json::from_slice(&go.fit_result.read()?)?;
    need(
        fitted["schema"] == "uor-r4.4418-source-writer-fit-result/1"
            && fitted["physical_cuda"] == true
            && fitted["p4_state_sha256"] == STATE
            && fitted["artifact_sha256"] == ARTIFACT,
        "unexpected fit provenance",
    )?;
    let expected = [
        (441600, "frozen"),
        (441600, "masked"),
        (441600, "exposed"),
        (441601, "masked"),
        (441601, "exposed"),
    ];
    let keys: BTreeSet<_> = go
        .bundles
        .iter()
        .map(|a| (a.seed, a.arm.as_str()))
        .collect();
    need(
        go.bundles.len() == 5 && keys == expected.into_iter().collect(),
        "invalid five arms",
    )?;
    let state = hex::decode(STATE)?
        .try_into()
        .map_err(|_| fail("state digest size"))?;
    let tok = hex::decode(&go.tokenizer.sha256)?
        .try_into()
        .map_err(|_| fail("tokenizer digest size"))?;
    let mut bundles = Vec::new();
    for arm in &go.bundles {
        if arm.arm != "frozen" {
            let name = format!("{}-{}.uorpw", arm.seed, arm.arm);
            need(
                recorded.get(name.as_str()) == Some(&arm.bundle.sha256.as_str()),
                "bundle absent from trained custody",
            )?;
        }
        let b = Bundle::decode_bound(&arm.bundle.read()?, &state, &tok)?;
        if arm.arm == "frozen" {
            need(
                arm.bundle.sha256 == FROZEN && b.writer_words().iter().all(|&w| w == 0),
                "wrong frozen writer",
            )?;
        } else {
            let matches = fitted["arms"]
                .as_array()
                .ok_or("missing fit arms")?
                .iter()
                .filter(|r| {
                    r["arm"] == arm.arm
                        && r["seed"] == arm.seed
                        && r["bundle_sha256"] == arm.bundle.sha256
                })
                .count();
            need(matches == 1, "unfitted or substituted cold bundle")?;
        }
        need(
            b.mode().label()
                == if arm.arm == "exposed" {
                    "exposed"
                } else {
                    "masked"
                },
            "bundle mode differs",
        )?;
        bundles.push(b);
    }
    let context = CudaContext::new(0)?;
    let (name, uuid, sm) = context.identity()?;
    need(
        name == "NVIDIA GeForce RTX 4090" && sm == (8, 9) && hex::encode(uuid) == go.gpu_uuid_hex,
        "unreleased physical GPU",
    )?;
    let source = SourceEntryGpu::new(&context, uuid)?;
    let (deploy, engines) = load_engines(&context, &go.p4.path)?;
    let inner = &deploy.p4.as_ref().ok_or("missing bound P4")?.inner;
    fs::DirBuilder::new().mode(0o700).create(&go.out)?;
    write_new(&go.out.join("GO.json"), &go_bytes)?;
    write_new(&go.out.join("FIT.json"), &review_bytes)?;
    let mut captures = Vec::new();
    for (arm, bundle) in go.bundles.iter().zip(&bundles) {
        let (source_carries, route_ids, routes) = authenticate_routes(
            &source,
            &engines,
            &deploy.model,
            &inner.codes,
            bundle.reader(),
            &input,
        )?;
        let mode = if arm.arm == "exposed" {
            Mode::SourceExposed
        } else {
            Mode::SourceMasked
        };
        let mut histories: Vec<_> = input.rows.iter().map(|r| r.prefix.clone()).collect();
        let mut emitted = vec![Vec::<u16>::new(); input.rows.len()];
        let mut steps = vec![Vec::<Value>::new(); input.rows.len()];
        for offset in 0..CAP {
            let active: Vec<_> = (0..histories.len())
                .filter(|&i| emitted[i].last() != Some(&1))
                .collect();
            if active.is_empty() {
                break;
            }
            let prefixes: Vec<_> = active.iter().map(|&i| histories[i].clone()).collect();
            let carries: Vec<_> = active.iter().map(|&i| source_carries[i]).collect();
            let decisions: Vec<_> = active.iter().map(|&i| route_ids[i]).collect();
            let batch = engines.batch(&prefixes)?;
            let winners = engines.lexical.evaluate_source(
                &batch.capture,
                None,
                mode,
                bundle.writer_words(),
                &carries,
                &decisions,
            )?;
            need(
                winners.len() == active.len() && batch.masses.len() == active.len() * 4095,
                "bad device output extent",
            )?;
            for (j, (&i, w)) in active.iter().zip(winners).enumerate() {
                let token = u16::try_from(w.token)?;
                need(
                    (1..4096).contains(&token)
                        && w.top_ties > 0
                        && w.source_route == u32::from(decisions[j])
                        && w.source_carry == u32::from(carries[j]),
                    "invalid physical decision",
                )?;
                let masses = &batch.masses[j * 4095..(j + 1) * 4095];
                let prior = *masses.iter().max().ok_or("missing prior")?;
                let first = masses
                    .iter()
                    .position(|&q| q == prior)
                    .ok_or("missing prior winner")?
                    + 1;
                need(
                    first == w.frozen_token as usize,
                    "physical prior winner differs",
                )?;
                need(
                    arm.arm != "frozen" || usize::from(token) == first,
                    "zero writer changed the frozen winner",
                )?;
                need(
                    (arm.arm == "exposed" && decisions[j] == 1) || w.applied_carry == w.carry_code,
                    "masked or absent source changed the effective carry",
                )?;
                steps[i].push(json!({"offset":offset,"prefix_sha256":prefix_digest(&histories[i]),
                    "predecessor_id":histories[i].last(),"current_carry":w.carry_code,"effective_carry":w.applied_carry,
                    "prior":{"token":first,"mass_q48":prior,"top_ties":masses.iter().filter(|&&q|q==prior).count()},
                    "writer":{"token":token,"score_q48":w.score_q48,"prior_q48":w.prior_q48,"top_ties":w.top_ties,
                              "addresses":w.winner_addresses}}));
                emitted[i].push(token);
                histories[i].push(token);
            }
        }
        for (i, row) in input.rows.iter().enumerate() {
            let r = &routes[i];
            let address=r.address.map(|[position,token_id,same_id_ordinal]|json!({ "position":position,"token_id":token_id,"same_id_ordinal":same_id_ordinal }));
            let output = json!({"schema":"uor-r4.4418-source-writer-cold/1","id":row.id,"arm":arm.arm,"seed":arm.seed,
                "bundle_sha256":arm.bundle.sha256,"prefix_ids":row.prefix,"user_bounds":[row.user.start,row.user.end],
                "route":{"kind":r.decision,"address":address,"source_carry_code":r.source_carry},
                "election":{"best_score":r.best_score,"best_index":r.best_index,"top_ties":r.top_ties},
                "emitted":emitted[i],"stop":if emitted[i].last()==Some(&1){"eos"}else{"cap"},"steps":steps[i]});
            serde_json::to_writer(&mut captures, &output)?;
            captures.push(b'\n');
        }
    }
    write_new(&go.out.join("gpu-generations.jsonl"), &captures)?;
    let info = json!({"schema":"uor-r4.4418-physical-replay/1","uuid":hex::encode(uuid),"sm":sm,
        "turns":80,"cap":CAP,"physical_cuda":true,"fit_members":go.fit_members,"cubins":{"p4":hex::encode(Sha256::digest(include_bytes!(env!("P4_QUAL_CUBIN")))),"lexical":env!("LEXICAL_CUBIN_SHA"),"source":env!("SOURCE_ENTRY_CUBIN_SHA")},"fit_result":go.fit_result,"binary":go.binary,"stage_members":go.stage_members,
        "artifact_sha256":ARTIFACT,"state_sha256":STATE,"tokenizer_sha256":go.tokenizer.sha256,
        "blind_sha256":PACKET,"captures_sha256":hex::encode(Sha256::digest(&captures))});
    write_new(
        &go.out.join("replay.json"),
        &serde_json::to_vec_pretty(&info)?,
    )?;
    let mut manifest = String::new();
    for name in [
        "FIT.json",
        "GO.json",
        "gpu-generations.jsonl",
        "replay.json",
    ] {
        let bytes = fs::read(go.out.join(name))?;
        manifest.push_str(&format!(
            "{}  {name}\n",
            hex::encode(Sha256::digest(&bytes))
        ));
    }
    write_new(&go.out.join("members.sha256"), manifest.as_bytes())?;
    Ok(())
}
