use super::*;

const STOCK_SOURCE: &str = "d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181";
const EVAL: &str = "extern \"C\" __global__ void bfy_v4_eval_records_kernel(";
const TRAIN: &str = "extern \"C\" __global__ void bfy_v4_batch_fwd_bwd_kernel(";

fn replace_once(source: &mut String, anchor: &str, replacement: &str) -> Result<()> {
    require(
        source.matches(anchor).count() == 1,
        "stock CUDA anchor changed",
    )?;
    *source = source.replacen(anchor, replacement, 1);
    Ok(())
}

pub fn generate(stock: &str, output: &str) -> Result<()> {
    let source = pinned_bytes(stock, STOCK_SOURCE)?;
    let source = std::str::from_utf8(&source)?;
    let (operators, _) = source
        .split_once(TRAIN)
        .ok_or("stock training boundary missing")?;
    let (_, evaluator) = source.split_once(EVAL).ok_or("stock evaluator missing")?;
    let mut operators = operators.to_owned();
    let mut evaluator = evaluator.to_owned();

    replace_once(
        &mut operators,
        "    int32_t* pkm_out\n",
        "    int32_t* pkm_out,\n    int32_t* s_raw_scores,\n    int32_t* trace\n",
    )?;
    replace_once(
        &mut operators,
        "            s_weights_q15\n        );",
        r#"            s_weights_q15,
            nullptr,
            nullptr,
            s_raw_scores
        );
        if (trace != nullptr && tid < PKM_TOP_K) {
            trace[mh * 3U * PKM_TOP_K + tid] = (int32_t)s_slots[tid];
            trace[mh * 3U * PKM_TOP_K + PKM_TOP_K + tid] = s_raw_scores[tid];
            trace[mh * 3U * PKM_TOP_K + 2U * PKM_TOP_K + tid] = s_weights_q15[tid];
        }"#,
    )?;
    replace_once(
        &mut evaluator,
        "uint16_t* __restrict__ out_greedy_tok\n",
        "uint16_t* __restrict__ out_greedy_tok,\n    int32_t* __restrict__ out_route,\n    int32_t* __restrict__ out_tail\n",
    )?;
    replace_once(
        &mut evaluator,
        "    __shared__ int32_t s_pkm_w[PKM_TOP_K];",
        "    __shared__ int32_t s_pkm_w[PKM_TOP_K];\n    __shared__ int32_t s_pkm_raw[PKM_TOP_K];",
    )?;
    replace_once(
        &mut evaluator,
        "            block_mhpkm_read_v4(",
        r#"            const uint32_t route_width = pkm_heads * 3U * PKM_TOP_K;
            const bool observe = mask[t + 1U] != 0U;
            const bool tail = observe && l + 1U == layers;
            int32_t* trace = observe ? out_route + ((size_t)r_idx * layers + l) * route_width : nullptr;
            int32_t* words = out_tail + (size_t)r_idx * 7U * dim;
            if (tail) {
                for (uint32_t d = tid; d < dim; d += bdim) {
                    words[d] = s_buf1[d];          // query n2
                    words[dim + d] = s_buf6[d];    // post-rotor residual
                    words[2U * dim + d] = s_buf5[d]; // ReGLU residual
                }
            }
            block_mhpkm_read_v4("#,
    )?;
    replace_once(
        &mut evaluator,
        "                s_buf4\n            );\n            for (uint32_t d = tid; d < dim; d += bdim) {\n                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);\n            }",
        r#"                s_buf4,
                s_pkm_raw,
                trace
            );
            for (uint32_t d = tid; d < dim; d += bdim) {
                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);
                if (tail) {
                    words[3U * dim + d] = s_buf4[d];
                    words[4U * dim + d] = s_x[d];
                }
            }"#,
    )?;
    replace_once(
        &mut evaluator,
        "            block_head_dots_64(s_buf2, coarse_centroids, s_c_scores, dim, stages);",
        r#"            int32_t* words = out_tail + (size_t)r_idx * 7U * dim;
            for (uint32_t d = tid; d < dim; d += bdim) {
                words[5U * dim + d] = s_buf2[d];
                words[6U * dim + d] = s_buf3[d];
            }
            block_head_dots_64(s_buf2, coarse_centroids, s_c_scores, dim, stages);"#,
    )?;
    let mut file = new_file(output)?;
    write!(
        file,
        "{operators}extern \"C\" __global__ void bfy_v4_tail_pkm_records_kernel({evaluator}"
    )?;
    file.sync_all()?;
    Ok(())
}
