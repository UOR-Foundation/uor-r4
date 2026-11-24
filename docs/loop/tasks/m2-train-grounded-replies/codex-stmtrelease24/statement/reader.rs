#![forbid(unsafe_code)]

use serde::Deserialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::io::{self, BufRead, BufReader, Write};
use std::ops::Range;
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use uor_r4_reader_runtime::conjunction::route::Routes;
use uor_r4_tokenizer::ByteBpeTokenizer;

type Fallible<T> = Result<T, Box<dyn Error>>;

const BASELINE: &str = "/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind/reader";
const READER_SHA: &str = "4f935d529d57c3c8e888d1326d19c987fc88e0f90fec30cad752d6f6d67a9e1c";
const TOKENIZER_SHA: &str = "d36d3e8700a123e620012df77de195f244fbdb4d05d9e1aa7e77fa9407590f89";
const ROLES: [&str; 2] = ["job", "home"];
const MAX_VALUE: usize = 16;
const MAX_SENTENCE: usize = 96;
const MAX_WORD_DISTANCE: usize = 2;
const MAX_TOKEN_DISTANCE: u32 = 16;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    prompt: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Support {
    provenance: String,
    job: Vec<String>,
    home: Vec<String>,
    denial: Vec<String>,
    interrogative_prefix: Vec<String>,
}

struct Baseline {
    process: Child,
    requests: ChildStdin,
    receipts: BufReader<ChildStdout>,
}

struct Witness {
    role: usize,
    name: String,
    words: Vec<Vec<u32>>,
}

struct DeclarationReader {
    tokenizer: ByteBpeTokenizer,
    heads: Routes,
    witnesses: Vec<Witness>,
    contrast: [BTreeSet<Vec<u32>>; 2],
    denial: Vec<(String, Vec<u32>)>,
    interrogative: Vec<(String, Vec<u32>)>,
    period: u32,
    question: u32,
    exclamation: u32,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Distance {
    words: usize,
    shared: Reverse<usize>,
    tokens: u32,
}

#[derive(Clone, Copy)]
struct Match {
    role: usize,
    start: usize,
    witness: usize,
    distance: Distance,
}

fn verify(path: &Path, expected: &str) -> Fallible<Vec<u8>> {
    let bytes = fs::read(path)?;
    let actual = format!("{:x}", Sha256::digest(&bytes));
    if actual != expected {
        return Err(format!("{} changed: {actual}", path.display()).into());
    }
    Ok(bytes)
}

fn baseline_path(name: &str) -> PathBuf {
    Path::new(BASELINE).join(name)
}

impl Baseline {
    fn open() -> Fallible<Self> {
        let executable = baseline_path("bin/native-fact-reader");
        verify(&executable, READER_SHA)?;
        let mut process = Command::new(executable)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .spawn()?;
        let requests = process.stdin.take().ok_or("missing predecessor stdin")?;
        let receipts = BufReader::new(process.stdout.take().ok_or("missing predecessor stdout")?);
        Ok(Self {
            process,
            requests,
            receipts,
        })
    }

    fn read(&mut self, original: &str) -> Fallible<Value> {
        self.requests.write_all(original.as_bytes())?;
        self.requests.write_all(b"\n")?;
        self.requests.flush()?;
        let mut line = String::new();
        if self.receipts.read_line(&mut line)? == 0 {
            return Err("predecessor returned no receipt".into());
        }
        Ok(serde_json::from_str(&line)?)
    }

    fn finish(self) -> Fallible<()> {
        let Self {
            mut process,
            requests,
            receipts: _,
        } = self;
        drop(requests);
        if !process.wait()?.success() {
            return Err("predecessor exited unsuccessfully".into());
        }
        Ok(())
    }
}

fn words(tokenizer: &ByteBpeTokenizer, text: &str) -> Vec<Vec<u32>> {
    text.split_whitespace()
        .map(|word| tokenizer.encode(&format!(" {}", word.to_ascii_lowercase())))
        .collect()
}

// Insertions/deletions cost one native word lane and replacements cost two.
// The integer alignment retains token-vector identity within each lane.
fn ordered_apart(left: &[Vec<u32>], right: &[Vec<u32>]) -> usize {
    let mut previous: Vec<_> = (0..=right.len()).collect();
    let mut next = previous.clone();
    for (row, word) in left.iter().enumerate() {
        next[0] = row + 1;
        for (column, other) in right.iter().enumerate() {
            next[column + 1] = (previous[column + 1] + 1)
                .min(next[column] + 1)
                .min(previous[column] + 2 * usize::from(word != other));
        }
        std::mem::swap(&mut previous, &mut next);
    }
    previous[right.len()]
}

fn punctuation(tokenizer: &ByteBpeTokenizer, surface: &str) -> Fallible<u32> {
    match tokenizer.encode(surface).as_slice() {
        [id] => Ok(*id),
        _ => Err(format!("missing terminal token for {surface:?}").into()),
    }
}

fn marker_forms(tokenizer: &ByteBpeTokenizer, phrases: &[String]) -> Vec<(String, Vec<u32>)> {
    phrases
        .iter()
        .flat_map(|phrase| {
            let mut title = phrase.clone();
            title[..1].make_ascii_uppercase();
            [phrase.clone(), title]
                .into_iter()
                .flat_map(|form| [form.clone(), format!(" {form}")])
                .map(|form| (phrase.clone(), tokenizer.encode(&form)))
        })
        .collect()
}

fn range(value: &Value, tape_len: usize) -> Fallible<Range<usize>> {
    let [start, end] = serde_json::from_value::<[usize; 2]>(value.clone())?;
    if start >= end || end > tape_len {
        return Err("bad predecessor tape range".into());
    }
    Ok(start..end)
}

impl DeclarationReader {
    fn load() -> Fallible<Self> {
        let bytes = verify(&baseline_path("state/tokenizer.json"), TOKENIZER_SHA)?;
        let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes)
            .ok_or("invalid predecessor tokenizer")?;
        let support: Support = serde_json::from_str(include_str!("support.json"))?;
        if support.provenance.is_empty() {
            return Err("missing witness provenance".into());
        }
        let mut records = BTreeMap::new();
        for (role, phrases) in [support.job, support.home].into_iter().enumerate() {
            for name in phrases {
                let tokens = tokenizer.encode(&name);
                if name.split_whitespace().count() < 3
                    || records.insert(tokens, (role, name)).is_some()
                {
                    return Err("short or duplicate witness head".into());
                }
            }
        }
        let heads = Routes::of(records.keys().cloned().collect(), 0, MAX_SENTENCE);
        let witnesses = (0..heads.len())
            .map(|index| {
                let tokens = heads.turn(index);
                let (role, name) = records.get(tokens).ok_or("missing witness metadata")?;
                Ok::<_, Box<dyn Error>>(Witness {
                    role: *role,
                    name: name.clone(),
                    words: words(&tokenizer, name),
                })
            })
            .collect::<Fallible<Vec<_>>>()?;
        let role_words = |role| -> BTreeSet<Vec<u32>> {
            witnesses
                .iter()
                .filter(|witness| witness.role == role)
                .flat_map(|witness| witness.words.iter().cloned())
                .collect()
        };
        let [job, home] = [role_words(0), role_words(1)];
        let contrast = [
            job.difference(&home).cloned().collect(),
            home.difference(&job).cloned().collect(),
        ];
        if contrast.iter().any(BTreeSet::is_empty) {
            return Err("missing discriminating words in witness groups".into());
        }
        Ok(Self {
            period: punctuation(&tokenizer, ".")?,
            question: punctuation(&tokenizer, "?")?,
            exclamation: punctuation(&tokenizer, "!")?,
            denial: marker_forms(&tokenizer, &support.denial),
            interrogative: marker_forms(&tokenizer, &support.interrogative_prefix),
            tokenizer,
            heads,
            witnesses,
            contrast,
        })
    }

    fn marker<'a>(
        &self,
        tokens: &[u32],
        markers: &'a [(String, Vec<u32>)],
        prefix_only: bool,
    ) -> Option<(&'a str, usize)> {
        let starts = if prefix_only { 1 } else { tokens.len() };
        for start in 0..starts.min(tokens.len()) {
            let suffix = &tokens[start..];
            if start > 0
                && !self
                    .tokenizer
                    .decode_bytes(&suffix[..1])
                    .first()
                    .is_some_and(u8::is_ascii_whitespace)
            {
                continue;
            }
            for (name, marker) in markers {
                if !suffix.starts_with(marker) {
                    continue;
                }
                if let Some(next) = suffix.get(marker.len()) {
                    if self
                        .tokenizer
                        .decode_bytes(&[*next])
                        .first()
                        .is_some_and(|byte| byte.is_ascii_alphanumeric() || *byte >= 128)
                    {
                        continue;
                    }
                }
                return Some((name, start));
            }
        }
        None
    }

    fn nearest(&self, tokens: &[u32]) -> Vec<Match> {
        let mut by_interval: BTreeMap<_, Match> = BTreeMap::new();
        let last = tokens.len() - 1;
        for start in last.saturating_sub(MAX_VALUE).max(1)..last {
            let first_value = self.tokenizer.decode_bytes(&tokens[start..start + 1]);
            if !first_value.first().is_some_and(u8::is_ascii_whitespace)
                || !first_value
                    .iter()
                    .any(|byte| byte.is_ascii_alphanumeric() || *byte >= 128)
            {
                continue;
            }
            let prefix = self.tokenizer.decode(&tokens[..start]);
            let head = self.tokenizer.encode(prefix.trim_start());
            let head_words = words(&self.tokenizer, &prefix);
            let head_distances = self.heads.apart(&head);
            for (index, witness) in self.witnesses.iter().enumerate() {
                let head_distance = head_distances[index];
                if head_distance > MAX_TOKEN_DISTANCE
                    || head_words.last() != witness.words.last()
                    || !head_words.iter().any(|word| {
                        self.contrast[witness.role].contains(word) && witness.words.contains(word)
                    })
                {
                    continue;
                }
                let apart = ordered_apart(&head_words, &witness.words);
                let shared = (head_words.len() + witness.words.len() - apart) / 2;
                if apart > MAX_WORD_DISTANCE || shared < 3 {
                    continue;
                }
                let distance = Distance {
                    words: apart,
                    shared: Reverse(shared),
                    tokens: head_distance,
                };
                let hit = Match {
                    role: witness.role,
                    start,
                    witness: index,
                    distance,
                };
                by_interval
                    .entry((hit.role, hit.start))
                    .and_modify(|saved| {
                        if distance < saved.distance {
                            *saved = hit;
                        }
                    })
                    .or_insert(hit);
            }
        }
        let mut hits: Vec<_> = by_interval.into_values().collect();
        hits.sort_by_key(|hit| hit.distance);
        hits
    }

    fn observe(
        &self,
        prompt: &[u32],
        sentence: Range<usize>,
        asked: Option<&Range<usize>>,
    ) -> (Option<(usize, [usize; 2])>, Value) {
        let original = &prompt[sentence.clone()];
        let mut trace = json!({"sentence":[sentence.start,sentence.end],"polarity":"unknown"});
        let terminal = original.last();
        if asked == Some(&sentence) || terminal == Some(&self.question) {
            trace["polarity"] = json!("question");
            trace["status"] = json!("question_boundary");
            return (None, trace);
        }
        if asked.is_some_and(|question| sentence.start >= question.end) {
            trace["status"] = json!("after_requested_question");
            return (None, trace);
        }
        if terminal != Some(&self.period) || original.len() < 3 || original.len() > MAX_SENTENCE {
            trace["status"] = json!("unsupported_boundary");
            return (None, trace);
        }
        if let Some((marker, index)) = self.marker(original, &self.denial, false) {
            trace["polarity"] = json!("negative");
            trace["status"] = json!("denial_witness");
            trace["witness"] = json!(marker);
            trace["witness_at"] = json!(sentence.start + index);
            return (None, trace);
        }
        let hits = self.nearest(original);
        let distinct = |hit: &Match| {
            json!({
                "role": ROLES[hit.role],
                "interval": [sentence.start + hit.start, sentence.end - 1],
                "witness": self.witnesses[hit.witness].name,
                "distance": [hit.distance.words, hit.distance.tokens],
                "shared_ordered": hit.distance.shared.0,
            })
        };
        trace["nearest"] = json!(hits.first().map(distinct));
        trace["competing"] = json!(hits.get(1).map(distinct));
        if hits.first().is_none_or(|hit| hit.distance.words > 0) {
            if let Some((marker, _)) = self.marker(original, &self.interrogative, true) {
                trace["polarity"] = json!("question");
                trace["status"] = json!("interrogative_witness");
                trace["witness"] = json!(marker);
                return (None, trace);
            }
        }
        let Some(best) = hits.first() else {
            trace["status"] = json!("unread");
            return (None, trace);
        };
        if hits.get(1).is_some_and(|next| {
            next.distance.words == best.distance.words
                && next.distance.shared == best.distance.shared
        }) {
            trace["status"] = json!("ambiguous_witness_read");
            return (None, trace);
        }
        let interval = [sentence.start + best.start, sentence.end - 1];
        trace["polarity"] = json!("affirmative");
        trace["status"] = json!("original_interval");
        trace["role"] = json!(ROLES[best.role]);
        trace["projected_original"] = json!(interval);
        (Some((best.role, interval)), trace)
    }

    fn read(&self, prompt: &[u32], mut baseline: Value) -> Fallible<Value> {
        let status = baseline
            .pointer("/evidence/tape_status")
            .and_then(Value::as_str);
        match status {
            Some("protocol_2") => {}
            Some(
                "invalid_bos_or_vocabulary"
                | "invalid_eos"
                | "missing_user_marker"
                | "missing_assistant_marker"
                | "ambiguous_role_markers"
                | "empty_user_content"
                | "assistant_prefix_not_open",
            ) => return Ok(baseline),
            _ => return Err("malformed predecessor tape status".into()),
        }
        let user_ranges = baseline
            .pointer("/evidence/user_ranges")
            .and_then(Value::as_array)
            .ok_or("missing predecessor user ranges")?;
        let asked = baseline
            .pointer("/evidence/question/original_sentence")
            .map(|value| range(value, prompt.len()))
            .transpose()?;
        let mut found = [Vec::new(), Vec::new()];
        let mut declarations = Vec::new();
        for user in user_ranges {
            let user = range(user, prompt.len())?;
            let mut start = user.start;
            for at in user.clone() {
                if [self.period, self.question, self.exclamation].contains(&prompt[at]) {
                    let (candidate, trace) = self.observe(prompt, start..at + 1, asked.as_ref());
                    if let Some((role, interval)) = candidate {
                        found[role].push(interval);
                    }
                    declarations.push(trace);
                    start = at + 1;
                }
            }
            if start < user.end {
                declarations.push(json!({
                    "sentence": [start,user.end],
                    "polarity": "unknown",
                    "status": "unterminated_user_segment",
                }));
            }
        }
        let old = json!({
            "job": baseline["job"],
            "home": baseline["home"],
            "declarations": baseline["evidence"]["declarations"],
        });
        for (role, candidates) in found.iter().enumerate() {
            let name = ROLES[role];
            let (span, status) = match candidates.as_slice() {
                [] => (None, "absent_or_unread"),
                [only] => (Some(*only), "unique"),
                _ => (None, "ambiguous_original_intervals"),
            };
            baseline[name] = json!(span);
            baseline["evidence"][format!("{name}_status")] = json!(status);
        }
        baseline["evidence"]["declarations"] = json!(declarations);
        baseline["evidence"]["declaration_reader"] = json!("masked_divisor_witness");
        baseline["evidence"]["prior_declaration_reader"] = old;
        Ok(baseline)
    }
}

fn main() -> Fallible<()> {
    let reader = DeclarationReader::load()?;
    let mut baseline = Baseline::open()?;
    let input = io::stdin().lock();
    let mut output = io::stdout().lock();
    for line in input.lines() {
        let line = line?;
        let request: Request = serde_json::from_str(&line)?;
        let receipt = baseline.read(&line)?;
        serde_json::to_writer(&mut output, &reader.read(&request.prompt, receipt)?)?;
        output.write_all(b"\n")?;
        output.flush()?;
    }
    baseline.finish()
}
