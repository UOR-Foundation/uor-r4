use super::*;

const STOCK_SOURCE: &str = "d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181";

fn replace_once(source: &mut String, anchor: &str, replacement: &str) -> Result<()> {
    require(
        source.matches(anchor).count() == 1,
        "stock evaluator anchor changed",
    )?;
    *source = source.replacen(anchor, replacement, 1);
    Ok(())
}

pub fn generate(stock: &str, output: &str) -> Result<()> {
    let source = pinned_bytes(stock, STOCK_SOURCE)?;
    let source = std::str::from_utf8(&source)?;
    let (operators, evaluator) = source
        .split_once("extern \"C\" __global__ void bfy_v4_eval_records_kernel(")
        .ok_or("stock evaluator not found")?;
    let mut evaluator = evaluator.to_owned();
    replace_once(
        &mut evaluator,
        "uint16_t* __restrict__ out_greedy_tok\n",
        "uint16_t* __restrict__ out_greedy_tok,\n    uint32_t sweep,\n    int32_t* __restrict__ out_coarse,\n    int32_t* __restrict__ out_fine\n",
    )?;
    // The caller uploads every initial word. Keep the separate stock BOS reset branch intact.
    let start = evaluator
        .find("\n    for (uint32_t l = 0U; l < layers; ++l) {")
        .ok_or("missing entry reset")?;
    let end = start
        + evaluator[start..]
            .find("\n    uint32_t n_quats")
            .ok_or("missing loop start")?;
    evaluator.replace_range(start..end, "\n");
    let anchor = "                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];\n            }\n            __syncthreads();";
    let hook = r#"
            if (sweep != 0U && t + 2U == rlen) {
                for (uint32_t c = tid; c < HIER_COARSE; c += bdim) {
                    out_coarse[(size_t)r_idx * HIER_COARSE + c] = s_c_scores[c];
                }
                for (uint32_t c = 0; c < HIER_COARSE; ++c) {
                    block_head_dots_64(
                        s_buf3, readout_emb + (size_t)c * HIER_FINE * dim,
                        s_f_scores, dim, stages
                    );
                    for (uint32_t f = tid; f < HIER_FINE; f += bdim) {
                        const uint32_t slot = c * HIER_FINE + f;
                        out_fine[(size_t)r_idx * vocab + vocab_inv[slot]] = s_f_scores[f];
                    }
                    __syncthreads();
                }
            }"#;
    replace_once(&mut evaluator, anchor, &format!("{anchor}{hook}"))?;
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    write!(
        file,
        "{operators}extern \"C\" __global__ void bfy_v4_splice_records_kernel({evaluator}"
    )?;
    Ok(())
}
