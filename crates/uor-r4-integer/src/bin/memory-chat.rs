//! `memory-chat`: a conversation against the exact slot memory.
//!
//! Statements are written to the store; questions are answered from it by a formed address, or
//! abstained. Nothing is generated: a returned value was stated earlier and is copied out verbatim,
//! which is the mechanism measured in `slot-address-check` and `slot-table-build`.
//!
//! Usage: `memory-chat [--artifact ARTIFACT --tokenizer TOKENIZER] [--table TABLE.json]` then one
//! utterance per line on stdin. A line ending in `?` is a question; anything else is a statement.
//! The artifact's `/18` tagger is used when no table file is given. The trunk fallback is off
//! unless `--trunk` is passed: a memory chat that cannot answer abstains rather than generating.

use std::io::{BufRead, Write};

use serde_json::json;
use sha2::{Digest, Sha256};
use uor_r4_integer::slot_memory::{SlotMemory, SlotTagger, ATTRIBUTES};
use uor_r4_integer::stack::{IntegerStackModel, StackChat};

fn main() -> std::process::ExitCode {
    let mut table_path: Option<String> = None;
    let mut artifact: Option<String> = None;
    let mut tokenizer: Option<String> = None;
    let mut protocol: u8 = 2;
    let mut reply_tokens: usize = 24;
    // The trunk is a diagnostic fallback and is off by default: a memory chat that cannot answer
    // abstains rather than letting a generated model invent (22 Nov).
    let mut trunk = false;
    let mut json_mode = false;
    let mut batch: Option<(String, String)> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        match a.as_str() {
            "--table" => table_path = args.next(),
            "--artifact" => artifact = args.next(),
            "--tokenizer" => tokenizer = args.next(),
            "--json" => json_mode = true,
            "--trunk" => trunk = true,
            "--protocol" => protocol = args.next().and_then(|v| v.parse().ok()).unwrap_or(2),
            "--reply-tokens" => reply_tokens = args.next().and_then(|v| v.parse().ok()).unwrap_or(24),
            "--batch" => {
                let input = args.next();
                let output = args.next();
                match (input, output) {
                    (Some(i), Some(o)) => batch = Some((i, o)),
                    _ => {
                        eprintln!("--batch wants INPUT OUT");
                        return std::process::ExitCode::FAILURE;
                    }
                }
            }
            other => {
                eprintln!("unknown argument {other}");
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    // The artifact first: a `/18` stack carries the tagger and the tokenizer it was fitted on, so
    // the file beside it is optional. A file given as well is an explicit override.
    let model = match (&artifact, &tokenizer) {
        (Some(artifact), _) => match IntegerStackModel::load(std::path::Path::new(artifact)) {
            Ok(model) => Some(model),
            Err(e) => {
                eprintln!("{artifact}: {e}");
                return std::process::ExitCode::FAILURE;
            }
        },
        _ => None,
    };
    if let (Some(model), Some(tokenizer)) = (&model, &tokenizer) {
        // A tagger is written in one tokenizer's words; a different tokenizer would split them
        // differently. The artifact records the SHA-256 it was fitted on.
        if let Some(expected) = model.slot_tagger_tokenizer_sha256() {
            let bytes = match std::fs::read(tokenizer) {
                Ok(bytes) => bytes,
                Err(e) => {
                    eprintln!("{tokenizer}: {e}");
                    return std::process::ExitCode::FAILURE;
                }
            };
            let digest = Sha256::digest(&bytes);
            let actual: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            if actual != expected {
                eprintln!(
                    "tokenizer {tokenizer} hashes to {actual}, but the artifact's tagger was fitted on {expected}"
                );
                return std::process::ExitCode::FAILURE;
            }
        }
    }
    let tagger = match (table_path.as_deref(), model.as_ref().and_then(|m| m.slot_tagger())) {
        (Some(path), _) => {
            let text = match std::fs::read_to_string(path) {
                Ok(text) => text,
                Err(e) => {
                    eprintln!("{path}: {e}");
                    return std::process::ExitCode::FAILURE;
                }
            };
            match SlotTagger::from_json(&text) {
                Ok(tagger) => {
                    if let Some(carried) = model.as_ref().and_then(|m| m.slot_tagger()) {
                        if carried.table() != tagger.table() {
                            eprintln!(
                                "table {path}: overrides the artifact's tagger ({} words differ)",
                                carried
                                    .table()
                                    .iter()
                                    .filter(|(w, a)| tagger.table().get(*w) != Some(a))
                                    .count()
                            );
                        }
                    }
                    tagger
                }
                Err(e) => {
                    eprintln!("{e}");
                    return std::process::ExitCode::FAILURE;
                }
            }
        }
        (None, Some(carried)) => {
            eprintln!(
                "tagger: artifact ({} words, fitted on tokenizer {})",
                carried.table().len(),
                model
                    .as_ref()
                    .and_then(|m| m.slot_tagger_tokenizer_sha256())
                    .unwrap_or("(unrecorded)")
            );
            carried.clone()
        }
        (None, None) => {
            eprintln!(
                "--table PATH is required when the artifact carries no tagger (the slot-table-build output)"
            );
            return std::process::ExitCode::FAILURE;
        }
    };
    let mut chat = match (&model, &tokenizer, trunk) {
        (Some(model), Some(tokenizer), true) => match StackChat::from_tokenizer_path(
            model,
            std::path::Path::new(tokenizer),
            protocol,
        ) {
            Ok(chat) => Some(chat),
            Err(e) => {
                eprintln!("tokenizer {tokenizer}: {e}");
                return std::process::ExitCode::FAILURE;
            }
        },
        _ => None,
    };
    if batch.is_some() && chat.is_none() {
        eprintln!("--batch generates trunk replies and needs --trunk with --artifact and --tokenizer");
        return std::process::ExitCode::FAILURE;
    }

    // Batch mode: generate one reply per prompt into JSONL, with the reference beside it, so the
    // chat gate can be graded offline. The memory is not consulted here — this measures the trunk.
    if let (Some((input, output)), Some(chat)) = (&batch, chat.as_mut()) {
        let reader = match std::fs::File::open(input) {
            Ok(file) => std::io::BufReader::new(file),
            Err(e) => {
                eprintln!("{input}: {e}");
                return std::process::ExitCode::FAILURE;
            }
        };
        let mut out = match std::fs::File::create(output) {
            Ok(file) => std::io::BufWriter::new(file),
            Err(e) => {
                eprintln!("{output}: {e}");
                return std::process::ExitCode::FAILURE;
            }
        };
        for line in std::io::BufRead::lines(reader) {
            let Ok(line) = line else { break };
            let Ok(row) = serde_json::from_str::<serde_json::Value>(&line) else { continue };
            let Some(prompt) = row.get("prompt").and_then(|p| p.as_str()) else { continue };
            let reference = row.get("reference").and_then(|r| r.as_str()).unwrap_or("");
            match chat.reply(prompt, reply_tokens) {
                Ok(reply) => {
                    let _ = writeln!(
                        out,
                        "{}",
                        serde_json::json!({"prompt": prompt, "model": reply.text.trim(), "reference": reference})
                    );
                }
                Err(e) => {
                    let _ = writeln!(
                        out,
                        "{}",
                        serde_json::json!({"prompt": prompt, "model": "", "reference": reference, "error": e.to_string()})
                    );
                }
            }
        }
        let _ = out.flush();
        return std::process::ExitCode::SUCCESS;
    }

    let mut memory = SlotMemory::default();
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if json_mode {
            let payload = if line.ends_with('?') {
                match memory.answer(&tagger, line) {
                    Some((entity, value)) => json!({
                        "user": line, "action": "answer", "entity": entity,
                        "attribute": attribute_name(&tagger, line), "value": value,
                    }),
                    None => match memory.typed_miss(&tagger, line) {
                        Some((entity, attribute)) => json!({
                            "user": line, "action": "abstain", "entity": entity,
                            "attribute": ATTRIBUTES[usize::from(attribute)],
                        }),
                        None => json!({"user": line, "action": "miss"}),
                    },
                }
            } else {
                match memory.write_statement(&tagger, line) {
                    Some((entity, attribute)) => json!({
                        "user": line, "action": "noted", "entity": entity,
                        "attribute": ATTRIBUTES[usize::from(attribute)],
                    }),
                    None => json!({"user": line, "action": "unread"}),
                }
            };
            let facts: Vec<_> = memory
                .facts()
                .into_iter()
                .map(|(entity, attribute, value)| {
                    json!({
                        "entity": entity,
                        "attribute": ATTRIBUTES[usize::from(attribute)],
                        "value": value,
                    })
                })
                .collect();
            let mut payload = payload;
            payload["facts"] = json!(facts);
            let _ = writeln!(out, "{payload}");
            continue;
        }
        let _ = writeln!(out, "user: {line}");
        if line.ends_with('?') {
            match memory.answer(&tagger, line) {
                Some((entity, value)) => {
                    let _ = writeln!(out, "assistant: {value}");
                    let _ = writeln!(out, "  [{entity} / {}]", attribute_name(&tagger, line));
                }
                None => {
                    // A formed address with no value abstains; it never falls through to the
                    // trunk, which would invent an answer for a slot the conversation opened.
                    if let Some((entity, attribute)) = memory.typed_miss(&tagger, line) {
                        let _ = writeln!(
                            out,
                            "assistant: I don't know that. [{entity} / {}]",
                            ATTRIBUTES[usize::from(attribute)]
                        );
                    } else {
                        match chat.as_mut() {
                            Some(chat) => match chat.reply(line, reply_tokens) {
                                Ok(reply) => {
                                    let _ = writeln!(out, "assistant: {}", reply.text.trim());
                                }
                                Err(e) => {
                                    let _ = writeln!(out, "assistant: (trunk error: {e})");
                                }
                            },
                            None => {
                                let _ = writeln!(out, "assistant: I don't know that.");
                            }
                        }
                    }
                }
            }
        } else {
            match memory.write_statement(&tagger, line) {
                Some((entity, attribute)) => {
                    let _ = writeln!(
                        out,
                        "assistant: noted ({entity} / {})",
                        ATTRIBUTES[attribute as usize]
                    );
                }
                None => match chat.as_mut() {
                    // Not a fact: the trunk answers, so a declarative turn is not dropped.
                    Some(chat) => match chat.reply(line, reply_tokens) {
                        Ok(reply) => {
                            let _ = writeln!(out, "assistant: {}", reply.text.trim());
                        }
                        Err(e) => {
                            let _ = writeln!(out, "assistant: (trunk error: {e})");
                        }
                    },
                    None => {
                        let _ = writeln!(out, "assistant: I couldn't read a fact there.");
                    }
                },
            }
        }
    }
    std::process::ExitCode::SUCCESS
}

fn attribute_name(tagger: &SlotTagger, question: &str) -> &'static str {
    tagger
        .attribute_of(question)
        .map(|a| ATTRIBUTES[a as usize])
        .unwrap_or("unknown")
}
