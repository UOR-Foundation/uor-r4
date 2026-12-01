use std::{env, fs, io::{self, Write}};

fn edit(src: &mut String, from: &str, to: &str) -> io::Result<()> {
    if src.matches(from).count() != 1 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, format!("non-unique source anchor: {from}")));
    }
    *src = src.replacen(from, to, 1);
    Ok(())
}

fn generate(src: &str) -> io::Result<String> {
    let mut src = src.to_owned();
    edit(&mut src, "bfy_v4_tail_pkm_records_kernel(", "bfy_v4_sequential_observe_kernel(")?;
    edit(&mut src, "    int32_t* __restrict__ out_tail\n", "    int32_t* __restrict__ out_tail,\n    int32_t* __restrict__ out_layer_read,\n    int32_t* __restrict__ out_gate,\n    int32_t* __restrict__ out_head\n")?;
    edit(&mut src, "    if (rlen < 2U) return;", "    if (rlen != 2U) return;")?;
    let start = src.find("    for (uint32_t l = 0U; l < layers; ++l) {\n        for (uint32_t d = tid; d < dim; d += bdim) {\n            carry_gl")
        .ok_or_else(|| io::Error::other("initial zero anchor absent"))?;
    let end = src[start..].find("    uint32_t n_quats = dim >> 2;")
        .ok_or_else(|| io::Error::other("post-zero anchor absent"))? + start;
    let zero = src[start..end].to_owned();
    edit(&mut src, &zero, "    // Caller initializes private lane state once and retains it across launches.\n")?;
    let route = "        if (trace != nullptr && tid < PKM_TOP_K) {\n            trace[mh * 3U * PKM_TOP_K + tid] = (int32_t)s_slots[tid];\n            trace[mh * 3U * PKM_TOP_K + PKM_TOP_K + tid] = s_raw_scores[tid];\n            trace[mh * 3U * PKM_TOP_K + 2U * PKM_TOP_K + tid] = s_weights_q15[tid];\n        }";
    edit(&mut src, route, r#"        if (trace != nullptr) {
            int32_t* head = trace + mh * (4U * PKM_TOP_K + 2U * sub_keys);
            if (tid < PKM_TOP_K) {
                head[tid] = (int32_t)s_slots[tid];
                head[PKM_TOP_K + tid] = s_raw_scores[tid];
                head[2U * PKM_TOP_K + tid] = s_weights_q15[tid];
                head[3U * PKM_TOP_K + tid] = (int32_t)(v_base + (size_t)s_slots[tid] * hd);
            }
            if (tid < sub_keys) {
                head[4U * PKM_TOP_K + tid] = s_sa[tid];
                head[4U * PKM_TOP_K + sub_keys + tid] = s_sb[tid];
            }
        }"#)?;
    edit(&mut src, "pkm_heads * 3U * PKM_TOP_K", "pkm_heads * (4U * PKM_TOP_K + 2U * sub_keys)")?;
    edit(&mut src, "                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);", r#"                s_x[d] = clamp_act(s_buf6[d] + s_buf5[d] + s_buf4[d]);
                out_layer_read[((size_t)r_idx * layers + l) * dim + d] = s_buf4[d];"#)?;
    edit(&mut src, "                carry_gate_q15_dev(z_g, carry_band_nibbles, q, &g, &dg);", r#"                carry_gate_q15_dev(z_g, carry_band_nibbles, q, &g, &dg);
                out_gate[((size_t)r_idx * layers + l) * n_quats + q] = g;"#)?;
    edit(&mut src, "                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];", r#"                int32_t* head = out_head + (size_t)r_idx * (3U + HIER_COARSE + HIER_FINE);
                head[0] = (int32_t)inp_slot;
                head[1] = (int32_t)best_c;
                head[2] = (int32_t)best_f;
                for (uint32_t c = 0U; c < HIER_COARSE; ++c) head[3U + c] = s_c_scores[c];
                for (uint32_t f = 0U; f < HIER_FINE; ++f) head[3U + HIER_COARSE + f] = s_f_scores[f];
                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];"#)?;
    Ok(src)
}

fn main() -> io::Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [parent, output] = args.as_slice() else {
        return Err(io::Error::other("generate VERIFIED_4409_PARENT NEW_OUTPUT"));
    };
    let source = generate(&fs::read_to_string(parent)?)?;
    fs::OpenOptions::new().create_new(true).write(true).open(output)?.write_all(source.as_bytes())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pins_anchors_and_keeps_model_operators() {
        let stock = include_str!("parent.cu");
        let next = generate(stock).unwrap();
        assert!(!next.contains("if (rlen < 2U) return;"));
        assert!(next.contains("if (rlen != 2U) return;"));
        assert_eq!(next.matches("carry_gl[(size_t)l * dim + d] = 0;").count(), 1);
        assert!(next.contains("toks[t] == 0U && t > 0U"));
        assert!(generate(&stock.replace("if (rlen < 2U) return;", "")).is_err());
        assert!(generate(&format!("{stock}\n    if (rlen < 2U) return;")).is_err());
    }
}
