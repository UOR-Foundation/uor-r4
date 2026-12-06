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

/// Which part of the model an AdamW slice belongs to (claude-471): the token embeddings, the
/// output head (readout, centroids, final norm, head projections), trunk layer `i`, or the read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum V4SliceGroup {
    Embeddings,
    Head,
    Layer(usize),
    Read,
    /// The context-row table (claude-508): the last slices of all, never frozen.
    ContextRows,
}

/// Entries per AdamW slice of the context-row table (claude-508): 2^14 rows of 30.
pub const CONTEXT_ROWS_SLICE_LEN: usize = (1 << 14) * 30;

#[derive(Clone, Debug)]
pub struct V4AdamWSliceTable {
    pub offsets: Vec<u64>,
    pub lens: Vec<u64>,
    pub cursors: Vec<u64>,
    pub is_q12: Vec<bool>,
    pub is_sparse: Vec<bool>,
    pub no_wd: Vec<bool>,
    pub is_pkm_key: Vec<bool>,
    pub group: Vec<V4SliceGroup>,
}

impl V4AdamWSliceTable {
    /// `--freeze-below L` (claude-471): the token embeddings and trunk layers `0..L` are frozen;
    /// the head, layers `L..` and the read train. One flag per slice, in slice order.
    pub fn freeze_below_mask(&self, below: usize) -> Vec<bool> {
        self.group
            .iter()
            .map(|g| match g {
                V4SliceGroup::Embeddings => true,
                V4SliceGroup::Layer(i) => *i < below,
                V4SliceGroup::Head | V4SliceGroup::Read | V4SliceGroup::ContextRows => false,
            })
            .collect()
    }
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
        let mut group = Vec::new();
        let mut cur_group = V4SliceGroup::Embeddings;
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
                group.push(cur_group);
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
        cur_group = V4SliceGroup::Head;
        push_slice!(&model.readout_emb, &adam.m_readout_emb, &adam.v_readout_emb, false, true, false, false);
        push_slice!(&model.coarse_centroids, &adam.m_coarse_centroids, &adam.v_coarse_centroids, false, false, true, false);
        push_slice!(&model.final_norm_q12, &adam.m_final_norm, &adam.v_final_norm, true, false, false, false);
        push_lin!(&model.head_proj_coarse, &adam.head_proj_coarse);
        push_lin!(&model.head_proj_fine, &adam.head_proj_fine);

        for (li, (l, la)) in model.layers.iter().zip(&adam.m_layers).enumerate() {
            cur_group = V4SliceGroup::Layer(li);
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
        // The read's slices come last (claude-457), in the order of the CPU AdamW step.
        if let (Some(kv), Some(akv)) = (model.kv.as_ref(), adam.kv.as_ref()) {
            cur_group = V4SliceGroup::Read;
            push_slice!(&kv.norm_q12, &akv.m_norm, &akv.v_norm, true, false, false, false);
            push_lin!(&kv.wq, &akv.wq);
            push_lin!(&kv.wk, &akv.wk);
            push_lin!(&kv.wv, &akv.wv);
            push_slice!(&kv.o_gain_q12, &akv.m_o_gain, &akv.v_o_gain, true, false, true, false);
            // The copy gate (claude-459): `w` then `b`, as the CPU AdamW step orders them.
            if let Some(gate) = kv.copy.as_ref() {
                assert_eq!(akv.m_copy_w.len(), gate.w.len(), "copy-gate moments are not shaped for the gate");
                assert_eq!(akv.m_copy_b.len(), gate.b_q14.len(), "copy-gate moments are not shaped for the gate");
                push_slice!(&gate.w, &akv.m_copy_w, &akv.v_copy_w, false, false, true, false);
                push_slice!(&gate.b_q14, &akv.m_copy_b, &akv.v_copy_b, false, false, true, false);
                // The other three heads' gates (claude-474), each `w` then `b`, after head 0's.
                assert_eq!(akv.copy_x.len(), gate.extra.len(), "copy-gate moments are not shaped for the heads");
                for (x, (mw, vw, mb, vb)) in gate.extra.iter().zip(&akv.copy_x) {
                    push_slice!(&x.w, mw, vw, false, false, true, false);
                    push_slice!(&x.b_q14, mb, vb, false, false, true, false);
                }
            }
        }
        // The trunk attention (claude-485) comes after the read, block by block, in the order of
        // the CPU AdamW step; each block belongs to the group of its trunk layer.
        if let Some(st) = model.attn.as_ref() {
            let ads = adam.attn.as_ref().expect("model has trunk attention but the AdamW state does not");
            assert_eq!(ads.len(), st.blocks.len(), "attention moments are not shaped for the stack");
            for ((b, a), &l) in st.blocks.iter().zip(ads).zip(&st.layers) {
                cur_group = V4SliceGroup::Layer(l);
                push_slice!(&b.norm_q12, &a.m_norm, &a.v_norm, true, false, false, false);
                push_lin!(&b.wq, &a.wq);
                push_lin!(&b.wk, &a.wk);
                push_lin!(&b.wv, &a.wv);
                push_lin!(&b.wo, &a.wo);
                push_slice!(&b.gq_q12, &a.m_gq, &a.v_gq, true, false, false, false);
                push_slice!(&b.gk_q12, &a.m_gk, &a.v_gk, true, false, false, false);
                push_slice!(&b.g_q12, &a.m_g, &a.v_g, true, false, true, false);
            }
        }
        // The context-row table (claude-508) is last, as in the CPU AdamW step: Q15, lazy-sparse,
        // weight decay on. It is cut into `CONTEXT_ROWS_SLICE_LEN` pieces so the update kernel
        // gives it many blocks; consecutive cursors make that the same rounding stream as one slice.
        if model.has_context_rows() {
            assert_eq!(adam.m_context_rows.len(), model.context_rows.len(), "context-row moments are not shaped for the table");
            assert_eq!(adam.v_context_rows.len(), model.context_rows.len(), "context-row moments are not shaped for the table");
            cur_group = V4SliceGroup::ContextRows;
            let mut at = 0usize;
            while at < model.context_rows.len() {
                let to = (at + CONTEXT_ROWS_SLICE_LEN).min(model.context_rows.len());
                push_slice!(&model.context_rows[at..to], &adam.m_context_rows[at..to], &adam.v_context_rows[at..to], false, true, false, false);
                at = to;
            }
        }
        let _ = cursor;
        let _ = cur_group;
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
                group,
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
        if let (Some(kv), Some(akv)) = (model.kv.as_mut(), adam.kv.as_mut()) {
            copy_slice(&mut cur, &mut kv.norm_q12, &mut akv.m_norm, &mut akv.v_norm);
            copy_lin(&mut cur, &mut kv.wq, &mut akv.wq);
            copy_lin(&mut cur, &mut kv.wk, &mut akv.wk);
            copy_lin(&mut cur, &mut kv.wv, &mut akv.wv);
            copy_slice(&mut cur, &mut kv.o_gain_q12, &mut akv.m_o_gain, &mut akv.v_o_gain);
            if let Some(gate) = kv.copy.as_mut() {
                copy_slice(&mut cur, &mut gate.w, &mut akv.m_copy_w, &mut akv.v_copy_w);
                copy_slice(&mut cur, &mut gate.b_q14, &mut akv.m_copy_b, &mut akv.v_copy_b);
                for (x, (mw, vw, mb, vb)) in gate.extra.iter_mut().zip(akv.copy_x.iter_mut()) {
                    copy_slice(&mut cur, &mut x.w, mw, vw);
                    copy_slice(&mut cur, &mut x.b_q14, mb, vb);
                }
            }
        }
        if let (Some(st), Some(ads)) = (model.attn.as_mut(), adam.attn.as_mut()) {
            for (b, a) in st.blocks.iter_mut().zip(ads.iter_mut()) {
                copy_slice(&mut cur, &mut b.norm_q12, &mut a.m_norm, &mut a.v_norm);
                copy_lin(&mut cur, &mut b.wq, &mut a.wq);
                copy_lin(&mut cur, &mut b.wk, &mut a.wk);
                copy_lin(&mut cur, &mut b.wv, &mut a.wv);
                copy_lin(&mut cur, &mut b.wo, &mut a.wo);
                copy_slice(&mut cur, &mut b.gq_q12, &mut a.m_gq, &mut a.v_gq);
                copy_slice(&mut cur, &mut b.gk_q12, &mut a.m_gk, &mut a.v_gk);
                copy_slice(&mut cur, &mut b.g_q12, &mut a.m_g, &mut a.v_g);
            }
        }
        if model.has_context_rows() {
            copy_slice(&mut cur, &mut model.context_rows, &mut adam.m_context_rows, &mut adam.v_context_rows);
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
        let mut kv_len = 0usize;
        if let Some(gkv) = grad.g_kv.as_ref() {
            let before = out.len();
            out.extend_from_slice(&gkv.norm);
            push_lin_g(&mut out, &gkv.wq);
            push_lin_g(&mut out, &gkv.wk);
            push_lin_g(&mut out, &gkv.wv);
            out.extend_from_slice(&gkv.o_gain);
            out.extend_from_slice(&gkv.copy_w);
            out.extend_from_slice(&gkv.copy_b);
            for (w, b) in gkv.copy_w_x.iter().zip(&gkv.copy_b_x) {
                out.extend_from_slice(w);
                out.extend_from_slice(b);
            }
            kv_len = out.len() - before;
        }
        let mut attn_len = 0usize;
        if let Some(gs) = grad.g_attn.as_ref() {
            let before = out.len();
            for g in gs {
                out.extend_from_slice(&g.norm);
                push_lin_g(&mut out, &g.wq);
                push_lin_g(&mut out, &g.wk);
                push_lin_g(&mut out, &g.wv);
                push_lin_g(&mut out, &g.wo);
                out.extend_from_slice(&g.gq);
                out.extend_from_slice(&g.gk);
                out.extend_from_slice(&g.g);
            }
            attn_len = out.len() - before;
        }
        let ctx_len = if model.has_context_rows() {
            assert_eq!(grad.g_context_rows.len(), model.context_rows.len(), "gradient is not shaped for the context-row table");
            out.extend_from_slice(&grad.g_context_rows);
            model.context_rows.len()
        } else {
            0
        };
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
        assert_eq!(out.len(), top + model.cfg.layers * layer_sz + kv_len + attn_len + ctx_len);
        out
    }
}

#[cfg(feature = "cuda")]
pub mod gpu {
    use super::*;
    use uor_r4_native_vector::butterfly_context_rows::{
        ContextRowHistory, CONTEXT_ROWS_NONE, CONTEXT_ROWS_PER_POSITION,
    };
    use uor_r4_native_vector::butterfly_kvread::{KV_KEY_DIM, KV_TOP_K};
    use cudarc::driver::{
        CudaContext, CudaFunction, CudaSlice, CudaStream, LaunchConfig, Ptx, PushKernelArg,
    };
    use std::sync::Arc;

    pub const INT_V4_CUBIN_BYTES: &[u8] = include_bytes!(env!("BFY_V4_INT_CUBIN"));

    /// Mirror of `kv_ws32_len` in the kernel source (claude-457); `heads` is 1 or 4 (claude-474).
    pub fn kv_ws32_len(max_seq: usize, dim: usize, keep: bool, heads: usize) -> usize {
        let steps = if keep { max_seq } else { 1 };
        max_seq * KV_KEY_DIM * heads + max_seq * dim + KV_KEY_DIM * heads + 2 * max_seq + 9 * steps * dim
            + 2 * max_seq * KV_TOP_K * heads + 2 * max_seq * heads + 5 * dim
            + max_seq + max_seq * heads + 2 * 64 + 2 * 64 * heads
            + 2 * max_seq * KV_TOP_K * heads + max_seq * heads + 2 * KV_TOP_K * heads + heads
    }

    /// Mirror of `kv_ws64_len` in the kernel source.
    pub fn kv_ws64_len(max_seq: usize, dim: usize, keep: bool, heads: usize) -> usize {
        (if keep { max_seq * KV_KEY_DIM * heads + max_seq * dim + max_seq } else { max_seq }) + KV_TOP_K
            + max_seq * heads * (2 + KV_TOP_K)
    }

    /// Mirrors of the attention layout helpers in the kernel source (claude-485).
    pub const ATTN_ENTRY: usize = 512;
    pub const ATTN_PICK_STEP: usize = 4 * 25;
    pub const ATTN_SCR64: usize = 80;
    pub fn attn_scr32_len(dim: usize) -> usize {
        18 * dim + 4 * 256 + 4 * 512 + ATTN_PICK_STEP
    }
    pub fn attn_state_len(n_blocks: usize, ring_bits: u32) -> usize {
        2 + (n_blocks << ring_bits) * ATTN_ENTRY
    }
    pub fn attn_ws32_len(dim: usize, n_blocks: usize, max_seq: usize) -> usize {
        attn_scr32_len(dim) + n_blocks * max_seq * ATTN_PICK_STEP
    }
    pub fn attn_ws64_len(n_blocks: usize, max_seq: usize) -> usize {
        ATTN_SCR64 + 2 * n_blocks * max_seq * 256
    }
    /// Smallest `b` with `2^b >= n` (`n >= 1`).
    pub fn ceil_log2(n: usize) -> u32 {
        n.max(1).next_power_of_two().trailing_zeros()
    }

    /// Offset of `picked[max_seq * heads][8]` inside one record's int32 workspace;
    /// `p[max_seq * heads][8]` and `nsel[max_seq * heads]` follow it (rows `t * heads + h`).
    pub fn kv_ws32_picked_off(max_seq: usize, dim: usize, keep: bool, heads: usize) -> usize {
        let steps = if keep { max_seq } else { 1 };
        max_seq * KV_KEY_DIM * heads + max_seq * dim + KV_KEY_DIM * heads + 2 * max_seq + 9 * steps * dim
    }

    /// The read choices of every evaluated position: `picked` and `p` are
    /// `[record][position][head][KV_TOP_K]` with `-1` and `0` past `nsel`; `nsel` and `g` are
    /// `[record][position][head]` (claude-474; one head drops the head axis).
    pub struct KvEvalReads {
        pub max_seq: usize,
        pub heads: usize,
        pub picked: Vec<i32>,
        pub p: Vec<i32>,
        pub nsel: Vec<i32>,
        /// The copy gate of every position, `[record][position]` (claude-459); empty without one.
        pub g: Vec<i32>,
    }

    /// Gate 1 of claude-504: fills the Givens table on the GPU for all 65,536 int16 shears and
    /// compares each entry with the CPU reference. Returns (beta mismatches, dbeta mismatches).
    pub fn givens_table_exhaustive_check() -> Result<(u64, u64), String> {
        use uor_r4_native_vector::butterfly_rotor::{givens_beta_q15, givens_dbeta_dalpha_q15};
        let ctx = CudaContext::new(0).map_err(|e| format!("CUDA init failed: {e}"))?;
        let stream = ctx.default_stream();
        let module = ctx
            .load_module(Ptx::from_binary(INT_V4_CUBIN_BYTES.to_vec()))
            .map_err(|e| format!("AOT v4 int cubin load failed: {e}"))?;
        let f = module
            .load_function("bfy_v4_givens_table_kernel")
            .map_err(|e| format!("load bfy_v4_givens_table_kernel: {e}"))?;
        let alphas: Vec<i16> = (i16::MIN..=i16::MAX).collect();
        let n = alphas.len() as u64;
        let d_w = stream.clone_htod(&alphas).map_err(|e| e.to_string())?;
        let mut d_b = stream.alloc_zeros::<i16>(alphas.len()).map_err(|e| e.to_string())?;
        let mut d_d = stream.alloc_zeros::<i32>(alphas.len()).map_err(|e| e.to_string())?;
        let cfg = LaunchConfig { grid_dim: (256, 1, 1), block_dim: (256, 1, 1), shared_mem_bytes: 0 };
        let mut b = stream.launch_builder(&f);
        b.arg(&d_w);
        b.arg(&n);
        b.arg(&mut d_b);
        b.arg(&mut d_d);
        #[allow(unsafe_code)]
        unsafe {
            b.launch(cfg).map_err(|e| format!("launch bfy_v4_givens_table: {e}"))?;
        }
        let hb = stream.clone_dtoh(&d_b).map_err(|e| e.to_string())?;
        let hd = stream.clone_dtoh(&d_d).map_err(|e| e.to_string())?;
        let mut bad_b = 0u64;
        let mut bad_d = 0u64;
        for (k, &a) in alphas.iter().enumerate() {
            if i32::from(hb[k]) != givens_beta_q15(i32::from(a)) {
                bad_b += 1;
            }
            if hd[k] != givens_dbeta_dalpha_q15(i32::from(a)) {
                bad_d += 1;
            }
        }
        Ok((bad_b, bad_d))
    }

    pub struct CudaV4ButterflyEngine {
        #[allow(dead_code)]
        pub ctx: Arc<CudaContext>,
        pub stream: Arc<CudaStream>,
        pub fn_fwd_bwd: CudaFunction,
        pub fn_adamw: CudaFunction,
        pub fn_eval: CudaFunction,
        /// Givens beta table fill and staleness check (claude-504).
        pub fn_givens: CudaFunction,
        pub fn_givens_check: CudaFunction,
        pub cfg: ButterflyV4Config,
        /// Packed carry band shifts of the model this engine was built from.
        pub carry_band: u32,
        pub d_weights: CudaSlice<i16>,
        /// `beta(alpha)` and `dbeta/dalpha` of every flat weight, refreshed after every write of `d_weights`.
        pub d_beta_tab: CudaSlice<i16>,
        pub d_dbeta_tab: CudaSlice<i32>,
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
        /// 1 when the model carries the in-context read; bits 2, 4, 8, 16 are the copy pointer,
        /// the advancing copy, the trunk route and the four-head read (claude-474).
        pub kv_on: u32,
        /// Read heads, 1 or 4.
        pub kv_heads: usize,
        /// Offset of the read in the flat weights and grads.
        pub kv_off: u64,
        pub d_kv_ws32: CudaSlice<i32>,
        pub d_kv_ws64: CudaSlice<i64>,
        /// Bit `l` set: trunk layer `l` carries attention (claude-485); 0 without it.
        pub attn_mask: u32,
        /// Offset of the attention stack in the flat weights and grads.
        pub attn_off: u64,
        /// Attention blocks in the stack.
        pub attn_blocks: usize,
        /// log2 of each training ring: holds `ATTN_WINDOW + max_seq_len` entries.
        pub attn_ring_bits: u32,
        /// Persistent rings and headers, one per stream (carried like `carry_state`).
        pub d_attn_state: CudaSlice<i32>,
        pub d_attn_ws32: CudaSlice<i32>,
        pub d_attn_ws64: CudaSlice<i64>,
        /// 1 when the model has the context-row table (claude-508).
        pub ctx_on: u32,
        /// Offset of the table in the flat weights and grads (it is the last block).
        pub ctx_off: u64,
        /// The last tokens of each stream's current record, carried like `carry_state`.
        pub ctx_hist: Vec<ContextRowHistory>,
        pub max_batch: usize,
        pub max_seq_len: usize,
        pub slices: V4AdamWSliceTable,
        /// One flag per AdamW slice: a frozen slice gets rate 0 (claude-471, `--freeze-below`).
        pub slice_frozen: Vec<bool>,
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
            let fn_givens = module
                .load_function("bfy_v4_givens_table_kernel")
                .map_err(|e| format!("load bfy_v4_givens_table_kernel: {e}"))?;
            let fn_givens_check = module
                .load_function("bfy_v4_givens_table_check_kernel")
                .map_err(|e| format!("load bfy_v4_givens_table_check_kernel: {e}"))?;

            let flat = FlatV4AdamWBuffers::pack(model, adam);
            let n_params = flat.weights.len();
            let d_weights = stream.clone_htod(&flat.weights).map_err(|e| e.to_string())?;
            let d_beta_tab = stream.alloc_zeros::<i16>(n_params).map_err(|e| e.to_string())?;
            let d_dbeta_tab = stream.alloc_zeros::<i32>(n_params).map_err(|e| e.to_string())?;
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
            // 1 = the read (claude-457); 3 = the read with its copy pointer (claude-459);
            // 7 = with the advancing copy (claude-463, mirrored by claude-464).
            let kv_on = match model.kv.as_ref() {
                None => 0u32,
                Some(k) => match k.copy.as_ref() {
                    Some(g) if g.advance => 7u32,
                    Some(_) => 3u32,
                    None => 1u32,
                },
            };
            let kv_heads = model.kv.as_ref().and_then(|k| k.copy.as_ref()).map_or(1, |g| g.heads());
            let kv_on = if kv_heads == 4 { kv_on | 16 } else { kv_on };
            let attn_params = model.attn.as_ref().map_or(0, |a| a.param_count());
            // The context-row table (claude-508) is the last block; the read and the attention
            // stack end where it starts.
            let ctx_len = model.context_rows.len();
            let ctx_on = if model.has_context_rows() && model.context_rows_state { 2 } else { u32::from(model.has_context_rows()) };
            let ctx_off = (model.param_count() - ctx_len) as u64;
            if ctx_on != 0 && adam.m_context_rows.len() != ctx_len {
                return Err("model has the context-row table but the AdamW state does not".to_string());
            }
            let kv_off = (model.param_count() - ctx_len - attn_params - model.kv.as_ref().map_or(0, |k| k.param_count())) as u64;
            let attn_off = (model.param_count() - ctx_len - attn_params) as u64;
            let (attn_mask, attn_blocks) = match model.attn.as_ref() {
                None => (0u32, 0usize),
                Some(st) => {
                    if model.cfg.layers > 32 {
                        return Err("trunk attention on the GPU needs at most 32 layers".to_string());
                    }
                    if adam.attn.is_none() {
                        return Err("model has trunk attention but the AdamW state does not".to_string());
                    }
                    // The kernel finds block i at the i-th set bit, so the layers must be
                    // strictly increasing and inside the trunk, one block each.
                    uor_r4_native_vector::butterfly_attn::TrunkAttnStack::check_layers(
                        &st.layers,
                        model.cfg.layers,
                    )
                    .map_err(|e| e.to_string())?;
                    if st.blocks.len() != st.layers.len() {
                        return Err("trunk attention blocks do not match its layers".to_string());
                    }
                    (st.layers.iter().fold(0u32, |m, &l| m | (1u32 << l)), st.blocks.len())
                }
            };
            let attn_ring_bits = ceil_log2(512 + max_seq_len);
            let (a_st, a32, a64) = if attn_mask != 0 {
                (
                    max_batch * attn_state_len(attn_blocks, attn_ring_bits),
                    max_batch * attn_ws32_len(model.cfg.dim, attn_blocks, max_seq_len),
                    max_batch * attn_ws64_len(attn_blocks, max_seq_len),
                )
            } else {
                (1, 1, 1)
            };
            let d_attn_state = stream.alloc_zeros::<i32>(a_st).map_err(|e| e.to_string())?;
            let d_attn_ws32 = stream.alloc_zeros::<i32>(a32).map_err(|e| e.to_string())?;
            let d_attn_ws64 = stream.alloc_zeros::<i64>(a64).map_err(|e| e.to_string())?;
            if kv_on != 0 && adam.kv.is_none() {
                return Err("model has the read but the AdamW state does not".to_string());
            }
            let (kv32, kv64) = if kv_on != 0 {
                (
                    max_batch * kv_ws32_len(max_seq_len, model.cfg.dim, true, kv_heads),
                    max_batch * kv_ws64_len(max_seq_len, model.cfg.dim, true, kv_heads),
                )
            } else {
                (1, 1)
            };
            let d_kv_ws32 = stream.alloc_zeros::<i32>(kv32).map_err(|e| e.to_string())?;
            let d_kv_ws64 = stream.alloc_zeros::<i64>(kv64).map_err(|e| e.to_string())?;

            let mut engine = Self {
                ctx,
                stream,
                fn_fwd_bwd,
                fn_adamw,
                fn_eval,
                fn_givens,
                fn_givens_check,
                cfg: model.cfg,
                carry_band,
                d_weights,
                d_beta_tab,
                d_dbeta_tab,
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
                kv_on,
                kv_heads,
                kv_off,
                d_kv_ws32,
                d_kv_ws64,
                attn_mask,
                attn_off,
                attn_blocks,
                attn_ring_bits,
                d_attn_state,
                d_attn_ws32,
                d_attn_ws64,
                ctx_on,
                ctx_off,
                ctx_hist: vec![ContextRowHistory::new(); max_batch],
                max_batch,
                max_seq_len,
                slice_frozen: vec![false; flat.slices.offsets.len()],
                slices: flat.slices,
            };
            engine.refresh_givens_table()?;
            engine.stream.synchronize().map_err(|e| e.to_string())?;
            Ok(engine)
        }

        /// Fills the Givens beta table from `d_weights` (claude-504). Called after the upload and after
        /// every AdamW step, on this engine's one stream, so the next launch reads current entries.
        pub fn refresh_givens_table(&mut self) -> Result<(), String> {
            let n = self.d_weights.len() as u64;
            let cfg = LaunchConfig { grid_dim: (1024, 1, 1), block_dim: (256, 1, 1), shared_mem_bytes: 0 };
            let mut b = self.stream.launch_builder(&self.fn_givens);
            b.arg(&self.d_weights);
            b.arg(&n);
            b.arg(&mut self.d_beta_tab);
            b.arg(&mut self.d_dbeta_tab);
            #[allow(unsafe_code)]
            unsafe {
                b.launch(cfg).map_err(|e| format!("launch bfy_v4_givens_table: {e}"))?;
            }
            Ok(())
        }

        /// Number of weight indices whose table entry differs from a fresh computation (0 when current).
        pub fn givens_table_stale_count(&self) -> Result<u64, String> {
            let n = self.d_weights.len() as u64;
            let mut d_stale = self.stream.alloc_zeros::<u64>(1).map_err(|e| e.to_string())?;
            let cfg = LaunchConfig { grid_dim: (1024, 1, 1), block_dim: (256, 1, 1), shared_mem_bytes: 0 };
            let mut b = self.stream.launch_builder(&self.fn_givens_check);
            b.arg(&self.d_weights);
            b.arg(&n);
            b.arg(&self.d_beta_tab);
            b.arg(&self.d_dbeta_tab);
            b.arg(&mut d_stale);
            #[allow(unsafe_code)]
            unsafe {
                b.launch(cfg).map_err(|e| format!("launch bfy_v4_givens_table_check: {e}"))?;
            }
            let h = self.stream.clone_dtoh(&d_stale).map_err(|e| e.to_string())?;
            Ok(h[0])
        }

        /// Route the read's query and key gradient into the trunk (claude-467, `kv_on & 8`);
        /// the CPU mirror is `KvReadGrad::trunk`. Forward and replay ignore the bit.
        pub fn set_kv_trunk_grad(&mut self, on: bool) -> Result<(), String> {
            if self.kv_on == 0 {
                return Err("the trunk route needs the read".to_string());
            }
            if on {
                self.kv_on |= 8;
            } else {
                self.kv_on &= !8;
            }
            Ok(())
        }

        /// Freeze AdamW slices (claude-471): a frozen slice gets rate 0, and the kernel then leaves
        /// its weights and moments untouched. One flag per slice, in slice order.
        pub fn set_frozen_slices(&mut self, mask: Vec<bool>) -> Result<(), String> {
            if mask.len() != self.slices.offsets.len() {
                return Err(format!(
                    "freeze mask has {} flags for {} slices",
                    mask.len(),
                    self.slices.offsets.len()
                ));
            }
            self.slice_frozen = mask;
            Ok(())
        }

        pub fn zero_grads(&mut self) -> Result<(), String> {
            self.stream.memset_zeros(&mut self.d_grads).map_err(|e| e.to_string())
        }

        pub fn reset_stream_states(&mut self) -> Result<(), String> {
            for h in &mut self.ctx_hist {
                h.reset();
            }
            self.stream.memset_zeros(&mut self.d_carry_state).map_err(|e| e.to_string())?;
            self.stream.memset_zeros(&mut self.d_attn_state).map_err(|e| e.to_string())?;
            self.stream.memset_zeros(&mut self.d_shift_state).map_err(|e| e.to_string())
        }

        #[allow(clippy::too_many_arguments)]
        pub fn accumulate_batch(
            &mut self,
            batch_tokens: &[u16],
            batch_mask: &[u8],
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
            let d_mask = self.stream.clone_htod(batch_mask).map_err(|e| e.to_string())?;
            let d_lens = self.stream.clone_htod(batch_lens).map_err(|e| e.to_string())?;
            let mut d_loss = self.stream.alloc_zeros::<u64>(batch_size).map_err(|e| e.to_string())?;
            let mut d_sup = self.stream.alloc_zeros::<u64>(batch_size).map_err(|e| e.to_string())?;
            // Context rows (claude-508): stream `b`'s history observes this call's input tokens
            // (every token but the last, which is a target only) and carries over to the next
            // call, exactly as its carry does. A start token clears it inside `observe`.
            let mut h_ctx = vec![CONTEXT_ROWS_NONE; if self.ctx_on != 0 { batch_size * stride_tok * CONTEXT_ROWS_PER_POSITION } else { 1 }];
            if self.ctx_on == 1 {
                if batch_tokens.len() < batch_size * stride_tok {
                    return Err("batch_tokens shorter than batch_size * stride_tok".to_string());
                }
                for (bi, (&len, hist)) in batch_lens.iter().zip(self.ctx_hist.iter_mut()).enumerate() {
                    let len = len as usize;
                    if len < 2 {
                        continue;
                    }
                    if len > stride_tok {
                        return Err("sequence longer than stride_tok".to_string());
                    }
                    for t in 0..len - 1 {
                        let rows = hist.observe(batch_tokens[bi * stride_tok + t]);
                        let at = (bi * stride_tok + t) * CONTEXT_ROWS_PER_POSITION;
                        h_ctx[at..at + CONTEXT_ROWS_PER_POSITION].copy_from_slice(&rows);
                    }
                }
            }
            let d_ctx = self.stream.clone_htod(&h_ctx).map_err(|e| e.to_string())?;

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
            b.arg(&self.kv_on);
            b.arg(&self.kv_off);
            b.arg(&mut self.d_kv_ws32);
            b.arg(&mut self.d_kv_ws64);
            b.arg(&self.attn_mask);
            b.arg(&self.attn_off);
            b.arg(&self.attn_ring_bits);
            b.arg(&mut self.d_attn_state);
            b.arg(&mut self.d_attn_ws32);
            b.arg(&mut self.d_attn_ws64);
            b.arg(&self.ctx_on);
            b.arg(&self.ctx_off);
            b.arg(&d_ctx);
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
                let lr = if self.slice_frozen[i] {
                    0
                } else if self.slices.is_pkm_key[i] && !learn_pkm_keys {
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
            self.refresh_givens_table()?;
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
            let (m, g, _) =
                self.eval_records_with_reads(flat_tokens, flat_mask, rec_offsets, rec_lens, reset_on_bos)?;
            Ok((m, g))
        }

        /// [`Self::eval_records`] plus the read choices of every position (claude-457).
        pub fn eval_records_with_reads(
            &self,
            flat_tokens: &[u16],
            flat_mask: &[u8],
            rec_offsets: &[u64],
            rec_lens: &[u32],
            reset_on_bos: bool,
        ) -> Result<(Vec<u64>, Vec<u16>, KvEvalReads), String> {
            let n_recs = rec_lens.len();
            let kv_max_seq = rec_lens.iter().map(|&l| (l as usize).saturating_sub(1)).max().unwrap_or(0).max(1);
            let hn = self.kv_heads;
            let empty_reads = KvEvalReads { max_seq: kv_max_seq, heads: hn, picked: Vec::new(), p: Vec::new(), nsel: Vec::new(), g: Vec::new() };
            if n_recs == 0 {
                return Ok((Vec::new(), Vec::new(), empty_reads));
            }
            let dim_us = self.cfg.dim;
            let (kv32, kv64) = if self.kv_on != 0 {
                (
                    n_recs * kv_ws32_len(kv_max_seq, dim_us, false, hn),
                    n_recs * kv_ws64_len(kv_max_seq, dim_us, false, hn),
                )
            } else {
                (1, 1)
            };
            let mut d_kv32 = self.stream.alloc_zeros::<i32>(kv32).map_err(|e| e.to_string())?;
            let mut d_kv64 = self.stream.alloc_zeros::<i64>(kv64).map_err(|e| e.to_string())?;
            let kv_max_u32 = kv_max_seq as u32;
            // Attention (claude-485): a fresh ring per record, big enough for its window.
            let eval_ring_bits = ceil_log2(kv_max_seq.min(512));
            let (e32, e64) = if self.attn_mask != 0 {
                (
                    n_recs * (attn_scr32_len(dim_us) + (self.attn_blocks << eval_ring_bits) * ATTN_ENTRY),
                    n_recs * ATTN_SCR64,
                )
            } else {
                (1, 1)
            };
            let mut d_attn32 = self.stream.alloc_zeros::<i32>(e32).map_err(|e| e.to_string())?;
            let mut d_attn64 = self.stream.alloc_zeros::<i64>(e64).map_err(|e| e.to_string())?;
            // Context rows (claude-508): every record is read from a fresh history, as a new
            // serving session reads it.
            let mut h_ctx = vec![CONTEXT_ROWS_NONE; if self.ctx_on != 0 { flat_tokens.len() * CONTEXT_ROWS_PER_POSITION } else { 1 }];
            if self.ctx_on == 1 {
                for (&off, &len) in rec_offsets.iter().zip(rec_lens) {
                    let (off, len) = (off as usize, len as usize);
                    let rec = flat_tokens.get(off..off + len).ok_or("record outside flat_tokens")?;
                    let mut hist = ContextRowHistory::new();
                    for (t, &tok) in rec.iter().enumerate() {
                        let at = (off + t) * CONTEXT_ROWS_PER_POSITION;
                        h_ctx[at..at + CONTEXT_ROWS_PER_POSITION].copy_from_slice(&hist.observe(tok));
                    }
                }
            }
            let d_ctx = self.stream.clone_htod(&h_ctx).map_err(|e| e.to_string())?;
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
            b.arg(&self.kv_on);
            b.arg(&self.kv_off);
            b.arg(&kv_max_u32);
            b.arg(&mut d_kv32);
            b.arg(&mut d_kv64);
            b.arg(&self.attn_mask);
            b.arg(&self.attn_off);
            b.arg(&eval_ring_bits);
            b.arg(&mut d_attn32);
            b.arg(&mut d_attn64);
            b.arg(&self.ctx_on);
            b.arg(&self.ctx_off);
            b.arg(&d_ctx);
            #[allow(unsafe_code)]
            unsafe {
                b.launch(cfg).map_err(|e| format!("launch bfy_v4_eval_records: {e}"))?;
            }
            let h_masses = self.stream.clone_dtoh(&d_masses).map_err(|e| e.to_string())?;
            let h_greedy = self.stream.clone_dtoh(&d_greedy).map_err(|e| e.to_string())?;
            let mut reads = empty_reads;
            if self.kv_on != 0 {
                let ws = self.stream.clone_dtoh(&d_kv32).map_err(|e| e.to_string())?;
                let rec_len = kv_ws32_len(kv_max_seq, dim_us, false, hn);
                let off = kv_ws32_picked_off(kv_max_seq, dim_us, false, hn);
                let pk = kv_max_seq * hn * KV_TOP_K;
                let sn = kv_max_seq * hn;
                for r in 0..n_recs {
                    let base = r * rec_len + off;
                    reads.picked.extend_from_slice(&ws[base..base + pk]);
                    reads.p.extend_from_slice(&ws[base + pk..base + 2 * pk]);
                    reads.nsel.extend_from_slice(&ws[base + 2 * pk..base + 2 * pk + sn]);
                    if self.kv_on & 2 != 0 {
                        // `support[max_seq * heads]`, five `[dim]` scratch rows and `tok[max_seq]`
                        // lie between `nsel` and `g` (the kernel's `kv_seq_ws`).
                        let g0 = base + 2 * pk + 2 * sn + 5 * dim_us + kv_max_seq;
                        reads.g.extend_from_slice(&ws[g0..g0 + sn]);
                    }
                }
            }
            Ok((h_masses, h_greedy, reads))
        }
    }
}

#[cfg(test)]
mod context_row_layout_tests {
    //! claude-508: the context-row table is the last block of the flat layout, cut into slices
    //! whose cursors continue as one slice's would, and it survives pack and unpack.
    use super::*;
    use uor_r4_native_vector::butterfly_rotor::LossKind;

    fn model() -> ButterflyV4Model {
        let mut m = ButterflyV4Model::new(ButterflyV4Config {
            vocab: HIER_VOCAB,
            dim: 32,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261128,
        })
        .unwrap();
        m.enable_context_rows();
        for (i, v) in m.context_rows.iter_mut().enumerate() {
            *v = (i % 251) as i16 - 125;
        }
        m
    }

    #[test]
    fn table_is_the_last_block_with_one_continuous_cursor() {
        let m = model();
        let mut plain = m.clone();
        plain.context_rows.clear();
        let a = ButterflyV4AdamState::zeros_for(&m);
        let flat = FlatV4AdamWBuffers::pack(&m, &a);
        let flat_plain = FlatV4AdamWBuffers::pack(&plain, &ButterflyV4AdamState::zeros_for(&plain));
        let n = m.context_rows.len();
        let off = flat.weights.len() - n;
        assert_eq!(off, flat_plain.weights.len());
        assert_eq!(&flat.weights[..off], &flat_plain.weights[..]);
        assert_eq!(&flat.weights[off..], &m.context_rows[..]);
        // Every slice before the table is the plain model's slice.
        let k = flat_plain.slices.offsets.len();
        assert_eq!(&flat.slices.offsets[..k], &flat_plain.slices.offsets[..]);
        assert_eq!(&flat.slices.cursors[..k], &flat_plain.slices.cursors[..]);
        // The table's slices tile it, and each cursor is the first cursor plus the distance.
        let (c0, mut at) = (flat.slices.cursors[k], off as u64);
        for i in k..flat.slices.offsets.len() {
            assert_eq!(flat.slices.group[i], V4SliceGroup::ContextRows);
            assert_eq!(flat.slices.offsets[i], at);
            assert_eq!(flat.slices.cursors[i], c0 + (at - off as u64));
            assert!(flat.slices.is_sparse[i] && !flat.slices.is_q12[i] && !flat.slices.no_wd[i]);
            assert!(flat.slices.lens[i] as usize <= CONTEXT_ROWS_SLICE_LEN);
            at += flat.slices.lens[i];
        }
        assert_eq!(at as usize, flat.weights.len());
        assert_eq!(c0, flat_plain.slices.cursors[k - 1] + flat_plain.slices.lens[k - 1]);
        assert!(!flat.slices.freeze_below_mask(2)[k]);

        let mut back = m.clone();
        back.context_rows.fill(0);
        let mut a_back = a.clone();
        flat.unpack_into(&mut back, &mut a_back);
        assert_eq!(back, m);

        let mut g = ButterflyV4Grad::zeros_for(&m);
        g.g_context_rows[7] = -5;
        let gflat = FlatV4AdamWBuffers::pack_grad(&m, &g);
        assert_eq!(gflat.len(), flat.weights.len());
        assert_eq!(gflat[off + 7], -5);
    }
}
