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
        "uint16_t* __restrict__ out_greedy_tok,\n    int32_t* __restrict__ out_h_coarse,\n    int32_t* __restrict__ out_h_fine\n",
    )?;
    let anchor =
        "            block_head_dots_64(s_buf2, coarse_centroids, s_c_scores, dim, stages);";
    let hook = r#"            int32_t* h_coarse = out_h_coarse + (size_t)r_idx * dim;
            int32_t* h_fine = out_h_fine + (size_t)r_idx * dim;
            for (uint32_t d = tid; d < dim; d += bdim) {
                h_coarse[d] = s_buf2[d];
                h_fine[d] = s_buf3[d];
            }
            __syncthreads();

            block_head_dots_64(h_coarse, coarse_centroids, s_c_scores, dim, stages);"#;
    replace_once(&mut evaluator, anchor, hook)?;
    // Elect directly from the captured words using the stock head, then compare
    // against a separate launch of the uninstrumented binary.
    let fine_anchor = "\n                s_buf3,\n                readout_emb";
    replace_once(
        &mut evaluator,
        fine_anchor,
        "\n                h_fine,\n                readout_emb",
    )?;
    replace_once(
        &mut evaluator,
        "\n                    s_buf3,\n                    readout_emb",
        "\n                    h_fine,\n                    readout_emb",
    )?;
    let mut file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    write!(
        file,
        "{operators}extern \"C\" __global__ void bfy_v4_feature_records_kernel({evaluator}"
    )?;
    Ok(())
}
