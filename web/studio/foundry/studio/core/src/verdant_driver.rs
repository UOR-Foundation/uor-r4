#![forbid(unsafe_code)]
//! In-memory virtual-FS effect driver for the Lean-certified `verdant_studio` binary.
//!
//! Runs `verdant_studio::run` deterministically inside `core.wasm` and natively in tests over
//! caller-supplied UTF-8 workspace files, refusing path traversal (`..`), paths outside
//! `/workspace`, and OS process spawning.

use std::collections::{BTreeMap, BTreeSet};

use serde_json::{json, Value};

use crate::verdant_studio::{
    run as engine_run, work as engine_work, Adt0 as Session, Adt2 as Event, Adt3 as Start,
    Adt4 as Failure, Adt5 as Kind, Adt6 as Entry, Adt7 as Shape, Adt9 as Request, Bytes, List,
};

const MAX_STEPS: usize = 250_000;
const VIRTUAL_INPUT_PATH: &str = ".verdant-input";
const PROVENANCE_RAW: &str = include_str!("verdant_provenance.json");

#[derive(Default)]
struct VirtualFs {
    files: BTreeMap<String, Vec<u8>>,
    dirs: BTreeSet<String>,
    initial_files: BTreeSet<String>,
    seeded_files: BTreeSet<String>,
    mutated_files: BTreeSet<String>,
    deleted_files: BTreeSet<String>,
}

impl VirtualFs {
    fn new(initial: &BTreeMap<String, String>, auto_init: bool) -> Result<Self, String> {
        let mut vfs = Self::default();
        vfs.dirs.insert(String::new());
        for (raw_path, content) in initial {
            let norm = normalize_path(raw_path).map_err(|msg| format!("{msg}: {raw_path}"))?;
            if norm.is_empty() {
                return Err(format!("invalid file path: {raw_path}"));
            }
            vfs.ensure_ancestors(&norm);
            vfs.initial_files.insert(norm.clone());
            vfs.files.insert(norm, content.as_bytes().to_vec());
        }
        if auto_init {
            vfs.seed_minimal_registers();
        }
        Ok(vfs)
    }

    fn seed_minimal_registers(&mut self) {
        for dir in [
            "model",
            "model/bindings",
            "model/encodings",
            "model/mappings",
            "model/matrix",
            "model/queue",
            "catalog",
            "app",
            "app/src",
            "app/src/Catalog",
            "studio",
            "studio/src",
            "stdlib",
            "stdlib/src",
        ] {
            self.ensure_ancestors(dir);
            self.dirs.insert(dir.to_owned());
        }
        let defaults: &[(&str, &str)] = &[
            ("model/requirements.json", "[]\n"),
            ("model/admissions.json", "[]\n"),
            ("model/owner-decisions.json", "[]\n"),
            ("model/strata.json", "[]\n"),
            ("model/register-lock.json", "[]\n"),
            ("model/authorities.toml", ""),
            ("model/ids.toml", "spec = \"template/2\"\n"),
            (
                "app/lexlean.toml",
                "spec = \"lexlean/project/1\"\nname = \"verdant-studio-core\"\nlanguage = \"1.2\"\nmodule_prefix = \"VerdantStudio\"\nsource_roots = [\"src\"]\nentrypoints = [\"src/Contract.lex.tex\"]\n",
            ),
            (
                "catalog/standards-index.csv",
                "id,domain,name,owner,phases,scope,adoption,adoption_code,source\n",
            ),
        ];
        for &(path, content) in defaults {
            if !self.files.contains_key(path) {
                self.ensure_ancestors(path);
                self.files.insert(path.to_owned(), content.as_bytes().to_vec());
                self.seeded_files.insert(path.to_owned());
            }
        }
    }

    fn ensure_ancestors(&mut self, norm: &str) {
        let mut cursor = String::new();
        let parts: Vec<&str> = norm.split('/').collect();
        for part in parts.iter().take(parts.len().saturating_sub(1)) {
            if part.is_empty() {
                continue;
            }
            if !cursor.is_empty() {
                cursor.push('/');
            }
            cursor.push_str(part);
            self.dirs.insert(cursor.clone());
        }
    }

    fn is_dir(&self, norm: &str) -> bool {
        if norm.is_empty() {
            return true;
        }
        if self.files.contains_key(norm) {
            return false;
        }
        if self.dirs.contains(norm) {
            return true;
        }
        let prefix = format!("{norm}/");
        self.files.keys().any(|k| k.starts_with(&prefix))
    }

    fn record_write(&mut self, norm: &str) {
        if norm == VIRTUAL_INPUT_PATH {
            return;
        }
        self.deleted_files.remove(norm);
        self.mutated_files.insert(norm.to_owned());
    }

    fn record_delete(&mut self, norm: &str) {
        if norm == VIRTUAL_INPUT_PATH {
            return;
        }
        self.mutated_files.remove(norm);
        if self.initial_files.contains(norm) {
            self.deleted_files.insert(norm.to_owned());
        }
    }

    fn handle(&mut self, request: Request) -> Result<Event, (u8, String)> {
        match request {
            Request::C0(path) => Ok(self.files_read(path.text())),
            Request::C1(path, data) => Ok(self.files_write(path.text(), data.octets())),
            Request::C2(path) => Ok(self.files_list(path.text())),
            Request::C3(path) => Ok(self.files_stat(path.text())),
            Request::C4(path) => Ok(self.files_create_dir(path.text())),
            Request::C5(path) => Ok(self.files_remove_file(path.text())),
            Request::C6(path) => Ok(self.files_remove_tree(path.text())),
            Request::C7(from, to) => Ok(self.files_rename(from.text(), to.text())),
            Request::C8(path) => Ok(self.files_canonical(path.text())),
            Request::C9(path) => Ok(self.files_lock(path.text())),
            Request::C10(_) | Request::C11(_, _) | Request::C12(_) => Ok(permission_refusal(
                "process execution is disabled in browser WASM",
            )),
            Request::C13(status, stdout, stderr) => {
                let out = String::from_utf8_lossy(stdout.octets()).into_owned();
                let err = String::from_utf8_lossy(stderr.octets()).into_owned();
                Err((status, if err.is_empty() { out } else { format!("{out}\x00{err}") }))
            }
        }
    }

    fn files_read(&self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        match self.files.get(&norm) {
            Some(bytes) => Event::C1(Ok(Bytes::lit(bytes))),
            None => not_found("file not found"),
        }
    }

    fn files_write(&mut self, raw: &str, octets: &[u8]) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if norm.is_empty() {
            return permission_refusal("cannot overwrite workspace root");
        }
        self.ensure_ancestors(&norm);
        self.files.insert(norm.clone(), octets.to_vec());
        self.record_write(&norm);
        Event::C2(Ok(()))
    }

    fn files_list(&self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if !self.is_dir(&norm) {
            return not_found("directory not found");
        }
        let prefix = if norm.is_empty() {
            String::new()
        } else {
            format!("{norm}/")
        };
        let mut children: BTreeSet<String> = BTreeSet::new();
        for path in self.files.keys() {
            if let Some(rest) = path.strip_prefix(&prefix) {
                if !rest.is_empty() {
                    let head = rest.split('/').next().unwrap_or(rest);
                    children.insert(head.to_owned());
                }
            }
        }
        for dir in &self.dirs {
            if let Some(rest) = dir.strip_prefix(&prefix) {
                if !rest.is_empty() {
                    let head = rest.split('/').next().unwrap_or(rest);
                    children.insert(head.to_owned());
                }
            }
        }
        let items: Vec<Vec<u8>> = children.into_iter().map(String::into_bytes).collect();
        Event::C3(Ok(bytes_list(items)))
    }

    fn files_stat(&self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if let Some(bytes) = self.files.get(&norm) {
            return Event::C4(Ok(Entry::C0(
                Shape::C0,
                bytes.len() as u64,
                Some((1, synthetic_inode(&norm))),
            )));
        }
        if self.is_dir(&norm) {
            return Event::C4(Ok(Entry::C0(
                Shape::C1,
                0,
                Some((1, synthetic_inode(&norm))),
            )));
        }
        not_found("path not found")
    }

    fn files_create_dir(&mut self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if !norm.is_empty() {
            self.ensure_ancestors(&norm);
            self.dirs.insert(norm);
        }
        Event::C2(Ok(()))
    }

    fn files_remove_file(&mut self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if self.files.remove(&norm).is_some() {
            self.record_delete(&norm);
            Event::C2(Ok(()))
        } else {
            not_found("file not found")
        }
    }

    fn files_remove_tree(&mut self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if norm.is_empty() {
            return permission_refusal("cannot remove workspace root");
        }
        let prefix = format!("{norm}/");
        let to_remove: Vec<String> = self
            .files
            .keys()
            .filter(|k| *k == &norm || k.starts_with(&prefix))
            .cloned()
            .collect();
        let dir_remove: Vec<String> = self
            .dirs
            .iter()
            .filter(|d| *d == &norm || d.starts_with(&prefix))
            .cloned()
            .collect();
        if to_remove.is_empty() && dir_remove.is_empty() {
            return not_found("path not found");
        }
        for path in to_remove {
            self.files.remove(&path);
            self.record_delete(&path);
        }
        for d in dir_remove {
            self.dirs.remove(&d);
        }
        Event::C2(Ok(()))
    }

    fn files_rename(&mut self, from_raw: &str, to_raw: &str) -> Event {
        let (Ok(from), Ok(to)) = (normalize_path(from_raw), normalize_path(to_raw)) else {
            return permission_refusal("invalid workspace path");
        };
        if from.is_empty() || to.is_empty() {
            return permission_refusal("cannot rename workspace root");
        }
        if let Some(bytes) = self.files.remove(&from) {
            self.record_delete(&from);
            self.ensure_ancestors(&to);
            self.files.insert(to.clone(), bytes);
            self.record_write(&to);
            return Event::C2(Ok(()));
        }
        if self.is_dir(&from) {
            let prefix = format!("{from}/");
            let moving: Vec<String> = self
                .files
                .keys()
                .filter(|k| k.starts_with(&prefix))
                .cloned()
                .collect();
            self.ensure_ancestors(&to);
            self.dirs.insert(to.clone());
            for old_path in moving {
                if let Some(bytes) = self.files.remove(&old_path) {
                    let suffix = old_path.strip_prefix(&prefix).unwrap_or("");
                    let new_path = format!("{to}/{suffix}");
                    self.record_delete(&old_path);
                    self.ensure_ancestors(&new_path);
                    self.files.insert(new_path.clone(), bytes);
                    self.record_write(&new_path);
                }
            }
            self.dirs.remove(&from);
            return Event::C2(Ok(()));
        }
        not_found("source path not found")
    }

    fn files_canonical(&self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if self.files.contains_key(&norm) || self.is_dir(&norm) {
            let abs = if norm.is_empty() {
                "/workspace".to_owned()
            } else {
                format!("/workspace/{norm}")
            };
            Event::C5(Ok(Bytes::lit(abs.as_bytes())))
        } else {
            not_found("path not found")
        }
    }

    fn files_lock(&mut self, raw: &str) -> Event {
        let Ok(norm) = normalize_path(raw) else {
            return permission_refusal("invalid workspace path");
        };
        if norm.is_empty() {
            return permission_refusal("cannot lock workspace root");
        }
        self.ensure_ancestors(&norm);
        self.files.entry(norm).or_default();
        Event::C2(Ok(()))
    }
}

fn normalize_path(raw: &str) -> Result<String, &'static str> {
    if raw.contains('\0') {
        return Err("NUL byte in path");
    }
    let slash = raw.replace('\\', "/");
    let stripped = if slash == "/workspace" {
        ""
    } else if let Some(rest) = slash.strip_prefix("/workspace/") {
        rest
    } else if slash.starts_with('/') {
        return Err("absolute path outside /workspace is not permitted");
    } else {
        slash.as_str()
    };
    let mut parts: Vec<&str> = Vec::new();
    for seg in stripped.split('/') {
        match seg {
            "" | "." => {}
            ".." => return Err("path traversal is not permitted"),
            other => parts.push(other),
        }
    }
    Ok(parts.join("/"))
}

fn synthetic_inode(norm: &str) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for &b in norm.as_bytes() {
        hash ^= u64::from(b);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash.max(1)
}

fn permission_refusal(msg: &str) -> Event {
    Event::C2(Err(Failure::C0(Kind::C2, Bytes::lit(msg.as_bytes()))))
}

fn not_found(msg: &str) -> Event {
    Event::C2(Err(Failure::C0(Kind::C0, Bytes::lit(msg.as_bytes()))))
}

fn bytes_list(mut items: Vec<Vec<u8>>) -> List<Bytes> {
    let mut out = List::nil();
    while let Some(last) = items.pop() {
        out = List::cons(Bytes::lit(&last), out);
    }
    out
}

fn pairs_list(mut items: Vec<(Vec<u8>, Vec<u8>)>) -> List<(Bytes, Bytes)> {
    let mut out = List::nil();
    while let Some((k, v)) = items.pop() {
        out = List::cons((Bytes::lit(&k), Bytes::lit(&v)), out);
    }
    out
}

fn build_start(args: &[String]) -> Event {
    let arg_bytes: Vec<Vec<u8>> = args.iter().map(|s| s.as_bytes().to_vec()).collect();
    let dir = Ok(Bytes::lit(b"/workspace"));
    let exe = Ok(Bytes::lit(b"/workspace/verdant_studio"));
    let env_pairs = Vec::new();
    Event::C0(Start::C0(
        bytes_list(arg_bytes),
        dir,
        exe,
        pairs_list(env_pairs),
        false,
    ))
}

fn resolve_args(raw_args: &[String], has_inline: bool) -> Vec<String> {
    let mut out: Vec<String> = raw_args
        .iter()
        .map(|a| {
            if has_inline && a == "-" {
                VIRTUAL_INPUT_PATH.to_owned()
            } else {
                a.clone()
            }
        })
        .collect();
    if has_inline && !out.is_empty() {
        let op = out[0].as_str();
        let single_file_op = matches!(
            op,
            "admit"
                | "stage-bindings"
                | "stage-mappings"
                | "stage-matrix"
                | "stage-admissions"
                | "stage-decisions"
                | "stage-encodings"
                | "admit-encoding"
                | "record-decision"
                | "ingest-index"
                | "ingest-authority"
                | "merge-gate"
                | "read-xml"
                | "read-xsd"
        );
        if single_file_op && out.len() == 1 {
            out.push(VIRTUAL_INPUT_PATH.to_owned());
        } else if op == "propose-encoding"
            && out.len() >= 3
            && out[1] != VIRTUAL_INPUT_PATH
            && !out[1].ends_with(".json")
            && !out[1].contains('/')
        {
            out.insert(1, VIRTUAL_INPUT_PATH.to_owned());
        }
    }
    out
}

fn provenance_json() -> Value {
    serde_json::from_str(PROVENANCE_RAW).unwrap_or_else(|_| json!({}))
}

/// Run a `verdant_studio` CLI operation against a virtual workspace described as JSON:
/// `{ args: [...], files?: { path: text }, inline_input?: string, auto_init?: bool }`.
pub fn run_from_json(value: &Value) -> Value {
    let raw_args: Vec<String> = match value["args"].as_array() {
        Some(arr) => arr
            .iter()
            .filter_map(|v| v.as_str().map(str::to_owned))
            .collect(),
        None => return json!({ "ok": false, "error": "args must be an array of strings" }),
    };
    let mut initial = BTreeMap::new();
    if let Some(obj) = value["files"].as_object() {
        for (k, v) in obj {
            let Some(text) = v.as_str() else {
                return json!({ "ok": false, "error": format!("file {k} content must be a string") });
            };
            initial.insert(k.clone(), text.to_owned());
        }
    }
    let auto_init = value["auto_init"].as_bool().unwrap_or(true);
    let inline_input = value["inline_input"].as_str();
    let args = resolve_args(&raw_args, inline_input.is_some());

    let mut vfs = match VirtualFs::new(&initial, auto_init) {
        Ok(v) => v,
        Err(err) => return json!({ "ok": false, "error": err }),
    };
    if let Some(input_text) = inline_input {
        vfs.files
            .insert(VIRTUAL_INPUT_PATH.to_owned(), input_text.as_bytes().to_vec());
    }

    let work_before = engine_work();
    let mut state: Option<Session> = None;
    let mut event = build_start(&args);
    let mut steps = 0usize;

    let (status, stdout, stderr) = loop {
        if steps >= MAX_STEPS {
            return json!({
                "ok": false,
                "status": 124,
                "stdout": "",
                "stderr": "verdant_studio exceeded virtual step budget",
                "written_files": {},
                "deleted_files": [],
                "steps": steps,
                "provenance": provenance_json(),
            });
        }
        steps += 1;
        match engine_run(state, event) {
            Ok((kept, request)) => {
                state = Some(kept);
                match vfs.handle(request) {
                    Ok(next_event) => event = next_event,
                    Err((code, combined)) => {
                        let (out, err) = match combined.split_once('\x00') {
                            Some((o, e)) => (o.to_owned(), e.to_owned()),
                            None => (combined, String::new()),
                        };
                        break (code, out, err);
                    }
                }
            }
            Err(_) => {
                break (
                    70,
                    String::new(),
                    "lexlean: arithmetic overflow in verdant_studio".to_owned(),
                );
            }
        }
    };

    let mut written_files: BTreeMap<String, String> = BTreeMap::new();
    let mut deleted_files: Vec<String> = Vec::new();
    if status == 0 {
        if !vfs.mutated_files.is_empty() {
            let mut export_paths: BTreeSet<String> = vfs.mutated_files.clone();
            export_paths.extend(vfs.seeded_files.iter().cloned());
            for path in export_paths {
                if let Some(bytes) = vfs.files.get(&path) {
                    written_files.insert(path, String::from_utf8_lossy(bytes).into_owned());
                }
            }
        }
        deleted_files.extend(vfs.deleted_files.into_iter());
    }

    json!({
        "ok": status == 0,
        "status": status,
        "stdout": stdout,
        "stderr": stderr,
        "written_files": written_files,
        "deleted_files": deleted_files,
        "work_units": engine_work().saturating_sub(work_before),
        "steps": steps,
        "provenance": provenance_json(),
    })
}
