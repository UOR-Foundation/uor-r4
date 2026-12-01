use super::*;

const SOURCE_PIN: &str = "ed9a17640948e0d5e96aafe13a1d82650dc266a7dc9d56d5fc23c160fbcb0d69";

fn replace_once(text: &str, old: &str, new: &str) -> Result<String> {
    require(
        text.matches(old).count() == 1,
        "observer insertion point changed",
    )?;
    Ok(text.replacen(old, new, 1))
}

pub(super) fn generate(stock: &str, output: &str) -> Result<()> {
    let bytes = pinned_bytes(stock, SOURCE_PIN)?;
    let source = std::str::from_utf8(&bytes)?;
    let (operators, records) = source
        .split_once("extern \"C\" __global__ void bfy_v4_eval_records_kernel(")
        .ok_or("stock evaluator not found")?;
    let (_, tail) = operators
        .split_once("__device__ void block_mhpkm_read_v4(")
        .ok_or("stock read operator not found")?;
    let (read, _) = tail
        .split_once("\n}\n")
        .ok_or("stock read operator end not found")?;
    let read = replace_once(read, "int32_t* pkm_out", "int32_t* pkm_out, int32_t* trace")?;
    let read = replace_once(
        &read,
        "        for (uint32_t j = tid; j < hd; j += bdim) {",
        r#"        if (trace != nullptr && tid == 0U) {
            for (uint32_t k = 0U; k < (uint32_t)PKM_TOP_K; ++k) {
                const uint32_t offset = 2U * (mh * PKM_TOP_K + k);
                trace[offset] = (int32_t)s_slots[k];
                trace[offset + 1U] = s_weights_q15[k];
            }
        }
        for (uint32_t j = tid; j < hd; j += bdim) {"#,
    )?;
    let records = replace_once(
        records,
        "uint16_t* __restrict__ out_greedy_tok",
        r#"uint16_t* __restrict__ out_greedy_tok,
    const uint16_t* __restrict__ candidate_ids,
    uint32_t candidate_count,
    int32_t* __restrict__ out_hidden,
    int32_t* __restrict__ out_coarse,
    int32_t* __restrict__ out_fine,
    int32_t* __restrict__ out_routes"#,
    )?;
    let records = replace_once(
        &records,
        "            block_mhpkm_read_v4(",
        "            block_mhpkm_read_v4_observed(",
    )?;
    let records = replace_once(
        &records,
        "                s_buf4\n            );",
        r#"                s_buf4,
                t == rlen - 2U
                    ? out_routes + 2U * (((size_t)r_idx * layers + l) * pkm_heads) * PKM_TOP_K
                    : nullptr
            );"#,
    )?;
    let records = replace_once(
        &records,
        "            uint32_t tgt_slot =",
        r#"            if (t == rlen - 2U) {
                for (uint32_t d = tid; d < dim; d += bdim) {
                    out_hidden[(size_t)r_idx * dim + d] = s_buf1[d];
                }
                for (uint32_t c = tid; c < HIER_COARSE; c += bdim) {
                    out_coarse[(size_t)r_idx * HIER_COARSE + c] = s_c_scores[c];
                }
            }
            uint32_t tgt_slot ="#,
    )?;
    let records = replace_once(&records,
        "                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];\n            }\n            __syncthreads();",
        r#"                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];
            }
            __syncthreads();
            if (t == rlen - 2U) {
                int32_t* trace = out_fine + (size_t)r_idx * (candidate_count + 1U) * HIER_FINE;
                for (uint32_t f = tid; f < HIER_FINE; f += bdim) {
                    trace[f] = s_f_scores[f];
                }
                __syncthreads();
                for (uint32_t i = 0; i < candidate_count; ++i) {
                    const uint32_t cell = (uint32_t)vocab_perm[candidate_ids[i]] >> 6;
                    block_head_dots_64(
                        s_buf3, readout_emb + (size_t)cell * HIER_FINE * dim,
                        s_f_scores, dim, stages
                    );
                    for (uint32_t f = tid; f < HIER_FINE; f += bdim) {
                        trace[(i + 1U) * HIER_FINE + f] = s_f_scores[f];
                    }
                    __syncthreads();
                }
            }"#)?;
    let generated = format!(
        "{operators}__device__ void block_mhpkm_read_v4_observed({read}\n}}\n\
         extern \"C\" __global__ void bfy_v4_observe_records_kernel({records}"
    );
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    file.write_all(generated.as_bytes())?;
    Ok(())
}
