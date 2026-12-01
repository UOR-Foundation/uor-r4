            for bi in 0..batch_size {
                let tokens = &b_toks[bi * stride..(bi + 1) * stride];
                let mask = &b_mask[bi * stride..(bi + 1) * stride];
                if k != 0 {
                    assert_eq!(prev[bi], (tokens[0], mask[0]));
                    non_reset_window_starts_after_first += u64::from(tokens[0] != 0);
                } else {
                    assert_eq!(tokens[0], 0);
                }
                prev[bi] = (tokens[seq_len], mask[seq_len]);
                bos_window_start += u64::from(tokens[0] == 0);
                bos_inside_window += tokens[1..seq_len].iter().filter(|&&id| id == 0).count() as u64;
                supervised_window_end_targets += u64::from(mask[seq_len] != 0);
                for (&token, &effective_mask) in tokens[1..].iter().zip(&mask[1..]) {
                    if effective_mask != 0 {
                        supervised += 1;
                        eos += u64::from(token == EOS_ID);
                    }
                }
                token_bytes.clear();
                token_bytes.extend(tokens.iter().flat_map(|id| id.to_le_bytes()));
                token_digests[bi].update(&token_bytes);
                mask_digests[bi].update(mask);
            }
        }
    let prefix_len = plan.steps * seq_len + 1;
    let lanes: Vec<_> = token_digests
        .into_iter()
        .zip(mask_digests)
        .enumerate()
        .map(|(lane, (token_digest, mask_digest))| {
            let tokens = &plan.lanes_tok[lane];
            let mask = &plan.lanes_mask[lane];
            json!({
                "lane": lane,
                "packed_window_tokens_sha256": hex::encode(token_digest.finalize()),
                "packed_window_mask_sha256": hex::encode(mask_digest.finalize()),
                "prefix_tokens_sha256": token_hash(&tokens[..prefix_len]),
                "prefix_mask_sha256": hex::encode(Sha256::digest(&mask[..prefix_len])),
                "scheduled_positions": tokens.len(),
                "prefix_positions": prefix_len,
            })
        })
        .collect();
    json!({
        "supervised_targets": supervised,
        "eos_targets": eos,
        "bos_window_starts": bos_window_start,
        "bos_inside_windows": bos_inside_window,
        "non_reset_window_starts_after_first": non_reset_window_starts_after_first,
        "supervised_window_end_targets": supervised_window_end_targets,
        "lanes": lanes,
    })
}
