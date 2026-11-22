//! Word kinship counted from a token stream: how often a run of tokens
//! stands within a window of a word, beside how often each stands at all.
//!
//! `kin-probe count TOKENS_U16 WINDOW WORDS SPANS OUT_JSON`
//!
//! `WORDS` is a comma list of token ids. `SPANS` is a list of runs parted
//! by `/`, each a comma list of token ids. The stream is little-endian u16
//! token ids. For every span and word the report gives the places where the
//! span stands and a stand of the word begins within `WINDOW` tokens before
//! the span's first token or after its last, each place of the span counted
//! once a word. No count is scaled: the reader of the report compares
//! `near * stands(other word)` with `near(other) * stands(word)`.
//!
//! `kin-probe build READER_FILE TOKENS_U16 LIMIT WINDOW LEAST LONGEST TIMES OUT_KIN OUT_JSON`
//!
//! counts the kin table of one reader (`conjunction::kin`): the grams are
//! runs of at most `LONGEST` tokens the reader does not hold, the words are
//! those of the frames its kept turns read at reply limit `LIMIT`; a gram is
//! kin only where it stands near the word more than `TIMES` times as often
//! as chance. The table
//! is written to `OUT_KIN` and what the count saw to `OUT_JSON`.
//!
//! `kin-probe read KIN_FILE IDS` prints the words the grams of the turn `IDS`
//! (a comma list) are kin to, one a gram (`Kin::words`).
//!
//! `kin-probe held READER_FILE LIMIT IDS` prints which of the tokens `IDS` the
//! reader holds (no gram may hold them) and the words its table is counted
//! for.
//!
//! A host count over a stream, not a model read and not a milestone count.

use serde_json::json;
use std::error::Error;

fn ids(list: &str) -> Result<Vec<u16>, Box<dyn Error>> {
    list.split(',')
        .filter(|id| !id.is_empty())
        .map(|id| Ok(id.trim().parse::<u16>()?))
        .collect()
}

fn tokens_of(path: &str) -> Result<Vec<u16>, Box<dyn Error>> {
    let bytes = std::fs::read(path)?;
    Ok(bytes
        .chunks_exact(2)
        .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
        .collect())
}

fn hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn build(args: &[String]) -> Result<(), Box<dyn Error>> {
    use uor_r4_discrete::conjunction::{kin::Kin, saved::Reader};
    if args.len() != 11 {
        return Err(
            "usage: kin-probe build READER_FILE TOKENS_U16 LIMIT WINDOW LEAST LONGEST TIMES OUT_KIN OUT_JSON"
                .into(),
        );
    }
    for out in [&args[9], &args[10]] {
        if std::path::Path::new(out).exists() {
            return Err(format!("{out} exists").into());
        }
    }
    let started = std::time::Instant::now();
    let file = std::fs::read(&args[2])?;
    let reader = Reader::from_bytes(&file).map_err(|e| e.to_string())?;
    let limit: usize = args[4].parse()?;
    let reads = reader.asked.binding_reads(&reader.ladder, limit);
    let words = reader.asked.kin_words(&reads);
    let held = reader.asked.kin_held();
    let tokens = tokens_of(&args[3])?;
    let (kin, counted) = Kin::count(
        &tokens,
        &held,
        &words,
        args[5].parse()?,
        args[6].parse()?,
        args[7].parse()?,
        args[8].parse()?,
    )?;
    let bytes = kin.to_bytes();
    if Kin::from_bytes(&bytes)? != kin {
        return Err("the table does not read back".into());
    }
    std::fs::write(&args[9], &bytes)?;
    let report = json!({
        "schema": "uor-r4.kin-table/1",
        "reader_sha256": hex(&file),
        "limit": limit,
        "tokens": counted.tokens,
        "window": kin.window,
        "least": kin.least,
        "longest": kin.longest,
        "times_chance": kin.times,
        "held_tokens": held.len(),
        "words": counted.words,
        "word_stands": counted.word_stands,
        "grams_standing_at_least_least_times_by_length": counted.frequent,
        "kin_grams": kin.len(),
        "kin_grams_by_word": counted.kin_by_word,
        "kin_sha256": hex(&bytes),
        "kin_bytes": bytes.len(),
        "count_ms_on_the_host_cpu": started.elapsed().as_millis() as u64,
    });
    std::fs::write(&args[10], serde_json::to_string(&report)?)?;
    println!("{report}");
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().collect();
    if args.get(1).map(String::as_str) == Some("build") {
        return build(&args);
    }
    if args.get(1).map(String::as_str) == Some("held") && args.len() == 5 {
        use uor_r4_discrete::conjunction::saved::Reader;
        let reader = Reader::from_bytes(&std::fs::read(&args[2])?).map_err(|e| e.to_string())?;
        let reads = reader.asked.binding_reads(&reader.ladder, args[3].parse()?);
        let held = reader.asked.kin_held();
        let asked: Vec<u32> = ids(&args[4])?.into_iter().map(u32::from).collect();
        let of: Vec<u32> = asked
            .iter()
            .copied()
            .filter(|id| held.contains(id))
            .collect();
        println!(
            "{}",
            json!({ "held": of, "words": reader.asked.kin_words(&reads) })
        );
        return Ok(());
    }
    if args.get(1).map(String::as_str) == Some("read") && args.len() == 4 {
        let kin = uor_r4_discrete::conjunction::kin::Kin::from_bytes(&std::fs::read(&args[2])?)?;
        let turn: Vec<u32> = ids(&args[3])?.into_iter().map(u32::from).collect();
        println!(
            "{}",
            json!({ "grams": kin.len(), "words": kin.words(&turn) })
        );
        return Ok(());
    }
    if args.len() != 7 || args[1] != "count" {
        return Err("usage: kin-probe count TOKENS_U16 WINDOW WORDS SPANS OUT_JSON".into());
    }
    let window: usize = args[3].parse()?;
    let words = ids(&args[4])?;
    let spans: Vec<Vec<u16>> = args[5].split('/').map(ids).collect::<Result<_, _>>()?;
    if spans.iter().any(Vec::is_empty) || words.is_empty() {
        return Err("an empty span or no word".into());
    }
    if std::path::Path::new(&args[6]).exists() {
        return Err("the report exists".into());
    }
    let tokens = tokens_of(&args[2])?;

    let mut word_of = vec![usize::MAX; usize::from(u16::MAX) + 1];
    for (index, &word) in words.iter().enumerate() {
        word_of[usize::from(word)] = index;
    }
    let mut word_stands = vec![0u64; words.len()];
    for &token in &tokens {
        let index = word_of[usize::from(token)];
        if index != usize::MAX {
            word_stands[index] += 1;
        }
    }
    let mut span_stands = vec![0u64; spans.len()];
    let mut near = vec![vec![0u64; words.len()]; spans.len()];
    let mut seen = vec![false; words.len()];
    for (which, span) in spans.iter().enumerate() {
        let first = span[0];
        for place in 0..tokens.len().saturating_sub(span.len() - 1) {
            if tokens[place] != first || tokens[place..place + span.len()] != span[..] {
                continue;
            }
            span_stands[which] += 1;
            seen.iter_mut().for_each(|mark| *mark = false);
            let low = place.saturating_sub(window);
            let high = (place + span.len() + window).min(tokens.len());
            let around = tokens[low..place]
                .iter()
                .chain(&tokens[place + span.len()..high]);
            for &token in around {
                let index = word_of[usize::from(token)];
                if index != usize::MAX && !seen[index] {
                    seen[index] = true;
                    near[which][index] += 1;
                }
            }
        }
    }
    let report = json!({
        "schema": "uor-r4.kin-count/1",
        "tokens": tokens.len(),
        "window": window,
        "words": words,
        "word_stands": word_stands,
        "spans": spans,
        "span_stands": span_stands,
        "near": near,
    });
    std::fs::write(&args[6], serde_json::to_string(&report)?)?;
    println!("{}", serde_json::to_string(&report)?);
    Ok(())
}
