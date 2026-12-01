use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, OpenOptionsExt},
    path::Path,
};

const ARMS: [&str; 3] = ["frozen", "aligned", "swapped"];

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn parse(bytes: &[u8]) -> Value {
    serde_json::from_slice(bytes).unwrap()
}

fn read(path: &Path) -> Value {
    parse(&fs::read(path).unwrap())
}

fn text(value: &Value) -> &str {
    value.as_str().unwrap()
}

fn reply(row: &Value) -> Vec<u8> {
    serde_json::from_value(row["response_bytes"].clone()).unwrap()
}

fn write(folder: &Path, name: &str, body: &Value) {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(folder.join(name))
        .unwrap();
    serde_json::to_writer_pretty(&mut file, body).unwrap();
    writeln!(file).unwrap();
}

fn capture(run: &Path, arm: &str, go: &Value, references: &[Value]) -> (Vec<Value>, Value) {
    let arm = run.join(arm);
    let body = fs::read(arm.join("ordinary/capture.jsonl")).unwrap();
    let capture_hash = sha(&body);
    let manifest = read(&arm.join("ordinary/manifest.json"));
    let parity_bytes = fs::read(arm.join("parity.json")).unwrap();
    let parity = parse(&parity_bytes);
    assert_eq!(parity["rows"], references.len());
    assert_eq!(parity["stock_self_fed_cuda_matches"], true);
    assert_eq!(parity["stock_cubin_sha256"], go["pins"]["stock"]["sha256"]);
    assert_eq!(
        parity["projection_sha256"],
        go["pins"]["projection"]["sha256"]
    );
    assert_eq!(parity["ordinary_capture_sha256"], capture_hash);
    assert_eq!(parity["checkpoint_sha256"], manifest["checkpoint_sha256"]);
    assert_eq!(
        manifest["tokenizer_sha256"],
        go["pins"]["tokenizer"]["sha256"]
    );
    let rows: Vec<_> = std::str::from_utf8(&body)
        .unwrap()
        .lines()
        .map(|line| parse(line.as_bytes()))
        .collect();
    assert_eq!(rows.len(), references.len());
    let mut boundary_count = 0;
    for (index, (row, truth)) in rows.iter().zip(references).enumerate() {
        assert_eq!(row["id"], index);
        assert_eq!(truth["id"], index);
        assert_eq!(row["prefix_u16le_sha256"], truth["prefix_u16le_sha256"]);
        let ids: Vec<u16> = serde_json::from_value(row["emitted"].clone()).unwrap();
        assert!((1..=32).contains(&ids.len()));
        let content_end = match text(&row["stop"]) {
            "eos" => ids.strip_suffix(&[1]).unwrap().len(),
            "invalid_bos" => ids.strip_suffix(&[0]).unwrap().len(),
            "cap" if ids.len() == 32 => ids.len(),
            _ => panic!("invalid stop status"),
        };
        assert!(ids[..content_end].iter().all(|id| (2..4096).contains(id)));
        let boundaries = row["state_boundaries"].as_array().unwrap().len();
        assert_eq!(boundaries, content_end + 1);
        assert_eq!(content_end == 0, reply(row).is_empty());
        boundary_count += boundaries;
    }
    assert_eq!(parity["state_boundaries"], boundary_count);
    (
        rows,
        json!({
            "ordinary_capture_sha256":capture_hash,
            "parity_sha256":sha(&parity_bytes),
            "stock_parity_rows": references.len(),
            "stock_parity_boundaries":boundary_count,
            "checkpoint_sha256":parity["checkpoint_sha256"]
        }),
    )
}

fn display(row: &Value) -> String {
    String::from_utf8_lossy(&reply(row)).into_owned()
}

fn histogram(values: impl Iterator<Item = usize>) -> BTreeMap<usize, usize> {
    let mut counts = BTreeMap::new();
    for value in values {
        *counts.entry(value).or_default() += 1;
    }
    counts
}

fn metrics(rows: &[Value]) -> Value {
    let replies: Vec<_> = rows.iter().map(reply).collect();
    let unique: BTreeSet<_> = replies.iter().collect();
    json!({
        "unique_raw_replies_including_empty":unique.len(),
        "empty_raw_replies":replies.iter().filter(|bytes| bytes.is_empty()).count(),
        "blank_display_replies_including_empty":rows.iter().filter(|row| display(row).trim().is_empty()).count(),
        "invalid_utf8_replies":replies.iter().filter(|bytes| std::str::from_utf8(bytes).is_err()).count(),
        "natural_eos":rows.iter().filter(|row| row["stop"]=="eos").count(),
        "cap":rows.iter().filter(|row| row["stop"]=="cap").count(),
        "invalid_bos":rows.iter().filter(|row| row["stop"]=="invalid_bos").count(),
        "reply_bytes_histogram":histogram(replies.iter().map(Vec::len)),
        "content_tokens_histogram":histogram(rows.iter().map(|row| row["emitted"].as_array().unwrap().len()-usize::from(row["stop"]!="cap")))
    })
}

fn readable(out: &Path, rows: &[Value]) {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(out.join("transcript.md"))
        .unwrap();
    writeln!(file, "# Native answer fit\n").unwrap();
    writeln!(file, "Four original questions and four wording variants. Each ordinary run saw the full passage and question. The two reference answer spans occur literally in the source passage. Paragraphs are omitted here. A natural EOS is a model stop; cap means the run reached 32 IDs.").unwrap();
    for row in rows {
        writeln!(
            file,
            "\n## {} ({})\n",
            row["id"].as_u64().unwrap() + 1,
            text(&row["cohort"])
        )
        .unwrap();
        writeln!(file, "**{}**\n", text(&row["question"])).unwrap();
        writeln!(
            file,
            "Source span: `{}`. Swapped span: `{}`.\n",
            text(&row["source_span"]),
            text(&row["swapped_span"])
        )
        .unwrap();
        for (arm, label) in ARMS.into_iter().zip(["Frozen", "True fit", "Swapped fit"]) {
            let ordinary = &row["ordinary"][arm];
            writeln!(file, "**{label}** ({})\n", text(&ordinary["stop"])).unwrap();
            let response = text(&ordinary["reply"]);
            if response.is_empty() {
                writeln!(file, "_Empty reply_\n").unwrap();
            } else {
                for line in response.split('\n') {
                    writeln!(file, "    {line}").unwrap();
                }
                writeln!(file).unwrap();
            }
        }
    }
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [run, go, out] = args.as_slice() else {
        panic!("usage: RUN VERIFIED_GO_JSON NEW_PRIVATE_DIRECTORY");
    };
    let run = Path::new(run);
    let seal = fs::read(run.join("SEALED")).unwrap();
    let sealed = std::str::from_utf8(&seal).unwrap();
    let (members_sha, name) = sealed.trim_end().split_once("  ").unwrap();
    assert_eq!(name, "members.sha256");
    assert_eq!(members_sha, sha(&fs::read(run.join(name)).unwrap()));
    let go_bytes = fs::read(go).unwrap();
    let go = parse(&go_bytes);
    let pinned = |name: &str| {
        let pin = &go["pins"][name];
        let bytes = fs::read(text(&pin["path"])).unwrap();
        assert_eq!(sha(&bytes), pin["sha256"]);
        parse(&bytes)
    };
    let projection = pinned("projection");
    let truth = pinned("truth");
    let wording = pinned("wording_review");
    assert_eq!(
        truth["projection_sha256"],
        go["pins"]["projection"]["sha256"]
    );
    let references = truth["rows"].as_array().unwrap();
    assert_eq!(references.len(), 72);
    let roles = projection["rows"].as_array().unwrap();
    assert_eq!(roles.len(), references.len());
    let tapes = ARMS.map(|arm| capture(run, arm, &go, references));
    assert_eq!(
        tapes[0].1["checkpoint_sha256"],
        go["pins"]["parent"]["sha256"]
    );
    for (arm, tape) in ARMS.into_iter().zip(&tapes).skip(1) {
        let dir = run.join(arm);
        let fitted = fs::read(dir.join("fit/checkpoint.bin")).unwrap();
        assert_eq!(tape.1["checkpoint_sha256"], sha(&fitted));
        assert_eq!(
            tape.1["checkpoint_sha256"],
            read(&dir.join("weights.json"))["checkpoint_sha256"]
        );
    }
    let mut transcript = Vec::new();
    for id in 0..8 {
        let source = &wording[id % 4];
        assert_eq!(source["source_id"], references[id]["source_id"]);
        let question = if id < 4 {
            &source["original_question"]
        } else {
            &source["paraphrase"]
        };
        let prompt = text(&roles[id]["messages"][0]["content"]);
        let passage = text(&source["passage"]);
        assert!(passage.contains(text(&source["answer"])));
        assert!(passage.contains(text(&source["swapped_answer"])));
        assert_eq!(prompt, format!("{passage} {}", text(question)));
        let outputs: BTreeMap<_, _> = ARMS
            .iter()
            .zip(tapes.iter())
            .map(|(arm, (rows, _))| {
                let row = &rows[id];
                (*arm, json!({"reply":display(row),"stop":row["stop"]}))
            })
            .collect();
        transcript.push(json!({
            "id":id,"cohort":references[id]["cohort"],"pair":references[id]["pair"],
            "question":question,"source_span":source["answer"],"swapped_span":source["swapped_answer"],
            "source_passage_sha256":sha(passage.as_bytes()),"ordinary":outputs
        }));
    }
    let mut seed = [0_u8; 32];
    fs::File::open("/dev/urandom")
        .unwrap()
        .read_exact(&mut seed)
        .unwrap();
    let mut key = Vec::new();
    let mut ballot = Vec::new();
    let mut unique_prompts = BTreeSet::new();
    let mut identical_raw = 0;
    let mut identical_display = 0;
    for id in 40..72 {
        assert_eq!(references[id]["cohort"], "guard");
        assert_eq!(roles[id]["id"], id);
        let [user] = roles[id]["messages"].as_array().unwrap().as_slice() else {
            panic!("one user message required");
        };
        let prompt = text(&user["content"]);
        assert_eq!(user["role"], "user");
        assert!(!prompt.trim().is_empty() && unique_prompts.insert(prompt));
        let paired = [&tapes[0].0[id], &tapes[1].0[id]];
        identical_raw += usize::from(reply(paired[0]) == reply(paired[1]));
        identical_display += usize::from(display(paired[0]) == display(paired[1]));
        let position = usize::from(
            Sha256::new()
                .chain_update(seed)
                .chain_update((id as u64).to_le_bytes())
                .finalize()[0]
                & 1,
        );
        let case = ballot.len() + 1;
        let entries: Vec<_> = ["A", "B"]
            .into_iter()
            .zip([position, 1 - position])
            .map(|(label, arm)| {
                key.push(
                    json!({"case":case,"projection_id":id,"label":label,"arm":ARMS[arm],
                "reply_sha256":sha(&reply(paired[arm]))}),
                );
                json!({"label":label,"reply":display(paired[arm]),"addresses_request":null,
                "factually_supported":null,"coherent_and_readable":null,"complete":null,"notes":""})
            })
            .collect();
        ballot.push(json!({"case":case,"prompt":prompt,"replies":entries}));
    }
    let out = Path::new(out);
    fs::DirBuilder::new().mode(0o700).create(out).unwrap();
    readable(out, &transcript);
    write(
        out,
        "transcript.json",
        &json!({
            "source":"The released human SQuAD passages are pinned in the verified projection and wording review. Each displayed span occurs literally in its visible passage. The passage digest is supplied per row.",
            "paragraphs_omitted":true, "rows":transcript
        }),
    );
    write(
        out,
        "ballot.json",
        &json!({
            "instructions":"Read the user prompt and rate both replies independently on each criterion. Use 0 for fails, 1 for partial, 2 for meets, and null when you cannot judge. Give a short reason. Assign equal ratings to identical replies. Blank replies are shown as captured. The replacement character may represent invalid UTF-8.",
            "cases":ballot
        }),
    );
    write(out, "private-key.json", &json!(key));
    write(
        out,
        "metrics.json",
        &json!({
            "rows_per_arm":32,"human_ratings_status":"NOT_RUN","identical_raw_reply_pairs":identical_raw,
            "identical_display_reply_pairs":identical_display,"frozen":metrics(&tapes[0].0[40..72]),
            "aligned":metrics(&tapes[1].0[40..72])
        }),
    );
    let inputs: BTreeMap<_, _> = ARMS
        .iter()
        .zip(tapes.iter())
        .map(|(arm, tape)| (*arm, &tape.1))
        .collect();
    write(
        out,
        "receipt.json",
        &json!({
            "go_sha256":sha(&go_bytes),"measurement_seal_sha256":sha(&seal),"projection_sha256":go["pins"]["projection"]["sha256"],
            "truth_sha256":go["pins"]["truth"]["sha256"],"wording_review_sha256":go["pins"]["wording_review"]["sha256"],
            "stock_cubin_sha256":go["pins"]["stock"]["sha256"],"inputs":inputs,
            "ballot_sha256":sha(&fs::read(out.join("ballot.json")).unwrap()),
            "transcript_sha256":sha(&fs::read(out.join("transcript.json")).unwrap()),
        "readable_transcript_sha256":sha(&fs::read(out.join("transcript.md")).unwrap()),
            "private_key_sha256":sha(&fs::read(out.join("private-key.json")).unwrap()),
            "metrics_sha256":sha(&fs::read(out.join("metrics.json")).unwrap())
        }),
    );
}
