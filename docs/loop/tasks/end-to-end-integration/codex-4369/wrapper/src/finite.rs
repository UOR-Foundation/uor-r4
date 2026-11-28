use crate::{
    cuda_backend::{
        gpu::{CudaV3ButterflyEngine, INT_V3_CUBIN_BYTES},
        FlatV3AdamWBuffers,
    },
    stage::{self, ensure, PairRows, Result, Tape, MARGIN, RIVAL_GAIN, STEP},
};
use cudarc::driver::Ptx;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use uor_r4_native_vector::{
    butterfly_rotor::loss_and_grad_64,
    butterfly_rotor_v3::{rmsnorm_forward_fast_q15, ButterflyV3Model},
};

const PARENT: &str = "20262de550c2a96a9cc87a7fecfd178567a11cf58dbd6ad2cb1ffc3e5bddb589";
const EPOCH: u32 = 4369;
const LIMIT: i64 = 1 << 22;
const GAIN: i32 = 1 << 20;
const OPENINGS: [u32; 2] = [3, 4];
const STRIDE: usize = 7;
const PREFIX_A: &[u16] = &[0, 42, 27];
const PREFIX_B: &[u16] = &[0, 137, 99, 73];

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn masks(model: &ButterflyV3Model) -> [u64; 65] {
    let mut masks = [u64::MAX; 65];
    let bos = usize::from(model.vocab_perm[0]);
    masks[1 + bos / 64] &= !(1 << (bos % 64));
    masks
}

fn tape(model: &ButterflyV3Model, groups: [usize; 2]) -> Result<Tape> {
    let mut tokens = Vec::new();
    let mut mask = Vec::new();
    let mut lens = [0; 2];
    for (row, prefix) in [PREFIX_A, PREFIX_B].into_iter().enumerate() {
        let label = model.vocab_inv[groups[row] * 64..(groups[row] + 1) * 64]
            .iter()
            .find(|&&token| token > 1)
            .ok_or("fixture group has no content label")?;
        let start = tokens.len();
        tokens.extend_from_slice(prefix);
        tokens.extend_from_slice(&[*label, 23, 1]);
        lens[row] = u32::try_from(tokens.len() - start)?;
        tokens.resize(start + STRIDE, 0);
        mask.resize(start + prefix.len(), 0);
        mask.resize(start + lens[row] as usize, 1);
        mask.resize(start + STRIDE, 0);
    }
    Ok(Tape {
        tokens,
        mask,
        lens,
        openings: OPENINGS,
        stride: STRIDE,
    })
}

fn groups(model: &ButterflyV3Model) -> Result<[usize; 2]> {
    let score = |prefix: &[u16]| -> Result<[i32; 64]> {
        let mut state = model.new_session();
        for &token in &prefix[..prefix.len() - 1] {
            model.step(token, &mut state)?;
        }
        Ok(model
            .step(prefix[prefix.len() - 1], &mut state)?
            .coarse_scores)
    };
    let (a, b) = (score(PREFIX_A)?, score(PREFIX_B)?);
    let differential = |group: usize| i64::from(a[group]) - i64::from(b[group]);
    let low = (0..64)
        .min_by_key(|&g| differential(g))
        .ok_or("empty head")?;
    let high = (0..64)
        .max_by_key(|&g| differential(g))
        .ok_or("empty head")?;
    ensure(
        differential(high) - differential(low) >= i64::from(MARGIN),
        "fixture lacks a directional hinge",
    )?;
    Ok([low, high])
}

// Replay the same integer checkpoint through the legacy physical workspace
// and ordinary native operators. The staged kernel independently checks the
// two ordinary coarse score words against its actual device scores.
fn prepass(
    model: &ButterflyV3Model,
    engine: &CudaV3ButterflyEngine,
    tape: &Tape,
    groups: [usize; 2],
    ws: &[i32],
) -> Result<(PairRows, [[i32; 64]; 2], Vec<serde_json::Value>)> {
    let (mass, ids) = engine.eval_records(
        &tape.tokens,
        &tape.mask,
        &[0, STRIDE as u64],
        &tape.lens,
        false,
    )?;
    let (dim, layers, max) = (model.cfg.dim, model.cfg.layers, engine.max_seq_len);
    let layer_words = max * dim;
    let record = (3 * layers + 2) * layer_words;
    ensure(
        ws.len() == 2 * record,
        "unexpected physical activation extent",
    )?;
    let mut scores = [[0; 64]; 2];
    let mut rows = [[0; 8]; 2];
    let mut choices = Vec::with_capacity(2);
    for row in 0..2 {
        let opening = tape.openings[row] as usize;
        let base = row * STRIDE;
        let prehead = row * record + 3 * layers * layer_words + (opening - 1) * dim;
        let (norm, _) =
            rmsnorm_forward_fast_q15(&ws[prehead..prehead + dim], &model.final_norm_q12);
        let hidden = model.head_proj.forward(&norm)?.0;
        let mut state = model.new_session();
        let ordinary = (0..opening)
            .try_fold(None, |_, step| -> Result<_> {
                let row_offset = row * record;
                for layer in 0..layers {
                    let carry = row_offset + (2 * layers + layer) * layer_words + step * dim;
                    ensure(
                        ws[carry..carry + dim] == state.carry[layer],
                        "opening carry mismatch",
                    )?;
                    for tap in 1..=3 {
                        let shift = &state.shift_hist[layer][(tap - 1) * dim..tap * dim];
                        if let Some(previous) = step.checked_sub(tap) {
                            let start =
                                row_offset + (layers + layer) * layer_words + previous * dim;
                            ensure(
                                ws[start..start + dim] == *shift,
                                "opening shift history mismatch",
                            )?;
                        } else {
                            ensure(
                                shift.iter().all(|&word| word == 0),
                                "opening initial shift was nonzero",
                            )?;
                        }
                    }
                }
                Ok(Some(model.step(tape.tokens[base + step], &mut state)?))
            })?
            .ok_or("missing ordinary opening transition")?;
        scores[row] = ordinary.coarse_scores;
        let label = tape.tokens[base + opening];
        ensure(
            ordinary.hidden_q15 == hidden
                && ordinary.greedy_token == ids[base + opening]
                && model.target_q48_mass_from_hidden(&hidden, label)? == mass[base + opening],
            "raw prehead/ordinary writer parity refused",
        )?;
        ensure(
            usize::from(model.vocab_perm[usize::from(label)]) / 64 == groups[row],
            "fixture target mapping mismatch",
        )?;
        choices.push(json!({
            "elected_group": ordinary.greedy_coarse, "elected_fine_slot": ordinary.greedy_fine,
            "emitted_id": ordinary.greedy_token, "physical_writer_id": ids[base + opening],
            "reference_id": label, "reference_group": groups[row], "partner_group": groups[1-row],
            "own_score_q15": scores[row][groups[row]], "partner_score_q15": scores[row][groups[1-row]],
        }));
        rows[row] = [
            row as i64,
            i64::from(EPOCH),
            opening as i64,
            i64::from(label),
            groups[row] as i64,
            groups[1 - row] as i64,
            i64::from(scores[row][groups[row]]),
            i64::from(scores[row][groups[1 - row]]),
        ];
    }
    Ok((rows, scores, choices))
}

fn delta(rows: &PairRows) -> i64 {
    rows.iter().map(|r| r[6] - r[7]).sum()
}

fn clips(
    model: &ButterflyV3Model,
    scores: &[[i32; 64]; 2],
    trace: &[i64],
    groups: [usize; 2],
    gain: i32,
) -> [i64; 2] {
    std::array::from_fn(|row| {
        let own = groups[row];
        let other = groups[1 - row];
        let (_, legacy) = loss_and_grad_64(&scores[row], own, model.cfg.loss_kind);
        let strongest = trace[row * 10];
        let derivative = trace[row * 10 + 3];
        let adjusted = |g: usize| {
            (i64::from(legacy[g])
                + if g == own {
                    -derivative
                } else if g as i64 == strongest {
                    derivative
                } else {
                    0
                })
            .clamp(-LIMIT, LIMIT)
        };
        i64::from(adjusted(own) - i64::from(gain) < -LIMIT)
            + i64::from(adjusted(other) + i64::from(gain) > LIMIT)
    })
}

fn strongest(
    model: &ButterflyV3Model,
    engine: &mut CudaV3ButterflyEngine,
    tape: &Tape,
) -> Result<((u128, u64), Vec<i64>)> {
    let (loss, count, trace) = engine.accumulate_opening_batch(
        &tape.tokens,
        &tape.mask,
        &tape.lens,
        tape.stride,
        true,
        &tape.openings,
        &masks(model),
        MARGIN,
        [RIVAL_GAIN; 2],
    )?;
    Ok(((loss, count), trace))
}

fn checkpoint(
    engine: &CudaV3ButterflyEngine,
    model: &ButterflyV3Model,
) -> Result<(ButterflyV3Model, FlatV3AdamWBuffers, Vec<u8>)> {
    let (mut saved, mut moments) = (model.clone(), model.new_adamw_state());
    engine.download_into(&mut saved, &mut moments)?;
    saved.step = STEP;
    let bytes = saved.to_bytes();
    let parsed = ButterflyV3Model::from_bytes(&bytes)?;
    ensure(parsed == saved, "checkpoint reload mismatch")?;
    let state = FlatV3AdamWBuffers::pack(&saved, &moments);
    Ok((parsed, state, bytes))
}

fn forward_equal(engine: &CudaV3ButterflyEngine, base: &[i32], other: &[i32]) -> Result<usize> {
    let region = engine.max_seq_len * engine.cfg.dim;
    let record = (3 * engine.cfg.layers + 2) * region;
    ensure(
        base.len() == 2 * record && other.len() == base.len(),
        "invalid workspace size",
    )?;
    for (left, right) in base.chunks_exact(record).zip(other.chunks_exact(record)) {
        ensure(
            left[..record - region] == right[..record - region],
            "paired gradient changed forward state",
        )?;
    }
    Ok(2 * (record - region))
}

fn observe(stage: &str, numbers: serde_json::Value) {
    eprintln!(
        "{}",
        json!({
            "protocol": "uor-guarded-paired-opening-frontier/1",
            "stage": stage,
            "numbers": numbers,
        })
    );
}

fn observe_attempt<'engine>(
    stage: &str,
    attempt: stage::Attempt<'engine>,
) -> stage::Attempt<'engine> {
    let evidence = attempt.evidence();
    observe(
        stage,
        json!({
            "base_loss_q15": evidence.exposure.0.to_string(),
            "labels": evidence.exposure.1,
            "strongest_trace": evidence.strongest,
            "pair_trace": evidence.pair,
        }),
    );
    attempt
}

const STORED_ARMS: [(&str, &str); 2] = [
    (
        "zero.uorbfy03",
        "1cfd72048fab4a613d575bd5bb1eeb8be4bf1318ef37c2edfd2bb23534e4f1e8",
    ),
    (
        "active.uorbfy03",
        "03668ee3c50df38ff1875069e861e386753580dbdf80865ce719f7da748f259c",
    ),
];
const FIRST_RECEIPT: &str = include_str!("../../evidence/finite.json");

fn first_receipt() -> Result<serde_json::Value> {
    ensure(
        sha(FIRST_RECEIPT.as_bytes())
            == "5e5539f72098c12ede23f27d2a6f0b6c2cf561d35c5ee4bba1da73aa887d9451",
        "first physical receipt digest mismatch",
    )?;
    Ok(serde_json::from_str(FIRST_RECEIPT)?)
}

fn write_export(dir: &Path, zero: &[u8], active: &[u8]) -> Result<()> {
    #[cfg(unix)]
    {
        use std::os::unix::fs::{DirBuilderExt, OpenOptionsExt};
        fs::DirBuilder::new().mode(0o700).create(dir)?;
        for ((name, _), bytes) in STORED_ARMS.iter().zip([zero, active]) {
            let mut file = fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .mode(0o600)
                .open(dir.join(name))?;
            file.write_all(bytes)?;
            file.sync_all()?;
        }
    }
    #[cfg(not(unix))]
    return Err("checkpoint export requires a Unix private directory".into());
    Ok(())
}

fn open_export(dir: &Path) -> Result<[ButterflyV3Model; 2]> {
    let mut models = Vec::with_capacity(2);
    for (name, expected) in STORED_ARMS {
        let bytes = fs::read(dir.join(name))?;
        let actual = sha(&bytes);
        observe(
            "stored_checkpoint",
            json!({"file":name,"bytes":bytes.len(),"sha256":actual,"first_sha256":expected}),
        );
        ensure(
            actual == expected,
            "stored checkpoint differs from first physical run",
        )?;
        let parsed = ButterflyV3Model::from_bytes(&bytes)?;
        ensure(
            parsed.step == STEP && parsed.to_bytes() == bytes,
            "stored checkpoint roundtrip refused",
        )?;
        models.push(parsed);
    }
    models
        .try_into()
        .map_err(|_| "expected exactly two stored checkpoints".into())
}

fn new_engine(model: &ButterflyV3Model) -> std::result::Result<CudaV3ButterflyEngine, String> {
    CudaV3ButterflyEngine::new(model, &model.new_adamw_state(), 2, STRIDE - 1)
}

fn reload(
    saved: &ButterflyV3Model,
    tokens: &Tape,
    groups: [usize; 2],
) -> Result<(i64, Vec<serde_json::Value>)> {
    let mut reloaded = new_engine(saved)?;
    ensure(
        reloaded.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && reloaded.ctx.compute_capability()? == (8, 9),
        "stored readback requires a physical RTX 4090 SM89",
    )?;
    strongest(saved, &mut reloaded, tokens)?;
    let workspace = reloaded.stream.clone_dtoh(&reloaded.d_act_ws)?;
    let (witness, _, choices) = prepass(saved, &reloaded, tokens, groups, &workspace)?;
    Ok((delta(&witness), choices))
}

fn verify_recorded(
    zero: &(i64, Vec<serde_json::Value>),
    active: &(i64, Vec<serde_json::Value>),
) -> Result<()> {
    let first = first_receipt()?;
    ensure(
        first["delta_reloaded_zero"] == zero.0
            && first["delta_reloaded_active"] == active.0
            && first["opening_reloaded_zero"] == json!(zero.1)
            && first["opening_reloaded_active"] == json!(active.1),
        "post-deserialization choices or reciprocal gaps differ from first physical run",
    )
}

const ROLE_PREFIX: [u16; 13] = [0, 55, 2728, 28, 318, 2301, 16, 201, 35, 560, 652, 714, 28];

fn ordinary_role_readback(models: [&ButterflyV3Model; 2]) -> Result<serde_json::Value> {
    let raw_prefix = ROLE_PREFIX
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>();
    let prefix_sha = sha(&raw_prefix);
    ensure(
        prefix_sha == "e7f8b69d59bf78904b3236f530e4bfab9826176bec9069f4e5cccf23534ed90d",
        "ordinary role prefix pin mismatch",
    )?;
    let mut query = ROLE_PREFIX.to_vec();
    query.push(1); // EOS marks the read position. Its target mass is unused.
    let mut mask = vec![0; query.len()];
    mask[ROLE_PREFIX.len()] = 1;
    let mut arms = Vec::with_capacity(2);
    for ((checkpoint, digest), model) in STORED_ARMS.iter().zip(models) {
        let engine = new_engine(model)?;
        ensure(
            engine.ctx.name()? == "NVIDIA GeForce RTX 4090"
                && engine.ctx.compute_capability()? == (8, 9),
            "ordinary role readback requires a physical RTX 4090 SM89",
        )?;
        let (_, greedy) =
            engine.eval_records(&query, &mask, &[0], &[u32::try_from(query.len())?], false)?;
        let gpu_id = *greedy
            .get(ROLE_PREFIX.len())
            .ok_or("missing physical role opening")?;
        let mut state = model.new_session();
        for token in &ROLE_PREFIX[..ROLE_PREFIX.len() - 1] {
            model.step(*token, &mut state)?;
        }
        let step = model.step(ROLE_PREFIX[ROLE_PREFIX.len() - 1], &mut state)?;
        let witness = json!({
            "file":checkpoint, "checkpoint_sha256":digest, "gpu_emitted_id":gpu_id,
            "emitted_id":step.greedy_token, "elected_group":step.greedy_coarse,
            "elected_fine_slot":step.greedy_fine, "prefix_ids":ROLE_PREFIX,
            "prefix_u16le_sha256":prefix_sha, "max_new_tokens":1,
        });
        observe("ordinary_role_opening", witness.clone());
        ensure(
            gpu_id == step.greedy_token,
            "ordinary role prefix writer parity refused",
        )?;
        arms.push(witness);
    }
    Ok(json!(arms))
}

pub(crate) fn verify_export(parent: &Path, export: &Path) -> Result<()> {
    ensure(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "CUDA_DISABLE_PTX_JIT=1 required",
    )?;
    let bytes = fs::read(parent)?;
    ensure(sha(&bytes) == PARENT, "fixture parent SHA mismatch")?;
    let model = ButterflyV3Model::from_bytes(&bytes)?;
    let groups = groups(&model)?;
    let tape = tape(&model, groups)?;
    let [zero, active] = open_export(export)?;
    let ordinary = ordinary_role_readback([&zero, &active])?;
    let zero = reload(&zero, &tape, groups)?;
    let active = reload(&active, &tape, groups)?;
    observe(
        "separate_process_readback",
        json!({
            "delta_zero":zero.0, "delta_active":active.0, "choices_zero":zero.1, "choices_active":active.1,
        }),
    );
    verify_recorded(&zero, &active)?;
    println!(
        "{}",
        json!({
            "protocol":"uor-guarded-paired-opening-export-readback/1",
            "verdict":"PASS", "delta_zero":zero.0, "delta_active":active.0,
            "choices_zero":zero.1, "choices_active":active.1,
            "checkpoint_sha256":STORED_ARMS, "ordinary_role_readback":ordinary,
        })
    );
    Ok(())
}

pub(crate) fn run(
    parent: &Path,
    paired_cubin: &Path,
    paired_sha: &str,
    export: Option<&Path>,
) -> Result<()> {
    if let Some(dir) = export {
        ensure(!dir.exists(), "export directory already exists")?;
        first_receipt()?;
    }
    ensure(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1"),
        "CUDA_DISABLE_PTX_JIT=1 required",
    )?;
    let parent_bytes = fs::read(parent)?;
    ensure(sha(&parent_bytes) == PARENT, "fixture parent SHA mismatch")?;
    let cubin = fs::read(paired_cubin)?;
    ensure(
        paired_sha.len() == 64
            && sha(&cubin) == paired_sha
            && paired_sha == "889aafbd184105c1da5957ebd8050290a24d25fb0ccec1a3092ab5edd88cc0ac",
        "paired cubin pin mismatch",
    )?;
    let model = ButterflyV3Model::from_bytes(&parent_bytes)?;
    ensure(
        model.step + 1 == STEP
            && model.cfg.dim == 512
            && model.cfg.layers == 6
            && model.cfg.vocab == 4096
            && model.to_bytes() == parent_bytes,
        "fixture parent shape/step/roundtrip mismatch",
    )?;
    let groups = groups(&model)?;
    let tokens = tape(&model, groups)?;
    let eligibility = masks(&model);
    observe(
        "fixture",
        json!({
            "dimension": model.cfg.dim, "layers": model.cfg.layers, "vocabulary": model.cfg.vocab,
            "step_before": model.step, "step_after": STEP, "epoch": EPOCH,
            "prefixes": [PREFIX_A, PREFIX_B], "tokens": tokens.tokens, "mask": tokens.mask,
            "row_lengths": tokens.lens, "opening_indices": tokens.openings, "groups": groups,
            "stride": STRIDE, "margin_q15": MARGIN, "rival_gain_q15": RIVAL_GAIN,
            "active_gain_q15": GAIN, "saturation_gain_q15": LIMIT,
        }),
    );
    let mut prior = new_engine(&model)?;
    let mut test = new_engine(&model)?;
    let uuid = |engine: &CudaV3ButterflyEngine| -> Result<String> {
        Ok(hex::encode(engine.ctx.uuid()?.bytes.map(|x| x as u8)))
    };
    let gpu = uuid(&prior)?;
    ensure(
        prior.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && prior.ctx.compute_capability()? == (8, 9)
            && gpu == uuid(&test)?,
        "expected one physical RTX 4090 SM89",
    )?;
    let module = test.ctx.load_module(Ptx::from_binary(cubin))?;
    let kernel = module.load_function("bfy_v3_pair_batch_fwd_bwd_kernel")?;
    let (base, rival) = strongest(&model, &mut prior, &tokens)?;
    ensure(base.1 == 6, "wrong base label count")?;
    let ws = prior.stream.clone_dtoh(&prior.d_act_ws)?;
    let (rows, scores, before_choices) = prepass(&model, &prior, &tokens, groups, &ws)?;
    let prior_grad = prior.download_grads()?;
    observe(
        "physical_prepass",
        json!({
            "gpu_uuid": gpu, "pair_rows": rows, "delta": delta(&rows), "choices": before_choices,
            "base_loss_q15": base.0.to_string(), "labels": base.1,
            "gradient_words": prior_grad.len(), "strongest_trace": rival,
        }),
    );
    let before = checkpoint(&test, &model)?.1;
    let mut refused = Vec::new();
    for (name, word, value, status) in [
        (
            "wrong_score",
            6,
            rows[0][6] + if rows[0][6] < LIMIT { 1 } else { -1 },
            -3,
        ),
        ("wrong_address", 4, (rows[0][4] + 1) % 64, -2),
        ("wrong_label", 3, 1, -2),
        ("wrong_epoch", 1, i64::from(EPOCH + 1), -2),
        ("wrong_row", 0, 1, -2),
        ("wrong_opening", 2, rows[0][2] + 1, -2),
    ] {
        let mut changed = rows;
        changed[0][word] = value;
        let attempt = stage::launch(
            &mut test,
            &kernel,
            &tokens,
            &eligibility,
            &changed,
            EPOCH,
            MARGIN,
            GAIN,
        )?;
        let trace = attempt.evidence().pair;
        observe(
            name,
            json!({ "expected_status": status, "row": changed[0], "pair_trace": trace }),
        );
        ensure(
            trace.iter().any(|r| r[0] == 1 && r[1] == status),
            "planted invalid device witness was not refused",
        )?;
        ensure(
            attempt
                .validate(&rows, base, &rival, MARGIN, GAIN, [0; 2])
                .is_err(),
            "planted witness passed optimizer guard",
        )?;
        refused.push(json!({"case":name,"trace":trace}));
    }
    let after_refusals = checkpoint(&test, &model)?.1;
    ensure(
        before.weights == after_refusals.weights
            && before.adam_m == after_refusals.adam_m
            && before.adam_v == after_refusals.adam_v
            && test.download_grads()?.iter().all(|&word| word == 0),
        "refused attempt changed committed gradients, weights or optimizer",
    )?;

    let saturated = clips(&model, &scores, &rival, groups, LIMIT as i32);
    ensure(
        saturated.iter().sum::<i64>() > 0,
        "saturation fixture did not plant clipping",
    )?;
    let saturation = observe_attempt(
        "saturation_launch",
        stage::launch(
            &mut test,
            &kernel,
            &tokens,
            &eligibility,
            &rows,
            EPOCH,
            MARGIN,
            LIMIT as i32,
        )?,
    )
    .validate(&rows, base, &rival, MARGIN, LIMIT as i32, saturated)?;
    let saturation_trace = saturation.evidence().pair;
    observe(
        "saturation_witness",
        json!({ "expected_clips": saturated, "pair_trace": saturation_trace }),
    );
    drop(saturation);

    let swapped = [groups[1], groups[0]];
    let inactive_tape = tape(&model, swapped)?;
    let mut inactive_prior = new_engine(&model)?;
    let (inactive_exposure, inactive_rival) =
        strongest(&model, &mut inactive_prior, &inactive_tape)?;
    let inactive_ws = inactive_prior.stream.clone_dtoh(&inactive_prior.d_act_ws)?;
    let (inactive_rows, _, _) = prepass(
        &model,
        &inactive_prior,
        &inactive_tape,
        swapped,
        &inactive_ws,
    )?;
    ensure(
        delta(&inactive_rows) >= i64::from(MARGIN),
        "inactive fixture is below hinge",
    )?;
    let inactive = observe_attempt(
        "inactive_launch",
        stage::launch(
            &mut test,
            &kernel,
            &inactive_tape,
            &eligibility,
            &inactive_rows,
            EPOCH,
            MARGIN,
            GAIN,
        )?,
    )
    .validate(
        &inactive_rows,
        inactive_exposure,
        &inactive_rival,
        MARGIN,
        GAIN,
        [0; 2],
    )?;
    ensure(
        inactive.gradients()? == inactive_prior.download_grads()?,
        "inactive hinge moved gradients",
    )?;
    let inactive_trace = inactive.evidence().pair;
    observe(
        "inactive_gradient",
        json!({ "delta": delta(&inactive_rows), "pair_trace": inactive_trace,
        "equal_gradient_words": prior_grad.len() }),
    );
    drop(inactive);

    let zero = observe_attempt(
        "zero_launch",
        stage::launch(
            &mut test,
            &kernel,
            &tokens,
            &eligibility,
            &rows,
            EPOCH,
            MARGIN,
            0,
        )?,
    )
    .validate(&rows, base, &rival, MARGIN, 0, [0; 2])?;
    ensure(
        zero.gradients()? == prior_grad,
        "zero-gain full gradient differs from original strongest-rival",
    )?;
    let zero_trace = zero.evidence().pair;
    let forward_words = forward_equal(&prior, &ws, &zero.forward_workspace()?)?;
    observe(
        "zero_gradient",
        json!({ "pair_trace": zero_trace,
        "equal_gradient_words": prior_grad.len(), "forward_words_equal": forward_words }),
    );
    zero.apply()?;
    prior.apply_adamw_step(STEP, 512, 19, 16, true, true)?;
    let (_, reference, reference_checkpoint) = checkpoint(&prior, &model)?;
    let (zero_model, zero_state, zero_checkpoint) = checkpoint(&test, &model)?;
    observe(
        "zero_update",
        json!({
            "checkpoint_sha256": sha(&zero_checkpoint), "reference_checkpoint_sha256": sha(&reference_checkpoint),
            "weight_words": zero_state.weights.len(), "moment_m_words": zero_state.adam_m.len(),
            "moment_v_words": zero_state.adam_v.len(), "weights_equal": reference.weights == zero_state.weights,
            "moment_m_equal": reference.adam_m == zero_state.adam_m, "moment_v_equal": reference.adam_v == zero_state.adam_v,
        }),
    );
    ensure(
        reference_checkpoint == zero_checkpoint
            && reference.weights == zero_state.weights
            && reference.adam_m == zero_state.adam_m
            && reference.adam_v == zero_state.adam_v,
        "zero-gain optimizer state or full checkpoint mismatch",
    )?;

    let mut active_engine = new_engine(&model)?;
    // CUDA functions and device allocations belong to one context. Resolve a
    // fresh function from the same byte-pinned cubin in this engine's context.
    let active_cubin = fs::read(paired_cubin)?;
    ensure(
        sha(&active_cubin) == paired_sha,
        "paired cubin changed after staging",
    )?;
    let active_module = active_engine
        .ctx
        .load_module(Ptx::from_binary(active_cubin))?;
    let active_kernel = active_module.load_function("bfy_v3_pair_batch_fwd_bwd_kernel")?;
    let active = observe_attempt(
        "active_launch",
        stage::launch(
            &mut active_engine,
            &active_kernel,
            &tokens,
            &eligibility,
            &rows,
            EPOCH,
            MARGIN,
            GAIN,
        )?,
    )
    .validate(&rows, base, &rival, MARGIN, GAIN, [0; 2])?;
    let active_grad = active.gradients()?;
    ensure(
        active_grad.len() == prior_grad.len(),
        "active gradient extent mismatch",
    )?;
    let different = active_grad
        .iter()
        .zip(&prior_grad)
        .filter(|(a, b)| a != b)
        .count();
    observe(
        "active_gradient",
        json!({ "different_gradient_words": different,
        "gradient_words": active_grad.len(), "pair_trace": active.evidence().pair }),
    );
    ensure(
        different > 0,
        "live paired update left all gradients unchanged",
    )?;
    let active_trace = active.evidence().pair;
    forward_equal(&prior, &ws, &active.forward_workspace()?)?;
    active.apply()?;
    let (active_model, _, active_checkpoint) = checkpoint(&active_engine, &model)?;
    observe(
        "active_update",
        json!({ "checkpoint_sha256": sha(&active_checkpoint),
        "zero_checkpoint_sha256": sha(&zero_checkpoint) }),
    );
    ensure(
        active_checkpoint != zero_checkpoint,
        "active full checkpoint did not change",
    )?;

    let (zero_model, active_model) = if let Some(dir) = export {
        write_export(dir, &zero_checkpoint, &active_checkpoint)?;
        let [zero, active] = open_export(dir)?;
        (zero, active)
    } else {
        (zero_model, active_model)
    };
    let zero = reload(&zero_model, &tokens, groups)?;
    let active = reload(&active_model, &tokens, groups)?;
    let (zero_d, zero_choices) = &zero;
    let (active_d, active_choices) = &active;
    observe(
        "reloaded_direction",
        json!({
            "delta_before": delta(&rows), "delta_reloaded_zero": zero_d,
            "delta_reloaded_active": active_d, "choices_before": before_choices,
            "choices_reloaded_zero": zero_choices, "choices_reloaded_active": active_choices,
        }),
    );
    ensure(
        active_d > zero_d,
        "reloaded active physical gap did not move in the planted direction",
    )?;
    let ordinary = if export.is_some() {
        let first = first_receipt()?;
        ensure(
            first["delta_before"] == delta(&rows)
                && first["opening_before"] == json!(before_choices),
            "initial fixture scores or choices differ from first physical run",
        )?;
        verify_recorded(&zero, &active)?;
        Some(ordinary_role_readback([&zero_model, &active_model])?)
    } else {
        None
    };
    let mut report = json!({
            "protocol":"uor-guarded-paired-opening-finite/1", "verdict":"PASS",
            "gpu_uuid":gpu, "dim":model.cfg.dim, "layers":model.cfg.layers, "parent_sha256":PARENT,
            "paired_cubin_sha256":paired_sha, "legacy_cubin_sha256":sha(INT_V3_CUBIN_BYTES),
            "step_before":model.step, "step_after":STEP, "row_lengths":tokens.lens, "opening_indices":tokens.openings,
            "margin_q15":MARGIN, "active_gain_q15":GAIN, "rival_gain_q15":RIVAL_GAIN,
            "labels_per_arm":base.1, "base_loss_q15":base.0.to_string(), "forward_words_equal":forward_words,
            "paired_prepass_rows":rows, "controls_refused_before_adamw":refused,
            "zero_trace":zero_trace, "active_trace":active_trace, "inactive_trace":inactive_trace,
            "saturation_trace":saturation_trace, "equal_zero_gradient_words":prior_grad.len(),
            "equal_weight_words":reference.weights.len(), "equal_moment_m_words":reference.adam_m.len(),
            "equal_moment_v_words":reference.adam_v.len(), "different_active_gradient_words":different,
            "opening_before":before_choices, "opening_reloaded_zero":zero_choices, "opening_reloaded_active":active_choices,
        "delta_before":delta(&rows), "delta_reloaded_zero":zero_d, "delta_reloaded_active":active_d,
            "zero_checkpoint_sha256":sha(&zero_checkpoint), "active_checkpoint_sha256":sha(&active_checkpoint),
    });
    if let Some(ordinary) = ordinary {
        report["ordinary_role_readback"] = ordinary;
    }
    println!("{report}");
    Ok(())
}
