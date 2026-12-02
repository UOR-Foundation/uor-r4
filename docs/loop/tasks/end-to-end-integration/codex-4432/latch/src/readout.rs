use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Prepared};

/// Complete score arrays in the order of visible native memory entries.
pub struct Scores {
    pub original: Vec<i32>,
    pub effective: Vec<i32>,
}

/// The score hook runs after the original previous-key/current-value append and
/// before native sparse selection. The same step consumes the resulting read in
/// the native residual, copy cursor, hierarchical head and greedy decision.
pub fn step(
    prepared: &ButterflyV4Prepared,
    token: u16,
    session: &mut ButterflyV4FastSession,
    mut modify: impl FnMut(usize, &[i32], &mut [i32]),
) -> Result<(u16, Scores), Box<dyn std::error::Error>> {
    let mut receipt = None;
    let next = prepared.step_greedy_research_scores(token, session, |index, state, scores| {
        assert!(
            receipt.is_none(),
            "expected exactly one native read per step"
        );
        let original = scores.to_vec();
        modify(index, state, scores);
        receipt = Some(Scores {
            original,
            effective: scores.to_vec(),
        });
    })?;
    let receipt = receipt.ok_or("native KV read absent")?;
    Ok((next, receipt))
}
