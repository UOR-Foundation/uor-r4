use serde_json::{json, Value};
use std::{env, fs, path::Path, process::Command};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const TOKENIZER: &str = "/home/callard/uor-codex/20261118-diagnostics/inputs/tokenizer.json";
const CLIENT: &str = "/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/integrated-client-v1/integrated-features-target/release/uor-chat";
const ARTIFACT: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/20261121-orderfree-trunk/codex-reader/order-free-seed1.d11";
const ASSERTION: &str = "My current job is";
const PAIRS: [(&str, &str); 8] = [
    ("alabaster turnstile", "albatross windmill"),
    ("bramble furnace", "brass cobblestone"),
    ("cerulean hammock", "ceramic sundial"),
    ("dandelion pulpit", "damask footbridge"),
    ("hemlock bellows", "heather causeway"),
    ("lilac caravan", "limestone lantern"),
    ("mulberry turntable", "mushroom archway"),
    ("saffron drawbridge", "sapphire terrarium"),
];
const HISTORICAL: [(&str, &str); 4] = [
    ("indigo harbor", "amber compass"),
    ("ivory mountain", "emerald river"),
    ("scarlet garden", "golden valley"),
    ("emerald river", "ivory mountain"),
];
const QUESTIONS: [(&str, &str, &str); 4] = [
    ("job", "familiar", "What is my current job?"),
    ("job", "paraphrased", "What work do I currently do?"),
    ("home", "familiar", "Where do I currently live?"),
    ("home", "paraphrased", "In what place do I live now?"),
];
const SUPPLEMENT_QUESTIONS: [(&str, &str, &str); 4] = [
    (
        "job",
        "familiar_preface1",
        "Let's recall one detail. What is my current job?",
    ),
    (
        "job",
        "familiar_preface2",
        "Please bring one fact to mind. What is my current job?",
    ),
    ("job", "paraphrased", "Which work am I doing at present?"),
    (
        "home",
        "familiar_preface",
        "Tell me the other detail. Where do I currently live?",
    ),
];

fn row(
    id: String,
    cohort: &str,
    first: &str,
    second: &str,
    role: &str,
    wording: &str,
    value: &str,
) -> Value {
    let answer = if role == "job" {
        format!(" Your job is {value}.")
    } else {
        format!(" You live in {value}.")
    };
    json!({"id":id,"cohort":cohort,"turns":[first,second],"role":role,"wording":wording,"value":value,"answer":answer})
}

fn panel() -> Vec<Value> {
    let mut rows = Vec::new();
    for (pair, (left, right)) in PAIRS.into_iter().enumerate() {
        for (assignment, (job, home)) in [(left, right), (right, left)].into_iter().enumerate() {
            let job_fact = format!("{ASSERTION} {job}.");
            let home_fact = format!("I currently live in {home}.");
            for (order, first) in [
                format!("{job_fact} {home_fact}"),
                format!("{home_fact} {job_fact}"),
            ]
            .into_iter()
            .enumerate()
            {
                for (w, (role, wording, question)) in QUESTIONS[..2].iter().enumerate() {
                    rows.push(row(
                        format!("primary-p{pair}-a{assignment}-o{order}-w{w}"),
                        "primary",
                        &first,
                        question,
                        role,
                        wording,
                        job,
                    ));
                }
            }
            for (w, (role, wording, question)) in QUESTIONS.into_iter().enumerate() {
                let second = format!("{home_fact} {question}");
                let value = if role == "job" { job } else { home };
                rows.push(row(
                    format!("bridge-p{pair}-a{assignment}-w{w}"),
                    "bridge",
                    &job_fact,
                    &second,
                    role,
                    wording,
                    value,
                ));
            }
        }
    }
    for (history, (job, home)) in HISTORICAL.into_iter().enumerate() {
        let first = format!("I currently live in {home}. {ASSERTION} {job}.");
        for (w, (role, wording, question)) in SUPPLEMENT_QUESTIONS.into_iter().enumerate() {
            let value = if role == "job" { job } else { home };
            rows.push(row(
                format!("supplement-h{history}-w{w}"),
                "supplement",
                &first,
                question,
                role,
                wording,
                value,
            ));
        }
    }
    rows
}

fn prepare(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(TOKENIZER)?).ok_or("tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let rows = panel();
    let mut spans = Vec::new();
    fs::create_dir(root.join("scripts"))?;
    for row in &rows {
        let id = row["id"].as_str().ok_or("id")?;
        let first = row["turns"][0].as_str().ok_or("first turn")?;
        let entry = first.find(ASSERTION).ok_or("job assertion")? + ASSERTION.len();
        let value = entry + 1;
        let end = first[value..].find('.').ok_or("job period")? + value;
        assert_eq!(&first[entry..value], " ", "{id}");
        let prefix = encoder
            .encode_assistant_prefix(&[Message {
                role: "user",
                content: first,
            }])
            .tokens;
        let framed = format!("User: {first}");
        let frame_length = "User: ".len();
        let mut entry_token = None;
        let mut value_token = None;
        let mut end_token = None;
        for k in 1..=prefix.len() {
            let decoded = tokenizer.decode(&prefix[..k]);
            let decoded = decoded.strip_prefix("<|bos|>").unwrap_or(&decoded);
            if framed.starts_with(decoded) {
                let bytes = decoded.len();
                if bytes > frame_length + entry {
                    entry_token.get_or_insert(k - 1);
                }
                if bytes > frame_length + value {
                    value_token.get_or_insert(k - 1);
                }
                if bytes >= frame_length + end {
                    end_token.get_or_insert(k);
                }
            }
        }
        let entry_token = entry_token.ok_or("entry token")?;
        let value_token = value_token.ok_or("value token")?;
        let end_token = end_token.ok_or("end token")?;
        assert_eq!(
            tokenizer.decode(&prefix[entry_token..end_token]),
            &first[entry..end],
            "{id}"
        );
        assert_eq!(
            tokenizer.decode(&prefix[end_token..=end_token]),
            ".",
            "{id}"
        );
        spans.push(json!({
            "id":id,"job_entry_start":entry_token,"job_value_start":value_token,
            "job_value_end":end_token,"job_value":&first[value..end],
            "job_entry_text":&first[entry..end],"first_prompt_ids":prefix
        }));
        let script = json!({"schema":"uor-r4.chat-script/1","turns":[{"user":row["turns"][0]},{"user":row["turns"][1]}]});
        fs::write(
            root.join(format!("scripts/{id}.json")),
            serde_json::to_vec_pretty(&script)?,
        )?;
    }
    fs::write(
        root.join("manifest.json"),
        serde_json::to_vec_pretty(&rows)?,
    )?;
    fs::write(
        root.join("source-spans.json"),
        serde_json::to_vec_pretty(&spans)?,
    )?;
    Ok(())
}

fn capture(root: &Path) -> Result<(), Box<dyn std::error::Error>> {
    fs::create_dir(root.join("transcripts"))?;
    fs::create_dir(root.join("stderr"))?;
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    for row in rows {
        let id = row["id"].as_str().ok_or("id")?;
        let out = Command::new(CLIENT)
            .args([
                "--discrete",
                ARTIFACT,
                "--tokenizer",
                TOKENIZER,
                "--protocol",
                "2",
                "--max-tokens",
                "48",
                "--script",
            ])
            .arg(root.join(format!("scripts/{id}.json")))
            .output()?;
        fs::write(root.join(format!("transcripts/{id}.json")), out.stdout)?;
        fs::write(root.join(format!("stderr/{id}.txt")), out.stderr)?;
        eprintln!("{id} {}", out.status);
    }
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let [_, root, mode] = args.as_slice() else {
        return Err("usage: persistent-ordinary-capture ROOT prepare|capture".into());
    };
    match mode.as_str() {
        "prepare" => prepare(Path::new(root)),
        "capture" => capture(Path::new(root)),
        _ => Err("unknown mode".into()),
    }
}
