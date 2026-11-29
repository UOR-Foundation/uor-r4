#[allow(dead_code)]
#[path = "../../panel/src/packet.rs"]
mod packet;

#[allow(dead_code)]
mod grade {
    include!("../../panel/src/grade.rs");

    pub(super) fn paired_transfer(bytes: &[u8]) -> Result<String> {
        let grade: serde_json::Value = read(bytes)?;
        let arms = grade["arms"]
            .as_array()
            .ok_or("missing transfer grade arms")?;
        need(
            grade["schema"] == GRADE
                && grade["cohort"] == "transfer"
                && grade["article_groups"] == TRANSFER
                && grade["cap"] == CAP
                && grade["parent_sha256"] == PARENT
                && grade["transfer_pass"] == true
                && arms
                    .iter()
                    .map(|a| a["arm"].as_str())
                    .eq(ARMS.into_iter().map(Some)),
            "sealed native transfer grade did not qualify",
        )?;
        let joint = arms[3]["groups"]
            .as_array()
            .ok_or("missing joint group outcomes")?;
        let ids: std::collections::BTreeSet<_> = joint
            .iter()
            .filter_map(|row| row["group_id"].as_str())
            .collect();
        need(
            joint.len() == TRANSFER && ids.len() == TRANSFER,
            "incomplete transfer group joins",
        )?;
        for (i, k) in [(0, "joint_vs_frozen"), (4, "joint_vs_exchanged")] {
            let groups = arms[i]["groups"]
                .as_array()
                .ok_or("missing comparison outcomes")?;
            let observed = paired(joint, groups)?;
            need(
                grade[k] == observed
                    && observed["p_at_most_0_05"] == true
                    && observed["net_complete_groups"]
                        .as_i64()
                        .is_some_and(|n| n > 0),
                "paired transfer contrasts did not qualify",
            )?;
        }
        Ok(arms[3]["receipt"]["checkpoint_sha256"]
            .as_str()
            .filter(|s| is_sha(s))
            .ok_or("missing qualified joint checkpoint identity")?
            .to_owned())
    }
}
use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const CAP: usize = 32;
const TRAIN: usize = 24;
const TRANSFER: usize = 50;
const TRUTH: &str = "uor-r4.4411-recurrent-transfer-truth/1";
const GRADE: &str = "uor-r4.4411-recurrent-transfer-grade/1";
const PROJECTION: &str = "uor-r4.4402-natural-prefixes/1";

fn need(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn is_sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(
        sha(&bytes) == pin,
        &format!("digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    Ok(serde_json::from_slice(bytes)?)
}

fn lines<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn jsonl<T: Serialize>(values: &[T]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for value in values {
        serde_json::to_writer(&mut bytes, value)?;
        bytes.push(b'\n');
    }
    Ok(bytes)
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

fn tokenizer(path: &str) -> Result<ByteBpeTokenizer> {
    let bytes = pinned(Path::new(path), TOKENIZER)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    need(tok.vocab_size() == 4096, "unexpected vocabulary size")?;
    Ok(tok)
}

use serde::Deserialize;
use serde_json::json as val;
use std::collections::{BTreeMap, BTreeSet};
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};

const GUARD: &str = "uor-r4.4411-reasoning-guard/1";
const ROWS: usize = 48;

struct Draw(u64);
impl Draw {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
        let n = self.0;
        let n = (n ^ (n >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        let n = (n ^ (n >> 27)).wrapping_mul(0x94d049bb133111eb);
        n ^ (n >> 31)
    }
    fn pick(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn shuffle<T>(&mut self, a: &mut [T]) {
        for i in (1..a.len()).rev() {
            a.swap(i, self.pick(i + 1));
        }
    }
}

fn stock_answers(start: usize, inc: usize, used: usize, shipped: usize) -> Result<String> {
    let exact = (start + inc - used - shipped).to_string();
    let mut work = vec![true; start];
    work.extend(std::iter::repeat_n(true, inc));
    for entry in work.iter_mut().rev().take(used) {
        *entry = false;
    }
    for entry in work.iter_mut().filter(|x| **x).take(shipped) {
        *entry = false;
    }
    need(
        work.into_iter().filter(|x| *x).count().to_string() == exact,
        "inventory oracle disagreement",
    )?;
    Ok(exact)
}

fn quantity(draw: &mut Draw, index: usize) -> Result<[(String, String); 2]> {
    let start = 87 + draw.pick(81);
    let inc = 13 + draw.pick(44);
    let a = 17 + draw.pick(25);
    let b = 13 + draw.pick(19);
    let delta = 2 + draw.pick(8);
    let uses = if index.is_multiple_of(2) {
        [a, a + delta]
    } else {
        [a + delta, a]
    };
    let mut result = Vec::new();
    for used in uses {
        let text=match index%3 {
            0=>format!("A library starts the day with {start} blank library cards. The clerk adds {inc} more, issues {used}, and sends {b} to another branch. How many blank cards are left? Reply with the number only."),
            1=>format!("At opening, a shop has {start} rolls of tape. A delivery brings {inc}. Later, customers buy {used} rolls and the manager moves {b} to another shop. How many rolls remain here? Give just the number."),
            _=>format!("The volunteer crew has {start} empty crates. It receives {inc} more, uses {used} for one order, and sends away another {b} still empty. How many empty crates does the crew still have? Answer with a number only."),
        };
        result.push((text, stock_answers(start, inc, used, b)?));
    }
    result.try_into().map_err(|_| "wrong quantity pair".into())
}

fn edge_answer(names: &[&str], edges: &[(usize, usize)]) -> Result<String> {
    let mut cursor = 0;
    for _ in 0..3 {
        let mut outgoing = edges.iter().filter(|(from, _)| *from == cursor);
        let next = outgoing.next().ok_or("missing required edge")?.1;
        need(outgoing.next().is_none(), "nondeterministic rule")?;
        cursor = next;
    }
    let mut endpoint = Vec::new();
    for &(a, b) in edges {
        for &(c, d) in edges {
            for &(e, f) in edges {
                if a == 0 && b == c && d == e {
                    endpoint.push(f);
                }
            }
        }
    }
    need(endpoint == [cursor], "path-enumeration oracle disagreement")?;
    Ok(names[cursor].into())
}

fn rules(draw: &mut Draw, index: usize) -> Result<[(String, String); 2]> {
    let mut names = [
        "Amber", "Birch", "Copper", "Dune", "Ember", "Flint", "Grove", "Harbor", "Iris", "Juniper",
        "Kite", "Linen", "Maple", "North", "Opal", "Pine", "Quartz", "Reed", "Slate", "Thyme",
        "Vale", "Willow", "Yarrow", "Zinc",
    ];
    draw.shuffle(&mut names);
    let pairs = [(0, 1), (1, 2), (2, 3), (4, 5), (6, 7)];
    let mut order = [0, 1, 2, 3, 4];
    draw.shuffle(&mut order);
    let mut result = Vec::new();
    for edge in if index.is_multiple_of(2) {
        [2, 4]
    } else {
        [4, 2]
    } {
        let mut edges = pairs;
        edges[1].1 = edge;
        let verbal = order
            .iter()
            .map(|&i| {
                let (left, right) = edges[i];
                format!("{} goes to {}.", names[left], names[right])
            })
            .collect::<Vec<_>>()
            .join(" ");
        let text=match index%3 {
            0=>format!("A museum uses one-way directions between its rooms. {verbal} Start in {} and follow exactly three directions, one at a time. Which room do you reach? Reply with its name only.",names[0]),
            1=>format!("Use the following routing rules. {verbal} A package starts at {}. Where is it after exactly three transfers? Give just the destination name.",names[0]),
            _=>format!("A game piece moves using only these one-way rules. {verbal} Starting on {}, take exactly three moves. What label is on the final square? Answer with the label only.",names[0]),
        };
        result.push((text, edge_answer(&names, &edges)?));
    }
    result.try_into().map_err(|_| "wrong rule pair".into())
}

#[derive(Serialize, Deserialize)]
struct Answer {
    id: usize,
    pair: usize,
    condition: usize,
    family: String,
    text: String,
    original_ids: Vec<u16>,
    prefix_sha256: String,
}

fn generated(tok: &ByteBpeTokenizer, seed: u64) -> Result<(Vec<packet::Prompt>, Vec<Answer>)> {
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let enc = protocol.bind(tok)?;
    let mut draw = Draw(seed);
    let mut samples = Vec::new();
    for pair in 0..(ROWS / 2) {
        let family = if pair < ROWS / 4 { "quantity" } else { "rules" };
        let variants = if pair < ROWS / 4 {
            quantity(&mut draw, pair)?
        } else {
            rules(&mut draw, pair)?
        };
        let [(a, x), (b, y)] = &variants;
        let tokens_a = a.split_ascii_whitespace().collect::<Vec<_>>();
        let tokens_b = b.split_ascii_whitespace().collect::<Vec<_>>();
        need(
            x != y
                && tokens_a.len() == tokens_b.len()
                && tokens_a
                    .iter()
                    .zip(&tokens_b)
                    .filter(|(a, b)| a != b)
                    .count()
                    == 1,
            "counterfactual does not change exactly one premise and the answer",
        )?;
        for (condition, (text, answer)) in variants.into_iter().enumerate() {
            samples.push((pair, condition, family, text, answer));
        }
    }
    draw.shuffle(&mut samples);
    let mut prompts = Vec::new();
    let mut answers = Vec::new();
    let mut unique = BTreeSet::new();
    for (id, (pair, condition, family, body, answer)) in samples.into_iter().enumerate() {
        let prefix = packet::boundary(&enc, &body)?;
        let document = enc.encode_document(&[
            Message {
                role: "user",
                content: &body,
            },
            Message {
                role: "assistant",
                content: &answer,
            },
        ]);
        let target = document
            .tokens
            .strip_prefix(
                prefix
                    .iter()
                    .copied()
                    .map(u32::from)
                    .collect::<Vec<_>>()
                    .as_slice(),
            )
            .ok_or("ordinary answer boundary changed")?;
        need(
            document.emitted_turns == 2
                && document.special_token_occurrences == 0
                && (2..=CAP).contains(&target.len())
                && target.last() == Some(&1)
                && target[..target.len() - 1]
                    .iter()
                    .all(|i| (2..4096).contains(i))
                && tok.decode_bytes(&target[..target.len() - 1]) == format!(" {answer}").as_bytes()
                && unique.insert(ids_sha(&prefix)),
            "duplicate/inexact native question or target",
        )?;
        answers.push(Answer {
            id,
            pair,
            condition,
            family: family.into(),
            text: answer,
            prefix_sha256: ids_sha(&prefix),
            original_ids: target.iter().map(|&i| i as u16).collect(),
        });
        prompts.push(packet::Prompt {
            id,
            prefix,
            messages: [packet::Turn {
                role: "user".into(),
                content: body,
            }],
        });
    }
    Ok((prompts, answers))
}

fn prepare(
    tok: &ByteBpeTokenizer,
    seed_file: &Path,
    train: &Path,
    train_sha: &str,
    out: &Path,
) -> Result<()> {
    let seed_bytes = fs::read(seed_file)?;
    let seed = u64::from_le_bytes(seed_bytes.as_slice().try_into()?);
    need(seed != 0, "invalid private seed")?;
    let known: packet::Projection = read(&pinned(train, train_sha)?)?;
    need(
        known.rows.len() == TRAIN * 4,
        "wrong TRAIN projection row count",
    )?;
    let prior: BTreeSet<_> = known.rows.iter().map(|row| ids_sha(&row.prefix)).collect();
    let (rows, answers) = generated(tok, seed)?;
    need(
        rows.iter()
            .all(|row| !prior.contains(&ids_sha(&row.prefix))),
        "fresh guard prefix seen in 4411 TRAIN",
    )?;
    let projection = json(&val!({"schema":PROJECTION,"tokenizer_sha256":TOKENIZER,"rows":rows}))?;
    let oracle = jsonl(&answers)?;
    let receipt = json(&val!({"schema":GUARD,"rows":ROWS,"pairs":ROWS/2,
        "families":{"quantity":ROWS/2,"rules":ROWS/2},"cap":CAP,"tokenizer_sha256":TOKENIZER,
        "train_projection_sha256":train_sha,"exact_train_prefix_overlap":0,
        "projection_sha256":sha(&projection),"private_truth_sha256":sha(&oracle),
        "private_seed_commitment_sha256":sha(&seed_bytes),"builder_sha256":sha(&fs::read(env::current_exe()?)?)}))?;
    fs::create_dir(out)?;
    let mut members = String::new();
    for (name, body) in [
        ("projection.json", projection),
        ("answers.jsonl", oracle),
        ("receipt.json", receipt),
    ] {
        create(&out.join(name), &body)?;
        members.push_str(&format!("{}  {name}\n", sha(&body)));
    }
    create(&out.join("members.sha256"), members.as_bytes())?;
    create(
        &out.join("SEALED"),
        format!("{}  members.sha256\n", sha(members.as_bytes())).as_bytes(),
    )
}

fn members(path: &Path, pin: &str) -> Result<[String; 3]> {
    let bytes = pinned(&path.join("members.sha256"), pin)?;
    need(
        fs::read_to_string(path.join("SEALED"))? == format!("{pin}  members.sha256\n"),
        "guard seal mismatch",
    )?;
    let lines = std::str::from_utf8(&bytes)?.lines().collect::<Vec<_>>();
    need(lines.len() == 3, "invalid guard membership")?;
    let mut result = Vec::new();
    for (row, name) in lines
        .into_iter()
        .zip(["projection.json", "answers.jsonl", "receipt.json"])
    {
        let (digest, file) = row.split_once("  ").ok_or("malformed guard member")?;
        need(is_sha(digest) && file == name, "invalid guard member")?;
        result.push(digest.to_owned());
    }
    result
        .try_into()
        .map_err(|_| "wrong guard membership".into())
}

#[derive(Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: String,
    response_bytes: Vec<u8>,
    state_boundaries: Vec<Boundary>,
}

#[derive(Deserialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

fn response(
    tok: &ByteBpeTokenizer,
    prompt: &packet::Prompt,
    answer: &Answer,
    capture: &Capture,
) -> Result<[bool; 3]> {
    let emitted = &capture.emitted;
    let usable = emitted
        .iter()
        .take_while(|&&id| id > 1)
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    let natural = emitted.get(usable.len()) == Some(&1) && emitted.len() == usable.len() + 1;
    let valid_stop = if natural {
        "eos"
    } else if emitted.len() == CAP && usable.len() == CAP {
        "cap"
    } else if emitted.get(usable.len()) == Some(&0) && emitted.len() == usable.len() + 1 {
        "invalid_bos"
    } else {
        ""
    };
    need(
        capture.id == prompt.id
            && capture.id == answer.id
            && capture.prefix_u16le_sha256 == answer.prefix_sha256
            && answer.prefix_sha256 == ids_sha(&prompt.prefix)
            && !emitted.is_empty()
            && emitted.len() <= CAP
            && emitted.iter().all(|&i| i < 4096)
            && !valid_stop.is_empty()
            && capture.stop == valid_stop
            && tok.decode_bytes(&usable) == capture.response_bytes
            && capture.state_boundaries.len() == usable.len() + 1
            && capture.state_boundaries.iter().enumerate().all(|(i, b)| {
                b.tokens_seen == prompt.prefix.len() + i
                    && is_sha(&b.carry_i32le_sha256)
                    && is_sha(&b.shift_hist_i32le_sha256)
            }),
        "invalid guard capture or stop",
    )?;
    let decoded = capture
        .response_bytes
        .strip_prefix(b" ")
        .unwrap_or(&capture.response_bytes)
        == answer.text.as_bytes();
    Ok([natural && *emitted == answer.original_ids, decoded, natural])
}

fn summarize(
    tok: &ByteBpeTokenizer,
    prompts: &[packet::Prompt],
    answers: &[Answer],
    received: &[Capture],
) -> Result<serde_json::Value> {
    need(
        prompts.len() == ROWS && answers.len() == ROWS && received.len() == ROWS,
        "wrong guard roster",
    )?;
    let mut pairs = BTreeMap::new();
    let mut totals: BTreeMap<&str, [usize; 5]> = BTreeMap::new();
    for (i, ((p, a), r)) in prompts.iter().zip(answers).zip(received).enumerate() {
        need(
            p.id == i
                && a.id == i
                && a.pair < ROWS / 2
                && a.condition < 2
                && matches!(a.family.as_str(), "quantity" | "rules"),
            "malformed reasoning row",
        )?;
        let [exact, decoded, eos] = response(tok, p, a, r)?;
        let pair = pairs
            .entry(a.pair)
            .or_insert((a.family.as_str(), [None; 2]));
        need(
            pair.0 == a.family && pair.1[a.condition].is_none(),
            "duplicate guard pair/condition",
        )?;
        pair.1[a.condition] = Some(exact);
        let t = totals.entry(a.family.as_str()).or_default();
        for (place, inc) in t[..4].iter_mut().zip([true, exact, decoded, eos]) {
            *place += usize::from(inc);
        }
    }
    for (_, (family, pair)) in pairs {
        need(
            pair.iter().all(Option::is_some),
            "incomplete reasoning pair",
        )?;
        totals.get_mut(family).ok_or("missing family")?[4] += usize::from(pair == [Some(true); 2]);
    }
    Ok(
        val!({"metric_order":["rows","exact_original_ids_through_eos","exact_decoded_content","natural_eos","paired_both_exact"],"counts":totals}),
    )
}

fn score(
    tok: &ByteBpeTokenizer,
    gate: &str,
    dir: &Path,
    pin: &str,
    capture: &Path,
    [receipt_pin, capture_pin]: [&str; 2],
    out: &Path,
) -> Result<()> {
    let [projection_pin, answers_pin, _] = members(dir, pin)?;
    let projection: packet::Projection =
        read(&pinned(&dir.join("projection.json"), &projection_pin)?)?;
    let answers: Vec<Answer> = lines(&pinned(&dir.join("answers.jsonl"), &answers_pin)?)?;
    let manifest: serde_json::Value = read(&pinned(&capture.join("manifest.json"), receipt_pin)?)?;
    need(
        manifest["schema"] == "uor-r4.butterfly-v4-chat/1"
            && manifest["tokenizer_sha256"] == TOKENIZER
            && manifest["checkpoint_sha256"] == gate
            && manifest["dialogue_protocol"] == 2
            && manifest["bos_id"] == 0
            && manifest["eos_id"] == 1
            && manifest["vocab_size"] == 4096,
        "guard capture differs from the qualified joint artifact or ordinary protocol",
    )?;
    let capture_bytes = pinned(&capture.join("capture.jsonl"), capture_pin)?;
    let captured: Vec<Capture> = lines(&capture_bytes)?;
    let aggregate = summarize(tok, &projection.rows, &answers, &captured)?;
    create(
        out,
        &json(
            &val!({"schema":GUARD,"projection_sha256":projection_pin,"capture_sha256":sha(&capture_bytes),
        "capture_manifest_sha256":receipt_pin,"checkpoint_sha256":gate,"aggregate":aggregate}),
        )?,
    )
}

fn fixture(tok: &ByteBpeTokenizer, p: &packet::Prompt, ids: Vec<u16>, stop: &str) -> Capture {
    let usable = ids
        .iter()
        .take_while(|&&x| x > 1)
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    Capture {
        id: p.id,
        prefix_u16le_sha256: ids_sha(&p.prefix),
        emitted: ids,
        stop: stop.into(),
        response_bytes: tok.decode_bytes(&usable),
        state_boundaries: (0..=usable.len())
            .map(|i| Boundary {
                tokens_seen: p.prefix.len() + i,
                carry_i32le_sha256: "c".repeat(64),
                shift_hist_i32le_sha256: "d".repeat(64),
            })
            .collect(),
    }
}

fn controls(tok: &ByteBpeTokenizer, out: &Path) -> Result<()> {
    let (prompts, answers) = generated(tok, 0xac184411)?;
    let mut totals = Vec::new();
    for mode in 0..4 {
        let mut replies = Vec::new();
        for (p, a) in prompts.iter().zip(&answers) {
            let partner = |condition| {
                answers
                    .iter()
                    .find(|other| other.pair == a.pair && other.condition == condition)
                    .ok_or("missing test partner")
            };
            let (ids, stop) = match mode {
                0 => (a.original_ids.clone(), "eos"),
                1 => (partner(0)?.original_ids.clone(), "eos"),
                2 => (partner(a.condition ^ 1)?.original_ids.clone(), "eos"),
                _ => (vec![a.original_ids[0]; CAP], "cap"),
            };
            replies.push(fixture(tok, p, ids, stop));
        }
        let counts = summarize(tok, &prompts, &answers, &replies)?;
        let expected = [[24, 12], [12, 0], [0, 0], [0, 0]][mode];
        for family in ["quantity", "rules"] {
            need(
                counts["counts"][family][1] == expected[0]
                    && counts["counts"][family][4] == expected[1],
                "reasoning grader control mismatch",
            )?;
        }
        totals.push(counts);
    }
    let mut tampered = fixture(tok, &prompts[0], answers[0].original_ids.clone(), "eos");
    tampered.response_bytes.extend_from_slice(b" <|eos|>");
    need(
        response(tok, &prompts[0], &answers[0], &tampered).is_err(),
        "accepted wrong response bytes",
    )?;
    need(
        grade::paired_transfer(b"{\"cohort\":\"train\",\"transfer_pass\":true}").is_err(),
        "unqualified grade opened guard",
    )?;
    create(
        out,
        &json(
            &val!({"schema":GUARD,"correct_fixed_original_exchanged_capped":totals,
        "wrong_reply_bytes_rejected":true,"unqualified_gate_rejected":true}),
        )?,
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["controls",tok,out]=>controls(&tokenizer(tok)?,Path::new(out)),
        ["prepare",tok,seed,train,pin,out]=>prepare(&tokenizer(tok)?,Path::new(seed),Path::new(train),pin,Path::new(out)),
        ["open",grade,pin,path,seal,out]=>{
            grade::paired_transfer(&pinned(Path::new(grade),pin)?)?;
            let [projection,_,_]=members(Path::new(path),seal)?;
            create(Path::new(out),&pinned(&Path::new(path).join("projection.json"),&projection)?)
        }
        ["score",tok,g,pin,packet,seal,capture,manifest,capture_sha,out]=>{
            let gate=grade::paired_transfer(&pinned(Path::new(g),pin)?)?;
            score(&tokenizer(tok)?,&gate,Path::new(packet),seal,Path::new(capture),[manifest,capture_sha],Path::new(out))
        }
        _=>Err("usage: controls TOKENIZER NEW_RECEIPT | prepare TOKENIZER PRIVATE_SEED TRAIN_PROJECTION SHA NEW_PACKET | open QUALIFIED_TRANSFER_GRADE SHA PACKET SEAL NEW_PROJECTION | score TOKENIZER QUALIFIED_TRANSFER_GRADE SHA PACKET SEAL CAPTURE_DIR CAPTURE_MANIFEST_SHA CAPTURE_SHA NEW_GRADE".into()),
    }
}
