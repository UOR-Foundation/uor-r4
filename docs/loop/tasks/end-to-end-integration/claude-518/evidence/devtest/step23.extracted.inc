                        const uint32_t kd2 = 2U * pkm_key_dim;
                        // Step 2: the gradient atomics (exact integer adds, so their order is free), flattened over
                        // (entry, half, j).
                        for (uint32_t u = tid; u < (uint32_t)PKM_TOP_K * kd2; u += bdim) {
                            uint32_t idx = u / kd2;
                            if (s_pkm_raw[idx] <= 0) continue;
                            uint32_t r = u - idx * kd2;
                            int64_t d_sc = s_pkm_dsc[idx];
                            if (r < pkm_key_dim) {
                                size_t ka_base = lo.pkm_key_a + k_base + (size_t)s_pkm_sub_a[idx] * pkm_key_dim;
                                atomic_add_i64(&grads[ka_base + r], (d_sc * (int64_t)s_buf1[h_off + r] + Q15_HALF) >> Q15_SHIFT);
                            } else {
                                uint32_t j = r - pkm_key_dim;
                                size_t kb_base = lo.pkm_key_b + k_base + (size_t)s_pkm_sub_b[idx] * pkm_key_dim;
                                atomic_add_i64(&grads[kb_base + j], (d_sc * (int64_t)s_buf1[h_off + pkm_key_dim + j] + Q15_HALF) >> Q15_SHIFT);
                            }
                        }
                        // Step 3: `s_buf2` is a clamped chain per element, so each element is owned by one thread that
                        // applies the entries in order 0..3 exactly as the serial loop did.
                        for (uint32_t r = tid; r < kd2; r += bdim) {
                            const bool kb_half = r >= pkm_key_dim;
                            const uint32_t j = kb_half ? r - pkm_key_dim : r;
                            int32_t acc = s_buf2[h_off + r];
                            for (uint32_t idx = 0U; idx < (uint32_t)PKM_TOP_K; ++idx) {
                                if (s_pkm_raw[idx] <= 0) continue;
                                size_t base = kb_half
                                    ? lo.pkm_key_b + k_base + (size_t)s_pkm_sub_b[idx] * pkm_key_dim
                                    : lo.pkm_key_a + k_base + (size_t)s_pkm_sub_a[idx] * pkm_key_dim;
                                acc = clamp_act(acc + round_shift_q15(s_pkm_dsc[idx] * (int64_t)weights[base + j]));
                            }
                            s_buf2[h_off + r] = acc;
                        }
                    }
