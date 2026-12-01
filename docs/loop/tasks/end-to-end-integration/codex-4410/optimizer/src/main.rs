//! Test what changes in an actual native update if the signed contributions of a fact span are omitted.
use cudarc::driver::{LaunchConfig, PushKernelArg};
use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::Path};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4AdamState, ButterflyV4Model as Model};
include!(concat!(env!("OUT_DIR"), "/stock.rs"));
use cuda_backend::{
    gpu::{CudaV4ButterflyEngine as Engine, INT_V4_CUBIN_BYTES},
    FlatV4AdamWBuffers,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const D: usize = 1024;
const WIDTH: usize = 6144;
const N: usize = 3 * WIDTH;
const SEED: u64 = 0x4409_0000;
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn must(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}

#[derive(Deserialize)]
struct Probe {
    pair_id: String,
    condition: String,
    requested_slot: String,
    input_ids: Vec<u16>,
    source_indices_a: Vec<usize>,
    source_indices_b: Vec<usize>,
}
struct Native {
    engine: Engine,
    initial: Vec<i16>,
    offsets: Vec<u64>,
    cursors: Vec<u64>,
    lens: Vec<u64>,
    rates: Vec<i32>,
    clamps: Vec<i32>,
    flags: Vec<u32>,
}
impl Native {
    fn new(model: &Model) -> Result<Self> {
        must(
            env::var("CUDA_VISIBLE_DEVICES")? == "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"
                && env::var("CUDA_DISABLE_PTX_JIT")? == "1",
            "wrong physical device/JIT configuration",
        )?;
        must(
            sha(INT_V4_CUBIN_BYTES)
                == "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47",
            "unexpected loaded cubin",
        )?;
        let adam = ButterflyV4AdamState::zeros(model.cfg);
        let flat = FlatV4AdamWBuffers::pack(model, &adam);
        let l = &model.layers[4];
        let slices = [&l.key_out, &l.value_out, &l.query_out];
        let expected = slices
            .iter()
            .flat_map(|v| v.diag_q12.iter().chain(&v.b_out.shears))
            .copied()
            .collect::<Vec<_>>();
        let table = &flat.slices;
        let candidates: Vec<_> = table
            .offsets
            .iter()
            .enumerate()
            .filter_map(|(idx, &o)| {
                let start = o as usize;
                (flat.weights.get(start..start + N) == Some(expected.as_slice())).then_some(idx)
            })
            .collect();
        must(
            expected.len() == N && candidates.len() == 1,
            "did not identify unique typed projection bytes",
        )?;
        let range = candidates[0]..candidates[0] + 6;
        let lens = table.lens[range.clone()].to_vec();
        let cursors = table.cursors[range.clone()].to_vec();
        must(
            lens == [1024, 5120, 1024, 5120, 1024, 5120]
                && table.is_q12[range.clone()] == [true, false, true, false, true, false],
            "stock slice representation mismatch",
        )?;
        must(
            table.is_sparse[range.clone()].iter().all(|b| !*b)
                && table.no_wd[range.clone()].iter().all(|b| !*b),
            "unexpected flags",
        )?;
        let offsets = table.offsets[range.clone()].to_vec();
        let flags = table.is_q12[range].iter().map(|&b| u32::from(b)).collect();
        let engine = Engine::new(model, &adam, 1, 1)?;
        Ok(Self {
            engine,
            initial: expected,
            offsets,
            cursors,
            lens,
            flags,
            rates: vec![256, 2048, 256, 2048, 256, 2048],
            clamps: vec![16384, 32767, 16384, 32767, 16384, 32767],
        })
    }
    fn update(&self, gradients: &[i64]) -> Result<Vec<i16>> {
        must(gradients.len() == N, "invalid gradient length")?;
        let s = &self.engine.stream;
        let mut w = s.clone_htod(&self.initial)?;
        let g = s.clone_htod(gradients)?;
        let mut m = s.alloc_zeros::<i32>(N)?;
        let mut v = s.alloc_zeros::<u64>(N)?;
        let offsets: Vec<_> = self.offsets.iter().map(|x| x - self.offsets[0]).collect();
        let os = s.clone_htod(&offsets)?;
        let ns = s.clone_htod(&self.lens)?;
        let cs = s.clone_htod(&self.cursors)?;
        let lr = s.clone_htod(&self.rates)?;
        let clip = s.clone_htod(&self.clamps)?;
        let flags = s.clone_htod(&self.flags)?;
        let wd = 0u32;
        let eps = 16u64;
        let mut args = s.launch_builder(&self.engine.fn_adamw);
        args.arg(&mut w)
            .arg(&g)
            .arg(&mut m)
            .arg(&mut v)
            .arg(&os)
            .arg(&ns)
            .arg(&cs)
            .arg(&lr)
            .arg(&clip)
            .arg(&flags)
            .arg(&wd)
            .arg(&eps)
            .arg(&SEED);
        // Six verified contiguous native slices address the three projection banks in compact storage.
        // Real stock cursors are retained for the optimizer's coordinate-indexed stochastic rounding.
        unsafe {
            args.launch(LaunchConfig {
                grid_dim: (6, 1, 1),
                block_dim: (256, 1, 1),
                shared_mem_bytes: 0,
            })?;
        }
        Ok(s.clone_dtoh(&w)?)
    }
    fn stock_reference(&mut self, g: &[i64]) -> Result<Vec<i16>> {
        let start = self.offsets[0] as usize;
        let range = start..start + N;
        self.engine
            .stream
            .memcpy_htod(g, &mut self.engine.d_grads.slice_mut(range.clone()))?;
        self.engine
            .apply_adamw_step(SEED, 2048, 0, 16, false, true)?;
        Ok(self
            .engine
            .stream
            .clone_dtoh(&self.engine.d_weights.slice(range))?)
    }
}
fn changes(a: &[i16], b: &[i16]) -> Vec<usize> {
    (0..3)
        .flat_map(|bank| {
            let base = bank * WIDTH;
            [base..base + D, base + D..base + WIDTH]
        })
        .map(|r| {
            a[r.clone()]
                .iter()
                .zip(&b[r])
                .filter(|(x, y)| x != y)
                .count()
        })
        .collect()
}
#[derive(Clone)]
struct Parts {
    all: Vec<i64>,
    a: Vec<i64>,
    b: Vec<i64>,
}
impl Parts {
    fn zeros() -> Self {
        Self {
            all: vec![0; N],
            a: vec![0; N],
            b: vec![0; N],
        }
    }
    fn outcome(&self, op: &Native) -> Result<Value> {
        let complete = op.update(&self.all)?;
        let view = |span: &[i64]| -> Result<Value> {
            let omitted: Vec<_> = self
                .all
                .iter()
                .zip(span)
                .map(|(x, y)| x.checked_sub(*y).ok_or("gradient overflow"))
                .collect::<std::result::Result<_, _>>()?;
            let isolated = op.update(span)?;
            Ok(
                json!({"gradient_nonzero":span.chunks_exact(WIDTH).map(|s|s.iter().filter(|&&v|v!=0).count()).collect::<Vec<_>>(),
            "isolated_update":changes(&op.initial,&isolated),"omission_changes_full_update":changes(&complete,&op.update(&omitted)?)}),
            )
        };
        Ok(
            json!({"full_update":changes(&op.initial,&complete),"a":view(&self.a)?,"b":view(&self.b)?}),
        )
    }
}
fn sum(dst: &mut [i64], src: &[i64]) -> Result<()> {
    for (x, y) in dst.iter_mut().zip(src) {
        *x = x.checked_add(*y).ok_or("signed gradient sum overflow")?;
    }
    Ok(())
}
fn row_parts(bytes: &[u8], p: &Probe) -> Result<Parts> {
    must(
        bytes.len() == p.input_ids.len() * N * 8,
        "projection tape length mismatch",
    )?;
    for set in [&p.source_indices_a, &p.source_indices_b] {
        must(
            !set.is_empty()
                && set.windows(2).all(|x| x[0] + 1 == x[1])
                && set.iter().all(|&x| x < p.input_ids.len()),
            "invalid source indices",
        )?;
    }
    must(
        p.source_indices_a
            .iter()
            .all(|x| !p.source_indices_b.contains(x)),
        "overlapping fact spans",
    )?;
    let mut parts = Parts::zeros();
    for (t, line) in bytes.chunks_exact(N * 8).enumerate() {
        let signed: Vec<_> = line
            .chunks_exact(8)
            .map(|b| i64::from_le_bytes(b.try_into().unwrap()))
            .collect();
        sum(&mut parts.all, &signed)?;
        if p.source_indices_a.contains(&t) {
            sum(&mut parts.a, &signed)?;
        }
        if p.source_indices_b.contains(&t) {
            sum(&mut parts.b, &signed)?;
        }
    }
    Ok(parts)
}
fn main() -> Result<()> {
    let argv: Vec<_> = env::args().skip(1).collect();
    let [mode, parent, rest @ ..] = argv.as_slice() else {
        return Err("expected finite PARENT or analyze PARENT PROBES TRACES".into());
    };
    let bytes = fs::read(parent)?;
    must(sha(&bytes) == PARENT, "unexpected parent")?;
    let model = Model::from_bytes(&bytes)?;
    let mut op = Native::new(&model)?;
    match (mode.as_str(), rest) {
        ("finite", []) => {
            let g: Vec<_> = (0..N)
                .map(|i| [0, 1, -7, 7, 8, -8, 64, -64, 1024, -1024, 16384, -16384][i % 12])
                .collect();
            let physical = op.update(&g)?;
            must(
                physical == op.stock_reference(&g)?,
                "compact/stock full update mismatch",
            )?;
            must(op.update(&vec![0; N])? == op.initial, "failed zero null")?;
            let changed = changes(&op.initial, &physical);
            must(changed.iter().all(|&n| n > 0), "plant failed a slice")?;
            println!(
                "{}",
                json!({"parent":PARENT,"stock_gradient_equivalence":true,"zero_unchanged":true,"tested_words":N,"changed":changed,"cursors":op.cursors})
            );
        }
        ("analyze", [probes, traces]) => {
            let text = fs::read_to_string(probes)?;
            let mut rows = Vec::new();
            let mut combined = Parts::zeros();
            for (i, line) in text.lines().enumerate() {
                let p: Probe = serde_json::from_str(line)?;
                let data = fs::read(Path::new(traces).join(format!("probe-{i:04}.params.i64le")))?;
                let parts = row_parts(&data, &p)?;
                sum(&mut combined.all, &parts.all)?;
                // Combined A/B designate requested/rival roles, independently of mention order.
                let (own, other) = match p.requested_slot.as_str() {
                    "a" => (&parts.a, &parts.b),
                    "b" => (&parts.b, &parts.a),
                    _ => return Err("unknown slot".into()),
                };
                sum(&mut combined.a, own)?;
                sum(&mut combined.b, other)?;
                rows.push(json!({"row":i,"pair":p.pair_id,"condition":p.condition,"requested":p.requested_slot,"params_sha256":sha(&data),"outcome":parts.outcome(&op)?}));
            }
            must(!rows.is_empty(), "empty probes")?;
            println!(
                "{}",
                serde_json::to_string_pretty(
                    &json!({"schema":"4410-native-source-omission/1","parent_sha256":PARENT,
            "probes_sha256":sha(text.as_bytes()),"slice_order":["key_diag_q12","key_shears_q15","value_diag_q12","value_shears_q15","query_diag_q12","query_shears_q15"],
            "rows":rows,"batch_a_requested_b_rival":combined.outcome(&op)?})
                )?
            );
        }
        _ => return Err("invalid optimizer mode or arguments".into()),
    }
    Ok(())
}
