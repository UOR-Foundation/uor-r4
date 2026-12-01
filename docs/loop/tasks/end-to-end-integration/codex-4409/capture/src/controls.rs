use super::*;
use uor_r4_native_vector::butterfly_rotor::ACT_CLAMP;

fn singleton((path, pin): (&str, &str)) -> Result<Row> {
    let records: Vec<Row> = read_jsonl(&pinned_bytes(path, pin)?)?;
    let [row]: [Row; 1] = records
        .try_into()
        .map_err(|_| "expected one finite control row")?;
    let prefix_hash = hash_words([0u16, 18, 42].map(u16::to_le_bytes));
    require(
        row.id == 0 && row.prefix_u16le_sha256 == prefix_hash,
        "unexpected synthetic control history",
    )?;
    Ok(row)
}

fn check_residual(tail: &Tail) -> Result<()> {
    for words in [
        &tail.query,
        &tail.rotor,
        &tail.ffn,
        &tail.read,
        &tail.before_norm,
        &tail.h_coarse,
        &tail.h_fine,
    ] {
        require(words.len() == DIM, "wrong residual width")?;
    }
    for (d, &word) in tail.before_norm.iter().enumerate() {
        let sum = i64::from(tail.rotor[d]) + i64::from(tail.ffn[d]) + i64::from(tail.read[d]);
        require(
            i64::from(word) == sum.clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)),
            "observed pre-normalization residual did not consume the captured PKM read",
        )?;
    }
    Ok(())
}

pub fn check(
    frozen: (&str, &str),
    active: (&str, &str),
    reopened: (&str, &str),
    inactive: (&str, &str),
) -> Result<()> {
    let frozen = singleton(frozen)?;
    let active = singleton(active)?;
    let reopened = singleton(reopened)?;
    let inactive = singleton(inactive)?;
    require(
        active == reopened,
        "reopened active checkpoint differs from its first capture",
    )?;
    require(
        frozen == inactive,
        "unselected value mutation changed the finite control",
    )?;
    require(
        frozen.routes == active.routes
            && frozen.carry_i32le_sha256 == active.carry_i32le_sha256
            && frozen.shift_hist_i32le_sha256 == active.shift_hist_i32le_sha256
            && frozen.tail.query == active.tail.query
            && frozen.tail.rotor == active.tail.rotor
            && frozen.tail.ffn == active.tail.ffn,
        "selected value mutation changed a protected boundary",
    )?;
    check_residual(&frozen.tail)?;
    check_residual(&active.tail)?;
    let changes =
        |before: &[i32], after: &[i32]| before.iter().zip(after).filter(|(a, b)| a != b).count();
    let read = changes(&frozen.tail.read, &active.tail.read);
    let before_norm = changes(&frozen.tail.before_norm, &active.tail.before_norm);
    let coarse = changes(&frozen.tail.h_coarse, &active.tail.h_coarse);
    let fine = changes(&frozen.tail.h_fine, &active.tail.h_fine);
    require(
        read > 0 && before_norm > 0 && coarse > 0 && fine > 0,
        "selected value mutation failed to affect both live head vectors",
    )?;
    require(
        frozen.tail.read[DIM / HEADS..] == active.tail.read[DIM / HEADS..],
        "head-zero value mutation changed other heads' local reads",
    )?;
    println!(
        "{}",
        serde_json::json!({
            "schema": "uor-r4.4409-tail-pkm-controls/1",
            "prefix": [0, 18, 42],
            "selected_changed_read_words": read,
            "selected_changed_pre_norm_words": before_norm,
            "selected_changed_coarse_head_words": coarse,
            "selected_changed_fine_head_words": fine,
            "frozen_winner": frozen.winner,
            "selected_winner": active.winner,
            "selected_original_id_changed": frozen.winner != active.winner,
            "unselected_capture_matches_frozen": true,
            "reopened_active_matches_first_capture": true,
            "routes_carry_shift_query_and_non_pkm_residual_unchanged": true,
        })
    );
    Ok(())
}
