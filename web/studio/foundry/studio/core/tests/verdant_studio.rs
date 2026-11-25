//! Integration tests for the Lean-certified `verdant_studio` engine & virtual-FS driver.

use serde_json::{json, Value};
use sha2::{Digest, Sha256};

#[test]
fn vendored_verdant_studio_source_matches_provenance_sha256() {
    let lib_src = include_str!("../src/verdant_studio.rs");
    let prov: Value =
        serde_json::from_str(include_str!("../src/verdant_provenance.json")).expect("provenance JSON");
    let actual_sha = format!("{:x}", Sha256::digest(lib_src.as_bytes()));
    assert_eq!(
        prov["files"]["src/lib.rs"].as_str(),
        Some(actual_sha.as_str()),
        "vendored verdant_studio.rs must match provenance.json byte-for-byte"
    );
}

#[test]
fn check_next_agenda_admit_decision_and_encoding_work_over_virtual_fs() {
    // 1. Fresh auto-initialized project passes `check`, `next`, `agenda`.
    let check_empty = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["check"],
        "files": {},
        "auto_init": true
    }));
    assert_eq!(check_empty["ok"], true, "check empty failed: {check_empty}");
    assert!(check_empty["written_files"].as_object().unwrap().is_empty());

    let next_res = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["next"],
        "files": {},
        "auto_init": true
    }));
    assert_eq!(next_res["ok"], true, "next failed: {next_res}");

    let agenda_res = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["agenda"],
        "files": {},
        "auto_init": true
    }));
    assert_eq!(agenda_res["ok"], true, "agenda failed: {agenda_res}");

    // 2. Admit a stakeholder requirement and a construct citing it, then verify `check`.
    let admit_lines = [
        json!({
            "id": "REQ-UI-01",
            "statement": "The studio editor previews valid scenes live.",
            "stakeholder": "casey",
            "evidence": { "source": "studio" }
        })
        .to_string(),
        json!({
            "construct": "PreviewScene",
            "req": "REQ-UI-01"
        })
        .to_string(),
    ]
    .join("\n");

    let admit_res = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["admit"],
        "inline_input": admit_lines,
        "files": {},
        "auto_init": true
    }));
    assert_eq!(admit_res["ok"], true, "admit failed: {admit_res}");
    let written = admit_res["written_files"].as_object().expect("written files map");
    assert!(written.contains_key("model/requirements.json"));
    assert!(written.contains_key("model/admissions.json"));
    assert!(written.contains_key("model/register-lock.json"));

    // Subsequent `check` over the written workspace passes, and duplicate admit is refused.
    let recheck = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["check"],
        "files": written,
        "auto_init": true
    }));
    assert_eq!(recheck["ok"], true, "recheck failed: {recheck}");

    let dup_admit = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["admit"],
        "inline_input": admit_lines,
        "files": written,
        "auto_init": true
    }));
    assert_eq!(dup_admit["ok"], false, "duplicate admit must be refused");

    // 3. Record an owner decision and refuse duplicate timestamps.
    let dec_line = json!({
        "agent": "antigravity",
        "at": "2026-11-25T02:00:00Z",
        "quote": "Admit PreviewScene under REQ-UI-01",
        "requirements": ["REQ-UI-01"]
    })
    .to_string();
    let dec_res = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["record-decision"],
        "inline_input": dec_line,
        "files": written,
        "auto_init": true
    }));
    assert_eq!(dec_res["ok"], true, "record-decision failed: {dec_res}");
    let after_dec = dec_res["written_files"].as_object().expect("decision written");
    assert!(after_dec.contains_key("model/owner-decisions.json"));

    // Merge mutated files into workspace state.
    let mut ws = written.clone();
    for (k, v) in after_dec {
        ws.insert(k.clone(), v.clone());
    }
    let dup_dec = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["record-decision"],
        "inline_input": dec_line,
        "files": ws,
        "auto_init": true
    }));
    assert_eq!(dup_dec["ok"], false, "duplicate owner decision must be refused");

    // 4. Propose a JSON Schema 2020-12 encoding -> `.lex.tex`.
    let schema = json!({
        "title": "SceneNode",
        "type": "object",
        "properties": {
            "id": { "type": "string" },
            "visible": { "type": "boolean" }
        },
        "required": ["id", "visible"]
    })
    .to_string();
    let enc_res = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["propose-encoding", "SceneNode", "req", "REQ-UI-01"],
        "inline_input": schema,
        "files": ws,
        "auto_init": true
    }));
    assert_eq!(enc_res["ok"], true, "propose-encoding failed: {enc_res}");
    let enc_written = enc_res["written_files"].as_object().expect("encoding written");
    assert!(
        enc_written.contains_key("app/src/Catalog/SceneNode.lex.tex"),
        "expected Catalog/SceneNode.lex.tex in {enc_written:?}"
    );
}

#[test]
fn path_traversal_and_outside_workspace_paths_are_refused() {
    let traversal = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["check"],
        "files": { "../etc/passwd": "root:x:0:0" },
        "auto_init": false
    }));
    assert_eq!(traversal["ok"], false);

    let arg_traversal = hologram_forge_core::verdant_driver::run_from_json(&json!({
        "args": ["admit", "../../etc/passwd"],
        "files": {},
        "auto_init": true
    }));
    assert_eq!(arg_traversal["ok"], false);
}
