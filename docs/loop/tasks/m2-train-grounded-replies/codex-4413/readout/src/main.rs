use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env,
    error::Error,
    fs, io,
    path::Path,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueEncoder, DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const CAP: usize = 32;
const N: usize = 12;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const SOURCE: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/codex-4411-natural-credit.nbwttXcj/packet-stage-v1/packet";
const PACKET: &str = "da32842570930d568c26a83349baf61d96001840583041dd0adbb3de722f95a5";
const PROJECTION: &str = "uor-r4.4402-natural-prefixes/1";
const CAPTURE: &str = "uor-r4.4411-natural-credit-ordinary-capture/1";
const MODEL_MANIFEST: &str = "uor-r4.butterfly-v4-chat/1";

include!("stock.inc");

#[derive(Deserialize)]
struct History {
    id: usize,
    pair_id: String,
    edition: usize,
    question_slot: usize,
    prompt: Prompt,
    input_ids: Vec<u16>,
    target_ids: Vec<u16>,
    response_mask: Vec<u8>,
    prefix_u16le_sha256: String,
    question_swap_row_id: usize,
    same_question_edition_row_ids: [usize; 3],
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Meta {
    schema: String,
    capture_origin: String,
    packet_sha256: String,
    projection_sha256: String,
    tokenizer_sha256: String,
    client_sha256: String,
    checkpoint_sha256: String,
    manifest_sha256: String,
    cap: usize,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    schema: String,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    dialogue_protocol: u16,
    bos_id: u16,
    eos_id: u16,
    vocab_size: u16,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Trace {
    prefix: Vec<u16>,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    max_tokens: usize,
    vocab_size: u16,
    bos_id: u16,
    eos_id: u16,
    checkpoint_sha256: String,
    manifest_sha256: String,
    tokenizer_sha256: String,
    state_boundaries: Vec<Boundary>,
}

fn ordinary_file(dir: &Path, name: &str) -> Result<Vec<u8>> {
    let path = dir.join(name);
    need(path.symlink_metadata()?.is_file(), "non-ordinary member")?;
    Ok(fs::read(path)?)
}

fn read_members(
    dir: &Path,
    digest: &str,
    expected: &BTreeSet<String>,
) -> Result<BTreeMap<String, Vec<u8>>> {
    let raw = ordinary_file(dir, "members.sha256")?;
    need(sha(&raw) == digest, "incorrect trusted member manifest")?;
    let mut names = BTreeSet::new();
    let mut verified = BTreeMap::new();
    for line in std::str::from_utf8(&raw)?.lines() {
        let (hash, name) = line.split_once("  ").ok_or("invalid member line")?;
        need(
            is_sha(hash) && expected.contains(name) && names.insert(name.to_owned()),
            "unexpected or duplicate manifest member",
        )?;
        let bytes = ordinary_file(dir, name)?;
        need(sha(&bytes) == hash, "member digest mismatch")?;
        verified.insert(name.to_owned(), bytes);
    }
    need(names == *expected, "missing required member")?;
    let observed = fs::read_dir(dir)?
        .map(|entry| {
            Ok(entry?
                .file_name()
                .into_string()
                .map_err(|_| "non-UTF8 member name")?)
        })
        .collect::<Result<BTreeSet<_>>>()?;
    names.insert("members.sha256".into());
    if expected.contains("receipt.json") {
        names.insert("SEALED".into());
    }
    need(names == observed, "unlisted or missing capture files")?;
    Ok(verified)
}

fn load_packet(tok: &ByteBpeTokenizer) -> Result<Vec<History>> {
    let dir = Path::new(SOURCE);
    let names = [
        "unique-histories.jsonl",
        "treatment-projection.json",
        "receipt.json",
    ]
    .map(str::to_owned)
    .into_iter()
    .collect();
    let sealed = read_members(dir, PACKET, &names)?;
    need(
        ordinary_file(dir, "SEALED")? == format!("{PACKET}  members.sha256\n").as_bytes(),
        "packet seal mismatch",
    )?;
    let rs: Vec<History> = lines(&sealed["unique-histories.jsonl"])?;
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    need(
        rs.len() == N && rs[0].pair_id != rs[6].pair_id,
        "invalid two-pair roster",
    )?;
    let mut seen = BTreeSet::new();
    for (i, row) in rs.iter().enumerate() {
        let base = i / 6 * 6;
        let n = row.prompt.prefix.len();
        let turn = &row.prompt.messages[0];
        let p = boundary(&encoder, &turn.content)?;
        need(
            row.id == i
                && row.prompt.id == i
                && row.pair_id == rs[base].pair_id
                && row.edition == (i % 6 / 2)
                && row.question_slot == i % 2
                && turn.role == "user"
                && row.prompt.prefix == p
                && row.prefix_u16le_sha256 == ids_sha(&p)
                && seen.insert(&row.prefix_u16le_sha256)
                && row.target_ids.len() == 6
                && row.target_ids.last() == Some(&1)
                && row.target_ids[..5].iter().all(|x| (2..4096).contains(x))
                && row.input_ids == [p.as_slice(), &row.target_ids].concat()
                && row.response_mask.len() == n + 6
                && row
                    .response_mask
                    .iter()
                    .enumerate()
                    .all(|(i, &m)| m == u8::from(i >= n))
                && row.question_swap_row_id == (i ^ 1)
                && row.same_question_edition_row_ids
                    == [base + i % 2, base + 2 + i % 2, base + 4 + i % 2],
            "packet row identity, role, prefix, answer or mask mismatch",
        )?;
    }
    for rows in rs.chunks_exact(6) {
        for edition in 0..3 {
            need(
                rows[2 * edition].target_ids != rows[2 * edition + 1].target_ids,
                "same-edition rivals alias",
            )?;
        }
        for slot in 0..2 {
            let changed = 2 * (slot + 1) + slot;
            let unchanged = 2 * (2 - slot) + slot;
            need(
                rows[slot].target_ids != rows[changed].target_ids
                    && rows[slot].target_ids == rows[unchanged].target_ids,
                "edit/unchanged references inconsistent",
            )?;
        }
    }
    Ok(rs)
}

fn projection(rows: &[History]) -> Result<Vec<u8>> {
    json(&json!({"schema":PROJECTION,"tokenizer_sha256":TOKENIZER,
        "rows":rows.iter().map(|r| &r.prompt).collect::<Vec<_>>() }))
}

fn expected_capture_files() -> BTreeSet<String> {
    let mut all = BTreeSet::from(["capture.meta.json".into(), "manifest.json".into()]);
    for i in 0..N {
        for ext in ["messages.json", "trace.json", "stdout"] {
            all.insert(format!("{i}.{ext}"));
        }
    }
    all
}

fn captures(
    tok: &ByteBpeTokenizer,
    rows: &[History],
    proj: &[u8],
    dir: &Path,
    pin: &str,
    client: &Path,
    checkpoint: &Path,
    expected_origin: &str,
) -> Result<(Meta, Vec<Capture>)> {
    let mut sealed = read_members(dir, pin, &expected_capture_files())?;
    let meta: Meta = read(&sealed["capture.meta.json"])?;
    let manifest_raw = &sealed["manifest.json"];
    let manifest: Manifest = read(manifest_raw)?;
    need(
        meta.schema == CAPTURE
            && meta.capture_origin == expected_origin
            && meta.packet_sha256 == PACKET
            && meta.projection_sha256 == sha(proj)
            && meta.tokenizer_sha256 == TOKENIZER
            && (1..=CAP).contains(&meta.cap)
            && meta.client_sha256 == sha(&fs::read(client)?)
            && meta.checkpoint_sha256 == sha(&fs::read(checkpoint)?)
            && meta.manifest_sha256 == sha(manifest_raw)
            && manifest.schema == MODEL_MANIFEST
            && manifest.checkpoint_sha256 == meta.checkpoint_sha256
            && manifest.tokenizer_sha256 == TOKENIZER
            && (
                manifest.dialogue_protocol,
                manifest.bos_id,
                manifest.eos_id,
                manifest.vocab_size,
            ) == (2, 0, 1, 4096),
        "capture, checkpoint, executable or manifest identity mismatch",
    )?;
    let parsed = rows
        .iter()
        .map(|row| {
            let i = row.id;
            let messages: Value = read(&sealed[&format!("{i}.messages.json")])?;
            let trace: Trace = read(&sealed[&format!("{i}.trace.json")])?;
            need(
                messages == serde_json::to_value(&row.prompt.messages)?
                    && trace.prefix == row.prompt.prefix
                    && trace.prefix_u16le_sha256 == row.prefix_u16le_sha256
                    && trace.checkpoint_sha256 == meta.checkpoint_sha256
                    && trace.manifest_sha256 == meta.manifest_sha256
                    && trace.tokenizer_sha256 == TOKENIZER
                    && trace.max_tokens == meta.cap
                    && (trace.bos_id, trace.eos_id, trace.vocab_size) == (0, 1, 4096),
                "messages, trace identity or ordinary prefix mismatch",
            )?;
            let capture = Capture {
                id: i,
                prefix_u16le_sha256: trace.prefix_u16le_sha256,
                emitted: trace.emitted,
                stop: trace.stop,
                state_boundaries: trace.state_boundaries,
                response_bytes: sealed
                    .remove(&format!("{i}.stdout"))
                    .ok_or("missing stdout")?,
            };
            validate_capture(tok, &capture, &row.prompt, meta.cap)?;
            Ok(capture)
        })
        .collect::<Result<Vec<_>>>()?;
    Ok((meta, parsed))
}

fn grade(tok: &ByteBpeTokenizer, rows: &[History], results: &[Capture]) -> Value {
    let ids = |i: usize| results[i].emitted.as_slice();
    let targets = |i: usize| rows[i].target_ids.as_slice();
    let exact = |i: usize| results[i].stop == Stop::Eos && ids(i) == targets(i);
    let bytes = |i| tok.decode_bytes(&content_ids(targets(i)));
    let rival =
        |i: usize| results[i].stop == Stop::Eos && ids(i) == targets(rows[i].question_swap_row_id);
    let mut pairs = Vec::new();
    let mut events = Vec::new();
    let mut mistakes = BTreeMap::new();
    for (i, capture) in results.iter().enumerate() {
        if let Some(t) = first_wrong(ids(i), targets(i)) {
            *mistakes.entry(t).or_insert(0) += 1;
            events.push(
                json!({"row":i,"offset":t,"expected_original_id":targets(i).get(t),
                "emitted_original_id":ids(i).get(t),"stop":capture.stop}),
            );
        }
    }
    for base in (0..N).step_by(6) {
        let directional: Vec<_> = (0..2).map(|slot| {
            let original = base + slot;
            let edited = rows[original].same_question_edition_row_ids[slot + 1];
            let unaffected_original = base + (slot ^ 1);
            let unaffected_edited = rows[unaffected_original].same_question_edition_row_ids[slot + 1];
            json!({
                "edited_source_slot":slot,
                "exact_edit_flip":exact(original) && exact(edited) && ids(original)!=ids(edited),
                "raw_edit_changed":ids(original)!=ids(edited) || results[original].stop!=results[edited].stop,
                "repeated_prior_reference":results[edited].stop==Stop::Eos && ids(edited)==targets(original),
                "raw_unaffected_invariance":ids(unaffected_original)==ids(unaffected_edited)
                    && results[unaffected_original].stop==results[unaffected_edited].stop,
                "exact_unaffected_invariance":exact(unaffected_original) && exact(unaffected_edited),
            })
        }).collect();
        let n = (base..base + 6).filter(|&i| exact(i)).count();
        pairs.push(json!({
            "article_ordinal":base/6,
            "strict_exact_through_eos":n,"all_six_exact":n==6,
            "editions_both_exact":(0..3).filter(|v|exact(base+2*v) && exact(base+2*v+1)).count(),
            "symmetric_wrong_source_editions":(0..3).filter(|v|rival(base+2*v) && rival(base+2*v+1)).count(),
            "edit_directions":directional
        }));
    }
    json!({"histories":N,"articles":2,
        "strict_exact_through_eos":(0..N).filter(|&i|exact(i)).count(),
        "exact_bytes_through_eos":(0..N).filter(|&i|results[i].stop==Stop::Eos && results[i].response_bytes==bytes(i)).count(),
        "same_bytes_alternative_id_sequence_through_eos":(0..N).filter(|&i|results[i].stop==Stop::Eos && !exact(i) && results[i].response_bytes==bytes(i)).count(),
        "cap_exact_looking_bytes":(0..N).filter(|&i|results[i].stop==Stop::Cap && results[i].response_bytes==bytes(i)).count(),
        "same_edition_rival_exact_through_eos":(0..N).filter(|&i|rival(i)).count(),
        "terminal":{"eos":results.iter().filter(|c|c.stop==Stop::Eos).count(),
                    "cap":results.iter().filter(|c|c.stop==Stop::Cap).count(),
                    "invalid_bos":results.iter().filter(|c|c.stop==Stop::InvalidBos).count()},
        "exact_by_reference_role": {
            "original": rows.iter().filter(|r|r.edition==0 && exact(r.id)).count(),
            "edited_asked": rows.iter().filter(|r|r.edition==1+r.question_slot && exact(r.id)).count(),
            "edited_unaffected": rows.iter().filter(|r|r.edition!=0 && r.edition!=1+r.question_slot && exact(r.id)).count(),
        },
        "first_wrong_histogram":mistakes,"first_wrong":events,"by_article":pairs})
}

include!("controls.rs");

mod linear;

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let (_, source, rest) = match args.as_slice() {
        [mode, tokenizer, rest @ ..] => (mode, tokenizer, rest),
        _ => return Err("expected prepare, controls or grade and tokenizer path".into()),
    };
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(source), TOKENIZER)?)
        .ok_or("invalid pinned tokenizer")?;
    need(tok.vocab_size() == 4096, "wrong original vocabulary size")?;
    let rows = load_packet(&tok)?;
    let projected = projection(&rows)?;
    match (&args[0][..], rest) {
        ("prepare", [out]) => {
            let out = Path::new(out);
            fs::create_dir(out)?;
            create(&out.join("projection.json"), &projected)?;
            create(&out.join("members.sha256"), format!("{}  projection.json\n", sha(&projected)).as_bytes())
        }
        ("controls", [out]) => controls(&tok, &rows, &projected, Path::new(out)),
        ("linear-grade", args) => {println!("{}",serde_json::to_string_pretty(&linear::run(&tok,&rows,&projected,args)?)?); Ok(())},
        ("grade", [projection_path, folder, trusted_members, client, checkpoint]) => {
            need(fs::read(projection_path)? == projected, "projection differs from sealed role messages")?;
            let (meta, records) = captures(&tok, &rows, &projected, Path::new(folder), trusted_members,
                Path::new(client), Path::new(checkpoint), "ordinary_client")?;
            println!("{}", serde_json::to_string_pretty(&json!({
                "schema":"uor-r4.4411-natural-credit-ordinary-grade/1","packet_sha256":PACKET,
                "projection_sha256":sha(&projected),"capture_member_manifest_sha256":trusted_members,
                "client_sha256":meta.client_sha256,"checkpoint_sha256":meta.checkpoint_sha256,
                "manifest_sha256":meta.manifest_sha256,"tokenizer_sha256":TOKENIZER,"cap":meta.cap,
                "result":grade(&tok,&rows,&records)
            }))?);
            Ok(())
        }
        _ => Err("usage: prepare TOKENIZER NEW_DIR | controls TOKENIZER NEW_DIR | grade TOKENIZER PROJECTION CAPTURE_DIR TRUSTED_MEMBERS_SHA CLIENT CHECKPOINT".into()),
    }
}
