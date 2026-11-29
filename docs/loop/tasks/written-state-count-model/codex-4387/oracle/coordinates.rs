
fn coordinates(plan: &CarryStreamPlan, seq_len: usize) -> Value {
    let prefix_len = plan.steps * seq_len + 1;
    let mut stage_digest = Sha256::new();
    let mut extents = 0usize;
    for ranges in &plan.source_ranges {
        let mut lane_digest = Sha256::new();
        let mut offset = 0usize;
        for &(start, end) in ranges {
            let length = (end - start).min(prefix_len - offset);
            for value in [offset, start, length] {
                lane_digest.update((value as u64).to_le_bytes());
            }
            extents += 1;
            offset += length;
            if offset == prefix_len {
                break;
            }
        }
        assert_eq!(offset, prefix_len);
        stage_digest.update(lane_digest.finalize());
    }
    json!({
        "sha256": hex::encode(stage_digest.finalize()),
        "consumed_extents": extents,
        "lane_prefix_positions": prefix_len,
    })
}
