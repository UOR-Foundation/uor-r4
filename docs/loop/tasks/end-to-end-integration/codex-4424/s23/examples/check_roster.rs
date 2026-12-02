//! Corpus-only S23 preflight using the pinned tokenizer. No checkpoint or model inputs.
#[path = "../src/roster.rs"]
mod roster;

use roster::Row;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn peer<'a>(
    rows: &'a [Row],
    r: &Row,
    article: usize,
    swapped: bool,
    reversed: bool,
    side: usize,
) -> Result<&'a Row, String> {
    rows.iter()
        .find(|x| {
            x.task == r.task
                && x.form == r.form
                && x.article == article
                && x.load == r.load
                && x.swapped == swapped
                && x.reversed == reversed
                && x.side == side
                && x.split == r.split
        })
        .ok_or_else(|| format!("missing factorial peer for {}", r.id))
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let bytes = fs::read(
        env::args_os()
            .nth(1)
            .ok_or("usage: check_roster TOKENIZER")?,
    )?;
    let digest = format!("{:x}", Sha256::digest(&bytes));
    if digest != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377" {
        return Err("tokenizer hash mismatch".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    let rows = roster::rows(&tok)?;
    let mut h = Sha256::new();
    let mut lengths = BTreeSet::new();
    for r in &rows {
        let other = peer(&rows, r, r.article, r.swapped, r.reversed, 1 - r.side)?;
        let exchange = peer(&rows, r, r.article, !r.swapped, r.reversed, r.side)?;
        let reverse = peer(&rows, r, r.article, r.swapped, !r.reversed, r.side)?;
        let next = match (r.split, r.article) {
            ("train", j) => 1 - j,
            ("dev", j) => 2 + (j - 1) % 3,
            _ => unreachable!(),
        };
        let donor = peer(&rows, r, next, r.swapped, r.reversed, r.side)?;
        if r.turns[..r.load] != other.turns[..r.load]
            || r.actor_steps != other.actor_steps
            || r.value_steps != other.value_steps
            || r.turns[r.load] != exchange.turns[r.load]
            || r.turns[r.load] != reverse.turns[r.load]
            || r.values[r.side] != exchange.values[1 - r.side]
            || r.values != reverse.values
            || !r.turns[..r.load]
                .iter()
                .eq(reverse.turns[..r.load].iter().rev())
            || r.expected
                .iter()
                .any(|x| !x.contains(&r.values[r.side]) || x.contains(&r.values[1 - r.side]))
        {
            return Err(format!("factorial or answer-surface mismatch: {}", r.id).into());
        }
        if r.actor_steps != donor.actor_steps
            || r.value_steps != donor.value_steps
            || [r.query_step, r.suffix_step, r.boundary_step]
                != [donor.query_step, donor.suffix_step, donor.boundary_step]
            || r.tokens.len() != donor.tokens.len()
            || r.values.iter().any(|v| donor.values.contains(v))
        {
            return Err(format!("unmatched unrelated-article donor {}", r.id).into());
        }
        for x in [
            r.id.as_bytes(),
            r.tokens
                .iter()
                .flat_map(|x| x.to_le_bytes())
                .collect::<Vec<_>>()
                .as_slice(),
        ] {
            h.update((x.len() as u64).to_le_bytes());
            h.update(x);
        }
        lengths.insert(r.tokens.len());
    }
    println!(
        "{}",
        json!({"kind":"tokenizer_only","tokenizer_sha":digest,
        "roster_source_sha":format!("{:x}",Sha256::digest(include_bytes!("../src/roster.rs"))),
        "row_id_and_token_digest":format!("{:x}",h.finalize()),"train_rows":rows.iter().filter(|r|r.split=="train").count(),
        "dev_rows":rows.iter().filter(|r|r.split=="dev").count(),"total_rows":rows.len(),
        "unrelated_donors_with_matched_positions":rows.len(),"source_values_single_piece":true,
        "actor_names_four_pieces":true,"observed_token_lengths":lengths})
    );
    Ok(())
}
