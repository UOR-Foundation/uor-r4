//! `open-memory`: a JSONL exact store for arbitrary `(entity, relation, value)` facts.
//!
//! One JSON object per input line, one per output line. `remember` writes (latest wins), `recall`
//! reads exactly, `facts` lists, `reset` clears. The model chooses the entity and relation; this
//! process only stores and returns them, so there is no tagger and no closed attribute set.

use std::io::{BufRead, Write};
use std::process::ExitCode;

use serde_json::{json, Value};
use uor_r4_integer::open_memory::OpenMemory;

/// The state file, when the process was started with `--state PATH`.
fn state_path() -> Option<std::path::PathBuf> {
    let mut args = std::env::args().skip(1);
    while let Some(argument) = args.next() {
        if argument == "--state" {
            return args.next().map(std::path::PathBuf::from);
        }
    }
    None
}

fn save(state: &Option<std::path::PathBuf>, memory: &OpenMemory) {
    if let Some(path) = state {
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        let _ = std::fs::write(path, memory.to_jsonl());
    }
}

fn main() -> ExitCode {
    let stdin = std::io::stdin();
    let stdout = std::io::stdout();
    let mut out = stdout.lock();
    let state = state_path();
    let mut memory = OpenMemory::default();
    if let Some(path) = &state {
        if let Ok(text) = std::fs::read_to_string(path) {
            memory.load_jsonl(&text);
        }
    }
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let result = match serde_json::from_str::<Value>(line) {
            Ok(value) => {
                let action = value
                    .get("action")
                    .and_then(Value::as_str)
                    .or_else(|| value.get("tool").and_then(Value::as_str))
                    .unwrap_or("");
                let mutating = matches!(action, "remember" | "forget" | "reset");
                let result = handle(&mut memory, &value);
                if mutating {
                    save(&state, &memory);
                }
                result
            }
            Err(error) => json!({"ok": false, "error": format!("bad json: {error}")}),
        };
        if writeln!(out, "{result}").is_err() {
            break;
        }
        let _ = out.flush();
    }
    ExitCode::SUCCESS
}

fn handle(memory: &mut OpenMemory, value: &Value) -> Value {
    let action = value
        .get("action")
        .and_then(Value::as_str)
        .or_else(|| value.get("tool").and_then(Value::as_str))
        .unwrap_or("");
    match action {
        "remember" => {
            let entity = value.get("entity").and_then(Value::as_str).unwrap_or("");
            let relation = value.get("relation").and_then(Value::as_str).unwrap_or("");
            let stored = value.get("value").and_then(Value::as_str).unwrap_or("");
            let ok = memory.remember(entity, relation, stored);
            json!({"ok": ok, "action": "remember"})
        }
        "recall" => {
            let entity = value.get("entity").and_then(Value::as_str).unwrap_or("");
            let relation = value.get("relation").and_then(Value::as_str).unwrap_or("");
            if relation.trim().is_empty() {
                // The record read: every relation for the entity, so a paraphrase of the relation
                // cannot miss a stored fact.
                let record: Vec<Value> = memory
                    .record(entity)
                    .into_iter()
                    .map(|(relation, stored)| json!({"relation": relation, "value": stored}))
                    .collect();
                return json!({
                    "ok": true,
                    "action": "recall",
                    "entity": entity.trim().to_lowercase(),
                    "record": record,
                });
            }
            json!({
                "ok": true,
                "action": "recall",
                "value": memory.recall(entity, relation),
            })
        }
        "entities" => {
            let entities: Vec<&str> = memory.entities();
            json!({"ok": true, "action": "entities", "entities": entities})
        }
        "search" => {
            let needle = value
                .get("query")
                .or_else(|| value.get("text"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let matches: Vec<Value> = memory
                .search(needle)
                .into_iter()
                .map(|(entity, relation, stored)| {
                    json!({"entity": entity, "relation": relation, "value": stored})
                })
                .collect();
            json!({"ok": true, "action": "search", "facts": matches})
        }
        "retrieve" => {
            let query = value
                .get("query")
                .or_else(|| value.get("text"))
                .and_then(Value::as_str)
                .unwrap_or("");
            let limit = value
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(8)
                .min(64) as usize;
            let facts: Vec<Value> = memory
                .retrieve(query, limit)
                .into_iter()
                .map(|(entity, relation, stored)| {
                    json!({"entity": entity, "relation": relation, "value": stored})
                })
                .collect();
            json!({"ok": true, "action": "retrieve", "facts": facts})
        }
        "recent" => {
            let limit = value
                .get("limit")
                .and_then(Value::as_u64)
                .unwrap_or(8)
                .min(64) as usize;
            let facts: Vec<Value> = memory
                .recent(limit)
                .into_iter()
                .map(|(entity, relation, stored)| {
                    json!({"entity": entity, "relation": relation, "value": stored})
                })
                .collect();
            json!({"ok": true, "action": "recent", "facts": facts})
        }
        "forget" => {
            let entity = value.get("entity").and_then(Value::as_str).unwrap_or("");
            let removed = memory.forget_entity(entity);
            json!({"ok": removed > 0, "action": "forget", "removed": removed})
        }
        "facts" => {
            let facts: Vec<Value> = memory
                .facts()
                .into_iter()
                .map(|(entity, relation, value)| {
                    json!({"entity": entity, "relation": relation, "value": value})
                })
                .collect();
            json!({"ok": true, "action": "facts", "facts": facts})
        }
        "reset" => {
            memory.reset();
            json!({"ok": true, "action": "reset"})
        }
        other => json!({"ok": false, "error": format!("unknown action {other:?}")}),
    }
}
