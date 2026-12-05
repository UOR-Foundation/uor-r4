#![cfg_attr(not(feature = "cuda"), forbid(unsafe_code), allow(dead_code))]

//! Flat parameter layout and AOT pure-integer CUDA engine for `UORBFY04`
//! (`butterfly_kernels_v4.cu`), matching `ButterflyV4Model::apply_adamw_step` byte-for-byte.

#[cfg(feature = "cuda")]
use uor_r4_native_vector::butterfly_rotor::Q15_MAX_I16;
use uor_r4_native_vector::butterfly_rotor::{
    ButterflyLinear, ButterflyLinearGrad, HIER_COARSE, HIER_VOCAB,
};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyLinearAdamStateV4, ButterflyV4AdamState, ButterflyV4Config, ButterflyV4Grad,
    ButterflyV4Model, DiagOutAdamStateV4, DiagOutButterfly, DiagOutButterflyGrad,
    SHIFT_MIX_TAPS_V4,
};

#[derive(Clone, Debug)]
pub struct V4AdamWSliceTable {
    pub offsets: Vec<u64>,
    pub lens: Vec<u64>,
    pub cursors: Vec<u64>,
    pub is_q12: Vec<bool>,
    pub is_sparse: Vec<bool>,
    pub no_wd: Vec<bool>,
    pub is_pkm_key: Vec<bool>,
}

#[derive(Clone, Debug)]
pub struct FlatV4AdamWBuffers {
    #[allow(dead_code)]
    pub cfg: ButterflyV4Config,
    pub weights: Vec<i16>,
    pub adam_m: Vec<i32>,
    pub adam_v: Vec<u64>,
    pub slices: V4AdamWSliceTable,
}

impl FlatV4AdamWBuffers {
    pub fn pack(model: &ButterflyV4Model, adam: &ButterflyV4AdamState) -> Self {
        let mut weights = Vec::with_capacity(model.param_count());
        let mut adam_m = Vec::with_capacity(model.param_count());
        let mut adam_v = Vec::with_capacity(model.param_count());
        let mut offsets = Vec::new();
        let mut lens = Vec::new();
        let mut cursors = Vec::new();
        let mut is_q12 = Vec::new();
        let mut is_sparse = Vec::new();
        let mut no_wd = Vec::new();
        let mut is_pkm_key = Vec::new();
        let mut cursor = 0u64;

        macro_rules! push_slice {
            ($w:expr, $m:expr, $v:expr, $q12:expr, $sparse:expr, $nowd:expr, $pkmk:expr) => {{
                let off = weights.len() as u64;
                let len = $w.len() as u64;
                weights.extend_from_slice($w);
                adam_m.extend_from_slice($m);
                adam_v.extend_from_slice($v);
                offsets.push(off);
                lens.push(len);
                cursors.push(cursor);
                is_q12.push($q12);
                is_sparse.push($sparse);
                no_wd.push($nowd);
                is_pkm_key.push($pkmk);
                cursor += len;
            }};
        }

        macro_rules! push_lin {
            ($lin:expr, $la:expr) => {{
                push_slice!(&$lin.b_in.shears, &$la.m_b_in, &$la.v_b_in, false, false, false, false);
                push_slice!(&$lin.diag_q12, &$la.m_diag, &$la.v_diag, true, false, false, false);
                push_slice!(&$lin.b_out.shears, &$la.m_b_out, &$la.v_b_out, false, false, false, false);
            }};
        }

        macro_rules! push_dob {
            ($dob:expr, $da:expr) => {{
                push_slice!(&$dob.diag_q12, &$da.m_diag, &$da.v_diag, true, false, false, false);
                push_slice!(&$dob.b_out.shears, &$da.m_b_out, &$da.v_b_out, false, false, false, false);
            }};
        }

        push_slice!(&model.embeddings, &adam.m_embeddings, &adam.v_embeddings, false, true, false, false);
        push_slice!(&model.readout_emb, &adam.m_readout_emb, &adam.v_readout_emb, false, true, false, false);
        push_slice!(&model.coarse_centroids, &adam.m_coarse_centroids, &adam.v_coarse_centroids, false, false, true, false);
        push_slice!(&model.final_norm_q12, &adam.m_final_norm, &adam.v_final_norm, true, false, false, false);
        push_lin!(&model.head_proj_coarse, &adam.head_proj_coarse);
        push_lin!(&model.head_proj_fine, &adam.head_proj_fine);

        for (l, la) in model.layers.iter().zip(&adam.m_layers) {
            push_slice!(&l.norm1_q12, &la.m_norm1, &la.v_norm1, true, false, false, false);
            push_slice!(&l.shift_mix_q15, &la.m_shift_mix, &la.v_shift_mix, false, false, true, false);
            push_slice!(&l.gate_bias_q15, &la.m_gate_bias, &la.v_gate_bias, false, false, true, false);
            push_slice!(&l.attn_b_in.shears, &la.m_attn_b_in, &la.v_attn_b_in, false, false, false, false);
            push_dob!(&l.rotor_out, &la.rotor);
            push_dob!(&l.key_out, &la.key);
            push_dob!(&l.value_out, &la.value);
            push_dob!(&l.query_out, &la.query);
            push_slice!(&l.norm2_q12, &la.m_norm2, &la.v_norm2, true, false, false, false);
            push_slice!(&l.ffn_b_in.shears, &la.m_ffn_b_in, &la.v_ffn_b_in, false, false, false, false);
            for br in 0..model.cfg.reglu_branches {
                push_dob!(&l.ffn_up[br], &la.ffn_up[br]);
                push_dob!(&l.ffn_gate[br], &la.ffn_gate[br]);
                push_dob!(&l.ffn_out[br], &la.ffn_out[br]);
            }
            push_slice!(&l.pkm.key_a, &la.m_pkm_key_a, &la.v_pkm_key_a, false, false, true, true);
            push_slice!(&l.pkm.key_b, &la.m_pkm_key_b, &la.v_pkm_key_b, false, false, true, true);
            push_slice!(&l.pkm.values, &la.m_pkm_values, &la.v_pkm_values, false, true, false, false);
        }
        // The conversation look-back table, when the model has one, is the last slice, so every
        // offset and optimizer cursor before it is the same as in a model without it.
        if model.has_lookback() {
            push_slice!(&model.lookback_emb, &adam.m_lookback_emb, &adam.v_lookback_emb, false, true, false, false);
        }
        assert_eq!(weights.len(), model.param_count());
        assert_eq!(adam_m.len(), model.param_count());
        assert_eq!(adam_v.len(), model.param_count());

        Self {
            cfg: model.cfg,
            weights,
            adam_m,
            adam_v,
            slices: V4AdamWSliceTable {
                offsets,
                lens,
                cursors,
                is_q12,
                is_sparse,
                no_wd,
                is_pkm_key,
            },
        }
    }

    pub fn unpack_into(&self, model: &mut ButterflyV4Model, adam: &mut ButterflyV4AdamState) {
        let mut cur = 0usize;
        let copy_slice = |cur: &mut usize, w: &mut [i16], m: &mut [i32], v: &mut [u64]| {
            let n = w.len();
            w.copy_from_slice(&self.weights[*cur..*cur + n]);
            m.copy_from_slice(&self.adam_m[*cur..*cur + n]);
            v.copy_from_slice(&self.adam_v[*cur..*cur + n]);
            *cur += n;
        };
        let copy_lin =
            |cur: &mut usize, lin: &mut ButterflyLinear, la: &mut ButterflyLinearAdamStateV4| {
                copy_slice(cur, &mut lin.b_in.shears, &mut la.m_b_in, &mut la.v_b_in);
                copy_slice(cur, &mut lin.diag_q12, &mut la.m_diag, &mut la.v_diag);
                copy_slice(cur, &mut lin.b_out.shears, &mut la.m_b_out, &mut la.v_b_out);
            };
        let copy_dob =
            |cur: &mut usize, dob: &mut DiagOutButterfly, da: &mut DiagOutAdamStateV4| {
                copy_slice(cur, &mut dob.diag_q12, &mut da.m_diag, &mut da.v_diag);
                copy_slice(cur, &mut dob.b_out.shears, &mut da.m_b_out, &mut da.v_b_out);
            };

        copy_slice(&mut cur, &mut model.embeddings, &mut adam.m_embeddings, &mut adam.v_embeddings);
        copy_slice(&mut cur, &mut model.readout_emb, &mut adam.m_readout_emb, &mut adam.v_readout_emb);
        copy_slice(&mut cur, &mut model.coarse_centroids, &mut adam.m_coarse_centroids, &mut adam.v_coarse_centroids);
        copy_slice(&mut cur, &mut model.final_norm_q12, &mut adam.m_final_norm, &mut adam.v_final_norm);
        copy_lin(&mut cur, &mut model.head_proj_coarse, &mut adam.head_proj_coarse);
        copy_lin(&mut cur, &mut model.head_proj_fine, &mut adam.head_proj_fine);

        for (l, la) in model.layers.iter_mut().zip(&mut adam.m_layers) {
            copy_slice(&mut cur, &mut l.norm1_q12, &mut la.m_norm1, &mut la.v_norm1);
            copy_slice(&mut cur, &mut l.shift_mix_q15, &mut la.m_shift_mix, &mut la.v_shift_mix);
            copy_slice(&mut cur, &mut l.gate_bias_q15, &mut la.m_gate_bias, &mut la.v_gate_bias);
            copy_slice(&mut cur, &mut l.attn_b_in.shears, &mut la.m_attn_b_in, &mut la.v_attn_b_in);
            copy_dob(&mut cur, &mut l.rotor_out, &mut la.rotor);
            copy_dob(&mut cur, &mut l.key_out, &mut la.key);
            copy_dob(&mut cur, &mut l.value_out, &mut la.value);
            copy_dob(&mut cur, &mut l.query_out, &mut la.query);
            copy_slice(&mut cur, &mut l.norm2_q12, &mut la.m_norm2, &mut la.v_norm2);
            copy_slice(&mut cur, &mut l.ffn_b_in.shears, &mut la.m_ffn_b_in, &mut la.v_ffn_b_in);
            for br in 0..model.cfg.reglu_branches {
                copy_dob(&mut cur, &mut l.ffn_up[br], &mut la.ffn_up[br]);
                copy_dob(&mut cur, &mut l.ffn_gate[br], &mut la.ffn_gate[br]);
                copy_dob(&mut cur, &mut l.ffn_out[br], &mut la.ffn_out[br]);
            }
            copy_slice(&mut cur, &mut l.pkm.key_a, &mut la.m_pkm_key_a, &mut la.v_pkm_key_a);
            copy_slice(&mut cur, &mut l.pkm.key_b, &mut la.m_pkm_key_b, &mut la.v_pkm_key_b);
            copy_slice(&mut cur, &mut l.pkm.values, &mut la.m_pkm_values, &mut la.v_pkm_values);
        }
        if model.has_lookback() {
            copy_slice(&mut cur, &mut model.lookback_emb, &mut adam.m_lookback_emb, &mut adam.v_lookback_emb);
        }
        assert_eq!(cur, self.weights.len());
    }

    pub fn pack_grad(model: &ButterflyV4Model, grad: &ButterflyV4Grad) -> Vec<i64> {
        let mut out = Vec::with_capacity(model.param_count());
        let push_lin_g = |buf: &mut Vec<i64>, lg: &ButterflyLinearGrad| {
            buf.extend_from_slice(&lg.b_in);
            buf.extend_from_slice(&lg.diag_q12);
            buf.extend_from_slice(&lg.b_out);
        };
        let push_dob_g = |buf: &mut Vec<i64>, dg: &DiagOutButterflyGrad| {
            buf.extend_from_slice(&dg.g_diag);
            buf.extend_from_slice(&dg.g_b_out);
        };

        out.extend_from_slice(&grad.g_embeddings);
        out.extend_from_slice(&grad.g_readout_emb);
        out.extend_from_slice(&grad.g_coarse_centroids);
        out.extend_from_slice(&grad.g_final_norm);
        push_lin_g(&mut out, &grad.g_head_proj_coarse);
        push_lin_g(&mut out, &grad.g_head_proj_fine);
        for lg in &grad.g_layers {
            out.extend_from_slice(&lg.g_norm1);
            out.extend_from_slice(&lg.g_shift_mix);
            out.extend_from_slice(&lg.g_gate_bias);
            out.extend_from_slice(&lg.g_attn_b_in);
            push_dob_g(&mut out, &lg.g_rotor);
            push_dob_g(&mut out, &lg.g_key);
            push_dob_g(&mut out, &lg.g_value);
            push_dob_g(&mut out, &lg.g_query);
            out.extend_from_slice(&lg.g_norm2);
            out.extend_from_slice(&lg.g_ffn_b_in);
            for br in 0..model.cfg.reglu_branches {
                push_dob_g(&mut out, &lg.g_ffn_up[br]);
                push_dob_g(&mut out, &lg.g_ffn_gate[br]);
                push_dob_g(&mut out, &lg.g_ffn_out[br]);
            }
            out.extend_from_slice(&lg.g_pkm_key_a);
            out.extend_from_slice(&lg.g_pkm_key_b);
            out.extend_from_slice(&lg.g_pkm_values);
        }
        out.extend_from_slice(&grad.g_lookback_emb);
        assert_eq!(out.len(), model.param_count());
        let dim = model.cfg.dim;
        let stages = dim.trailing_zeros() as usize;
        let lin_sz = (stages + 1) * dim;
        let shear_len = stages * (dim / 2);
        let dob_sz = dim + shear_len;
        let top = 2 * HIER_VOCAB * dim + HIER_COARSE * dim + dim + 2 * lin_sz;
        let hd = model.cfg.pkm_head_dim();
        let kd = model.cfg.pkm_key_dim();
        let key_sz = model.cfg.pkm_heads * model.cfg.pkm_sub_keys * kd;
        let val_sz = model.cfg.pkm_heads * model.cfg.pkm_sub_keys * model.cfg.pkm_sub_keys * hd;
        let layer_sz = dim
            + SHIFT_MIX_TAPS_V4 * dim
            + (dim / 4)
            + shear_len
            + 4 * dob_sz
            + dim
            + shear_len
            + (3 * model.cfg.reglu_branches) * dob_sz
            + 2 * key_sz
            + val_sz;
        assert_eq!(out.len(), top + model.cfg.layers * layer_sz + model.lookback_emb.len());
        out
    }
}

#[cfg(feature = "cuda")]
pub mod gpu {
    use super::*;
    use cudarc::driver::{
        CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, Ptx, PushKernelArg,
    };
    use std::sync::Arc;
    use uor_r4_native_vector::butterfly_lookback::{lookback_rows_for_stream, LOOKBACK_NO_ROW};

    /// Table offset the kernels read as "this model has no conversation look-back".
    pub const LOOKBACK_ABSENT: u64 = u64::MAX;

    pub const INT_V4_CUBIN_BYTES: &[u8] = include_bytes!(env!("BFY_V4_INT_CUBIN"));

    pub struct CudaV4ButterflyEngine {
        #[allow(dead_code)]
        pub ctx: Arc<CudaContext>,
        pub stream: Arc<CudaStream>,
        pub fn_fwd_bwd: CudaFunction,
        pub fn_adamw: CudaFunction,
        pub fn_eval: CudaFunction,
        pub cfg: ButterflyV4Config,
        /// Packed carry band shifts of the model this engine was built from.
        pub carry_band: u32,
        /// Where the look-back table starts in the flat weights, or `LOOKBACK_ABSENT`.
        pub lb_off: u64,
        pub d_weights: CudaSlice<i16>,
        pub d_grads: CudaSlice<i64>,
        pub d_adam_m: CudaSlice<i32>,
        pub d_adam_v: CudaSlice<u64>,
        pub d_vocab_perm: CudaSlice<u16>,
        pub d_vocab_inv: CudaSlice<u16>,
        pub d_slice_offsets: CudaSlice<u64>,
        pub d_slice_lens: CudaSlice<u64>,
        pub d_slice_cursors: CudaSlice<u64>,
        pub d_act_ws: CudaSlice<i32>,
        pub d_carry_state: CudaSlice<i32>,
        pub d_shift_state: CudaSlice<i32>,
        pub d_dh_carry_ws: CudaSlice<i32>,
        pub d_dshift_ws: CudaSlice<i32>,
        pub max_batch: usize,
        pub max_seq_len: usize,
        pub slices: V4AdamWSliceTable,
    }

    impl CudaV4ButterflyEngine {
        pub fn new(
            model: &ButterflyV4Model,
            adam: &ButterflyV4AdamState,
            max_batch: usize,
            max_seq_len: usize,
        ) -> Result<Self, String> {
            model.cfg.validate().map_err(|e| e.to_string())?;
            let carry_band = model.carry_band_nibbles().map_err(|e| e.to_string())?;
            if model.cfg.dim > 1024 {
                return Err(format!("CUDA MAX_DIM is 1024, got {}", model.cfg.dim));
            }
            let ctx = CudaContext::new(0).map_err(|e| format!("CUDA init failed: {e}"))?;
            let stream = ctx.default_stream();
            let module = ctx
                .load_module(Ptx::from_binary(INT_V4_CUBIN_BYTES.to_vec()))
                .map_err(|e| format!("AOT v4 int cubin load failed: {e}"))?;
            let fn_fwd_bwd = module
                .load_function("bfy_v4_batch_fwd_bwd_kernel")
                .map_err(|e| format!("load bfy_v4_batch_fwd_bwd_kernel: {e}"))?;
            let fn_adamw = module
                .load_function("bfy_v4_adamw_update_kernel")
                .map_err(|e| format!("load bfy_v4_adamw_update_kernel: {e}"))?;
            let fn_eval = module
                .load_function("bfy_v4_eval_records_kernel")
                .map_err(|e| format!("load bfy_v4_eval_records_kernel: {e}"))?;

            let flat = FlatV4AdamWBuffers::pack(model, adam);
            let n_params = flat.weights.len();
            let lb_off = if model.has_lookback() {
                (n_params - model.lookback_emb.len()) as u64
            } else {
                LOOKBACK_ABSENT
            };
            let d_weights = stream.clone_htod(&flat.weights).map_err(|e| e.to_string())?;
            let d_grads = stream.alloc_zeros::<i64>(n_params).map_err(|e| e.to_string())?;
            let d_adam_m = stream.clone_htod(&flat.adam_m).map_err(|e| e.to_string())?;
            let d_adam_v = stream.clone_htod(&flat.adam_v).map_err(|e| e.to_string())?;
            let d_vocab_perm = stream.clone_htod(&model.vocab_perm).map_err(|e| e.to_string())?;
            let d_vocab_inv = stream.clone_htod(&model.vocab_inv).map_err(|e| e.to_string())?;
            let d_slice_offsets = stream.clone_htod(&flat.slices.offsets).map_err(|e| e.to_string())?;
            let d_slice_lens = stream.clone_htod(&flat.slices.lens).map_err(|e| e.to_string())?;
            let d_slice_cursors = stream.clone_htod(&flat.slices.cursors).map_err(|e| e.to_string())?;

            let act_elems = max_batch * (3 * model.cfg.layers + 3) * max_seq_len * model.cfg.dim;
            let carry_elems = max_batch * model.cfg.layers * model.cfg.dim;
            let shift_elems = max_batch * model.cfg.layers * (SHIFT_MIX_TAPS_V4 - 1) * model.cfg.dim;
            let d_act_ws = stream.alloc_zeros::<i32>(act_elems).map_err(|e| e.to_string())?;
            let d_carry_state = stream.alloc_zeros::<i32>(carry_elems.max(1)).map_err(|e| e.to_string())?;
            let d_shift_state = stream.alloc_zeros::<i32>(shift_elems.max(1)).map_err(|e| e.to_string())?;
            let d_dh_carry_ws = stream.alloc_zeros::<i32>(carry_elems.max(1)).map_err(|e| e.to_string())?;
            let d_dshift_ws = stream.alloc_zeros::<i32>(shift_elems.max(1)).map_err(|e| e.to_string())?;

            Ok(Self {
                ctx,
                stream,
                fn_fwd_bwd,
                fn_adamw,
                fn_eval,
                cfg: model.cfg,
                carry_band,
                lb_off,
                d_weights,
                d_grads,
                d_adam_m,
                d_adam_v,
                d_vocab_perm,
                d_vocab_inv,
                d_slice_offsets,
                d_slice_lens,
                d_slice_cursors,
                d_act_ws,
                d_carry_state,
                d_shift_state,
                d_dh_carry_ws,
                d_dshift_ws,
                max_batch,
                max_seq_len,
                slices: flat.slices,
            })
        }

        pub fn zero_grads(&mut self) -> Result<(), String> {
            self.stream.memset_zeros(&mut self.d_grads).map_err(|e| e.to_string())
        }

        pub fn reset_stream_states(&mut self) -> Result<(), String> {
            self.stream.memset_zeros(&mut self.d_carry_state).map_err(|e| e.to_string())?;
            self.stream.memset_zeros(&mut self.d_shift_state).map_err(|e| e.to_string())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn accumulate_batch(
            &mut self,
            batch_tokens: &[u16],
            batch_mask: &[u8],
            batch_lookback: Option<&[u16]>,
            batch_lens: &[u32],
            stride_tok: usize,
            reset_on_bos: bool,
            sft_eos_shift: u32,
        ) -> Result<(u128, u64), String> {
            let batch_size = batch_lens.len();
            if batch_size == 0 || batch_size > self.max_batch {
                return Err(format!("batch_size {batch_size} out of 1..={}", self.max_batch));
            }
            if batch_lens.iter().any(|&l| l >= 2 && (l as usize - 1) > self.max_seq_len) {
                return Err(format!("sequence len exceeds max_seq_len {}", self.max_seq_len));
            }
            let d_toks = self.stream.clone_htod(batch_tokens).map_err(|e| e.to_string())?;
            // One look-back row per token, lane by lane, laid out like `batch_tokens`. A model with
            // the table must be given the rows; a model without it must not.
            let d_lookback = match (self.lb_off != LOOKBACK_ABSENT, batch_lookback) {
                (true, Some(rows)) if rows.len() == batch_tokens.len() => {
                    Some(self.stream.clone_htod(rows).map_err(|e| e.to_string())?)
                }
                (false, None) => None,
                (true, Some(rows)) => {
                    return Err(format!(
                        "look-back rows: {} given for {} tokens",
                        rows.len(),
                        batch_tokens.len()
                    ))
                }
                (true, None) => return Err("this model has a look-back table: rows are required".to_owned()),
                (false, Some(_)) => return Err("look-back rows given to a model without the table".to_owned()),
            };
            let d_mask = self.stream.clone_htod(batch_mask).map_err(|e| e.to_string())?;
            let d_lens = self.stream.clone_htod(batch_lens).map_err(|e| e.to_string())?;
            let mut d_loss = self.stream.alloc_zeros::<u64>(batch_size).map_err(|e| e.to_string())?;
            let mut d_sup = self.stream.alloc_zeros::<u64>(batch_size).map_err(|e| e.to_string())?;

            let (loss_code_u8, loss_param) = self.cfg.loss_kind.code();
            let loss_code = u32::from(loss_code_u8);
            let dim = self.cfg.dim as u32;
            let stages = dim.trailing_zeros();
            let layers = self.cfg.layers as u32;
            let reglu_branches = self.cfg.reglu_branches as u32;
            let pkm_heads = self.cfg.pkm_heads as u32;
            let sub_keys = self.cfg.pkm_sub_keys as u32;
            let pkm_head_dim = self.cfg.pkm_head_dim() as u32;
            let pkm_key_dim = self.cfg.pkm_key_dim() as u32;
            let stride_u32 = stride_tok as u32;
            let max_seq_u32 = self.max_seq_len as u32;
            let reset_u32 = u32::from(reset_on_bos);
            let threads = dim.min(256);

            let cfg = LaunchConfig {
                grid_dim: (batch_size as u32, 1, 1),
                block_dim: (threads, 1, 1),
                shared_mem_bytes: 0,
            };
            let mut b = self.stream.launch_builder(&self.fn_fwd_bwd);
            b.arg(&self.d_weights);
            b.arg(&self.d_vocab_perm);
            b.arg(&d_toks);
            b.arg(&d_mask);
            // Without the table the kernel never reads this pointer; the tokens stand in for it.
            b.arg(d_lookback.as_ref().unwrap_or(&d_toks));
            b.arg(&self.lb_off);
            b.arg(&d_lens);
            b.arg(&stride_u32);
            b.arg(&dim);
            b.arg(&stages);
            b.arg(&layers);
            b.arg(&reglu_branches);
            b.arg(&pkm_heads);
            b.arg(&sub_keys);
            b.arg(&pkm_head_dim);
            b.arg(&pkm_key_dim);
            b.arg(&loss_code);
            b.arg(&loss_param);
            b.arg(&reset_u32);
            b.arg(&sft_eos_shift);
            b.arg(&self.carry_band);
            b.arg(&mut self.d_act_ws);
            b.arg(&mut self.d_carry_state);
            b.arg(&mut self.d_shift_state);
            b.arg(&mut self.d_dh_carry_ws);
            b.arg(&mut self.d_dshift_ws);
            b.arg(&max_seq_u32);
            b.arg(&mut self.d_grads);
            b.arg(&mut d_loss);
            b.arg(&mut d_sup);
            #[allow(unsafe_code)]
            unsafe {
                b.launch(cfg).map_err(|e| format!("launch bfy_v4_batch_fwd_bwd: {e}"))?;
            }
            let h_loss = self.stream.clone_dtoh(&d_loss).map_err(|e| e.to_string())?;
            let h_sup = self.stream.clone_dtoh(&d_sup).map_err(|e| e.to_string())?;
            Ok((h_loss.iter().map(|&v| u128::from(v)).sum(), h_sup.iter().sum()))
        }

        #[allow(clippy::too_many_arguments)]
        pub fn apply_adamw_step(
            &mut self,
            step_seed: u64,
            lr_q8: i32,
            wd_shift: u32,
            eps: u64,
            sparse_skip: bool,
            learn_pkm_keys: bool,
        ) -> Result<(), String> {
            let lr_q12 = if lr_q8 <= 0 { 0 } else { (lr_q8 >> 3).max(1) };
            let q15_lim = i32::from(Q15_MAX_I16);
            let q12_lim = 16_384;
            let n = self.slices.offsets.len();
            let mut lrs = Vec::with_capacity(n);
            let mut clamps = Vec::with_capacity(n);
            let mut flags = Vec::with_capacity(n);
            for i in 0..n {
                let is_q12 = self.slices.is_q12[i];
                let is_sp = sparse_skip && self.slices.is_sparse[i];
                let no_wd = self.slices.no_wd[i];
                let lr = if self.slices.is_pkm_key[i] && !learn_pkm_keys {
                    0
                } else if is_q12 {
                    lr_q12
                } else {
                    lr_q8
                };
                lrs.push(lr);
                clamps.push(if is_q12 { q12_lim } else { q15_lim });
                flags.push(u32::from(is_q12) | (u32::from(is_sp) << 1) | (u32::from(no_wd) << 2));
            }
            let d_lrs = self.stream.clone_htod(&lrs).map_err(|e| e.to_string())?;
            let d_clamps = self.stream.clone_htod(&clamps).map_err(|e| e.to_string())?;
            let d_flags = self.stream.clone_htod(&flags).map_err(|e| e.to_string())?;

            let cfg = LaunchConfig {
                grid_dim: (n as u32, 1, 1),
                block_dim: (256, 1, 1),
                shared_mem_bytes: 0,
            };
            let mut b = self.stream.launch_builder(&self.fn_adamw);
            b.arg(&mut self.d_weights);
            b.arg(&self.d_grads);
            b.arg(&mut self.d_adam_m);
            b.arg(&mut self.d_adam_v);
            b.arg(&self.d_slice_offsets);
            b.arg(&self.d_slice_lens);
            b.arg(&self.d_slice_cursors);
            b.arg(&d_lrs);
            b.arg(&d_clamps);
            b.arg(&d_flags);
            b.arg(&wd_shift);
            b.arg(&eps);
            b.arg(&step_seed);
            #[allow(unsafe_code)]
            unsafe {
                b.launch(cfg).map_err(|e| format!("launch bfy_v4_adamw_update: {e}"))?;
            }
            self.stream.synchronize().map_err(|e| e.to_string())
        }

        pub fn download_grads(&self) -> Result<Vec<i64>, String> {
            self.stream.clone_dtoh(&self.d_grads).map_err(|e| e.to_string())
        }

        pub fn download_carry_and_shift(&self) -> Result<(Vec<i32>, Vec<i32>), String> {
            let c = self.stream.clone_dtoh(&self.d_carry_state).map_err(|e| e.to_string())?;
            let s = self.stream.clone_dtoh(&self.d_shift_state).map_err(|e| e.to_string())?;
            Ok((c, s))
        }

        pub fn download_into(
            &self,
            model: &mut ButterflyV4Model,
            adam: &mut ButterflyV4AdamState,
        ) -> Result<(), String> {
            let w = self.stream.clone_dtoh(&self.d_weights).map_err(|e| e.to_string())?;
            let m = self.stream.clone_dtoh(&self.d_adam_m).map_err(|e| e.to_string())?;
            let v = self.stream.clone_dtoh(&self.d_adam_v).map_err(|e| e.to_string())?;
            let flat = FlatV4AdamWBuffers {
                cfg: self.cfg,
                weights: w,
                adam_m: m,
                adam_v: v,
                slices: self.slices.clone(),
            };
            flat.unpack_into(model, adam);
            Ok(())
        }

        pub fn eval_records(
            &self,
            flat_tokens: &[u16],
            flat_mask: &[u8],
            rec_offsets: &[u64],
            rec_lens: &[u32],
            reset_on_bos: bool,
        ) -> Result<(Vec<u64>, Vec<u16>), String> {
            let n_recs = rec_lens.len();
            if n_recs == 0 {
                return Ok((Vec::new(), Vec::new()));
            }
            // Each record is its own conversation: its rows come from the same function the serving
            // session uses, so evaluation reads what a served model would read.
            let d_lookback = if self.lb_off != LOOKBACK_ABSENT {
                let mut rows = vec![LOOKBACK_NO_ROW; flat_tokens.len()];
                for (&off, &len) in rec_offsets.iter().zip(rec_lens) {
                    let (off, len) = (off as usize, len as usize);
                    let rec = flat_tokens
                        .get(off..off + len)
                        .ok_or_else(|| "eval record outside the token buffer".to_owned())?;
                    rows[off..off + len]
                        .copy_from_slice(&lookback_rows_for_stream(rec, self.cfg.vocab));
                }
                Some(self.stream.clone_htod(&rows).map_err(|e| e.to_string())?)
            } else {
                None
            };
            let d_toks = self.stream.clone_htod(flat_tokens).map_err(|e| e.to_string())?;
            let d_mask = self.stream.clone_htod(flat_mask).map_err(|e| e.to_string())?;
            let d_offs = self.stream.clone_htod(rec_offsets).map_err(|e| e.to_string())?;
            let d_lens = self.stream.clone_htod(rec_lens).map_err(|e| e.to_string())?;
            let mut d_carry = self
                .stream
                .alloc_zeros::<i32>((n_recs * self.cfg.layers * self.cfg.dim).max(1))
                .map_err(|e| e.to_string())?;
            let mut d_shift = self
                .stream
                .alloc_zeros::<i32>(
                    (n_recs * self.cfg.layers * (SHIFT_MIX_TAPS_V4 - 1) * self.cfg.dim).max(1),
                )
                .map_err(|e| e.to_string())?;
            let mut d_masses = self
                .stream
                .alloc_zeros::<u64>(flat_tokens.len())
                .map_err(|e| e.to_string())?;
            let mut d_greedy = self
                .stream
                .alloc_zeros::<u16>(flat_tokens.len())
                .map_err(|e| e.to_string())?;

            let (loss_code_u8, loss_param) = self.cfg.loss_kind.code();
            let loss_code = u32::from(loss_code_u8);
            let vocab = self.cfg.vocab as u32;
            let dim = self.cfg.dim as u32;
            let stages = dim.trailing_zeros();
            let layers = self.cfg.layers as u32;
            let reglu_branches = self.cfg.reglu_branches as u32;
            let pkm_heads = self.cfg.pkm_heads as u32;
            let sub_keys = self.cfg.pkm_sub_keys as u32;
            let pkm_head_dim = self.cfg.pkm_head_dim() as u32;
            let pkm_key_dim = self.cfg.pkm_key_dim() as u32;
            let reset_u32 = u32::from(reset_on_bos);
            let threads = dim.min(256);

            let cfg = LaunchConfig {
                grid_dim: (n_recs as u32, 1, 1),
                block_dim: (threads, 1, 1),
                shared_mem_bytes: 0,
            };
            let mut b = self.stream.launch_builder(&self.fn_eval);
            b.arg(&self.d_weights);
            b.arg(&self.d_vocab_perm);
            b.arg(&self.d_vocab_inv);
            b.arg(&d_toks);
            b.arg(&d_mask);
            b.arg(d_lookback.as_ref().unwrap_or(&d_toks));
            b.arg(&self.lb_off);
            b.arg(&d_offs);
            b.arg(&d_lens);
            b.arg(&vocab);
            b.arg(&dim);
            b.arg(&stages);
            b.arg(&layers);
            b.arg(&reglu_branches);
            b.arg(&pkm_heads);
            b.arg(&sub_keys);
            b.arg(&pkm_head_dim);
            b.arg(&pkm_key_dim);
            b.arg(&loss_code);
            b.arg(&loss_param);
            b.arg(&reset_u32);
            b.arg(&self.carry_band);
            b.arg(&mut d_carry);
            b.arg(&mut d_shift);
            b.arg(&mut d_masses);
            b.arg(&mut d_greedy);
            #[allow(unsafe_code)]
            unsafe {
                b.launch(cfg).map_err(|e| format!("launch bfy_v4_eval_records: {e}"))?;
            }
            let h_masses = self.stream.clone_dtoh(&d_masses).map_err(|e| e.to_string())?;
            let h_greedy = self.stream.clone_dtoh(&d_greedy).map_err(|e| e.to_string())?;
            Ok((h_masses, h_greedy))
        }
    }
}
