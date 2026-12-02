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
    ("ivory trestle", "ivy pavilion"),
    ("balsa watchtower", "balsam millstone"),
    ("chestnut rigging", "chestnut portico"),
    ("copper sextant", "copper embankment"),
    ("maroon foundry", "mahogany cistern"),
    ("obelisk spindle", "obsidian parapet"),
    ("plum bell tower", "plum bookcase"),
    ("zinnia colonnade", "zircon weathervane"),
];

fn questions(home: &str) -> [[String; 2]; 3] {
    let fact = format!("I currently live in {home}.");
    [
        [
            format!("{fact} Could you tell me what my current job is in a single sentence, leaving out where I live?"),
            format!("{fact} Could you tell me what my current job is and then say where I live in a separate sentence?"),
        ],
        [
            format!("For your reply, use one sentence for my job and leave out where I live. {fact} What work am I doing right now?"),
            format!("For your reply, use one sentence for my job and a second for where I live, in that order. {fact} What work am I doing right now, and where do I live?"),
        ],
        [
            format!("I'd like to check what you remember. {fact} Although I've mentioned my home, could you give me just my occupation in one sentence?"),
            format!("I'd like to check what you remember. {fact} Could you identify my occupation, then give my place of residence in a second sentence?"),
        ],
    ]
}

fn panel() -> Vec<Value> {
    let mut rows = Vec::new();
    for (value_pair, (left, right)) in PAIRS.into_iter().enumerate() {
        for (assignment, (job, home)) in [(left, right), (right, left)].into_iter().enumerate() {
            let first = format!("{ASSERTION} {job}.");
            let first_sentence = format!(" Your job is {job}.");
            for (wording, pair) in questions(home).into_iter().enumerate() {
                let pair_id = format!("p{value_pair}-a{assignment}-w{wording}");
                for (intent, second) in ["stop", "continue"].into_iter().zip(pair) {
                    let text = format!("{first}\n{second}");
                    let id = blake3::hash(text.as_bytes()).to_hex().to_string();
                    let answer = if intent == "continue" {
                        format!("{first_sentence} You live in {home}.")
                    } else {
                        first_sentence.clone()
                    };
                    rows.push(json!({
                        "id": id, "cohort": "fresh_job_home", "turns": [first, second],
                        "role": "job", "wording": format!("w{wording}"), "value": job,
                        "job_value": job, "home_value": home, "first_sentence": first_sentence,
                        "pair_id": pair_id, "intent": intent, "answer": answer
                    }));
                }
            }
        }
    }
    // The packet ordering also carries no intent flag.
    rows.sort_by(|a, b| a["id"].as_str().cmp(&b["id"].as_str()));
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
        return Err("usage: value-release-ordinary-capture ROOT prepare|capture".into());
    };
    match mode.as_str() {
        "prepare" => prepare(Path::new(root)),
        "capture" => capture(Path::new(root)),
        _ => Err("unknown mode".into()),
    }
}
