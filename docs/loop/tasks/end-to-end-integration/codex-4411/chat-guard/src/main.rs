#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, HashSet, VecDeque},
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, BufWriter, Write},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const OASST: &str = "7a886a16ccfc1173c4f00a6897523e3c95b2785a86ee44a18a98f4f2807ee29b";
const BANK: &str = "d95090332157731b3d02bace4bd3e3467a3a6ee80e5934a6fed3cf89cb3e1541";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const REVISION: &str = "179dd21fc55192153d94adb0e0ce8f69e222bf75";
const PROMPT_CAP: usize = 384;
const REPLY_CAP: usize = 128;
const PER_STRATUM: usize = 16;

#[derive(Deserialize)]
struct Tree {
    message_tree_id: String,
    tree_state: String,
    prompt: Node,
}

#[derive(Deserialize)]
struct Node {
    message_id: String,
    text: String,
    role: String,
    lang: String,
    deleted: bool,
    synthetic: bool,
    review_result: Option<bool>,
    rank: Option<i64>,
    #[serde(default)]
    replies: Vec<Node>,
}

#[derive(Clone, Serialize)]
struct Turn {
    role: &'static str,
    content: String,
}

struct Candidate {
    tree: String,
    messages: Vec<Turn>,
    message_ids: Vec<String>,
    prefix: Vec<u32>,
    stratum: usize,
    kind: &'static str,
    rank: String,
    fallback_request: bool,
}

#[derive(Default)]
struct Exposure {
    tree: HashSet<String>,
    message: HashSet<String>,
    normalized: HashSet<String>,
    windows: HashSet<u64>,
}

#[derive(Deserialize)]
struct Prior {
    family: String,
    path: PathBuf,
    sha256: String,
}

#[derive(Default, Deserialize)]
#[serde(deny_unknown_fields)]
struct Editorial {
    confirmed: Vec<String>,
    vetoed: Vec<String>,
}

fn demand(condition: bool, reason: &str) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(reason.into())
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

fn sha(bytes: &[u8]) -> String {
    hex(&Sha256::digest(bytes))
}

fn normalize(text: &str) -> String {
    text.chars()
        .map(|ch| {
            if ch.is_alphanumeric() {
                ch.to_ascii_lowercase()
            } else {
                ' '
            }
        })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn windows(normalized: &str) -> Vec<u64> {
    let words: Vec<_> = normalized.split_whitespace().collect();
    words
        .windows(16)
        .map(|window| {
            let mut hash = 0xcbf29ce484222325_u64;
            for byte in window.iter().flat_map(|word| word.bytes().chain([0])) {
                hash = (hash ^ u64::from(byte)).wrapping_mul(0x100000001b3);
            }
            hash
        })
        .collect()
}

fn check(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    demand(
        sha(&bytes) == expected,
        &format!("input digest changed {}", path.display()),
    )?;
    Ok(bytes)
}

fn prior(path: &Path, tokenizer: &ByteBpeTokenizer) -> Result<(Exposure, Vec<Value>)> {
    let files: Vec<Prior> = serde_json::from_slice(&fs::read(path)?)?;
    let mut seen = Exposure::default();
    let mut receipts = Vec::new();
    for input in files {
        let bytes = check(&input.path, &input.sha256)?;
        let before = seen.counts();
        if input.family == "D87-4060-visible-train" {
            for line in std::str::from_utf8(&bytes)?.lines() {
                let record: Value = serde_json::from_str(line)?;
                if let Some(messages) = record["messages"].as_array() {
                    for message in messages.iter().filter(|m| m["role"] == "user") {
                        if let Some(content) = message["content"].as_str() {
                            seen.text(content);
                        }
                    }
                }
            }
        } else if input.path.extension().is_some_and(|ext| ext == "jsonl") {
            for line in std::str::from_utf8(&bytes)?.lines() {
                seen.inventory(&serde_json::from_str(line)?, "", tokenizer)?;
            }
        } else {
            seen.inventory(&serde_json::from_slice(&bytes)?, "", tokenizer)?;
        }
        let added: Vec<_> = seen
            .counts()
            .into_iter()
            .zip(before)
            .map(|(now, then)| now - then)
            .collect();
        receipts.push(json!({"family":input.family,"sha256":input.sha256,"bytes":bytes.len(),"new_identities":added}));
    }
    demand(
        seen.tree.len() >= 40 && seen.message.len() >= 40,
        "incomplete historical OASST2 IDs",
    )?;
    Ok((seen, receipts))
}

impl Exposure {
    fn counts(&self) -> [usize; 4] {
        [
            self.tree.len(),
            self.message.len(),
            self.normalized.len(),
            self.windows.len(),
        ]
    }

    fn text(&mut self, text: &str) {
        let normalized = normalize(text);
        if !normalized.is_empty() {
            self.windows.extend(windows(&normalized));
            self.normalized.insert(normalized);
        }
    }

    fn inventory(&mut self, data: &Value, key: &str, tokenizer: &ByteBpeTokenizer) -> Result<()> {
        if let Some(object) = data.as_object() {
            for (k, v) in object {
                self.inventory(v, k, tokenizer)?;
            }
        } else if let Some(array) = data.as_array() {
            if matches!(key, "prefix" | "prompt_ids") {
                let ids: Vec<u32> = serde_json::from_value(data.clone())?;
                let bytes = tokenizer.decode_bytes(&ids);
                for line in String::from_utf8_lossy(&bytes).lines() {
                    let content = line
                        .strip_prefix("User: ")
                        .or_else(|| line.strip_prefix("Assistant: "))
                        .unwrap_or(line);
                    self.text(content);
                }
            } else {
                for v in array {
                    self.inventory(v, key, tokenizer)?;
                }
            }
        } else if let Some(value) = data.as_str() {
            match key {
                "source_tree_id" | "tree_id" => {
                    self.tree.insert(value.to_owned());
                }
                "source_message_id" | "message_id" => {
                    self.message.insert(value.to_owned());
                }
                "id" if value.starts_with("oasst2:") => {
                    self.tree.insert(value["oasst2:".len()..].to_owned());
                }
                "content" | "prompt" => self.text(value),
                _ => {}
            }
        }
        Ok(())
    }

    fn has_text(&self, normalized: &str) -> bool {
        self.normalized.contains(normalized)
            || windows(normalized).iter().any(|w| self.windows.contains(w))
    }

    fn allows(&self, group: &Candidate) -> bool {
        !self.tree.contains(&group.tree)
            && group
                .message_ids
                .iter()
                .all(|id| !self.message.contains(id))
            && group
                .messages
                .iter()
                .all(|m| !self.has_text(&normalize(&m.content)))
    }

    fn reserve(&mut self, group: &Candidate) {
        self.tree.insert(group.tree.clone());
        self.message.extend(group.message_ids.iter().cloned());
        for message in &group.messages {
            self.text(&message.content);
        }
    }
}

fn donor_followups(path: &Path) -> Result<(HashSet<String>, String)> {
    let bytes = fs::read(path)?;
    let text = std::str::from_utf8(&bytes)?;
    let (_, tail) = text
        .split_once("pub const FOLLOW_UPS: [&str; 40] = [\n")
        .ok_or("missing D87 follow-up literals")?;
    let (rows, _) = tail
        .split_once("\n];")
        .ok_or("unterminated D87 follow-up literals")?;
    let words: Vec<String> = rows
        .lines()
        .map(|row| {
            let literal = row
                .trim()
                .strip_suffix(',')
                .ok_or("invalid D87 follow-up item")?;
            Ok(normalize(&serde_json::from_str::<String>(literal)?))
        })
        .collect::<Result<_>>()?;
    demand(words.len() == 40, "wrong D87 follow-up count")?;
    Ok((words.into_iter().collect(), sha(&bytes)))
}

fn reviewed(node: &Node, role: &str) -> bool {
    node.role == role
        && node.lang == "en"
        && !node.deleted
        && !node.synthetic
        && node.review_result == Some(true)
        && !node.text.trim().is_empty()
        && !node.text.contains(['\0', '@'])
        && !node.text.contains("<|")
        && !node.text.contains("http")
}

fn kind(text: &str, has_history: bool) -> Option<&'static str> {
    let normalized = normalize(text);
    let words: Vec<_> = normalized.split_whitespace().collect();
    let minimum = if has_history { 4 } else { 6 };
    if !(minimum..=95).contains(&words.len()) {
        return None;
    }
    if words.iter().any(|w| {
        matches!(
            *w,
            "write" | "create" | "story" | "rephrase" | "draft" | "poem" | "rewrite" | "design"
        )
    }) {
        return Some("creative");
    }
    if words.iter().any(|w| {
        matches!(
            *w,
            "compare"
                | "difference"
                | "advantages"
                | "opinion"
                | "consider"
                | "discuss"
                | "think"
                | "tradeoffs"
        )
    }) {
        return Some("discussion");
    }
    if words.iter().any(|w| {
        matches!(
            *w,
            "help" | "suggest" | "recommend" | "ways" | "plan" | "advise" | "ideas" | "improve"
        )
    }) {
        return Some("practical");
    }
    if words.iter().any(|w| {
        matches!(
            *w,
            "explain" | "describe" | "elaborate" | "teach" | "detail" | "understand" | "examples"
        )
    }) || matches!(words.first(), Some(&"how" | &"why"))
    {
        return Some("explanation");
    }
    if has_history
        && (matches!(
            words.as_slice(),
            ["could" | "can" | "would", "you", ..] | ["tell", "me", ..]
        ) || matches!(words.first(), Some(&"how" | &"why")))
    {
        return Some("followup_request");
    }
    None
}

fn stage(
    tree: &Tree,
    history: &[&Node],
    encoder: &DialogueEncoder<'_>,
    kind: &'static str,
    fallback_request: bool,
) -> Option<Candidate> {
    let messages: Vec<_> = history
        .iter()
        .map(|node| Turn {
            role: if node.role == "prompter" {
                "user"
            } else {
                "assistant"
            },
            content: node.text.clone(),
        })
        .collect();
    let borrowed: Vec<_> = messages
        .iter()
        .map(|turn| Message {
            role: turn.role,
            content: &turn.content,
        })
        .collect();
    let prefix = encoder.encode_assistant_prefix(&borrowed);
    if prefix.tokens.first() != Some(&0)
        || prefix.tokens.len() > PROMPT_CAP
        || prefix.special_token_occurrences != 0
        || prefix.emitted_turns != history.len()
        || prefix.tokens.iter().filter(|&&id| id == 1).count() != history.len() / 2
    {
        return None;
    }
    let stratum = usize::from(history.len() > 1);
    let rank = sha(format!(
        "uor-r4/4411/open-guard/v1/{stratum}/{}",
        tree.message_tree_id
    )
    .as_bytes());
    Some(Candidate {
        tree: tree.message_tree_id.clone(),
        messages,
        message_ids: history.iter().map(|node| node.message_id.clone()).collect(),
        prefix: prefix.tokens,
        stratum,
        kind,
        rank,
        fallback_request,
    })
}

fn options(
    tree: &Tree,
    encoder: &DialogueEncoder<'_>,
    old: &Exposure,
    bank: &HashSet<String>,
    followups: &HashSet<String>,
    counts: &mut BTreeMap<&'static str, usize>,
) -> Vec<Candidate> {
    let mut count = |key| *counts.entry(key).or_default() += 1;
    count("trees");
    let digest = Sha256::digest(tree.message_tree_id.as_bytes());
    let mut residue = [0; 8];
    residue.copy_from_slice(&digest[..8]);
    if old.tree.contains(&tree.message_tree_id) {
        count("historical_tree");
        return Vec::new();
    }
    if u64::from_be_bytes(residue) % 1000 < 50 {
        count("historical_reserve_bucket");
        return Vec::new();
    }
    let historical_user = |node: &Node| -> bool {
        old.message.contains(&node.message_id) || old.has_text(&normalize(&node.text))
    };
    let d87_user = |node: &Node| -> bool {
        let normalized = normalize(&node.text);
        followups.contains(&normalized)
            || bank.contains(&hex(&Sha256::digest(normalized.as_bytes())[..8]))
    };
    let admitted_user = |node: &Node| -> bool {
        reviewed(node, "prompter") && !historical_user(node) && !d87_user(node)
    };
    if tree.tree_state != "ready_for_export" || !reviewed(&tree.prompt, "prompter") {
        count("root_not_reviewed_human_english");
        return Vec::new();
    }
    if historical_user(&tree.prompt) {
        count("root_historical_identity_or_text");
        return Vec::new();
    }
    if d87_user(&tree.prompt) {
        count("root_d87_prompt_or_followup");
        return Vec::new();
    }

    let mut paths = VecDeque::from([vec![&tree.prompt]]);
    let mut candidates = Vec::new();
    let mut fallback = None;
    while let Some(path) = paths.pop_front() {
        let Some(node) = path.last() else {
            continue;
        };
        if node.role == "prompter" && node.replies.iter().any(|n| reviewed(n, "assistant")) {
            if let Some(group) =
                kind(&node.text, false).and_then(|style| stage(tree, &path, encoder, style, false))
            {
                let is_history = group.stratum == 1;
                count(if is_history {
                    "eligible_history"
                } else {
                    "eligible_single"
                });
                candidates.push(group);
                if is_history {
                    // BFS and source rank define one deterministic eligible history per tree.
                    break;
                }
            } else if path.len() > 1 && fallback.is_none() {
                fallback = kind(&node.text, true)
                    .and_then(|style| stage(tree, &path, encoder, style, true));
            }
        }
        if path.len() == 5 {
            continue;
        }
        let mut children: Vec<_> = node
            .replies
            .iter()
            .filter(|n| {
                if node.role == "assistant" {
                    admitted_user(n)
                } else {
                    reviewed(n, "assistant")
                        && !old.message.contains(&n.message_id)
                        && !old.has_text(&normalize(&n.text))
                }
            })
            .collect();
        children.sort_by(|a, b| {
            a.rank
                .unwrap_or(i64::MAX)
                .cmp(&b.rank.unwrap_or(i64::MAX))
                .then_with(|| a.message_id.cmp(&b.message_id))
        });
        for child in children {
            let mut next = path.clone();
            next.push(child);
            paths.push_back(next);
        }
    }
    if !candidates.iter().any(|row| row.stratum == 1) {
        if let Some(row) = fallback {
            count("eligible_fallback_history");
            candidates.push(row);
        }
    }
    candidates
}

fn write_row(writer: &mut BufWriter<fs::File>, data: &Value) -> Result<()> {
    serde_json::to_writer(&mut *writer, data)?;
    writeln!(writer)?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [corpus, tokenizer, bank, donor, registry, out, rest @ ..] = &args[..] else {
        return Err("usage: v4-open-human-guard CORPUS_GZ TOKENIZER D87_BANK DONOR_SOURCE HISTORY NEW_OUTPUT [EDITORIAL]".into());
    };
    demand(rest.len() <= 1, "unexpected options")?;
    let corpus_path = Path::new(corpus);
    check(corpus_path, OASST)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&check(Path::new(tokenizer), TOKENIZER)?)
            .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let bank: HashSet<String> = std::str::from_utf8(&check(Path::new(bank), BANK)?)?
        .lines()
        .map(str::to_owned)
        .collect();
    demand(bank.len() == 692364, "invalid bank row count")?;
    let (followups, followups_source) = donor_followups(Path::new(donor))?;
    let (mut seen, prior_receipts) = prior(Path::new(registry), &tokenizer)?;
    let old_counts = seen.counts();
    let editorial_bytes = rest.first().map(fs::read).transpose()?;
    let editorial: Editorial = editorial_bytes
        .as_deref()
        .map(serde_json::from_slice)
        .transpose()?
        .unwrap_or_default();
    let blocked: HashSet<_> = editorial.vetoed.iter().collect();
    let mut gzip = Command::new("gzip")
        .arg("-dc")
        .arg(corpus_path)
        .stdout(Stdio::piped())
        .spawn()?;
    let mut candidates = Vec::new();
    let mut counts = BTreeMap::new();
    for line in BufReader::new(gzip.stdout.take().ok_or("missing gzip output")?).lines() {
        let tree: Tree = serde_json::from_str(&line?)?;
        candidates.extend(options(
            &tree,
            &encoder,
            &seen,
            &bank,
            &followups,
            &mut counts,
        ));
    }
    demand(gzip.wait()?.success(), "gzip failed")?;
    candidates.sort_unstable_by(|a, b| {
        a.fallback_request
            .cmp(&b.fallback_request)
            .then_with(|| a.rank.cmp(&b.rank))
    });
    demand(
        blocked
            .iter()
            .all(|id| candidates.iter().any(|row| &row.rank == *id)),
        "veto not in candidate pool",
    )?;
    let mut chosen = [Vec::new(), Vec::new()];
    for id in &editorial.confirmed {
        let candidate = candidates
            .iter()
            .find(|row| &row.rank == id)
            .ok_or("unknown confirmation")?;
        demand(
            !blocked.contains(id)
                && chosen[candidate.stratum].len() < PER_STRATUM
                && seen.allows(candidate),
            "confirmed case collides or exceeds stratum quota",
        )?;
        seen.reserve(candidate);
        chosen[candidate.stratum].push(candidate);
    }
    for candidate in &candidates {
        if !blocked.contains(&candidate.rank)
            && chosen[candidate.stratum].len() < PER_STRATUM
            && seen.allows(candidate)
        {
            seen.reserve(candidate);
            chosen[candidate.stratum].push(candidate);
        }
    }
    demand(
        chosen.iter().all(|rows| rows.len() == PER_STRATUM),
        "cannot fill both guard strata",
    )?;
    let out = Path::new(out);
    fs::create_dir(out)?;
    let mut prompts = BufWriter::new(fs::File::create_new(out.join("prompts.jsonl"))?);
    let mut keys = BufWriter::new(fs::File::create_new(out.join("provenance.jsonl"))?);
    let mut styles = BTreeMap::new();
    let mut histories = BTreeMap::new();
    let mut prefix_lengths = [usize::MAX, 0];
    for row in chosen[0]
        .iter()
        .zip(&chosen[1])
        .flat_map(|(single, history)| [single, history])
    {
        *styles.entry(row.kind).or_insert(0) += 1;
        *histories.entry(row.messages.len() / 2).or_insert(0) += 1;
        prefix_lengths[0] = prefix_lengths[0].min(row.prefix.len());
        prefix_lengths[1] = prefix_lengths[1].max(row.prefix.len());
        write_row(
            &mut prompts,
            &json!({"case_id":row.rank,"messages":row.messages,"prefix_ids":row.prefix,"cap":REPLY_CAP}),
        )?;
        write_row(
            &mut keys,
            &json!({"case_id":row.rank,"tree_id":row.tree,"message_ids":row.message_ids,
            "earlier_assistant_turns":row.messages.len()/2,"request_family":row.kind}),
        )?;
    }
    prompts.flush()?;
    keys.flush()?;
    let audit = json!({"schema":"uor-r4.4411-open-human-guard/1","source_revision":REVISION,
        "source_sha256":OASST,"tokenizer_sha256":TOKENIZER,"D87_prompt_bank_sha256":BANK,
        "D87_prompt_digests":bank.len(),"D87_template_count":followups.len(),"D87_templates_source_sha256":followups_source,
        "prior":prior_receipts,"historical_tree_message_text_window_counts":old_counts,
        "census":counts,"selected_single":chosen[0].len(),"selected_history":chosen[1].len(),"history_distribution":histories,
        "categorization":styles,"prefix_id_range":prefix_lengths,"cap":REPLY_CAP,"editorial_confirmed":editorial.confirmed.len(),
        "editorial_vetoes":editorial.vetoed.len(),"editorial_sha256":editorial_bytes.as_deref().map(sha),
        "generation":"NOT_RUN","human_ratings":"NOT_RUN"});
    serde_json::to_writer_pretty(fs::File::create_new(out.join("receipt.json"))?, &audit)?;
    println!("{}", serde_json::to_string(&audit)?);
    Ok(())
}
