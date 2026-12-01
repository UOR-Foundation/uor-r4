use super::{require, Case, Result, Row, EOS, VOCAB};
use crate::{
    backend::{CudaV3ButterflyEngine as Engine, FlatV3AdamWBuffers},
    finite::{download, update, EPS, LR_Q8, WD_SHIFT},
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Write,
    path::Path,
};
use uor_r4_native_vector::butterfly_rotor_v3::{ButterflyV3AdamWState, ButterflyV3Model};

const INITIAL_MODEL: &str = "16efde01f2ba71e762d9d61da6548265a4e50638bb382b071305c76f4ad72add";
const INITIAL_M: &str = "8b5f9d72b33a8760e37bc8853018a56502def0ec500ed38877c9d2385b19a24b";
const INITIAL_V: &str = "3c775b924badf035d034696b7f8e7c8e3b4256f2accabea9cc4c9df883763ecd";
const INITIAL_STEP: u64 = 3422;
const FIT_SHA: &str = "57b9cd92403fe1387a46b42bde5309c9447d5d69a4cdaa857aaf62c5a2747415";
const PARAMS: usize = 15_130_880;
const PAIRS: usize = 3;
const MAX_TRANSITIONS: usize = 4096;

struct Pair {
    id: u64,
    rows: [Row; 2],
}

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn read_pin(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if hash(&bytes) != pin {
        return Err(format!("SHA-256 mismatch for {}", path.display()).into());
    }
    Ok(bytes)
}

fn intake(path: &Path, pin: &str) -> Result<Vec<Pair>> {
    require(
        pin == FIT_SHA,
        "SHA does not identify the registered fit tape",
    )?;
    let bytes = read_pin(path, pin)?;
    let rows = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str::<Case>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    require(rows.len() == PAIRS * 2, "expected three fit pairs")?;
    let mut pairs = Vec::with_capacity(PAIRS);
    for (index, cases) in rows.chunks_exact(2).enumerate() {
        let ordinal = u64::try_from(index + 1)?;
        let [stop, cont] = cases else {
            return Err("incomplete fit pair".into());
        };
        require(
            stop.pair == ordinal
                && cont.pair == ordinal
                && stop.id == 2 * ordinal - 1
                && cont.id == 2 * ordinal
                && stop.condition == "stop"
                && cont.condition == "continue",
            "fit pair must have a unique identity and stop/continue order",
        )?;
        let rows = [Row::from_case(stop)?, Row::from_case(cont)?];
        require(
            rows.iter().all(|row| row.release <= MAX_TRANSITIONS)
                && rows[0].tokens[rows[0].release] == EOS
                && rows[1].tokens[rows[1].release] > EOS,
            "fit pair exceeds full tape capacity or lacks distinct release actions",
        )?;
        pairs.push(Pair {
            id: stop.pair,
            rows,
        });
    }
    Ok(pairs)
}

pub(crate) fn check(args: &[String]) -> Result<()> {
    let [data, pin] = args else {
        return Err("usage: release-mask-finite --check-fit-input FIT_JSONL SHA256".into());
    };
    let pairs = intake(data.as_ref(), pin)?;
    println!(
        "{}",
        json!({
            "fit_sha256":pin, "pairs":pairs.iter().map(|pair| pair.id).collect::<Vec<_>>(),
            "transitions":pairs.iter().map(|pair| pair.rows.each_ref().map(|row| row.release)).collect::<Vec<_>>(),
            "release_labels":PAIRS*2,
        })
    );
    Ok(())
}

fn initial(path: &Path) -> Result<(ButterflyV3Model, ButterflyV3AdamWState)> {
    let bytes = read_pin(&path.join("model.uorbfy03"), INITIAL_MODEL)?;
    let mut model = ButterflyV3Model::from_bytes(&bytes)?;
    require(
        model.step == INITIAL_STEP
            && model.cfg.dim == 512
            && model.cfg.layers == 6
            && model.cfg.vocab == usize::from(VOCAB)
            && model.param_count() == PARAMS
            && model.to_bytes() == bytes,
        "parent native shape, step or round trip mismatch",
    )?;
    let mut state = model.new_adamw_state();
    let mut flat = FlatV3AdamWBuffers::pack(&model, &state);
    let m = read_pin(&path.join("adam-m.i32le"), INITIAL_M)?;
    let v = read_pin(&path.join("adam-v.u64le"), INITIAL_V)?;
    require(
        m.len() == PARAMS * 4 && v.len() == PARAMS * 8,
        "parent moment extent mismatch",
    )?;
    for (word, bytes) in flat.adam_m.iter_mut().zip(m.chunks_exact(4)) {
        *word = i32::from_le_bytes(bytes.try_into()?);
    }
    for (word, bytes) in flat.adam_v.iter_mut().zip(v.chunks_exact(8)) {
        *word = u64::from_le_bytes(bytes.try_into()?);
    }
    flat.unpack_into(&mut model, &mut state);
    Ok((model, state))
}

fn write(path: &Path, bytes: &[u8]) -> Result<String> {
    let mut file = File::options().write(true).create_new(true).open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(hash(bytes))
}

fn save(path: &Path, engine: &Engine, model: &ButterflyV3Model, identity: Value) -> Result<Value> {
    let (model, adam) = download(engine, model, INITIAL_STEP + PAIRS as u64)?;
    let pending = path.join(".endpoint.pending");
    fs::create_dir(&pending)?;
    let bytes = model.to_bytes();
    require(
        ButterflyV3Model::from_bytes(&bytes)?.to_bytes() == bytes,
        "endpoint serialization mismatch",
    )?;
    let model_sha = write(&pending.join("model.uorbfy03"), &bytes)?;
    let flat = FlatV3AdamWBuffers::pack(&model, &adam);
    let m = flat
        .adam_m
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect::<Vec<_>>();
    let v = flat
        .adam_v
        .iter()
        .flat_map(|word| word.to_le_bytes())
        .collect::<Vec<_>>();
    let m_sha = write(&pending.join("adam-m.i32le"), &m)?;
    let v_sha = write(&pending.join("adam-v.u64le"), &v)?;
    require(
        read_pin(&pending.join("model.uorbfy03"), &model_sha)? == bytes,
        "cold endpoint does not match the verified native serialization",
    )?;
    read_pin(&pending.join("adam-m.i32le"), &m_sha)?;
    read_pin(&pending.join("adam-v.u64le"), &v_sha)?;
    let receipt = json!({
        "identity":identity,"model_sha256":model_sha,
        "adam_m_sha256":m_sha,"adam_v_sha256":v_sha,"step":model.step,
    });
    write(
        &pending.join("receipt.json"),
        &serde_json::to_vec(&receipt)?,
    )?;
    File::open(&pending)?.sync_all()?;
    fs::rename(pending, path.join("endpoint"))?;
    File::open(path)?.sync_all()?;
    Ok(receipt)
}

pub(crate) fn cli(args: &[String]) -> Result<()> {
    let [arm, data, pin, parent, output] = args else {
        return Err("usage: release-mask-finite --paired-fit aligned|exchanged FIT_JSONL SHA256 PARENT_DIR FRESH_OUTPUT".into());
    };
    let exchanged = match arm.as_str() {
        "aligned" => false,
        "exchanged" => true,
        _ => return Err("unknown fit arm".into()),
    };
    let pairs = intake(data.as_ref(), pin)?;
    require(
        std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
            && std::env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok("0"),
        "requires CUDA_DISABLE_PTX_JIT=1 and CUDA_VISIBLE_DEVICES=0",
    )?;
    let output = Path::new(output);
    fs::create_dir(output)?;
    let (model, adam) = initial(parent.as_ref())?;
    let capacity = pairs
        .iter()
        .flat_map(|p| &p.rows)
        .map(|row| row.release)
        .max()
        .ok_or("no fit rows")?;
    let mut engine = Engine::new(&model, &adam, 2, capacity)?;
    require(
        engine.ctx.name()? == "NVIDIA GeForce RTX 4090"
            && engine.ctx.compute_capability()? == (8, 9),
        "requires Wick's physical RTX 4090 SM89",
    )?;
    let identity = json!({
        "schema":"uor-r4.v3-release-paired-fit/1","arm":arm,"fit_sha256":pin,
        "init_model_sha256":INITIAL_MODEL,"init_m_sha256":INITIAL_M,"init_v_sha256":INITIAL_V,
        "aot_sha256":hash(crate::backend::INT_V3_CUBIN_BYTES),
        "executable_sha256":hash(&fs::read(std::env::current_exe()?)?),
        "max_transitions":capacity,"learning_rate_q8":LR_Q8,"weight_decay_shift":WD_SHIFT,
        "epsilon":EPS,"sparse_skip":true,"learn_pkm_keys":true,
    });
    write(&output.join("run.json"), &serde_json::to_vec(&identity)?)?;
    for (index, pair) in pairs.iter().enumerate() {
        let epoch = INITIAL_STEP + u64::try_from(index + 1)?;
        let stride = pair
            .rows
            .iter()
            .map(|r| r.tokens.len())
            .max()
            .ok_or("empty fit pair")?;
        let mut tokens = vec![0; stride * 2];
        let mut mask = vec![0; stride * 2];
        let mut lens = [0; 2];
        let mut labels = [0; 2];
        for (i, row) in pair.rows.iter().enumerate() {
            row.check_mask(&row.mask)?;
            let chunk = i * stride;
            tokens[chunk..chunk + row.tokens.len()].copy_from_slice(&row.tokens);
            mask[chunk..chunk + row.mask.len()].copy_from_slice(&row.mask);
            lens[i] = u32::try_from(row.tokens.len())?;
            let target_row = &pair.rows[i ^ usize::from(exchanged)];
            labels[i] = target_row.tokens[target_row.release];
            tokens[chunk + row.release] = labels[i];
        }
        engine.zero_grads()?;
        let (loss, supervised) = engine.accumulate_batch(&tokens, &mask, &lens, stride, true)?;
        require(supervised == 2, "device did not visit both release labels")?;
        update(&mut engine, epoch)?;
        let record = json!({
            "optimizer_step":epoch,"pair":pair.id,"arm":arm,"row_lengths":lens,
            "release_label_ids":labels,"supervised":supervised,
            "loss_q15":loss.to_string(),
        });
        write(
            &output.join(format!("step-{}.json", index + 1)),
            &serde_json::to_vec(&record)?,
        )?;
    }

    let receipt = save(output, &engine, &model, identity)?;
    println!("{receipt}");
    Ok(())
}
