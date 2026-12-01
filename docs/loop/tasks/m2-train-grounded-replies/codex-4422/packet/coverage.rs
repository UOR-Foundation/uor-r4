use serde_json::{json, Value};
use std::{collections::BTreeMap, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn indexed(path: &str) -> Result<BTreeMap<String, Value>> {
    let mut rows = BTreeMap::new();
    for line in fs::read_to_string(path)?.lines() {
        let row: Value = serde_json::from_str(line)?;
        let id = row["case_id"].as_str().ok_or("missing case ID")?.to_owned();
        if rows.insert(id, row).is_some() {
            return Err("duplicate case ID".into());
        }
    }
    Ok(rows)
}

fn normalize(text: &str) -> String {
    text.trim_start_matches(' ').to_ascii_lowercase()
}

fn ids(value: &Value) -> Result<Vec<u32>> {
    Ok(serde_json::from_value(value.clone())?)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [tokenizer, labels, cases, raw] = args.as_slice() else {
        return Err("usage: coverage TOKENIZER LABELS SPAN_CANDIDATES ORDINARY_CAPTURE".into());
    };
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid original tokenizer")?;
    let labels = indexed(labels)?;
    let cases = indexed(cases)?;
    let raw = indexed(raw)?;
    if labels.len() != 12 || !labels.keys().eq(cases.keys()) || !labels.keys().eq(raw.keys()) {
        return Err("coverage roster mismatch".into());
    }
    for (id, label) in &labels {
        let captured = &raw[id]["ordinary"];
        let prompt = ids(&captured["prompt_ids"])?;
        let generated = ids(&captured["generated_ids"])?;
        let body = generated.strip_suffix(&[1]).unwrap_or(&generated);
        if tok.decode(body) != captured["text"] {
            return Err(format!("{id}: text differs from original emitted IDs").into());
        }
        let candidates = cases[id]["candidates"]
            .as_array()
            .ok_or("missing candidate list")?;
        let expected = label["expected"].as_str().map(normalize);
        let mut matching = Vec::new();
        for row in candidates {
            let start = usize::try_from(row["start"].as_u64().ok_or("missing span start")?)?;
            let end = usize::try_from(row["end"].as_u64().ok_or("missing span end")?)?;
            let body = prompt
                .get(start..end)
                .ok_or("candidate outside literal prompt")?;
            let decoded = tok.decode_bytes(body);
            if let (Ok(text), Some(expected)) = (std::str::from_utf8(&decoded), &expected) {
                if normalize(text) == *expected {
                    matching.push(json!({"start":start,"end":end,"original_ids":body}));
                }
            }
        }
        println!(
            "{}",
            json!({"case_id":id,"eligible_spans":candidates.len(),
            "answer_supported":expected.is_some(),"matching_spans":matching})
        );
    }
    Ok(())
}
