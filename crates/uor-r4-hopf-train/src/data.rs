//! Corpus stream with the reference script's exact record order (`stream_text_records`,
//! `extract_record_text`, `random.Random(42)`), its tokenization (`tokenizers`, the same Rust core
//! the Python binding wraps) and its micro-batch slicing. The stream state serializes, so a resumed
//! run continues the same token sequence (B5).

use std::collections::HashMap;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::pyjson::float_repr;

/// The script's nine Studio tool dialogues, already in ChatML, dumped from the script itself.
pub fn tool_texts() -> Vec<String> {
    serde_json::from_str(include_str!("studio_tools.json")).expect("studio_tools.json")
}

// ---------------------------------------------------------------- CPython's random.Random

/// MT19937 as in CPython's `_randommodule.c`.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct PyRandom {
    mt: Vec<u32>,
    idx: usize,
}

impl PyRandom {
    /// `random.Random(seed)` for a non-negative integer seed: `init_by_array` over its 32-bit words.
    pub fn new(seed: u64) -> Self {
        let mut key = vec![seed as u32];
        if seed >> 32 != 0 {
            key.push((seed >> 32) as u32);
        }
        let mut r = PyRandom {
            mt: vec![0; 624],
            idx: 624,
        };
        r.init_genrand(19650218);
        let (n, kl) = (624usize, key.len());
        let (mut i, mut j) = (1usize, 0usize);
        for _ in 0..n.max(kl) {
            let p = r.mt[i - 1] ^ (r.mt[i - 1] >> 30);
            r.mt[i] = (r.mt[i] ^ p.wrapping_mul(1664525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= n {
                r.mt[0] = r.mt[n - 1];
                i = 1;
            }
            if j >= kl {
                j = 0;
            }
        }
        for _ in 0..n - 1 {
            let p = r.mt[i - 1] ^ (r.mt[i - 1] >> 30);
            r.mt[i] = (r.mt[i] ^ p.wrapping_mul(1566083941)).wrapping_sub(i as u32);
            i += 1;
            if i >= n {
                r.mt[0] = r.mt[n - 1];
                i = 1;
            }
        }
        r.mt[0] = 0x8000_0000;
        r
    }

    fn init_genrand(&mut self, s: u32) {
        self.mt[0] = s;
        for i in 1..624 {
            let p = self.mt[i - 1] ^ (self.mt[i - 1] >> 30);
            self.mt[i] = p.wrapping_mul(1812433253).wrapping_add(i as u32);
        }
        self.idx = 624;
    }

    fn genrand(&mut self) -> u32 {
        const UPPER: u32 = 0x8000_0000;
        const LOWER: u32 = 0x7fff_ffff;
        const MATRIX_A: u32 = 0x9908_b0df;
        if self.idx >= 624 {
            for k in 0..624 {
                let y = (self.mt[k] & UPPER) | (self.mt[(k + 1) % 624] & LOWER);
                self.mt[k] =
                    self.mt[(k + 397) % 624] ^ (y >> 1) ^ if y & 1 != 0 { MATRIX_A } else { 0 };
            }
            self.idx = 0;
        }
        let mut y = self.mt[self.idx];
        self.idx += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    /// `random()`: 53 bits from two draws.
    pub fn random(&mut self) -> f64 {
        let a = (self.genrand() >> 5) as f64;
        let b = (self.genrand() >> 6) as f64;
        (a * 67108864.0 + b) * (1.0 / 9007199254740992.0)
    }

    /// `_randbelow_with_getrandbits(n)`, n in 1..=2^32.
    pub fn randbelow(&mut self, n: u64) -> u64 {
        assert!(
            n >= 1 && n <= 1 << 32,
            "randbelow({n}) outside the supported range"
        );
        let k = 64 - n.leading_zeros();
        loop {
            let r = (self.genrand() >> (32 - k)) as u64;
            if r < n {
                return r;
            }
        }
    }

    pub fn shuffle<T>(&mut self, x: &mut [T]) {
        for i in (1..x.len()).rev() {
            let j = self.randbelow(i as u64 + 1) as usize;
            x.swap(i, j);
        }
    }

    pub fn choice(&mut self, n: usize) -> usize {
        self.randbelow(n as u64) as usize
    }
}

// ---------------------------------------------------------------- Python text semantics

/// `str.isspace()`: Unicode White_Space plus the ASCII separators U+001C..U+001F.
fn py_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

fn py_strip(s: &str) -> &str {
    s.trim_matches(py_space)
}

/// Python truthiness of a parsed JSON value.
fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}

fn num_str(n: &serde_json::Number) -> String {
    if n.is_i64() || n.is_u64() {
        n.to_string()
    } else {
        float_repr(n.as_f64().unwrap_or(f64::NAN))
    }
}

/// `repr()` of a str, for containers rendered by `str()`.
fn py_repr_str(s: &str) -> String {
    let q = if s.contains('\'') && !s.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut o = String::with_capacity(s.len() + 2);
    o.push(q);
    for c in s.chars() {
        match c {
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            '\r' => o.push_str("\\r"),
            '\t' => o.push_str("\\t"),
            c if c == q => {
                o.push('\\');
                o.push(c)
            }
            c if (c as u32) < 0x20 || (0x7f..=0xa0).contains(&(c as u32)) || c == '\u{ad}' => {
                o.push_str(&format!("\\x{:02x}", c as u32))
            }
            c if matches!(c as u32, 0x2028 | 0x2029 | 0x200b..=0x200f | 0xfeff) => {
                o.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => o.push(c),
        }
    }
    o.push(q);
    o
}

fn py_repr(v: &Value) -> String {
    match v {
        Value::String(s) => py_repr_str(s),
        other => py_str(other),
    }
}

/// `str(value)` of a parsed JSON value. Integers beyond 64 bits, and repr escapes of rare
/// non-printable characters inside containers, are outside what this reproduces.
pub fn py_str(v: &Value) -> String {
    match v {
        Value::Null => "None".into(),
        Value::Bool(true) => "True".into(),
        Value::Bool(false) => "False".into(),
        Value::Number(n) => num_str(n),
        Value::String(s) => s.clone(),
        Value::Array(a) => format!("[{}]", a.iter().map(py_repr).collect::<Vec<_>>().join(", ")),
        Value::Object(o) => format!(
            "{{{}}}",
            o.iter()
                .map(|(k, v)| format!("{}: {}", py_repr_str(k), py_repr(v)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    }
}

fn get_str(o: &serde_json::Map<String, Value>, k: &str, default: &str) -> String {
    o.get(k).map(py_str).unwrap_or_else(|| default.to_string())
}

fn chat(role: &str, content: &str) -> String {
    format!("<|im_start|>{role}\n{content}<|im_end|>\n")
}

fn think(reasoning: &Value, ans: &str) -> String {
    format!("<think>\n{}\n</think>\n{ans}", py_str(reasoning))
}

/// `extract_record_text`, branch for branch.
pub fn extract_record_text(v: &Value) -> Option<String> {
    let o = v.as_object()?;
    let is_list = |k: &str| o.get(k).is_some_and(Value::is_array);
    // donor-jsonl (D87): messages are user turns, turns[i] holds the answer to messages[i].
    if is_list("messages")
        && is_list("turns")
        && o["turns"].as_array().is_some_and(|t| {
            !t.is_empty()
                && t.iter()
                    .all(|t| t.as_object().is_some_and(|t| t.contains_key("answer")))
        })
    {
        let mut parts = String::new();
        for (m, t) in o["messages"]
            .as_array()
            .unwrap()
            .iter()
            .zip(o["turns"].as_array().unwrap())
        {
            let Some(m) = m.as_object() else { continue };
            let t = t.as_object().unwrap();
            parts += &chat(&get_str(m, "role", "user"), &get_str(m, "content", ""));
            let mut ans = get_str(t, "answer", "");
            if let Some(r) = t.get("reasoning").filter(|r| truthy(r)) {
                ans = think(r, &ans);
            }
            parts += &chat("assistant", &ans);
        }
        return (!parts.is_empty()).then_some(parts);
    }
    if is_list("messages") {
        let mut parts = String::new();
        for m in o["messages"].as_array().unwrap() {
            let Some(m) = m.as_object() else { continue };
            let role = get_str(m, "role", "user");
            let mut content = get_str(m, "content", "");
            if let Some(r) = m.get("reasoning_content").filter(|r| truthy(r)) {
                if role == "assistant" {
                    content = think(r, &content);
                }
            }
            parts += &chat(&role, &content);
        }
        return (!parts.is_empty()).then_some(parts);
    }
    if is_list("conversations") {
        let map: HashMap<&str, &str> = [
            ("human", "user"),
            ("user", "user"),
            ("gpt", "assistant"),
            ("assistant", "assistant"),
            ("system", "system"),
        ]
        .into_iter()
        .collect();
        let mut parts = String::new();
        for m in o["conversations"].as_array().unwrap() {
            let Some(m) = m.as_object() else { continue };
            let from = m
                .get("from")
                .map(py_str)
                .unwrap_or_else(|| get_str(m, "role", "user"))
                .to_lowercase();
            let role = map.get(from.as_str()).copied().unwrap_or("user");
            let val = m
                .get("value")
                .map(py_str)
                .unwrap_or_else(|| get_str(m, "content", ""));
            parts += &chat(role, &val);
        }
        return (!parts.is_empty()).then_some(parts);
    }
    let first = |keys: &[&str]| {
        keys.iter()
            .find_map(|k| o.get(*k))
            .map(py_str)
            .unwrap_or_default()
    };
    if o.contains_key("prompt")
        && ["response", "completion", "output"]
            .iter()
            .any(|k| o.contains_key(*k))
    {
        let mut ans = first(&["response", "completion", "output"]);
        let r = o
            .get("reasoning_content")
            .filter(|r| truthy(r))
            .or_else(|| o.get("reasoning"));
        if let Some(r) = r.filter(|r| truthy(r)) {
            ans = think(r, &ans);
        }
        return Some(format!(
            "{}{}",
            chat("user", &py_str(&o["prompt"])),
            chat("assistant", &ans)
        ));
    }
    if o.contains_key("instruction") && (o.contains_key("output") || o.contains_key("response")) {
        let inp = get_str(o, "input", "");
        let inp = py_strip(&inp);
        let ins = py_str(&o["instruction"]);
        let user = if inp.is_empty() {
            ins
        } else {
            format!("{ins}\n\n{inp}")
        };
        return Some(format!(
            "{}{}",
            chat("user", &user),
            chat("assistant", &first(&["output", "response"]))
        ));
    }
    if o.contains_key("question") && o.contains_key("answer") {
        return Some(format!(
            "{}{}",
            chat("user", &py_str(&o["question"])),
            chat("assistant", &py_str(&o["answer"]))
        ));
    }
    ["text", "content", "body", "markdown"]
        .iter()
        .find_map(|k| o.get(*k).filter(|v| truthy(v)).map(py_str))
}

// ---------------------------------------------------------------- files

const EXTS: [&str; 6] = [".jsonl", ".jsonl.gz", ".json", ".parquet", ".txt", ".md"];

/// `discover_data_files`: `os.walk` order (directory entries in `readdir` order, files sorted
/// within each directory, symlinked directories listed but not entered), or the one named file.
pub fn discover(spec: &Path) -> std::io::Result<Vec<PathBuf>> {
    fn walk(dir: &Path, out: &mut Vec<PathBuf>) -> std::io::Result<()> {
        let (mut dirs, mut names) = (Vec::new(), Vec::new());
        for e in fs::read_dir(dir)? {
            let e = e?;
            let p = e.path();
            if p.is_dir() {
                if !e.file_type()?.is_symlink() {
                    dirs.push(p);
                }
            } else {
                names.push(e.file_name().to_string_lossy().into_owned());
            }
        }
        names.sort();
        for n in names {
            let low = n.to_lowercase();
            if EXTS.iter().any(|x| low.ends_with(x)) {
                out.push(dir.join(&n));
            }
        }
        for d in dirs {
            walk(&d, out)?;
        }
        Ok(())
    }
    let mut out = Vec::new();
    if spec.is_dir() {
        walk(spec, &mut out)?;
    } else if spec.exists() {
        out.push(spec.to_path_buf());
    }
    Ok(out)
}

/// UTF-8 with `errors="ignore"`: invalid byte sequences are dropped.
fn decode_ignore(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len());
    for chunk in bytes.utf8_chunks() {
        s.push_str(chunk.valid());
    }
    s
}

/// Text-mode lines with universal newlines: `\n`, `\r\n` and `\r` all end a line.
fn next_line(text: &str, pos: usize) -> Option<(&str, usize)> {
    if pos >= text.len() {
        return None;
    }
    let rest = &text[pos..];
    match rest.find(['\n', '\r']) {
        None => Some((rest, text.len())),
        Some(i) => {
            let end = if rest[i..].starts_with("\r\n") {
                i + 2
            } else {
                i + 1
            };
            Some((&rest[..i], pos + end))
        }
    }
}

#[derive(Debug)]
pub enum DataError {
    NoFiles(PathBuf),
    Io(PathBuf, std::io::Error),
    /// The reference reads Parquet through pyarrow; this loader refuses it instead of skipping it.
    Parquet(PathBuf),
}

impl std::fmt::Display for DataError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            DataError::NoFiles(p) => write!(f, "no readable corpus files under {}", p.display()),
            DataError::Io(p, e) => write!(f, "{}: {e}", p.display()),
            DataError::Parquet(p) => write!(
                f,
                "{}: Parquet input is not supported by the Rust loader",
                p.display()
            ),
        }
    }
}

impl std::error::Error for DataError {}

enum Body {
    Lines { text: String, jsonl: bool },
    Items(Vec<Value>),
}

fn load(p: &Path) -> Result<Body, DataError> {
    let low = p.to_string_lossy().to_lowercase();
    if low.ends_with(".parquet") {
        return Err(DataError::Parquet(p.to_path_buf()));
    }
    let raw = fs::read(p).map_err(|e| DataError::Io(p.to_path_buf(), e))?;
    let bytes = if low.ends_with(".gz") {
        let mut d = Vec::new();
        flate2::read::MultiGzDecoder::new(&raw[..])
            .read_to_end(&mut d)
            .map_err(|e| DataError::Io(p.to_path_buf(), e))?;
        d
    } else {
        raw
    };
    let text = decode_ignore(&bytes);
    if low.ends_with(".json") {
        // json.load failure skips the whole file; a list is iterated, anything else is one item.
        return Ok(Body::Items(match serde_json::from_str::<Value>(&text) {
            Ok(Value::Array(a)) => a,
            Ok(v) => vec![v],
            Err(_) => Vec::new(),
        }));
    }
    Ok(Body::Lines {
        jsonl: low.ends_with(".jsonl") || low.ends_with(".jsonl.gz"),
        text,
    })
}

// ---------------------------------------------------------------- the stream

/// Everything needed to continue the stream exactly where it stopped.
#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct StreamState {
    pub rng: PyRandom,
    /// This epoch's shuffled file order (indices into the discovered list), if an epoch started.
    pub order: Option<Vec<usize>>,
    /// Position in `order`.
    pub file: usize,
    /// Byte offset into the decoded file (line files) or the item index (`.json`).
    pub pos: usize,
    /// A record text due right after a tool sample that preceded it.
    pub pending: Option<String>,
    pub texts: u64,
}

pub struct Stream {
    files: Vec<PathBuf>,
    mix: f64,
    tools: Vec<String>,
    body: Option<Body>,
    pub state: StreamState,
}

impl Stream {
    pub fn new(spec: &Path, mix: f64) -> Result<Self, DataError> {
        let files = discover(spec).map_err(|e| DataError::Io(spec.to_path_buf(), e))?;
        if files.is_empty() {
            return Err(DataError::NoFiles(spec.to_path_buf()));
        }
        let state = StreamState {
            rng: PyRandom::new(42),
            order: None,
            file: 0,
            pos: 0,
            pending: None,
            texts: 0,
        };
        Ok(Stream {
            files,
            mix,
            tools: tool_texts(),
            body: None,
            state,
        })
    }

    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    /// Continue from a saved state (the same corpus must be given).
    pub fn restore(&mut self, state: StreamState) {
        self.state = state;
        self.body = None;
    }

    fn maybe_tool(&mut self) -> Option<String> {
        if self.mix > 0.0 && self.state.rng.random() < self.mix {
            let i = self.state.rng.choice(self.tools.len());
            return Some(self.tools[i].clone());
        }
        None
    }

    /// One record's yield: an optional tool sample first, then the record's text if it has one.
    fn emit(&mut self, text: Option<String>) -> Option<String> {
        match self.maybe_tool() {
            Some(tool) => {
                self.state.pending = text;
                Some(tool)
            }
            None => text,
        }
    }

    /// `next(stream)`.
    pub fn next_text(&mut self) -> Result<String, DataError> {
        let out = self.next_inner()?;
        self.state.texts += 1;
        Ok(out)
    }

    fn next_inner(&mut self) -> Result<String, DataError> {
        if let Some(p) = self.state.pending.take() {
            return Ok(p);
        }
        loop {
            let order_len = self.state.order.as_ref().map(|o| o.len());
            if order_len.is_none_or(|n| self.state.file >= n) {
                let mut order: Vec<usize> = (0..self.files.len()).collect();
                self.state.rng.shuffle(&mut order);
                self.state.order = Some(order);
                self.state.file = 0;
                self.state.pos = 0;
                self.body = None;
            }
            if self.body.is_none() {
                let idx = self.state.order.as_ref().unwrap()[self.state.file];
                self.body = Some(load(&self.files[idx])?);
            }
            enum Got {
                Eof,
                Blank,
                Record(Option<String>),
            }
            let pos = self.state.pos;
            let got = match self.body.as_ref().unwrap() {
                Body::Items(items) => match items.get(pos) {
                    None => Got::Eof,
                    Some(it) => Got::Record(extract_record_text(it)),
                },
                Body::Lines { text, jsonl } => match next_line(text, pos) {
                    None => Got::Eof,
                    Some((line, _)) => {
                        let line = py_strip(line);
                        if line.is_empty() {
                            Got::Blank
                        } else if *jsonl || line.starts_with('{') {
                            Got::Record(
                                serde_json::from_str::<Value>(line)
                                    .ok()
                                    .and_then(|v| extract_record_text(&v)),
                            )
                        } else {
                            Got::Record(Some(format!("{line}\n")))
                        }
                    }
                },
            };
            self.state.pos = match self.body.as_ref().unwrap() {
                Body::Items(_) => pos + 1,
                Body::Lines { text, .. } => next_line(text, pos).map_or(pos, |(_, n)| n),
            };
            match got {
                Got::Eof => {
                    self.state.file += 1;
                    self.state.pos = 0;
                    self.body = None;
                }
                // A blank line: `continue` before the tool draw.
                Got::Blank => {}
                // `if txt:` drops an empty text, but the tool draw has already happened.
                Got::Record(text) => {
                    if let Some(t) = self.emit(text.filter(|t| !t.is_empty())) {
                        return Ok(t);
                    }
                }
            }
        }
    }
}

// ---------------------------------------------------------------- token batches

#[derive(Clone, Serialize, Deserialize, PartialEq, Debug)]
pub struct BatchState {
    pub stream: StreamState,
    pub buf: Vec<u32>,
}

/// `token_buf` and the micro-batch slicing of the training loop.
pub struct Batcher {
    pub stream: Stream,
    tok: tokenizers::Tokenizer,
    buf: Vec<u32>,
}

impl Batcher {
    pub fn new(
        stream: Stream,
        tokenizer_json: &Path,
    ) -> Result<Self, Box<dyn std::error::Error + Send + Sync>> {
        Ok(Batcher {
            stream,
            tok: tokenizers::Tokenizer::from_file(tokenizer_json)?,
            buf: Vec::new(),
        })
    }

    /// `tok.encode(text).ids` (special tokens added, as the binding's default).
    pub fn encode(&self, text: &str) -> Result<Vec<u32>, Box<dyn std::error::Error + Send + Sync>> {
        Ok(self.tok.encode(text, true)?.get_ids().to_vec())
    }

    /// The next `need` tokens of the stream.
    pub fn take(
        &mut self,
        need: usize,
    ) -> Result<Vec<u32>, Box<dyn std::error::Error + Send + Sync>> {
        while self.buf.len() < need {
            let t = self.stream.next_text()?;
            let ids = self.encode(&t)?;
            self.buf.extend(ids);
        }
        let rest = self.buf.split_off(need);
        Ok(std::mem::replace(&mut self.buf, rest))
    }

    pub fn state(&self) -> BatchState {
        BatchState {
            stream: self.stream.state.clone(),
            buf: self.buf.clone(),
        }
    }

    pub fn restore(&mut self, s: BatchState) {
        self.stream.restore(s.stream);
        self.buf = s.buf;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn py_text_rules() {
        assert_eq!(py_strip("\u{1c}\u{a0} x \t"), "x");
        assert_eq!(py_str(&serde_json::json!(1.5)), "1.5");
        assert_eq!(py_str(&serde_json::json!(true)), "True");
        assert_eq!(py_str(&serde_json::json!(["a", 1, null])), "['a', 1, None]");
        assert_eq!(py_str(&serde_json::json!({"k": "it's"})), "{'k': \"it's\"}");
        let t = "a\rb\r\nc\nd";
        let mut p = 0;
        let mut lines = Vec::new();
        while let Some((l, n)) = next_line(t, p) {
            lines.push(l.to_string());
            p = n;
        }
        assert_eq!(lines, ["a", "b", "c", "d"]);
    }

    #[test]
    fn mt_first_words_match_cpython() {
        // random.Random(42).random() for the first two draws (CPython 3.x).
        let mut r = PyRandom::new(42);
        assert_eq!(float_repr(r.random()), "0.6394267984578837");
        assert_eq!(float_repr(r.random()), "0.025010755222666936");
    }
}
