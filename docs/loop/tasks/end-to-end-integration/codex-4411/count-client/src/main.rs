use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json as val, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[allow(dead_code)]
#[path = "../../panel/src/packet.rs"]
mod packet;

#[allow(dead_code)]
mod grade {
    include!("../../panel/src/grade.rs");

    pub(super) fn count_measure(
        ids: &[u16],
        expected: &[u16],
        frozen: &[u16],
    ) -> (Option<usize>, Value, Vec<usize>) {
        (
            first_wrong(ids, expected),
            measure(ids, expected, frozen),
            loops(ids),
        )
    }

    pub(super) fn count_pair(a: &[Value], b: &[Value]) -> Result<Value> {
        paired(a, b)
    }

    pub(super) fn control_source() -> Result<Vec<u8>> {
        synthetic_source()
    }
}

#[allow(dead_code)]
#[path = "../../../../../../../crates/uor-r4-discrete/src/exact_suffix_table.rs"]
mod exact_suffix;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const CAP: usize = 32;
const TRAIN: usize = 24;
const TRANSFER: usize = 50;
const TRUTH: &str = "uor-r4.4411-recurrent-transfer-truth/1";
const GRADE: &str = "uor-r4.4411-recurrent-transfer-grade/1";
const PROJECTION: &str = "uor-r4.4402-natural-prefixes/1";
const GO: &str = "uor-r4.4411-count-client-release/1";
const CAPTURE: &str = "uor-r4.4411-count-capture/1";
const ARMS: [&str; 3] = ["frozen", "aligned", "exchanged"];
const TABLE_BYTES: usize = 21_734_384;
const DEPLOYMENT_BYTES: usize = 22_000_135;
const MANIFEST_BYTES: usize = 358;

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
fn is_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c))
}
fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    need(
        is_sha(pin) && fs::symlink_metadata(path)?.is_file(),
        "invalid digest or nonregular file",
    )?;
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
    let mut b = serde_json::to_vec_pretty(value)?;
    b.push(b'\n');
    Ok(b)
}
fn jsonl<T: Serialize>(values: &[T]) -> Result<Vec<u8>> {
    let mut b = Vec::new();
    for value in values {
        serde_json::to_writer(&mut b, value)?;
        b.push(b'\n');
    }
    Ok(b)
}
fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Pin {
    path: PathBuf,
    sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Deploy {
    arm: String,
    directory: PathBuf,
    manifest_sha256: String,
    training_manifest_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Transfer {
    train_packet: PathBuf,
    train_packet_members_sha256: String,
    train_grade: Pin,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    cohort: String,
    adapter_sha256: String,
    client: Pin,
    packet_members_sha256: String,
    projection_sha256: String,
    deployments: [Deploy; 3],
    transfer: Option<Transfer>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    format: String,
    table: String,
    table_sha256: String,
    tokenizer: String,
    tokenizer_sha256: String,
    train_manifest_sha256: String,
    eos_id: u16,
    order_limit: usize,
}

fn tokenizer(bytes: &[u8]) -> Result<ByteBpeTokenizer> {
    need(sha(bytes) == TOKENIZER, "unexpected tokenizer identity")?;
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(bytes).ok_or("invalid tokenizer")?;
    need(
        t.vocab_size() == 4096
            && t.token_id("<|bos|>") == Some(0)
            && t.token_id("<|eos|>") == Some(1),
        "invalid count token IDs",
    )?;
    Ok(t)
}

fn package(d: &Deploy) -> Result<(Value, Vec<u8>)> {
    need(
        d.directory.is_absolute() && fs::symlink_metadata(&d.directory)?.is_dir(),
        "deployment must be an absolute directory",
    )?;
    let names: BTreeSet<_> = fs::read_dir(&d.directory)?
        .map(|e| e.map(|e| e.file_name()))
        .collect::<std::io::Result<_>>()?;
    need(
        names
            == ["manifest.json", "tokenizer.json", "table.bin"]
                .map(std::ffi::OsString::from)
                .into_iter()
                .collect(),
        "deployment member roster mismatch",
    )?;
    let manifest_path = d.directory.join("manifest.json");
    let table_path = d.directory.join("table.bin");
    let tokenizer_path = d.directory.join("tokenizer.json");
    let size = |p: &Path| -> Result<usize> {
        let m = fs::symlink_metadata(p)?;
        need(m.is_file(), "deployment member is not a regular file")?;
        Ok(usize::try_from(m.len())?)
    };
    let widths = [
        size(&manifest_path)?,
        size(&table_path)?,
        size(&tokenizer_path)?,
    ];
    need(
        widths
            == [
                MANIFEST_BYTES,
                TABLE_BYTES,
                DEPLOYMENT_BYTES - MANIFEST_BYTES - TABLE_BYTES,
            ],
        "deployed file sizes or byte envelope differ",
    )?;
    let m: Manifest = read(&pinned(&manifest_path, &d.manifest_sha256)?)?;
    need(
        m.format == "UORESC01"
            && m.table == "table.bin"
            && m.tokenizer == "tokenizer.json"
            && m.tokenizer_sha256 == TOKENIZER
            && is_sha(&m.train_manifest_sha256)
            && m.train_manifest_sha256 == d.training_manifest_sha256
            && m.eos_id == 1
            && m.order_limit == 64,
        "unsupported or unauthenticated exact-suffix manifest",
    )?;
    let table = pinned(&table_path, &m.table_sha256)?;
    let tok = pinned(&tokenizer_path, &m.tokenizer_sha256)?;
    need(
        widths == [MANIFEST_BYTES, table.len(), tok.len()],
        "deployment member changed while authenticating",
    )?;
    exact_suffix::Table::open(&table, Some(4096))?;
    Ok((
        val!({"arm":d.arm,"manifest_sha256":d.manifest_sha256,"table_sha256":m.table_sha256,
        "tokenizer_sha256":m.tokenizer_sha256,"training_manifest_sha256":m.train_manifest_sha256,
        "bytes":{"manifest":widths[0],"table":widths[1],"tokenizer":widths[2],"total":DEPLOYMENT_BYTES}}),
        tok,
    ))
}

fn packet_seal(dir: &Path, expected: &str) -> Result<Vec<u8>> {
    let member_path = dir.join("members.sha256");
    let bytes = pinned(&member_path, expected)?;
    need(
        fs::read_to_string(dir.join("SEALED"))? == format!("{expected}  members.sha256\n"),
        "invalid packet seal",
    )?;
    Ok(bytes)
}

struct Ready {
    release: Release,
    release_pin: String,
    projection: packet::Projection,
    tokenizer: ByteBpeTokenizer,
    receipts: Vec<Value>,
    group_count: usize,
}

fn ready(go: &Path, pin: &str, dir: &Path) -> Result<Ready> {
    let r: Release = read(&pinned(go, pin)?)?;
    let group_count = match r.cohort.as_str() {
        "train" => TRAIN,
        "transfer" => TRANSFER,
        _ => return Err("invalid cohort".into()),
    };
    need(
        r.schema == GO
            && r.adapter_sha256 == sha(&fs::read(env::current_exe()?)?)
            && r.client.path.is_absolute()
            && r.deployments.iter().map(|d| d.arm.as_str()).eq(ARMS)
            && (r.cohort == "transfer") == r.transfer.is_some(),
        "invalid count release or executable identity",
    )?;
    pinned(&r.client.path, &r.client.sha256)?;
    let mut receipts = Vec::new();
    let mut tokenizer_bytes = None;
    for deploy in &r.deployments {
        let (receipt, bytes) = package(deploy)?;
        if let Some(previous) = &tokenizer_bytes {
            need(previous == &bytes, "deployment tokenizers differ")?;
        } else {
            tokenizer_bytes = Some(bytes);
        }
        receipts.push(receipt);
    }
    let tokenizer = tokenizer(&tokenizer_bytes.ok_or("missing tokenizer")?)?;
    if let Some(t) = &r.transfer {
        need(t.train_packet != dir, "transfer aliases TRAIN packet")?;
        packet_seal(&t.train_packet, &t.train_packet_members_sha256)?;
        let (_, truth, _) = packet::load(&t.train_packet, "train", TRAIN, &tokenizer)?;
        grade::preflight_transfer(
            &pinned(&t.train_grade.path, &t.train_grade.sha256)?,
            &truth,
            &t.train_packet,
        )?;
    }
    let members = packet_seal(dir, &r.packet_members_sha256)?;
    need(
        std::str::from_utf8(&members)?.lines().next()
            == Some(&format!("{}  projection.json", r.projection_sha256)),
        "projection SHA does not match sealed packet",
    )?;
    let bytes = pinned(&dir.join("projection.json"), &r.projection_sha256)?;
    let schema: Value = read(&bytes)?;
    need(
        schema["schema"] == PROJECTION && schema["tokenizer_sha256"] == TOKENIZER,
        "unexpected ordinary projection schema/tokenizer",
    )?;
    let projection: packet::Projection = read(&bytes)?;
    need(
        projection.rows.len() == group_count * 4,
        "wrong count prompt roster",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let mut unique = BTreeSet::new();
    for (i, p) in projection.rows.iter().enumerate() {
        need(
            p.id == i
                && p.messages[0].role == "user"
                && packet::boundary(&encoder, &p.messages[0].content)? == p.prefix
                && unique.insert(ids_sha(&p.prefix)),
            "ordinary prompt IDs or serialization differ",
        )?;
    }
    Ok(Ready {
        release: r,
        release_pin: pin.into(),
        projection,
        tokenizer,
        receipts,
        group_count,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    Cap,
    Miss,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trace {
    emitted_ids: Vec<u16>,
    stop: Stop,
    effective_orders: Vec<usize>,
    winner_counts: Vec<u64>,
    prefix_tokens: usize,
    prefix_sha256: String,
    binding_ns: u128,
    prefill_ns: u128,
    decode_ns: u128,
}

fn validate(tok: &ByteBpeTokenizer, p: &packet::Prompt, t: &Trace, reply: &[u8]) -> Result<()> {
    let n = t.emitted_ids.len();
    let eos = t.emitted_ids.iter().position(|&i| i == 1);
    need(
        t.prefix_tokens == p.prefix.len()
            && t.prefix_sha256 == ids_sha(&p.prefix)
            && t.emitted_ids.iter().all(|&i| (1..4096).contains(&i))
            && n <= CAP
            && n == t.effective_orders.len()
            && n == t.winner_counts.len()
            && t.effective_orders.iter().enumerate().all(|(k, i)| {
                exact_suffix::ORDERS.contains(i) && *i <= p.prefix.len().saturating_add(k)
            })
            && t.winner_counts.iter().all(|&i| i > 0)
            && match t.stop {
                Stop::Eos => eos.is_some_and(|i| i + 1 == n),
                Stop::Cap => eos.is_none() && n == CAP,
                Stop::Miss => eos.is_none() && n < CAP,
            },
        "count prefix, emitted IDs, order/count alignment or natural stop mismatch",
    )?;
    let content = t
        .emitted_ids
        .iter()
        .take_while(|&&i| i != 1)
        .copied()
        .map(u32::from)
        .collect::<Vec<_>>();
    need(
        tok.decode_bytes(&content) == reply,
        "client reply bytes differ from decoded original IDs",
    )
}

fn raw(dir: &Path, id: usize, kind: &str) -> PathBuf {
    dir.join(format!("{id:04}.{kind}"))
}

fn preflight_info(r: &Ready) -> Value {
    val!({"schema":CAPTURE,"cohort":r.release.cohort,"go_sha256":r.release_pin,
        "adapter_sha256":r.release.adapter_sha256,"client_sha256":r.release.client.sha256,
        "packet_members_sha256":r.release.packet_members_sha256,"projection_sha256":r.release.projection_sha256,
        "cap":CAP,"rows_per_arm":r.projection.rows.len(),"deployments":r.receipts})
}

fn capture(r: &Ready, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let messages = out.join("messages");
    fs::create_dir(&messages)?;
    for p in &r.projection.rows {
        create(&raw(&messages, p.id, "json"), &json(&p.messages)?)?;
    }
    let mut rows = Vec::new();
    for d in &r.release.deployments {
        let dir = out.join(&d.arm);
        fs::create_dir(&dir)?;
        for p in &r.projection.rows {
            let trace = raw(&dir, p.id, "trace.json");
            let input = raw(&messages, p.id, "json");
            let output = Command::new(&r.release.client.path)
                .arg("--exact-suffix")
                .arg(&d.directory)
                .arg("--messages")
                .arg(&input)
                .arg("--manifest-sha256")
                .arg(&d.manifest_sha256)
                .arg("--max-tokens")
                .arg(CAP.to_string())
                .arg("--trace-file")
                .arg(&trace)
                .output()?;
            need(
                output.status.success() && output.stderr.is_empty(),
                &format!(
                    "ordinary {} count client failed at row {}: {}",
                    d.arm,
                    p.id,
                    String::from_utf8_lossy(&output.stderr)
                ),
            )?;
            let bytes = fs::read(&trace)?;
            let t: Trace = read(&bytes)?;
            validate(&r.tokenizer, p, &t, &output.stdout)?;
            create(&raw(&dir, p.id, "reply.bin"), &output.stdout)?;
            rows.push(val!({"arm":d.arm,"id":p.id,"prompt_sha256":sha(&fs::read(&input)?),"trace_sha256":sha(&bytes),
                "reply_sha256":sha(&output.stdout)}));
        }
    }
    let mut receipt = preflight_info(r);
    receipt["rows"] = val!(rows);
    let bytes = json(&receipt)?;
    create(&out.join("receipt.json"), &bytes)?;
    create(
        &out.join("SEALED"),
        format!("{}  receipt.json\n", sha(&bytes)).as_bytes(),
    )
}

fn group_grade(
    tok: &ByteBpeTokenizer,
    truth: &packet::Truth,
    rows: &[(Trace, Vec<u8>)],
    frozen: &[(Trace, Vec<u8>)],
) -> Result<Value> {
    let mut scores = Vec::new();
    for ((t, (row, reply)), (base, _)) in truth.rows.iter().zip(rows).zip(frozen) {
        let (first, error, loops) =
            grade::count_measure(&row.emitted_ids, &t.target, &base.emitted_ids);
        let eos = row.stop == Stop::Eos;
        let eos_at = row.emitted_ids.len().saturating_sub(1);
        let decoded = reply.strip_prefix(b" ").unwrap_or(reply) == t.human_answer.as_bytes();
        let original = &truth.rows[t.id / 4 * 4 + t.slot].target;
        let opposite = &truth.rows[t.id ^ 1].target;
        let piece = |id: Option<&u16>| id.map(|x| tok.decode(&[u32::from(*x)]));
        scores.push(val!({"id":t.id,"group_id":t.group_id,"version":t.version,"slot":t.slot,"edited_slot":t.edited_slot,
            "stop":row.stop,"natural_eos":eos,"target":t.target,"emitted":row.emitted_ids,
            "exact_through_eos":eos && first.is_none(),"decoded_exact_through_eos":eos && decoded,"decoded_content_exact":decoded,
            "premature_eos":eos && first==Some(eos_at) && eos_at<t.target.len()-1,
            "eos_after_wrong_content":eos && first.is_some_and(|i|i<eos_at),
            "follows_original_exactly":eos && row.emitted_ids==*original,
            "follows_other_question_exactly":eos && row.emitted_ids==*opposite,
            "emission_changed_from_frozen":row.emitted_ids != base.emitted_ids,
            "error":error,"first_wrong_decoded":first.map(|i|val!({"index":i,"expected_piece":piece(t.target.get(i)),"observed_piece":piece(row.emitted_ids.get(i))})),
            "repeating_token_block_widths_at_least_three_cycles":loops,
            "effective_orders":row.effective_orders,"winner_counts":row.winner_counts}));
    }
    let mut groups = Vec::new();
    for (i, g) in scores.chunks_exact(4).enumerate() {
        let t = &truth.rows[i * 4];
        let a = t.edited_slot;
        let b = a ^ 1;
        let exact = |i: usize| g[i]["exact_through_eos"] == true;
        groups.push(
            val!({"group_id":t.group_id,"edited_slot":a,"complete_four":(0..4).all(exact),
            "decoded_complete_four":g.iter().all(|r|r["decoded_exact_through_eos"]==true),
            "edited_pair_exact":exact(a)&&exact(a+2),"unaffected_pair_exact":exact(b)&&exact(b+2),
            "edited_original_exact":exact(a),"edited_after_edit_exact":exact(a+2),
            "unaffected_original_exact":exact(b),"unaffected_after_edit_exact":exact(b+2),
            "edited_answer_switched":g[a]["emitted"]!=g[a+2]["emitted"],
            "unaffected_answer_changed":g[b]["emitted"]!=g[b+2]["emitted"]}),
        );
    }
    let count = |items: &[Value], key: &str| items.iter().filter(|x| x[key] == true).count();
    let stops = |s: &str| scores.iter().filter(|x| x["stop"] == s).count();
    let mut movement = BTreeMap::new();
    for row in &scores {
        let key = row["error"]["first_wrong_movement"]
            .as_str()
            .ok_or("missing first error movement")?;
        *movement.entry(key).or_insert(0_usize) += 1;
    }
    Ok(val!({"summary":{
        "rows":scores.len(),"article_groups":groups.len(),"complete_four":count(&groups,"complete_four"),
        "decoded_complete_four":count(&groups,"decoded_complete_four"),
        "edited_pairs_exact":count(&groups,"edited_pair_exact"),"unaffected_pairs_exact":count(&groups,"unaffected_pair_exact"),
        "affected_original_exact":count(&groups,"edited_original_exact"),"affected_after_edit_exact":count(&groups,"edited_after_edit_exact"),
        "unaffected_original_exact":count(&groups,"unaffected_original_exact"),"unaffected_after_edit_exact":count(&groups,"unaffected_after_edit_exact"),
        "exact_through_eos":count(&scores,"exact_through_eos"),"decoded_exact_through_eos":count(&scores,"decoded_exact_through_eos"),
        "decoded_content_exact":count(&scores,"decoded_content_exact"),"natural_eos":stops("eos"),
        "premature_eos":count(&scores,"premature_eos"),"eos_after_wrong_content":count(&scores,"eos_after_wrong_content"),
        "stop":{"eos":stops("eos"),"cap":stops("cap"),"miss":stops("miss")},
        "first_wrong_movement":movement,
        "repetition_rows":scores.iter().filter(|x|x["repeating_token_block_widths_at_least_three_cycles"].as_array().is_some_and(|v|!v.is_empty())).count()},
        "groups":groups,"rows":scores}))
}

fn grade_capture(
    r: &Ready,
    packet: &Path,
    raw_dir: &Path,
    capture_sha: &str,
    out: &Path,
) -> Result<()> {
    let (_, truth, truth_sha) =
        packet::load(packet, &r.release.cohort, r.group_count, &r.tokenizer)?;
    if let Some(t) = &r.release.transfer {
        let truth_value = serde_json::to_value(&truth)?;
        need(
            truth_value["train_release"]["train_grade_sha256"] == t.train_grade.sha256,
            "transfer grade identity mismatch",
        )?;
    }
    let bytes = pinned(&raw_dir.join("receipt.json"), capture_sha)?;
    need(
        fs::read_to_string(raw_dir.join("SEALED"))? == format!("{capture_sha}  receipt.json\n"),
        "unsealed count capture",
    )?;
    let mut receipt: Value = read(&bytes)?;
    let records = receipt["rows"].take();
    receipt
        .as_object_mut()
        .ok_or("invalid receipt")?
        .remove("rows");
    need(
        receipt == preflight_info(r),
        "count capture release identity differs",
    )?;
    let records = records.as_array().ok_or("missing raw count receipt rows")?;
    let n = r.projection.rows.len();
    need(
        records.len() == n * ARMS.len(),
        "incomplete raw count receipt roster",
    )?;
    let get_pin = |v: &Value, k: &str| -> Result<String> {
        Ok(v[k]
            .as_str()
            .filter(|s| is_sha(s))
            .ok_or("missing raw member hash")?
            .to_owned())
    };
    let mut arms = Vec::new();
    for (i, arm) in ARMS.iter().enumerate() {
        let mut rows = Vec::new();
        for (p, row) in r.projection.rows.iter().zip(&records[i * n..(i + 1) * n]) {
            need(
                row["arm"] == *arm && row["id"] == p.id,
                "raw count prompt join differs",
            )?;
            let prompt = pinned(
                &raw(&raw_dir.join("messages"), p.id, "json"),
                &get_pin(row, "prompt_sha256")?,
            )?;
            need(
                prompt == json(&p.messages)?,
                "archived messages differ from ordinary panel",
            )?;
            let dir = raw_dir.join(arm);
            let t: Trace = read(&pinned(
                &raw(&dir, p.id, "trace.json"),
                &get_pin(row, "trace_sha256")?,
            )?)?;
            let bytes = pinned(
                &raw(&dir, p.id, "reply.bin"),
                &get_pin(row, "reply_sha256")?,
            )?;
            validate(&r.tokenizer, p, &t, &bytes)?;
            rows.push((t, bytes));
        }
        arms.push(rows);
    }
    let mut grades = Vec::new();
    for (arm, tape) in ARMS.into_iter().zip(&arms) {
        let mut g = group_grade(&r.tokenizer, &truth, tape, &arms[0])?;
        g["arm"] = val!(arm);
        grades.push(g);
    }
    let groups = |i: usize| {
        grades[i]["groups"]
            .as_array()
            .ok_or("missing count group outcomes")
    };
    let aligned_frozen = grade::count_pair(groups(1)?, groups(0)?)?;
    let aligned_exchanged = grade::count_pair(groups(1)?, groups(2)?)?;
    create(
        out,
        &json(
            &val!({"schema":"uor-r4.4411-count-grade/1","cohort":r.release.cohort,
        "capture_receipt_sha256":capture_sha,"projection_sha256":r.release.projection_sha256,"truth_sha256":truth_sha,
        "deployments":r.receipts,"arms":grades,"aligned_vs_frozen":aligned_frozen,
        "aligned_vs_exchanged":aligned_exchanged,"cap":CAP}),
        )?,
    )
}

fn controls(tok: &ByteBpeTokenizer, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let bad_package = out.canonicalize()?.join("invalid-deployment");
    fs::create_dir(&bad_package)?;
    for name in ["manifest.json", "tokenizer.json", "table.bin"] {
        create(&bad_package.join(name), b"bad fixture")?;
    }
    need(
        package(&Deploy {
            arm: "frozen".into(),
            directory: bad_package,
            manifest_sha256: sha(b"bad fixture"),
            training_manifest_sha256: "0".repeat(64),
        })
        .is_err(),
        "truncated deployment passed the byte envelope check",
    )?;
    let packet_dir = out.join("panel");
    packet::build(
        tok,
        &grade::control_source()?,
        "synthetic",
        2,
        None,
        None,
        &packet_dir,
    )?;
    let (p, truth, _) = packet::load(&packet_dir, "synthetic", 2, tok)?;
    let synthetic = |p: &packet::Prompt, emitted: Vec<u16>, stop: Stop| {
        let n = emitted.len();
        let reply = tok.decode_bytes(
            &emitted
                .iter()
                .take_while(|&&i| i != 1)
                .copied()
                .map(u32::from)
                .collect::<Vec<_>>(),
        );
        (
            Trace {
                emitted_ids: emitted,
                stop,
                effective_orders: vec![4; n],
                winner_counts: vec![1; n],
                prefix_tokens: p.prefix.len(),
                prefix_sha256: ids_sha(&p.prefix),
                binding_ns: 0,
                prefill_ns: 0,
                decode_ns: 0,
            },
            reply,
        )
    };
    let mut tapes = Vec::new();
    for mode in 0..6 {
        let mut tape = Vec::new();
        for (i, row) in p.rows.iter().enumerate() {
            let t = &truth.rows[i];
            let (ids, stop) = match mode {
                0 => (t.target.clone(), Stop::Eos),
                1 => (truth.rows[i / 4 * 4 + t.slot].target.clone(), Stop::Eos),
                2 => (truth.rows[i ^ 1].target.clone(), Stop::Eos),
                3 => (t.target[..t.target.len() - 1].to_vec(), Stop::Miss),
                4 => (vec![t.target[0]; CAP], Stop::Cap),
                _ => (Vec::new(), Stop::Miss),
            };
            let (trace, text) = synthetic(row, ids, stop);
            validate(tok, row, &trace, &text)?;
            tape.push((trace, text));
        }
        tapes.push(tape);
    }
    let results = tapes
        .iter()
        .map(|t| group_grade(tok, &truth, t, &tapes[0]))
        .collect::<Result<Vec<_>>>()?;
    let complete = |i: usize| results[i]["summary"]["complete_four"].as_u64();
    need(
        complete(0) == Some(2)
            && (1..6).all(|i| complete(i) == Some(0))
            && results[1]["summary"]["unaffected_pairs_exact"] == 2
            && results[2]["summary"]["exact_through_eos"] == 0
            && results[3]["summary"]["decoded_content_exact"] == 8
            && results[3]["summary"]["stop"]["miss"] == 8
            && results[4]["summary"]["stop"]["cap"] == 8,
        "count grader failed synthetic ordinary controls",
    )?;
    let p = &p.rows[0];
    let (mut t, reply) = synthetic(p, vec![1], Stop::Eos);
    need(
        validate(tok, p, &t, b"<|eos|>").is_err(),
        "fake printed EOS accepted",
    )?;
    t.stop = Stop::Miss;
    need(
        validate(tok, p, &t, &reply).is_err(),
        "mislabelled EOS accepted",
    )?;
    t.stop = Stop::Eos;
    t.winner_counts[0] = 0;
    need(
        validate(tok, p, &t, &reply).is_err(),
        "zero winning count accepted",
    )?;
    t.winner_counts[0] = 1;
    t.effective_orders[0] = 63;
    need(
        validate(tok, p, &t, &reply).is_err(),
        "invented suffix order accepted",
    )?;
    t.effective_orders[0] = 4;
    t.prefix_sha256 = "0".repeat(64);
    need(
        validate(tok, p, &t, &reply).is_err(),
        "wrong prefix join accepted",
    )?;
    let result = val!({"schema":"uor-r4.4411-count-controls/1","perfect":2,"fixed_original":0,"exchanged_questions":0,
        "miss_after_correct_content":0,"cap":0,"empty_miss":0,
        "fake_eos_rejected":true,"wrong_stop_rejected":true,"zero_count_rejected":true,
        "impossible_order_rejected":true,"wrong_prefix_rejected":true,"truncated_deployment_rejected":true});
    create(&out.join("controls.json"), &json(&result)?)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.iter().map(String::as_str).collect::<Vec<_>>().as_slice() {
        ["controls",tok,out]=>controls(&tokenizer(&pinned(Path::new(tok),TOKENIZER)?)?,Path::new(out)),
        ["preflight",go,pin,packet,out]=>create(Path::new(out),&json(&preflight_info(&ready(Path::new(go),pin,Path::new(packet))?))?),
        ["capture",go,pin,packet,out]=>capture(&ready(Path::new(go),pin,Path::new(packet))?,Path::new(out)),
        ["grade",go,pin,packet,capture,capture_sha,out]=>grade_capture(&ready(Path::new(go),pin,Path::new(packet))?,Path::new(packet),Path::new(capture),capture_sha,Path::new(out)),
        _=>Err("usage: v4-recurrent-count-client controls TOKENIZER NEW_DIR | preflight GO SHA PACKET NEW_JSON | capture GO SHA PACKET NEW_DIR | grade GO SHA PACKET CAPTURE CAPTURE_RECEIPT_SHA NEW_JSON".into()),
    }
}
