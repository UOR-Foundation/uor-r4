//! claude-501 extractor (from claude-496/extract; adds NAME_GROUPS_FILE and ASKED_ONLY): frozen-model frames and native-read rows for prompt items. Standalone.
//! USAGE: extract MODEL TOKENIZER ITEMS.jsonl OUTDIR
//! Item: {"id","kind":"real"|"nosrc","pair","twin","family","order","passage","question","facts":[{"name","value"}],"asked":"name","answer":"value"|null}
//! The user message is `passage + " " + question`, encoded as the assistant-prefix of the
//! literal_roles_v2 protocol (as claude-492). Items that break the registered assumptions
//! (value not a single BPE, name or value not unique in the passage, no `?`) are dropped with a
//! reason, before and independent of any model output. Integer arithmetic only.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, io::Write};
use uor_r4_native_vector::{
    butterfly_kvread::KV_KEY_DIM,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
const M_SHA: &str = "c35f974e302c6fdd48e6b50aa72bb23814a589ae32fb1d11df55b835a18dba1a";
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const QMARK: u16 = 33;

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn tokenize(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s).iter().map(|&x| u16::try_from(x).unwrap()).collect()
}
fn find_all(h: &[u16], n: &[u16]) -> Vec<usize> {
    if n.is_empty() || h.len() < n.len() {
        return vec![];
    }
    h.windows(n.len()).enumerate().filter_map(|(i, x)| (x == n).then_some(i)).collect()
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    // SINGLE_BPE_FILE=words.txt: tokenizer only; print the words whose " word" is one BPE token, then exit.
    if let Ok(wf) = std::env::var("SINGLE_BPE_FILE") {
        let tb = fs::read(&a[2]).unwrap();
        assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
        let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
        for w in fs::read_to_string(wf).unwrap().split_whitespace() {
            if tokenize(&tok, &format!(" {}", w)).len() == 1 {
                println!("{}", w);
            }
        }
        return;
    }
    // NAME_GROUPS_FILE=names.txt: tokenizer only; print "name<TAB>n_tokens<TAB>final_token_id<TAB>token_ids" per name (leading space), exit.
    if let Ok(nf) = std::env::var("NAME_GROUPS_FILE") {
        let tb = fs::read(&a[2]).unwrap();
        assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
        let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
        for w in fs::read_to_string(nf).unwrap().split_whitespace() {
            let t = tokenize(&tok, &format!(" {}", w));
            let ids: Vec<String> = t.iter().map(|x| x.to_string()).collect();
            println!("{}\t{}\t{}\t{}", w, t.len(), t.last().unwrap(), ids.join(","));
        }
        return;
    }
    // ASKED_ONLY=1: only the asked fact is checked and recorded (any value length; value_step = first token of the asked value span).
    let asked_only = std::env::var("ASKED_ONLY").is_ok();
    // EXTRACT_DRYRUN=1: tokenisation checks only (no model step); rows carry ids, drops are real.
    let dry = std::env::var("EXTRACT_DRYRUN").is_ok();
    assert_eq!(a.len(), 5, "USAGE MODEL TOKENIZER ITEMS OUTDIR");
    let mb = fs::read(&a[1]).unwrap();
    let tb = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&mb), M_SHA, "model sha");
    assert_eq!(sha(&tb), T_SHA, "tokenizer sha");
    let items: Vec<Value> = fs::read(&a[3])
        .unwrap()
        .split(|&c| c == b'\n')
        .filter(|l| !l.is_empty())
        .map(|l| serde_json::from_slice(l).unwrap())
        .collect();
    fs::create_dir_all(&a[4]).unwrap();
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert!(model.kv.as_ref().and_then(|k| k.copy.as_ref()).is_some(), "KV read with copy gate");
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let proto = DialogueProtocol::literal_roles_v2(&tok).unwrap();
    let dot_ids = tokenize(&tok, ".");
    assert_eq!(dot_ids.len(), 1, "DOT must be one token");
    let dot_id = dot_ids[0];
    let enc = proto.bind(&tok).unwrap();

    let mut rows = Vec::new();
    let mut dropped = Vec::new();
    let mut frames: Vec<u8> = Vec::new();
    let mut nframes = 0usize;
    'item: for it in &items {
        let id = it["id"].as_str().unwrap().to_string();
        let drop = |why: &str, dropped: &mut Vec<Value>| dropped.push(json!({"id": id, "reason": why}));
        let passage = it["passage"].as_str().unwrap();
        let question = it["question"].as_str().unwrap();
        let content = format!("{} {}", passage, question);
        let e = enc.encode_assistant_prefix(&[Message { role: "user", content: &content }]);
        if e.special_token_occurrences != 0 {
            drop("special token in text", &mut dropped);
            continue;
        }
        let ids: Vec<u16> = e.tokens.iter().map(|&x| u16::try_from(x).unwrap()).collect();
        let src = tokenize(&tok, &format!(" {}", passage));
        let end = 4 + src.len();
        if ids.len() < end + 2 || ids[..4] != [0, 55, 2728, 28] || ids[4..end] != src[..] {
            drop("prefix or passage tokenisation mismatch", &mut dropped);
            continue;
        }
        let p = &ids[4..end];
        let mut facts = Vec::new();
        for f in it["facts"].as_array().unwrap() {
            if asked_only && f["name"] != it["asked"] {
                continue;
            }
            let name = tokenize(&tok, &format!(" {}", f["name"].as_str().unwrap()));
            let val = tokenize(&tok, &format!(" {}", f["value"].as_str().unwrap()));
            if val.is_empty() || (!asked_only && val.len() != 1) {
                drop("value is not a single BPE", &mut dropped);
                continue 'item;
            }
            let (nf, vf) = (find_all(p, &name), find_all(p, &val));
            if nf.len() != 1 || vf.len() != 1 {
                drop("name or value not unique in passage", &mut dropped);
                continue 'item;
            }
            if nf[0] + name.len() >= vf[0] + 1 && nf[0] >= vf[0] {
                drop("name after value", &mut dropped);
                continue 'item;
            }
            facts.push(json!({"name": f["name"], "value": f["value"], "name_pos": 4 + nf[0],
                "name_len": name.len(), "value_step": 4 + vf[0], "value_tok": val[0]}));
        }
        let qrel: Vec<usize> = ids[end..].iter().enumerate().filter_map(|(i, &t)| (t == QMARK).then_some(end + i)).collect();
        if qrel.len() != 1 || qrel[0] + 1 >= ids.len() + 1 {
            drop("question mark not unique", &mut dropped);
            continue;
        }
        let qm = qrel[0];
        let last = ids.len() - 1;
        if qm + 1 < 12 {
            drop("too short for the 12-frame window", &mut dropped);
            continue;
        }
        let asked = it["asked"].as_str().unwrap();
        let asked_idx = facts.iter().position(|f| f["name"] == asked);
        if dry {
            rows.push(json!({"id": id, "kind": it["kind"]}));
            continue;
        }
        let mut sess = prep.new_session();
        let off = nframes;
        for &id_ in &ids {
            prep.step_greedy(id_, &mut sess).unwrap();
            let c = sess.kv_last.as_ref().expect("model must carry a KV read");
            for k in 0..D {
                frames.extend_from_slice(&c.n[k].to_le_bytes());
            }
            nframes += 1;
        }
        let c = sess.kv_last.as_ref().unwrap();
        let mem = &sess.kv_mem;
        let picked_steps: Vec<usize> = c.picked.iter().map(|&e| mem.entry_step[e]).collect();
        rows.push(json!({"id": id, "kind": it["kind"], "ids": ids, "len": last + 1, "qm": qm, "last": last,
            "frame_offset": off, "pair": it["pair"], "twin": it["twin"], "family": it["family"], "order": it["order"], "facts": facts, "asked_fact": asked_idx, "answer": it["answer"],
            "native_picked_steps": picked_steps, "native_p": c.p}));
    }
    let rows_b: Vec<u8> = rows.iter().flat_map(|r| [serde_json::to_vec(r).unwrap(), b"\n".to_vec()].concat()).collect();
    let drop_b: Vec<u8> = dropped.iter().flat_map(|r| [serde_json::to_vec(r).unwrap(), b"\n".to_vec()].concat()).collect();
    fs::write(format!("{}/rows.jsonl", a[4]), &rows_b).unwrap();
    fs::write(format!("{}/dropped.jsonl", a[4]), &drop_b).unwrap();
    let mut f = fs::File::create(format!("{}/frames.i32le", a[4])).unwrap();
    f.write_all(&frames).unwrap();
    let man = json!({"model_sha256": M_SHA, "tokenizer_sha256": T_SHA, "frame_dim": D, "dot_id": dot_id, "items_in": items.len(),
        "rows": rows.len(), "dropped": dropped.len(), "frames": nframes,
        "rows_sha256": sha(&rows_b), "frames_sha256": sha(&frames), "dropped_sha256": sha(&drop_b),
        "items_sha256": sha(&fs::read(&a[3]).unwrap())});
    fs::write(format!("{}/manifest.json", a[4]), serde_json::to_string_pretty(&man).unwrap()).unwrap();
    println!("{}", serde_json::to_string_pretty(&man).unwrap());
}
