//! [claude] `claude-454`, check I11 of SHEET.md: is any scored value in the told-fact slice?
//!
//! The slice's token ids are decoded to bytes with the pinned tokenizer. Each value string is
//! then searched in those bytes as a case-sensitive byte match, which is the off-panel line's
//! own rule. The values are the 16 strings of `offpanel/values.tsv` and every told value of
//! `m2-fresh256`, decoded from the `original_source_ids` of the panel's Source segments.
//!
//! By the sheet, a hit on an `m2-fresh256` value fails I11. A hit on an off-panel value does
//! not: it names the conversation number whose two conversations are dropped.
//!
//! CPU only. It reads its inputs and writes one JSON record. It trains nothing and scores no
//! model.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Res<T> = Result<T, String>;

const UORT_HEADER_BYTES: usize = 64;
const EXCERPT_BYTES: usize = 48;
const SELF_CHECK_BYTES: usize = 24;

fn sha256_hex(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn flag(args: &[String], name: &str) -> Res<String> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .cloned()
        .ok_or_else(|| format!("missing {name} VALUE"))
}

fn read_pinned(path: &str, pin: &str, what: &str) -> Res<Vec<u8>> {
    let bytes = fs::read(path).map_err(|e| format!("{what} ({path}): {e}"))?;
    let got = sha256_hex(&bytes);
    if got != pin {
        return Err(format!("{what}: sha256 {got} is not the pin {pin}"));
    }
    Ok(bytes)
}

/// The token ids of a `UORT` token file: a 64-byte header (`UORT`, then at byte 8 the token
/// count as a little-endian `u64`), then one little-endian `u16` per token. The trainer skips
/// the same header. The header is not text: read as tokens it would put 32 false ids in front.
fn parse_uort_tokens(bytes: &[u8]) -> Res<Vec<u32>> {
    if bytes.len() < UORT_HEADER_BYTES || &bytes[..4] != b"UORT" {
        return Err("slice tokens: no UORT header".to_owned());
    }
    let mut count = [0u8; 8];
    count.copy_from_slice(&bytes[8..16]);
    let count = u64::from_le_bytes(count);
    let body = &bytes[UORT_HEADER_BYTES..];
    if body.len() % 2 != 0 {
        return Err("slice tokens: odd payload byte count".to_owned());
    }
    if count != (body.len() / 2) as u64 {
        return Err(format!(
            "slice tokens: the header counts {count} tokens and the payload holds {}",
            body.len() / 2
        ));
    }
    Ok(body
        .chunks_exact(2)
        .map(|b| u32::from(u16::from_le_bytes([b[0], b[1]])))
        .collect())
}

/// The offset of every match of `needle` in `hay`, overlapping matches included.
fn find_all(hay: &[u8], needle: &[u8]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > hay.len() {
        return Vec::new();
    }
    let first = needle[0];
    let last = hay.len() - needle.len();
    let mut out = Vec::new();
    for i in 0..=last {
        if hay[i] == first && &hay[i..i + needle.len()] == needle {
            out.push(i);
        }
    }
    out
}

/// The off-panel values: one line per conversation number, `NN<TAB>first<TAB>second`.
fn parse_offpanel_values(text: &str) -> Res<Vec<(String, String)>> {
    let mut out = Vec::new();
    for (n, line) in text.lines().enumerate() {
        if line.is_empty() {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 3 || cols.iter().any(|c| c.is_empty()) {
            return Err(format!(
                "off-panel values, line {}: expected three tab-separated fields",
                n + 1
            ));
        }
        out.push((format!("{}a", cols[0]), cols[1].to_owned()));
        out.push((format!("{}b", cols[0]), cols[2].to_owned()));
    }
    if out.is_empty() {
        return Err("off-panel values: the file holds no value".to_owned());
    }
    Ok(out)
}

/// Every distinct told value of the panel, with how many Source segments carry it.
fn m2_told_values(
    inputs: &Value,
    tok: &ByteBpeTokenizer,
) -> Res<(usize, usize, BTreeMap<String, usize>)> {
    let cases = inputs["cases"]
        .as_array()
        .ok_or("m2 inputs: missing cases")?;
    let mut sources = 0usize;
    let mut values: BTreeMap<String, usize> = BTreeMap::new();
    for case in cases {
        for seg in case["segments"]
            .as_array()
            .ok_or("m2 inputs: missing segments")?
        {
            if seg["kind"].as_str() != Some("Source") {
                continue;
            }
            let ids: Vec<u32> = seg["original_source_ids"]
                .as_array()
                .ok_or("m2 inputs: a Source segment has no original_source_ids")?
                .iter()
                .map(|v| {
                    v.as_u64()
                        .map(|x| x as u32)
                        .ok_or("m2 inputs: a source id is not a number")
                })
                .collect::<Result<_, _>>()?;
            let value = tok.decode(&ids).trim().to_owned();
            if value.is_empty() {
                return Err("m2 inputs: a Source segment decodes to an empty value".to_owned());
            }
            sources += 1;
            *values.entry(value).or_insert(0) += 1;
        }
    }
    if values.is_empty() {
        return Err("m2 inputs: no Source segment found".to_owned());
    }
    Ok((cases.len(), sources, values))
}

fn excerpt(hay: &[u8], at: usize, len: usize) -> String {
    let lo = at.saturating_sub(EXCERPT_BYTES);
    let hi = (at + len + EXCERPT_BYTES).min(hay.len());
    String::from_utf8_lossy(&hay[lo..hi]).replace('\n', " ")
}

/// One searched value: its count by the rule, and beside it the count with ASCII case folded.
fn search_row(id: &str, value: &str, text: &[u8], text_lower: &[u8]) -> (Value, usize) {
    let hits = find_all(text, value.as_bytes());
    let folded = find_all(text_lower, value.to_ascii_lowercase().as_bytes()).len();
    let row = json!({
        "id": id,
        "value": value,
        "hits": hits.len(),
        "hits_with_ascii_case_folded": folded,
        "first_offset": hits.first(),
        "first_excerpt": hits.first().map(|&at| excerpt(text, at, value.len())),
    });
    (row, hits.len())
}

fn run(args: &[String]) -> Res<()> {
    let tokens_path = flag(args, "--tokens")?;
    let tokens_pin = flag(args, "--tokens-sha256")?;
    let tok_path = flag(args, "--tokenizer")?;
    let tok_pin = flag(args, "--tokenizer-sha256")?;
    let values_path = flag(args, "--offpanel-values")?;
    let values_pin = flag(args, "--offpanel-values-sha256")?;
    let m2_path = flag(args, "--m2-inputs")?;
    let m2_pin = flag(args, "--m2-inputs-sha256")?;
    let out_path = PathBuf::from(flag(args, "--out")?);
    if out_path.exists() {
        return Err(format!(
            "{} exists; this tool does not overwrite a record",
            out_path.display()
        ));
    }

    let tok_bytes = read_pinned(&tok_path, &tok_pin, "tokenizer.json")?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes)
        .ok_or_else(|| "failed to load tokenizer.json".to_owned())?;
    let raw = read_pinned(&tokens_path, &tokens_pin, "slice tokens")?;
    let ids = parse_uort_tokens(&raw)?;
    let text = tok.decode_bytes(&ids);
    let text_lower = text.to_ascii_lowercase();
    if text.len() < 4 * SELF_CHECK_BYTES {
        return Err("the decoded slice is too short to search".to_owned());
    }

    // Self-check on the real text: a piece cut from the middle of the slice must be found where
    // it was cut. A search that cannot find it would report no hit for anything.
    let cut = text.len() / 2;
    let piece = text[cut..cut + SELF_CHECK_BYTES].to_vec();
    if !find_all(&text, &piece).contains(&cut) {
        return Err(
            "self-check failed: the search did not find a piece of the slice itself".to_owned(),
        );
    }

    let values_bytes = read_pinned(&values_path, &values_pin, "off-panel values")?;
    let values_text =
        String::from_utf8(values_bytes).map_err(|e| format!("off-panel values: {e}"))?;
    let offpanel = parse_offpanel_values(&values_text)?;
    let m2_bytes = read_pinned(&m2_path, &m2_pin, "m2 inputs.json")?;
    let m2_json: Value =
        serde_json::from_slice(&m2_bytes).map_err(|e| format!("m2 inputs.json: {e}"))?;
    let (m2_cases, m2_sources, m2_values) = m2_told_values(&m2_json, &tok)?;

    let mut offpanel_rows = Vec::new();
    let mut offpanel_hit_numbers: BTreeSet<String> = BTreeSet::new();
    for (id, value) in &offpanel {
        let (row, hits) = search_row(id, value, &text, &text_lower);
        if hits > 0 {
            offpanel_hit_numbers.insert(id[..id.len() - 1].to_owned());
        }
        offpanel_rows.push(row);
    }
    let mut m2_rows = Vec::new();
    let mut m2_values_hit = 0usize;
    for (n, (value, segments)) in m2_values.iter().enumerate() {
        let (mut row, hits) = search_row(&format!("m2-{n:02}"), value, &text, &text_lower);
        row["source_segments"] = json!(segments);
        if hits > 0 {
            m2_values_hit += 1;
        }
        m2_rows.push(row);
    }

    let i11 = if m2_values_hit == 0 { "PASS" } else { "FAIL" };
    let record = json!({
        "schema": "uor-r4.claude-454.slice-search/1",
        "check": "I11 of docs/loop/tasks/end-to-end-integration/claude-454/SHEET.md",
        "rule": "case-sensitive byte match of each value string in the slice's decoded bytes; a hit on an m2-fresh256 value fails I11, a hit on an off-panel value drops that number's two conversations",
        "inputs": {
            "slice_tokens": { "path": tokens_path, "sha256": tokens_pin, "tokens": ids.len() },
            "tokenizer": { "path": tok_path, "sha256": tok_pin },
            "offpanel_values": { "path": values_path, "sha256": values_pin, "values": offpanel.len() },
            "m2_inputs": {
                "path": m2_path,
                "sha256": m2_pin,
                "cases": m2_cases,
                "source_segments": m2_sources,
                "distinct_told_values": m2_values.len(),
            },
        },
        "decoded_bytes": text.len(),
        "self_check": { "piece_offset": cut, "piece_bytes": SELF_CHECK_BYTES, "found": true },
        "offpanel": offpanel_rows,
        "offpanel_numbers_dropped": offpanel_hit_numbers,
        "m2": m2_rows,
        "m2_values_hit": m2_values_hit,
        "i11": i11,
    });
    let body = serde_json::to_string_pretty(&record).map_err(|e| e.to_string())?;
    fs::write(&out_path, format!("{body}\n"))
        .map_err(|e| format!("{}: {e}", out_path.display()))?;
    println!(
        "[slice-search] {} tokens, {} decoded bytes; off-panel values {} (numbers dropped: {}); m2 told values {} distinct over {} source segments, {} hit; I11 {}",
        ids.len(),
        text.len(),
        offpanel.len(),
        offpanel_hit_numbers.len(),
        m2_values.len(),
        m2_sources,
        m2_values_hit,
        i11
    );
    Ok(())
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = run(&args) {
        eprintln!("slice-search: {e}");
        std::process::exit(1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn find_all_is_a_case_sensitive_byte_match() {
        let hay = b"My job is tin walrus. Tin Walrus is not tin walrus.";
        assert_eq!(find_all(hay, b"tin walrus"), vec![10, 40]);
        assert_eq!(find_all(hay, b"Tin Walrus"), vec![22]);
        assert!(find_all(hay, b"TIN WALRUS").is_empty());
        assert!(find_all(hay, b"tin walruses").is_empty());
    }

    fn uort(count: u64, tokens: &[u16]) -> Vec<u8> {
        let mut bytes = vec![0u8; UORT_HEADER_BYTES];
        bytes[..4].copy_from_slice(b"UORT");
        bytes[8..16].copy_from_slice(&count.to_le_bytes());
        for t in tokens {
            bytes.extend_from_slice(&t.to_le_bytes());
        }
        bytes
    }

    #[test]
    fn the_header_is_skipped_and_its_count_is_checked() {
        assert_eq!(
            parse_uort_tokens(&uort(3, &[0, 4095, 7])).unwrap(),
            vec![0, 4095, 7]
        );
        // A header that counts more or fewer tokens than the payload holds.
        assert!(parse_uort_tokens(&uort(4, &[0, 4095, 7]))
            .unwrap_err()
            .contains("header counts"));
        // No magic, and a file shorter than a header.
        let mut no_magic = uort(1, &[5]);
        no_magic[0] = b'X';
        assert!(parse_uort_tokens(&no_magic)
            .unwrap_err()
            .contains("no UORT header"));
        assert!(parse_uort_tokens(b"UORT")
            .unwrap_err()
            .contains("no UORT header"));
        // An odd payload.
        let mut odd = uort(1, &[5]);
        odd.push(0);
        assert!(parse_uort_tokens(&odd).unwrap_err().contains("odd payload"));
    }

    #[test]
    fn find_all_handles_the_edges() {
        assert!(find_all(b"abc", b"").is_empty());
        assert!(find_all(b"ab", b"abc").is_empty());
        assert_eq!(find_all(b"abc", b"abc"), vec![0]);
        assert_eq!(find_all(b"xabc", b"abc"), vec![1]);
        // Overlapping matches are all counted.
        assert_eq!(find_all(b"aaaa", b"aa"), vec![0, 1, 2]);
    }

    #[test]
    fn offpanel_values_give_two_ids_per_line() {
        let got = parse_offpanel_values("01\ttin walrus\tplaid comet\n07\t4172\t9035\n").unwrap();
        assert_eq!(
            got,
            vec![
                ("01a".to_owned(), "tin walrus".to_owned()),
                ("01b".to_owned(), "plaid comet".to_owned()),
                ("07a".to_owned(), "4172".to_owned()),
                ("07b".to_owned(), "9035".to_owned()),
            ]
        );
        assert!(parse_offpanel_values("01\ttin walrus\n").is_err());
        assert!(parse_offpanel_values("").is_err());
        assert!(parse_offpanel_values("01\t\tplaid comet\n").is_err());
    }

    #[test]
    fn a_folded_search_finds_what_the_rule_does_not() {
        let text = b"My dog is called Paper Zeppelin.".to_vec();
        let lower = text.to_ascii_lowercase();
        let (row, hits) = search_row("03a", "paper zeppelin", &text, &lower);
        assert_eq!(hits, 0);
        assert_eq!(row["hits_with_ascii_case_folded"], 1);
        assert!(row["first_offset"].is_null());
    }
}
