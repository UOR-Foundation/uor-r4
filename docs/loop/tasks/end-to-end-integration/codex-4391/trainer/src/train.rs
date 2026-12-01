use crate::{Result, input};
use serde::Deserialize;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uor_r4_native_vector::{butterfly_rotor::HIER_FINE, butterfly_rotor_v4::ButterflyV4Model};

const PARENT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const ROLES: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";
const CANDIDATES: &str = "12cd1bef84af672078cd530caa5f18da96f44cd6ef5c775d78109a2e6a53b103";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PAIRS: usize = 89;
const MAX_PREFIX: usize = 1078;
const STRIDE: usize = MAX_PREFIX + 1;
const SEED: u64 = 4390;
pub(crate) const LR_Q8: i32 = 128;
pub(crate) const WEIGHT_DECAY_SHIFT: u32 = 0;
pub(crate) const EPSILON: u64 = 1;
const OPENING_MASK: u8 = 2;
const CAUSAL_IDS: usize = 171_995;
const PRIOR_EXPOSURE: &str = "b2023c35fae5946a860d0fd590468844ec705649ad862413a61a628a726ed3d1";
const TRUE_TARGETS: &str = "937614edb3eee9849e56ff6018e6da39b2efd4a9410f35c220392d0edcaced8d";
const EXCHANGED_TARGETS: &str = "dc03fc24b3daff329bc6aed11af43ba2b763c32abd5c0a7711a5f59937e64b91";

fn record_exposure(schedule: &mut Sha256, pair: &ExamplePair, seed: u64) {
    schedule.update((pair.id as u64).to_le_bytes());
    schedule.update(seed.to_le_bytes());
    for prefix in &pair.prefixes {
        schedule.update(((prefix.len() + 1) as u32).to_le_bytes());
        for &token in prefix {
            schedule.update(token.to_le_bytes());
        }
        let mut mask = [0; STRIDE];
        mask[prefix.len()] = OPENING_MASK;
        schedule.update(mask);
    }
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn require(accept: bool, reason: &str) -> Result<()> {
    if !accept {
        return Err(reason.into());
    }
    Ok(())
}

fn pinned(path: &Path, pin: &str, label: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != pin {
        return Err(format!("{label} SHA-256 mismatch").into());
    }
    Ok(bytes)
}

#[derive(Deserialize)]
struct Target {
    id: usize,
    pair: usize,
    expected: Vec<u16>,
}

#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
struct ExamplePair {
    id: usize,
    prefixes: [Vec<u16>; 2],
    gold: [u16; 2],
}

#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
pub struct Prepared {
    parent: ButterflyV4Model,
    examples: Vec<ExamplePair>,
    receipt: Value,
    sha256: String,
}

impl Prepared {
    pub fn summary(&self) -> Value {
        json!({ "plan": self.receipt, "plan_sha256": self.sha256 })
    }
}

pub(crate) fn optimizer_seed(step: u64) -> u64 {
    SEED ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15)
}

pub fn prepare(
    parent: &Path,
    tape: &Path,
    roles: &Path,
    candidates: &Path,
    tokenizer: &Path,
) -> Result<Prepared> {
    let paired = input::read(tape, roles, candidates, tokenizer)?;
    let source = pinned(tape, TAPE, "4381 TRAIN tape")?;
    let targets = std::str::from_utf8(&source)?
        .lines()
        .enumerate()
        .map(|(index, line)| {
            serde_json::from_str(line).map_err(|_| format!("malformed target row {}", index + 1))
        })
        .collect::<std::result::Result<Vec<Target>, _>>()?;
    require(
        paired.len() == PAIRS && targets.len() == 2 * PAIRS,
        "wrong released TRAIN roster length",
    )?;
    let parent_bytes = pinned(parent, PARENT, "frozen parent")?;
    let parent = ButterflyV4Model::from_bytes(&parent_bytes)?;
    let cfg = parent.cfg;
    require(
        (
            cfg.vocab,
            cfg.dim,
            cfg.layers,
            cfg.reglu_branches,
            cfg.pkm_heads,
            cfg.pkm_sub_keys,
        ) == (4096, 512, 10, 4, 8, 32)
            && parent.to_bytes() == parent_bytes,
        "parent config or exact integer checkpoint round trip mismatch",
    )?;

    let mut schedule = Sha256::new();
    let mut exposure = Sha256::new();
    let mut true_targets = Sha256::new();
    let mut exchanged_targets = Sha256::new();
    let mut tokens = 0usize;
    let mut min_prefix = MAX_PREFIX;
    let mut max_prefix = 0;
    let mut same_coarse_cell = 0usize;
    let mut repeats = 0usize;
    let mut examples = Vec::with_capacity(PAIRS);
    for (index, (validated, rows)) in paired.into_iter().zip(targets.chunks_exact(2)).enumerate() {
        let [a, b] = rows else {
            return Err("original target pair has missing sides".into());
        };
        let gold = [
            *a.expected.first().ok_or("missing A opening target")?,
            *b.expected.first().ok_or("missing B opening target")?,
        ];
        require(
            a.id == index * 2 + 1
                && b.id == a.id + 1
                && a.pair == b.pair
                && gold[0] != gold[1]
                && gold.iter().all(|&id| (1..4096).contains(&id)),
            "invalid opening target identity",
        )?;
        let prefixes = [validated.a, validated.b];
        let target_cells =
            gold.map(|id| usize::from(parent.vocab_perm[usize::from(id)]) / HIER_FINE);
        same_coarse_cell += usize::from(target_cells[0] == target_cells[1]);
        schedule.update((a.pair as u64).to_le_bytes());
        for prefix in &prefixes {
            require(
                prefix.len() <= MAX_PREFIX
                    && prefix.first() == Some(&0)
                    && !prefix[1..].contains(&0),
                "invalid causal prefix length or BOS placement",
            )?;
            tokens += prefix.len();
            min_prefix = min_prefix.min(prefix.len());
            max_prefix = max_prefix.max(prefix.len());
            schedule.update((prefix.len() as u64).to_le_bytes());
            for &id in prefix {
                schedule.update(id.to_le_bytes());
            }
        }
        for id in gold {
            schedule.update(id.to_le_bytes());
        }
        let seed = optimizer_seed(parent.step + index as u64 + 1);
        schedule.update(seed.to_le_bytes());
        repeats += usize::from(validated.prior_answer);
        let pair = ExamplePair {
            id: a.pair,
            prefixes,
            gold,
        };
        record_exposure(&mut exposure, &pair, seed);
        true_targets.update(gold[0].to_le_bytes());
        true_targets.update(gold[1].to_le_bytes());
        exchanged_targets.update(gold[1].to_le_bytes());
        exchanged_targets.update(gold[0].to_le_bytes());
        examples.push(pair);
    }
    require(
        tokens == CAUSAL_IDS
            && hex::encode(exposure.finalize()) == PRIOR_EXPOSURE
            && hex::encode(true_targets.finalize()) == TRUE_TARGETS
            && hex::encode(exchanged_targets.finalize()) == EXCHANGED_TARGETS
            && repeats == 1,
        "causal exposure, rounding keys, or labels differ from sealed 4390 training",
    )?;
    let permutation = parent
        .vocab_perm
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>();
    let receipt = json!({
        "schema": "uor-r4.4391-plan/1",
        "inputs": {
            "checkpoint_sha256": PARENT, "tape_sha256": TAPE, "roles_sha256": ROLES,
            "candidates_sha256": CANDIDATES, "tokenizer_sha256": TOKENIZER
        },
        "parent_step": parent.step,
        "parameter_words": parent.param_count(),
        "permutation_u16le_sha256": sha(&permutation),
        "schedule_sha256": hex::encode(schedule.finalize()),
        "input_mask_schedule_sha256": PRIOR_EXPOSURE,
        "target_assignment_sha256": {"true": TRUE_TARGETS, "exchanged": EXCHANGED_TARGETS},
        "pair_batches_per_fit": examples.len(),
        "causal_input_ids_per_fit": tokens,
        "nonpad_transitions_per_fit": tokens,
        "unsupervised_nonpad_transitions_per_fit": tokens - 2 * examples.len(),
        "supervised_openings_per_fit": 2 * examples.len(),
        "min_prefix_ids": min_prefix, "max_prefix_ids": max_prefix,
        "same_coarse_target_cell_pairs": same_coarse_cell,
        "different_coarse_target_cell_pairs": examples.len() - same_coarse_cell,
        "pairs_with_exact_prior_assistant_answer": repeats,
        "batch_size": 2, "batch_stride": STRIDE, "epochs": 1,
        "mask_at_target_slot": OPENING_MASK, "earlier_mask": 0,
        "label_exchange": "within_each_pair",
        "hinge": {
            "gain": 32768, "margin_q15": 256, "excluded_original_id": 0,
            "distinguishing_head": "coarse if labels occupy different cells, otherwise fine",
            "weaker_lane": "lower signed own minus partner score, lane A on equality",
            "weak_third_gain": 16384, "weak_partner_gain": 16384,
            "strong_third_gain": 32768, "other_head_strongest_gain": 32768
        },
        "optimizer": {
            "first_moment": "i32", "second_moment": "u64", "accumulated_gradient": "i64",
            "initial_moments": "zero", "seed": SEED, "lr_q8": LR_Q8,
            "wd_shift": WEIGHT_DECAY_SHIFT, "epsilon": EPSILON, "sparse_skip": true,
            "learn_pkm_keys": true, "step_key": "seed XOR (absolute_step * 0x9e3779b97f4a7c15 mod 2^64)"
        }
    });
    let sha256 = sha(&serde_json::to_vec(&receipt)?);
    Ok(Prepared {
        parent,
        examples,
        receipt,
        sha256,
    })
}

#[cfg(feature = "cuda")]
mod physical {
    use super::*;
    use crate::device::{self, FlatV4AdamWBuffers, gpu::CudaV4ButterflyEngine};
    use std::{
        env,
        io::{BufWriter, Write},
        os::unix::fs::{DirBuilderExt, OpenOptionsExt},
        process::Command,
        time::Instant,
    };
    use uor_r4_native_vector::{
        butterfly_rotor::HIER_COARSE, butterfly_rotor_v4::ButterflyV4AdamState,
    };

    const CHECKPOINT: &str = "model.uorbfy04";
    const OPTIMIZER: &str = "optimizer.bin";
    const STARTUP_PAIR: usize = 2;
    const STARTUP_TARGETS: [u16; 2] = [2216, 318];
    const STARTUP_TRUE_GAPS: [i32; 2] = [-23_551, 23_312];
    const PRIOR_FROZEN_GRADE: &str =
        "84ea679a15030a9d452b583a5b4a709f21aed18ff23bdc2042068b9d1e4f02d7";

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Go {
        schema: String,
        lab: String,
        unit: u32,
        mode: String,
        fit_sha256: String,
        executable_sha256: String,
        gpu_uuid: String,
        compute_cap: String,
        plan_sha256: Option<String>,
        finite_sha256: Option<String>,
    }

    fn digest_pin(s: &str) -> bool {
        s.len() == 64
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }

    fn admitted(
        mode: &str,
        path: &Path,
        pin: &Path,
        plan: Option<&Prepared>,
    ) -> Result<(Go, Vec<u8>)> {
        let pin = pin
            .to_str()
            .filter(|s| digest_pin(s))
            .ok_or("invalid GO digest")?;
        let bytes = pinned(path, pin, "4391 GO")?;
        let go: Go = serde_json::from_slice(&bytes)?;
        require(
            go.schema == "uor-r4.4391-go/1"
                && go.lab == "codex"
                && go.unit == 4391
                && go.mode == mode
                && digest_pin(&go.fit_sha256)
                && digest_pin(&go.executable_sha256)
                && go.plan_sha256.as_deref() == plan.map(|p| p.sha256.as_str())
                && go.finite_sha256.as_deref().is_some_and(digest_pin) == plan.is_some()
                && (plan.is_some() || go.finite_sha256.is_none()),
            "GO does not authorize this phase, plan or finite prerequisite",
        )?;
        let binary = fs::read(env::current_exe()?)?;
        require(
            sha(&binary) == go.executable_sha256,
            "GO executable identity mismatch",
        )?;

        let compiled_cap = concat!(env!("BFY_V4_CAP_MAJOR"), ".", env!("BFY_V4_CAP_MINOR"));
        require(
            compiled_cap == "8.9"
                && go.compute_cap == compiled_cap
                && go.gpu_uuid.strip_prefix("GPU-").is_some_and(|id| {
                    id.len() == 36 && id.bytes().all(|b| b.is_ascii_hexdigit() || b == b'-')
                })
                && env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(go.gpu_uuid.as_str())
                && env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
            "require the released single CUDA device, compiled SASS capability and disabled PTX JIT",
        )?;
        let output = Command::new("nvidia-smi")
            .args([
                "--id",
                &go.gpu_uuid,
                "--query-gpu=uuid,compute_cap",
                "--format=csv,noheader,nounits",
            ])
            .output()?;
        let gpu = format!("{}, {}", go.gpu_uuid, go.compute_cap);
        require(
            output.status.success() && std::str::from_utf8(&output.stdout)?.trim() == gpu,
            "released physical GPU was not found at the bound capability",
        )?;
        Ok((go, bytes))
    }

    fn mkdir(path: &Path) -> Result<()> {
        fs::DirBuilder::new().mode(0o700).create(path)?;
        Ok(())
    }

    fn create(path: &Path) -> Result<fs::File> {
        Ok(fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .mode(0o600)
            .open(path)?)
    }

    fn save(path: &Path, bytes: &[u8]) -> Result<String> {
        let mut file = create(path)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        let hash = sha(bytes);
        require(
            sha(&fs::read(path)?) == hash,
            "saved member hash differs on readback",
        )?;
        Ok(hash)
    }

    fn seal(dir: &Path, members: &[(&str, String)]) -> Result<String> {
        let mut ledger = String::new();
        for (name, digest) in members {
            ledger.push_str(&format!("{digest}  {name}\n"));
        }
        let hash = save(&dir.join("members.sha256"), ledger.as_bytes())?;
        fs::File::open(dir)?.sync_all()?;
        save(&dir.join("SEALED"), format!("{hash}\n").as_bytes())?;
        fs::File::open(dir)?.sync_all()?;
        Ok(hash)
    }

    pub fn finite(out: &Path, path: &Path, pin: &Path) -> Result<Value> {
        let (go, go_bytes) = admitted("finite", path, pin, None)?;
        mkdir(out)?;
        let go_sha = save(&out.join("GO.json"), &go_bytes)?;
        let mut evidence = device::finite()?;
        evidence["multi_step_optimizer"] = crate::optimizer_witness::run()?;
        let receipt = json!({
            "schema": "uor-r4.4391-finite/1", "go_sha256": go_sha, "fit_sha256": go.fit_sha256,
            "executable_sha256": go.executable_sha256, "gpu_uuid": go.gpu_uuid,
            "compute_cap": go.compute_cap, "evidence": evidence
        });
        let receipt_sha = save(&out.join("COMPLETE.json"), &serde_json::to_vec(&receipt)?)?;
        let seal_sha = seal(
            out,
            &[("GO.json", go_sha), ("COMPLETE.json", receipt_sha.clone())],
        )?;
        Ok(json!({ "receipt_sha256": receipt_sha, "seal_sha256": seal_sha }))
    }

    fn check_finite_seal(path: &Path, finite_pin: &str, fit: &Go) -> Result<(Vec<u8>, String)> {
        require(
            path.file_name().is_some_and(|name| name == "COMPLETE.json"),
            "expected the sealed finite directory's COMPLETE.json",
        )?;
        let root = path.parent().ok_or("missing finite result directory")?;
        let bytes = pinned(path, finite_pin, "physical finite receipt")?;
        let receipt: Value = serde_json::from_slice(&bytes)?;
        let go_sha = receipt["go_sha256"]
            .as_str()
            .filter(|pin| digest_pin(pin))
            .ok_or("invalid finite GO digest")?;
        let expected_ledger = format!("{go_sha}  GO.json\n{finite_pin}  COMPLETE.json\n");
        let ledger = fs::read(root.join("members.sha256"))?;
        let seal_sha = sha(&ledger);
        require(
            ledger == expected_ledger.as_bytes()
                && fs::read(root.join("SEALED"))? == format!("{seal_sha}\n").as_bytes(),
            "physical finite member ledger or seal mismatch",
        )?;
        let go: Go = serde_json::from_slice(&pinned(&root.join("GO.json"), go_sha, "finite GO")?)?;
        require(
            go.schema == "uor-r4.4391-go/1"
                && go.lab == "codex"
                && go.unit == 4391
                && go.mode == "finite"
                && go.plan_sha256.is_none()
                && go.finite_sha256.is_none()
                && go.fit_sha256 == fit.fit_sha256
                && go.executable_sha256 == fit.executable_sha256
                && go.gpu_uuid == fit.gpu_uuid
                && go.compute_cap == fit.compute_cap
                && receipt["fit_sha256"] == fit.fit_sha256,
            "finite plan and training release do not bind the same FIT, executable and GPU",
        )?;
        Ok((bytes, seal_sha))
    }

    #[cfg(test)]
    #[test]
    fn host_rejects_unsealed_finite_and_cross_fit_releases() -> Result<()> {
        let timestamp = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?;
        let dir = env::temp_dir().join(format!(
            "4391-finite-seal-{}-{}",
            std::process::id(),
            timestamp.as_nanos()
        ));
        mkdir(&dir)?;
        let registered_go = json!({
            "schema": "uor-r4.4391-go/1", "lab": "codex", "unit": 4391, "mode": "finite",
            "fit_sha256": "a".repeat(64), "executable_sha256": "b".repeat(64),
            "gpu_uuid": "GPU-00000000-0000-0000-0000-000000000000", "compute_cap": "8.9"
        });
        let go_sha = save(&dir.join("GO.json"), &serde_json::to_vec(&registered_go)?)?;
        let complete = dir.join("COMPLETE.json");
        let receipt = json!({ "go_sha256": go_sha, "fit_sha256": registered_go["fit_sha256"] });
        let receipt_sha = save(&complete, &serde_json::to_vec(&receipt)?)?;
        let mut bound: Go = serde_json::from_value(registered_go)?;
        bound.mode = "train".into();
        assert!(check_finite_seal(&complete, &receipt_sha, &bound).is_err());
        seal(
            &dir,
            &[("GO.json", go_sha), ("COMPLETE.json", receipt_sha.clone())],
        )?;
        assert!(check_finite_seal(&complete, &receipt_sha, &bound).is_ok());
        bound.fit_sha256 = "c".repeat(64);
        assert!(check_finite_seal(&complete, &receipt_sha, &bound).is_err());
        Ok(())
    }

    fn words_changed(baseline: &[i16], current: &[i16]) -> Value {
        let mut changed = 0usize;
        let mut max_delta = 0u16;
        for (left, right) in baseline.iter().zip(current) {
            changed += usize::from(left != right);
            max_delta = max_delta.max(left.abs_diff(*right));
        }
        json!({ "words": current.len(), "changed": changed, "max_abs_delta": max_delta })
    }

    fn weights_changed(baseline: &FlatV4AdamWBuffers, current: &FlatV4AdamWBuffers) -> Value {
        let boundaries = &baseline.slices.offsets;
        let groups = [
            ("input_embeddings", 0, 1),
            ("fine_readout", 1, 2),
            ("coarse_centroids", 2, 3),
            ("final_norm", 3, 4),
            ("coarse_projection", 4, 7),
            ("fine_projection", 7, 10),
            ("trunk_layers", 10, boundaries.len()),
        ];
        let mut detail = serde_json::Map::new();
        for (name, from, to) in groups {
            let start = boundaries[from] as usize;
            let end = boundaries
                .get(to)
                .map_or(current.weights.len(), |v| *v as usize);
            detail.insert(
                name.into(),
                words_changed(&baseline.weights[start..end], &current.weights[start..end]),
            );
        }
        json!({ "total": words_changed(&baseline.weights, &current.weights), "groups": detail })
    }

    fn save_optimizer(path: &Path, state: &FlatV4AdamWBuffers, step: u64) -> Result<String> {
        let mut file = BufWriter::new(create(path)?);
        file.write_all(b"UORV4AD1")?;
        file.write_all(&(state.weights.len() as u64).to_le_bytes())?;
        file.write_all(&step.to_le_bytes())?;
        for &moment in &state.adam_m {
            file.write_all(&moment.to_le_bytes())?;
        }
        for &moment in &state.adam_v {
            file.write_all(&moment.to_le_bytes())?;
        }
        file.flush()?;
        file.get_ref().sync_all()?;
        require(
            file.get_ref().metadata()?.len() == 24 + 12 * state.weights.len() as u64,
            "optimizer snapshot size disagrees with native field widths",
        )?;
        Ok(sha(&fs::read(path)?))
    }

    fn save_state(path: &Path, words: &[i32]) -> Result<String> {
        let bytes = words
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect::<Vec<_>>();
        save(path, &bytes)
    }

    fn pack_batch(
        pair: &ExamplePair,
        exchanged: bool,
        tokens: &mut [u16],
        mask: &mut [u8],
    ) -> [u32; 2] {
        tokens.fill(0);
        mask.fill(0);
        let mut lengths = [0; 2];
        for (lane, prefix) in pair.prefixes.iter().enumerate() {
            let offset = lane * STRIDE;
            let target = offset + prefix.len();
            tokens[offset..target].copy_from_slice(prefix);
            tokens[target] = pair.gold[lane ^ usize::from(exchanged)];
            mask[target] = OPENING_MASK;
            lengths[lane] = (prefix.len() + 1) as u32;
        }
        lengths
    }

    #[cfg(test)]
    #[test]
    fn host_batch_masks_preserve_causal_history() {
        let pair = ExamplePair {
            id: 1,
            prefixes: [vec![0, 120, 1, 215], vec![0, 130, 216]],
            gold: [99, 100],
        };
        let mut tokens = vec![u16::MAX; 2 * STRIDE];
        let mut mask = vec![u8::MAX; 2 * STRIDE];
        for exchanged in [false, true] {
            let lengths = pack_batch(&pair, exchanged, &mut tokens, &mut mask);
            assert_eq!(lengths, [5, 4]);
            for (lane, prefix) in pair.prefixes.iter().enumerate() {
                let offset = lane * STRIDE;
                let target_at = offset + prefix.len();
                assert_eq!(&tokens[offset..target_at], prefix);
                assert_eq!(tokens[target_at], pair.gold[lane ^ usize::from(exchanged)]);
                assert_eq!(mask[target_at], OPENING_MASK);
                assert!(mask[offset..target_at].iter().all(|&value| value == 0));
                assert!(
                    mask[target_at + 1..offset + STRIDE]
                        .iter()
                        .all(|&value| value == 0)
                );
                assert!(
                    tokens[target_at + 1..offset + STRIDE]
                        .iter()
                        .all(|&id| id == 0)
                );
            }
        }
    }

    fn run_arm(
        name: &str,
        prepared: &Prepared,
        out: &Path,
        baseline: &FlatV4AdamWBuffers,
        frozen_optimizer_sha256: Option<&str>,
    ) -> Result<(Value, FlatV4AdamWBuffers)> {
        let arm = out.join(name);
        mkdir(&arm)?;
        let mut model = prepared.parent.clone();
        let mut adam = ButterflyV4AdamState::zeros(model.cfg);
        let mut members: Vec<(&str, String)> = Vec::new();
        let mut supervision = 0u64;
        let mut hinge_loss_q15 = 0u128;
        let mut causal_ids = 0usize;
        let mut updates = 0usize;
        let mut target_counts = [0u64; 4096];
        let mut exposure = Sha256::new();
        let mut opened_target_assignments = Sha256::new();
        let mut staged_forward_ids = 0u64;
        let mut staged_score_words = 0u64;
        let mut staged_gap_score_reads = 0u64;
        let mut staged_forward_ns = 0u128;
        let mut shadow_state_bytes_copied = 0u128;
        let mut staged_kernel_launches = 0u64;
        let mut weaker_lane_batches = [0u64; 2];
        let mut final_state = Value::Null;
        let mut startup_score_parity = Value::Null;
        let mut steps = BufWriter::new(create(&arm.join("steps.jsonl"))?);
        let elapsed = Instant::now();

        if name != "frozen" {
            let mut device = CudaV4ButterflyEngine::new(&model, &adam, 2, MAX_PREFIX)?;
            let mut tokens = vec![0u16; 2 * STRIDE];
            let mut mask = vec![0u8; 2 * STRIDE];
            for (index, pair) in prepared.examples.iter().enumerate() {
                let exchanged = name == "exchanged";
                let lengths = pack_batch(pair, exchanged, &mut tokens, &mut mask);
                let step = prepared.parent.step + index as u64 + 1;
                let seed = optimizer_seed(step);
                exposure.update((pair.id as u64).to_le_bytes());
                exposure.update(seed.to_le_bytes());
                for (lane, length) in lengths.iter().enumerate() {
                    let offset = lane * STRIDE;
                    let target_at = offset + *length as usize - 1;
                    let gold = tokens[target_at];
                    target_counts[usize::from(gold)] += 1;
                    opened_target_assignments.update(gold.to_le_bytes());
                    exposure.update(length.to_le_bytes());
                    for &token in &tokens[offset..target_at] {
                        exposure.update(token.to_le_bytes());
                    }
                    exposure.update(&mask[offset..offset + STRIDE]);
                }
                device.reset_stream_states()?;
                device.zero_grads()?;
                let ((loss, supervised), work) =
                    device.accumulate_paired_batch(&tokens, &mask, &lengths, STRIDE, true, 0)?;
                let active = pair.prefixes.iter().map(Vec::len).sum::<usize>();
                let cells = pair
                    .gold
                    .map(|id| usize::from(model.vocab_perm[usize::from(id)]) / HIER_FINE);
                let expected_head = if cells[0] == cells[1] {
                    "fine"
                } else {
                    "coarse"
                };
                require(
                    supervised == 2
                        && work.distinguishing_head == expected_head
                        && work.staged_forward_ids == active as u64
                        && work.staged_score_words == (2 * HIER_COARSE) as u64
                        && work.staged_gap_score_reads == 4
                        && work.kernel_launches == 2
                        && work.weaker_lane
                            == usize::from(
                                work.own_partner_gaps_q15[0] > work.own_partner_gaps_q15[1],
                            ),
                    "device paired receipt differs from the host schedule or scored head",
                )?;
                if index == 0 {
                    let expected_gaps =
                        STARTUP_TRUE_GAPS.map(|gap| if exchanged { -gap } else { gap });
                    let assigned_targets = [
                        STARTUP_TARGETS[usize::from(exchanged)],
                        STARTUP_TARGETS[usize::from(!exchanged)],
                    ];
                    require(
                        pair.id == STARTUP_PAIR
                            && pair.gold == STARTUP_TARGETS
                            && work.distinguishing_head == "coarse"
                            && work.own_partner_gaps_q15 == expected_gaps,
                        "first paired batch disagrees with archived ordinary parent scores",
                    )?;
                    startup_score_parity = json!({
                        "pair_id": pair.id, "assigned_original_ids": assigned_targets,
                        "head": work.distinguishing_head, "parent_checkpoint_sha256": PARENT,
                        "archived_ordinary_grade_member": "grade/frozen.pairs.json",
                        "archived_ordinary_grade_member_sha256": PRIOR_FROZEN_GRADE,
                        "archived_ordinary_gaps_q15": expected_gaps,
                        "physical_staged_gaps_q15": work.own_partner_gaps_q15,
                        "checked_before_first_optimizer_step": true
                    });
                }
                device.apply_adamw_step(seed, LR_Q8, WEIGHT_DECAY_SHIFT, EPSILON, true, true)?;
                staged_forward_ids += work.staged_forward_ids;
                staged_score_words += work.staged_score_words;
                staged_gap_score_reads += work.staged_gap_score_reads;
                staged_forward_ns += u128::from(work.staged_forward_ns);
                shadow_state_bytes_copied += work.shadow_state_bytes as u128;
                staged_kernel_launches += work.kernel_launches - 1;
                weaker_lane_batches[work.weaker_lane] += 1;
                supervision += supervised;
                hinge_loss_q15 += loss;
                causal_ids += active;
                updates += 1;
                serde_json::to_writer(
                    &mut steps,
                    &json!({
                        "pair_id": pair.id, "step": step, "rounding_key": seed,
                        "prefix_lengths": pair.prefixes.each_ref().map(Vec::len),
                        "causal_ids": active, "supervised": supervised, "hinge_loss_q15": loss,
                        "paired_work": work
                    }),
                )?;
                steps.write_all(b"\n")?;
                steps.flush()?;
                if updates % 5 == 0 || updates == PAIRS {
                    eprintln!("{name} {updates}/{PAIRS} batches");
                }
            }
            device.download_into(&mut model, &mut adam)?;
            model.step = prepared.parent.step + updates as u64;
            let (carry, shift) = device.download_carry_and_shift()?;
            let carry_sha = save_state(&arm.join("carry.i32le"), &carry)?;
            let shift_sha = save_state(&arm.join("shift.i32le"), &shift)?;
            final_state = json!({
                "scope": "last_batch_pre_update_forward",
                "carry_i32le_sha256": carry_sha, "shift_i32le_sha256": shift_sha,
                "carry_words": carry.len(), "shift_words": shift.len(),
                "carry_nonzero": carry.iter().filter(|&&word| word != 0).count(),
                "shift_nonzero": shift.iter().filter(|&&word| word != 0).count()
            });
            members.push(("carry.i32le", carry_sha));
            members.push(("shift.i32le", shift_sha));
        }
        let elapsed_ms = elapsed.elapsed().as_millis();
        steps.flush()?;
        steps.get_ref().sync_all()?;
        members.push(("steps.jsonl", sha(&fs::read(arm.join("steps.jsonl"))?)));
        require(
            model.vocab_perm == prepared.parent.vocab_perm
                && model.vocab_inv == prepared.parent.vocab_inv,
            "fit changed the original token permutation",
        )?;
        let bytes = model.to_bytes();
        let reread = ButterflyV4Model::from_bytes(&bytes)?;
        require(
            reread.step == model.step && reread.to_bytes() == bytes,
            "fitted checkpoint failed exact lossless integer round trip",
        )?;
        let checkpoint_sha256 = save(&arm.join(CHECKPOINT), &bytes)?;
        members.push((CHECKPOINT, checkpoint_sha256.clone()));

        let flat = FlatV4AdamWBuffers::pack(&model, &adam);
        let optimizer_sha256 = save_optimizer(&arm.join(OPTIMIZER), &flat, model.step)?;
        members.push((OPTIMIZER, optimizer_sha256.clone()));
        let init_optimizer = frozen_optimizer_sha256.unwrap_or(&optimizer_sha256);
        let target_histogram = target_counts
            .iter()
            .flat_map(|count| count.to_le_bytes())
            .collect::<Vec<_>>();
        let mut receipt = json!({
            "arm": name, "checkpoint": format!("{name}/{CHECKPOINT}"), "checkpoint_sha256": checkpoint_sha256,
            "optimizer": format!("{name}/{OPTIMIZER}"), "optimizer_sha256": optimizer_sha256,
            "initial_optimizer_sha256": init_optimizer, "initial_step": prepared.parent.step, "final_step": model.step,
            "updates": updates, "supervised_openings": supervision, "causal_input_ids": causal_ids,
            "hinge_loss_q15": hinge_loss_q15, "elapsed_ms": elapsed_ms,
            "targets_u16le_sha256": hex::encode(opened_target_assignments.finalize()),
            "target_histogram_u64le_sha256": sha(&target_histogram),
            "input_mask_schedule_sha256": hex::encode(exposure.finalize()),
            "staged_forward_ids": staged_forward_ids, "staged_score_words": staged_score_words,
            "staged_gap_score_reads": staged_gap_score_reads, "staged_forward_ns": staged_forward_ns,
            "staged_activation_workspace_write_bytes": u128::from(staged_forward_ids)
                * (3 * model.cfg.layers + 3) as u128 * model.cfg.dim as u128 * size_of::<i32>() as u128,
            "shadow_state_bytes_copied": shadow_state_bytes_copied, "staged_kernel_launches": staged_kernel_launches,
            "weaker_lane_batches": weaker_lane_batches,
            "startup_score_parity": startup_score_parity,
            "final_stream_state": final_state,
            "weights_vs_parent": weights_changed(baseline, &flat),
            "nonzero_first_moments": flat.adam_m.iter().filter(|&&value| value != 0).count(),
            "nonzero_second_moments": flat.adam_v.iter().filter(|&&value| value != 0).count(),
            "verified_original_id_permutation": true
        });
        let fit_sha = save(&arm.join("fit.json"), &serde_json::to_vec(&receipt)?)?;
        members.push(("fit.json", fit_sha));
        receipt["seal_sha256"] = seal(&arm, &members)?.into();
        Ok((receipt, flat))
    }

    pub fn fit(
        prepared: Prepared,
        finite: &Path,
        out: &Path,
        path: &Path,
        pin: &Path,
    ) -> Result<Value> {
        let (go, go_bytes) = admitted("train", path, pin, Some(&prepared))?;
        let finite_pin = go.finite_sha256.as_deref().ok_or("missing finite pin")?;
        let (finite_bytes, finite_members_sha256) = check_finite_seal(finite, finite_pin, &go)?;
        let finite: Value = serde_json::from_slice(&finite_bytes)?;
        let evidence = &finite["evidence"];
        let replay = &evidence["optimizer_and_replay"];
        let causality = &replay["prefix_causality"];
        let optimizer = &evidence["multi_step_optimizer"];
        require(
            finite["schema"] == "uor-r4.4391-finite/1"
                && finite["gpu_uuid"] == go.gpu_uuid
                && finite["compute_cap"] == go.compute_cap
                && finite["executable_sha256"] == go.executable_sha256
                && evidence["schema"] == "uor-r4.4391-physical-finite/1"
                && evidence["margin_q15"] == prepared.receipt["hinge"]["margin_q15"]
                && evidence["gain_q15"] == prepared.receipt["hinge"]["gain"]
                && optimizer["schema"] == "uor-r4.4391-optimizer-witness/1"
                && optimizer["steps"]
                    .as_array()
                    .is_some_and(|steps| steps.len() == crate::optimizer_witness::STEPS)
                && optimizer["consecutive_integer_updates"] == true
                && evidence["contrast_head_cases"]
                    .as_array()
                    .is_some_and(|cases| {
                        [
                            "coarse_weaker_a",
                            "coarse_weaker_b",
                            "fine_shared_cell_tie",
                            "mask_zero",
                            "partner_inactive",
                        ]
                        .iter()
                        .all(|&required| cases.iter().any(|case| case["case"] == required))
                    })
                && replay["ordinary_opening_gradient_differs"] == true
                && replay["full_head_gradient_match"] == true
                && replay["carry_shift_replay_match"] == true
                && replay["cold_writer_match"] == true
                && replay["masked_gradient_zero"] == true
                && replay["stock_gradient_match"] == true
                && replay["registered_optimizer"]["lr_q8"] == LR_Q8
                && replay["registered_optimizer"]["epsilon"] == EPSILON
                && causality["dirty_prelude_changes_unreset_state"] == true
                && causality["dirty_embedding_gradient_words"] == 0
                && causality["supervised_tail_embedding_gradient_words"] == json!([0, 0])
                && causality["exchanged_labels_preserve_carry_and_shift"] == true
                && causality["exchanged_labels_change_gradient"] == true,
            "finite receipt not from the released executable and GPU",
        )?;
        mkdir(out)?;
        let go_sha = save(&out.join("GO.json"), &go_bytes)?;
        let finite_sha = save(&out.join("finite.json"), &finite_bytes)?;
        let plan_sha = save(
            &out.join("plan.json"),
            &serde_json::to_vec(&prepared.receipt)?,
        )?;
        require(plan_sha == prepared.sha256, "written plan digest differs")?;

        let zero = ButterflyV4AdamState::zeros(prepared.parent.cfg);
        let baseline = FlatV4AdamWBuffers::pack(&prepared.parent, &zero);
        drop(zero);
        require(
            baseline.adam_m.iter().all(|&m| m == 0) && baseline.adam_v.iter().all(|&v| v == 0),
            "optimizer initial moments are not zero",
        )?;

        let (frozen, _) = run_arm("frozen", &prepared, out, &baseline, None)?;
        require(
            frozen["checkpoint_sha256"] == PARENT,
            "frozen control differs from parent",
        )?;
        let initial_optimizer = frozen["optimizer_sha256"]
            .as_str()
            .ok_or("missing initial optimizer pin")?;
        let (truth, true_flat) =
            run_arm("true", &prepared, out, &baseline, Some(initial_optimizer))?;
        let (exchanged, exchanged_flat) = run_arm(
            "exchanged",
            &prepared,
            out,
            &baseline,
            Some(initial_optimizer),
        )?;
        require(
            truth["supervised_openings"] == exchanged["supervised_openings"]
                && truth["supervised_openings"] == prepared.receipt["supervised_openings_per_fit"]
                && truth["causal_input_ids"] == exchanged["causal_input_ids"]
                && truth["causal_input_ids"] == prepared.receipt["causal_input_ids_per_fit"]
                && truth["updates"] == exchanged["updates"]
                && truth["updates"] == prepared.receipt["pair_batches_per_fit"]
                && truth["input_mask_schedule_sha256"] == exchanged["input_mask_schedule_sha256"]
                && truth["input_mask_schedule_sha256"] == PRIOR_EXPOSURE
                && truth["target_histogram_u64le_sha256"]
                    == exchanged["target_histogram_u64le_sha256"]
                && truth["targets_u16le_sha256"] == TRUE_TARGETS
                && exchanged["targets_u16le_sha256"] == EXCHANGED_TARGETS,
            "paired fit arms disagree in exposures, or exchanged labels match true labels",
        )?;

        let mut receipt = json!({
            "schema": "uor-r4.4391-train/1", "go_sha256": go_sha, "fit_sha256": go.fit_sha256,
            "finite_sha256": finite_sha, "finite_members_sha256": finite_members_sha256,
            "executable_sha256": go.executable_sha256,
            "gpu_uuid": go.gpu_uuid, "compute_cap": go.compute_cap,
            "inputs": prepared.receipt["inputs"], "arms": { "frozen": frozen, "true": truth, "exchanged": exchanged },
            "true_vs_exchanged_weights": weights_changed(&true_flat, &exchanged_flat)
        });
        receipt["inputs"]["plan_sha256"] = plan_sha.clone().into();
        let receipt_sha = save(&out.join("COMPLETE.json"), &serde_json::to_vec(&receipt)?)?;
        let arm_seals = ["frozen", "true", "exchanged"].map(|arm| {
            let digest = receipt["arms"][arm]["seal_sha256"]
                .as_str()
                .ok_or("missing arm seal")?;
            Ok::<_, Box<dyn std::error::Error>>(sha(format!("{digest}\n").as_bytes()))
        });
        let [frozen_seal, true_seal, exchanged_seal] = arm_seals;
        let seal_sha = seal(
            out,
            &[
                ("GO.json", go_sha),
                ("finite.json", finite_sha),
                ("plan.json", plan_sha),
                ("COMPLETE.json", receipt_sha.clone()),
                ("frozen/SEALED", frozen_seal?),
                ("true/SEALED", true_seal?),
                ("exchanged/SEALED", exchanged_seal?),
            ],
        )?;
        Ok(json!({ "receipt_sha256": receipt_sha, "seal_sha256": seal_sha }))
    }
}

#[cfg(feature = "cuda")]
pub use physical::{finite, fit};
