use super::*;
use cudarc::driver::{
    CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, Ptx, PushKernelArg,
};
use serde_json::{json, Value};
use std::sync::Arc;
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model;

const GPU: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";
const STOCK: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const SEQ: &[u8] = include_bytes!("../sequential.sm89.cubin");
const SEQ_SHA: &str = "5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74";
type State = (Vec<i32>, Vec<i32>);

struct Device<'m> {
    model: &'m ButterflyV4Model,
    stream: Arc<CudaStream>,
    stock: CudaFunction,
    sequential: CudaFunction,
    weights: CudaSlice<i16>,
    perm: CudaSlice<u16>,
    inv: CudaSlice<u16>,
}

impl<'m> Device<'m> {
    fn new(model: &'m ButterflyV4Model, artifact: &[u8], stock: &[u8]) -> Result<Self> {
        let cfg = model.cfg;
        require(
            (
                cfg.dim,
                cfg.layers,
                cfg.vocab,
                cfg.reglu_branches,
                cfg.pkm_heads,
                cfg.pkm_sub_keys,
            ) == (D, L, 4096, 4, H, S)
                && artifact.get(37) == Some(&1)
                && model.to_bytes() == artifact,
            "invalid artifact geometry or codec",
        )?;
        require(
            sha(stock) == STOCK && sha(SEQ) == SEQ_SHA,
            "invalid stock or sequential cubin",
        )?;
        require(
            std::env::var("CUDA_VISIBLE_DEVICES").as_deref() == Ok(GPU)
                && std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() == Ok("1")
                && std::env::var("CUDA_DISABLE_JIT").as_deref() == Ok("1")
                && std::env::var_os("CUDA_FORCE_JIT").is_none()
                && std::env::var_os("CUDA_FORCE_PTX_JIT").is_none(),
            "expected physical Wick GPU and disabled JIT",
        )?;
        require(
            CudaContext::device_count()? == 1,
            "expected one visible GPU",
        )?;
        let ctx = CudaContext::new(0)?;
        let uuid = ctx
            .uuid()?
            .bytes
            .iter()
            .map(|b| format!("{:02x}", *b as u8))
            .collect::<String>();
        require(
            uuid == GPU[4..].replace('-', "")
                && ctx.compute_capability()? == (8, 9)
                && ctx.name()?.contains("RTX 4090"),
            "wrong physical CUDA device",
        )?;
        let stock = ctx
            .load_module(Ptx::from_binary(stock.to_vec()))?
            .load_function("bfy_v4_eval_records_kernel")?;
        let sequential = ctx
            .load_module(Ptx::from_binary(SEQ.to_vec()))?
            .load_function("bfy_v4_sequential_observe_kernel")?;
        let stream = ctx.default_stream();
        let params = &artifact[60 + 2 * 4096..artifact.len() - 8];
        require(
            params.len() == model.param_count() * 2,
            "stock parameter flat width differs",
        )?;
        let parameters = params
            .chunks_exact(2)
            .map(|b| i16::from_le_bytes([b[0], b[1]]))
            .collect::<Vec<_>>();
        let weights = stream.clone_htod(&parameters)?;
        let perm = stream.clone_htod(&model.vocab_perm)?;
        let inv = stream.clone_htod(&model.vocab_inv)?;
        Ok(Self {
            model,
            stream,
            stock,
            sequential,
            weights,
            perm,
            inv,
        })
    }

    fn evaluate(
        &self,
        consumed: &[u16],
        state: &mut (CudaSlice<i32>, CudaSlice<i32>),
        trace: Option<&mut [CudaSlice<i32>; 5]>,
    ) -> Result<Vec<u16>> {
        require(
            !consumed.is_empty() && consumed.len() < 4096 && consumed.iter().all(|&x| x < 4096),
            "invalid native record",
        )?;
        require(
            trace.is_none() || consumed.len() == 1,
            "sequential ABI consumes one input",
        )?;
        let stream = &self.stream;
        let ids = consumed.iter().copied().chain([1]).collect::<Vec<_>>();
        let mut mask = vec![1u8; ids.len()];
        mask[0] = 0;
        let tokens = stream.clone_htod(&ids)?;
        let masks = stream.clone_htod(&mask)?;
        let offsets = stream.clone_htod(&[0u64])?;
        let lens = stream.clone_htod(&[ids.len() as u32])?;
        let mut loss = stream.alloc_zeros::<u64>(ids.len())?;
        let mut choices = stream.clone_htod(&vec![u16::MAX; ids.len()])?;
        let cfg = self.model.cfg;
        let (code, p) = cfg.loss_kind.code();
        let code = u32::from(code);
        let (v, d, st, l, b, h, k, hd, kd) = (
            cfg.vocab as u32,
            cfg.dim as u32,
            cfg.dim.trailing_zeros(),
            cfg.layers as u32,
            cfg.reglu_branches as u32,
            cfg.pkm_heads as u32,
            cfg.pkm_sub_keys as u32,
            cfg.pkm_head_dim() as u32,
            cfg.pkm_key_dim() as u32,
        );
        let band = self.model.carry_band_nibbles()?;
        let kernel = if trace.is_some() {
            &self.sequential
        } else {
            &self.stock
        };
        let mut args = stream.launch_builder(kernel);
        args.arg(&self.weights)
            .arg(&self.perm)
            .arg(&self.inv)
            .arg(&tokens)
            .arg(&masks)
            .arg(&offsets)
            .arg(&lens)
            .arg(&v)
            .arg(&d)
            .arg(&st)
            .arg(&l)
            .arg(&b)
            .arg(&h)
            .arg(&k)
            .arg(&hd)
            .arg(&kd)
            .arg(&code)
            .arg(&p)
            .arg(&0u32)
            .arg(&band)
            .arg(&mut state.0)
            .arg(&mut state.1)
            .arg(&mut loss)
            .arg(&mut choices);
        if let Some(trace) = trace {
            for buffer in trace {
                args.arg(buffer);
            }
        }
        unsafe {
            args.launch(LaunchConfig {
                grid_dim: (1, 1, 1),
                block_dim: (256, 1, 1),
                shared_mem_bytes: 0,
            })?
        };
        let result = stream.clone_dtoh(&choices)?;
        require(
            result[1..].iter().all(|&id| id < 4096),
            "missing device winner",
        )?;
        Ok(result[1..].to_vec())
    }

    fn state(&self, raw: &(CudaSlice<i32>, CudaSlice<i32>)) -> Result<State> {
        Ok((
            self.stream.clone_dtoh(&raw.0)?,
            self.stream.clone_dtoh(&raw.1)?,
        ))
    }
    fn upload_state(&self, state: &State) -> Result<(CudaSlice<i32>, CudaSlice<i32>)> {
        require(
            state.0.len() == CARRY && state.1.len() == SHIFT,
            "wrong carried shape",
        )?;
        Ok((
            self.stream.clone_htod(&state.0)?,
            self.stream.clone_htod(&state.1)?,
        ))
    }
}

fn digest_words(d: &mut Sha256, words: &[i32]) {
    for &w in words {
        d.update(w.to_le_bytes());
    }
}

pub fn replay_ordinary(
    artifact: &[u8],
    stock: &[u8],
    plans: &[ordinary::Playback],
) -> Result<Value> {
    let model = ButterflyV4Model::from_bytes(artifact)?;
    let rust = ButterflyV4Prepared::from_model(&model)?;
    let gpu = Device::new(&model, artifact, stock)?;
    let zero = (vec![0; CARRY], vec![0; SHIFT]);
    let mut witness = gpu.upload_state(&zero)?;
    let mut tapes: [CudaSlice<i32>; 5] = [ROUTE, TAIL, READ, GATE, HEAD]
        .map(|w| gpu.stream.clone_htod(&vec![MISSING; w]))
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| "trace shape")?;
    let mut receipts = Vec::new();
    for plan in plans {
        let stock_winners = gpu.evaluate(&plan.history, &mut witness, None)?;
        let stock_final = gpu.state(&witness)?;
        let mut carry_cuda = gpu.upload_state(&zero)?;
        let mut session = rust.new_session();
        let mut trace = Trace::new();
        let mut digests: [Sha256; 7] = std::array::from_fn(|_| Sha256::new());
        let mut boundary = plan.boundaries.iter().peekable();
        let mut final_state = None;
        for (t, &id) in plan.history.iter().enumerate() {
            for (buf, width) in tapes.iter_mut().zip([ROUTE, TAIL, READ, GATE, HEAD]) {
                gpu.stream.memcpy_htod(&vec![MISSING; width], buf)?;
            }
            let one = gpu.evaluate(&[id], &mut carry_cuda, Some(&mut tapes))?;
            let winner = trace.step(&rust, &mut session, id)?;
            let verify = || -> Result<State> {
                require(
                    one == [winner]
                        && winner == stock_winners[t]
                        && session.tokens_seen as usize == t + 1,
                    "sequential, stock, and Rust winners or cursor differ",
                )?;
                let state = gpu.state(&carry_cuda)?;
                let (c, s) = words(&session);
                exact("carry", &c, &state.0, CARRY, t)?;
                exact("shift", &s, &state.1, SHIFT, t)?;
                Ok(state)
            };
            let state =
                verify().map_err(|e| format!("ordinary row {} input {t}: {e}", plan.row))?;
            let compare = || -> Result<()> {
                for (i, (name, want, width)) in trace.fields().into_iter().enumerate() {
                    let actual = gpu.stream.clone_dtoh(&tapes[[0, 2, 3, 1, 4][i]])?;
                    if name == "head" {
                        heads(want, &actual, &model.vocab_inv, t)?;
                    } else {
                        exact(name, want, &actual, width, t)?;
                    }
                    digest_words(&mut digests[2 + i], want);
                }
                if boundary.peek().is_some_and(|b| b.consumed == t + 1) {
                    ordinary::matched(
                        boundary.next().ok_or("missing endpoint")?,
                        t + 1,
                        winner,
                        &state.0,
                        &state.1,
                    )?;
                }
                Ok(())
            };
            let mut compare = compare;
            compare().map_err(|e| format!("ordinary row {} input {t}: {e}", plan.row))?;
            digest_words(&mut digests[0], &state.0);
            digest_words(&mut digests[1], &state.1);
            final_state = Some(state);
        }
        require(
            boundary.next().is_none(),
            "ordinary boundary never consumed",
        )?;
        let state = final_state.ok_or("empty consumed record")?;
        exact(
            "stock final carry",
            &stock_final.0,
            &state.0,
            CARRY,
            plan.history.len() - 1,
        )?;
        exact(
            "stock final shift",
            &stock_final.1,
            &state.1,
            SHIFT,
            plan.history.len() - 1,
        )?;
        receipts.push(json!({"row":plan.row,"consumed":plan.history.len(),"history_u16le_sha256":ordinary::ids_sha(&plan.history),
            "stock_winners_u16le_sha256":ordinary::ids_sha(&stock_winners),"ordinary_boundaries":plan.boundaries.len(),
            "stop":plan.stop,"compared_fields":["carry","shift","pkm_routes","pkm_reads","gates","tail","head"],
            "field_digests":digests.map(|d|format!("{:x}",d.finalize()))}));
    }
    Ok(
        json!({"schema":"uor-r4.kv-linear-ordinary-arm/1","checkpoint_sha256":sha(artifact),"stock_sha256":STOCK,"observer_sha256":SEQ,
        "rows":receipts,"sequential_transitions":plans.iter().map(|p|p.history.len()).sum::<usize>(),
        "stock_witness_transitions":plans.iter().map(|p|p.history.len()).sum::<usize>(),
        "ordinary_boundary_and_trace_match":true,"full_native_parity_qualified":false}),
    )
}
