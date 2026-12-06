//! claude-457 Gate 0: fine-tune saved `f0` on 20 conversations (arms `kv`, `nokv`, `swap`) and
//! replay each conversation self-fed, greedy, cap 48, exactly as the ordinary client does.
//!
//! The conversations are encoded with the client's own dialogue encoder (`literal_roles_v2`), so
//! every training prefix is the token sequence the client builds for the same messages.

use crate::{flag_val, has_flag, opt_flag, read_and_pin, sha256_hex, Res, EOS_ID, PIN_TOKENIZER_SHA256};
use serde_json::{json, Value};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};
use uor_r4_tokenizer::ByteBpeTokenizer;

pub(crate) const BOS_ID: u16 = 0;
/// Seed salt of the read's projections (the same salt the parity cases use).
pub(crate) const KV_SEED_SALT: u64 = 0x4B56;

#[derive(serde::Deserialize)]
struct Passage {
    id: String,
    passage: String,
    edit: [String; 2],
    q1: String,
    a1: String,
    q2: String,
    a2: String,
}

/// One scored conversation: the first user turn (passage and question 1), the true fact reply,
/// question 2 and its partner reply; `trained_fact` is what the arm was taught (the other
/// version's fact under `swap`).
pub struct Conv {
    pub id: String,
    pub version: &'static str,
    pub user1: String,
    pub fact: String,
    pub trained_fact: String,
    pub q2: String,
    pub partner: String,
    /// The changed words as they appear in this version's passage.
    pub fact_words: String,
}

fn load_convs(path: &Path, swap: bool) -> Res<Vec<Conv>> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let ps: Vec<Passage> = serde_json::from_slice(&bytes).map_err(|e| format!("passages: {e}"))?;
    if ps.len() != 10 {
        return Err(format!("expected 10 passages, got {}", ps.len()));
    }
    let mut out = Vec::with_capacity(20);
    for p in &ps {
        let [old, new] = &p.edit;
        if p.passage.matches(old.as_str()).count() != 1 || !p.a1.contains(old.as_str()) {
            return Err(format!("{}: the edit words must occur once in the passage and in a1", p.id));
        }
        let facts = [p.a1.clone(), p.a1.replacen(old.as_str(), new, 1)];
        let passages = [p.passage.clone(), p.passage.replacen(old.as_str(), new, 1)];
        let words = [old.clone(), new.clone()];
        for (v, version) in ["orig", "edit"].into_iter().enumerate() {
            out.push(Conv {
                id: p.id.clone(),
                version,
                user1: format!("{} {}", passages[v], p.q1),
                fact: facts[v].clone(),
                trained_fact: if swap { facts[1 - v].clone() } else { facts[v].clone() },
                q2: p.q2.clone(),
                partner: p.a2.clone(),
                fact_words: words[v].clone(),
            });
        }
    }
    Ok(out)
}

pub(crate) fn load_tokenizer(path: &Path) -> Res<ByteBpeTokenizer> {
    let tok_bytes = read_and_pin(path, Some(PIN_TOKENIZER_SHA256), "tokenizer.json")?;
    ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes)
        .ok_or_else(|| "failed to load tokenizer.json".to_owned())
}

pub(crate) fn msgs<'a>(turns: &'a [(&'static str, &'a str)]) -> Vec<Message<'a>> {
    turns.iter().map(|&(role, content)| Message { role, content }).collect()
}

/// The full training document of one conversation and its response mask (reply content + EOS).
pub(crate) fn encode_training(tok: &ByteBpeTokenizer, c: &Conv) -> Res<(Vec<u16>, Vec<u8>)> {
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(tok).map_err(|e| format!("{e}"))?;
    let turns = [
        ("user", c.user1.as_str()),
        ("assistant", c.trained_fact.as_str()),
        ("user", c.q2.as_str()),
        ("assistant", c.partner.as_str()),
    ];
    let d = enc.encode_document(&msgs(&turns));
    if d.emitted_turns != 4 || d.special_token_occurrences != 0 || d.tokens.last() != Some(&u32::from(EOS_ID)) {
        return Err(format!("{} {}: bad training document", c.id, c.version));
    }
    Ok((d.tokens.iter().map(|&t| t as u16).collect(), d.response_mask))
}

/// One general training dialog (claude-466): any user/assistant sequence in the `per-turn/v1`
/// client form that ends with an assistant reply. Every assistant reply and its EOS is supervised.
#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct Dialog {
    pub id: String,
    pub kind: String,
    pub turns: Vec<Turn>,
}

#[derive(serde::Deserialize, serde::Serialize, Clone)]
pub struct Turn {
    pub role: String,
    pub content: String,
}

/// Encode a dialog as a training document and check, fail closed, that every reply's prefix is
/// the client's own prompt for the turns before it (`encode_prompt`, the `per-turn/v1` form) and
/// that the loss mask is exactly every reply's tokens and its EOS.
pub(crate) fn encode_dialog_training(tok: &ByteBpeTokenizer, d: &Dialog) -> Res<(Vec<u16>, Vec<u8>)> {
    let bad = |what: &str| Err(format!("dialog {}: {what}", d.id));
    let t = &d.turns;
    let shape_ok = t.first().is_some_and(|x| x.role == "user")
        && t.last().is_some_and(|x| x.role == "assistant")
        && t.iter().all(|x| (x.role == "user" || x.role == "assistant") && !x.content.trim().is_empty())
        && !t.windows(2).any(|w| w[0].role == "assistant" && w[1].role == "assistant");
    if !shape_ok {
        return bad("turns must start with user, end with assistant, never repeat assistant, and be nonempty");
    }
    let role = |r: &str| -> &'static str { if r == "user" { "user" } else { "assistant" } };
    let all: Vec<(&'static str, &str)> = t.iter().map(|x| (role(&x.role), x.content.as_str())).collect();
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(tok).map_err(|e| format!("{e}"))?;
    let doc = enc.encode_document(&msgs(&all));
    if doc.emitted_turns != t.len() || doc.special_token_occurrences != 0 || doc.tokens.last() != Some(&u32::from(EOS_ID)) {
        return bad("bad training document");
    }
    let toks: Vec<u16> = doc.tokens.iter().map(|&x| x as u16).collect();
    let mask = doc.response_mask;
    if mask.len() != toks.len() {
        return bad("mask length");
    }
    let mut want = vec![0u8; toks.len()];
    let mut end = 0usize;
    for (i, turn) in t.iter().enumerate().filter(|(_, x)| x.role == "assistant") {
        let (p, _) = encode_prompt(tok, &all[..i])?;
        if !toks.starts_with(&p) || p.len() < end {
            return bad("a client prefix is not a prefix of the training document");
        }
        let e = p.len() + toks[p.len()..].iter().position(|&x| x == EOS_ID).ok_or("no EOS after a reply")?;
        let ids: Vec<u32> = toks[p.len()..e].iter().map(|&x| u32::from(x)).collect();
        let raw = tok.decode(&ids);
        if raw.strip_prefix(' ').unwrap_or(&raw) != turn.content {
            return bad("a reply span does not decode to its reply");
        }
        want[p.len()..=e].iter_mut().for_each(|m| *m = 1);
        end = e + 1;
    }
    if end != toks.len() || want != mask {
        return bad("the loss mask is not exactly the replies and their EOS");
    }
    Ok((toks, mask))
}

/// The client's prefix for the next reply, and the token range of the last user message.
pub(crate) fn encode_prompt(tok: &ByteBpeTokenizer, turns: &[(&'static str, &str)]) -> Res<(Vec<u16>, std::ops::Range<usize>)> {
    let proto = DialogueProtocol::literal_roles_v2(tok).map_err(|e| format!("{e}"))?;
    let enc = proto.bind(tok).map_err(|e| format!("{e}"))?;
    let (d, range) = enc.encode_assistant_prefix_with_user_range(&msgs(turns));
    Ok((d.tokens.iter().map(|&t| t as u16).collect(), range.ok_or("no user range")?))
}

/// Prompt positions whose token bytes overlap `words` inside the last user message.
pub(crate) fn fact_positions(tok: &ByteBpeTokenizer, prompt: &[u16], user: &std::ops::Range<usize>, content: &str, words: &str) -> Res<Vec<usize>> {
    // The encoder writes the content as " {content}": byte 0 of the user range is that space.
    let ids: Vec<u32> = prompt[user.clone()].iter().map(|&t| u32::from(t)).collect();
    if tok.decode_bytes(&ids) != format!(" {content}").into_bytes() {
        return Err("the user range does not decode to the space and the content".to_owned());
    }
    let start = content.find(words).ok_or("fact words not in the user message")?;
    let (lo, hi) = (start + 1, start + 1 + words.len());
    let mut out = Vec::new();
    let mut at = 0usize;
    for pos in user.clone() {
        let n = tok.decode_bytes(&[u32::from(prompt[pos])]).len();
        if at < hi && at + n > lo {
            out.push(pos);
        }
        at += n;
    }
    Ok(out)
}

/// Fail-closed before training and scoring: the training document must extend the client's own
/// prefixes token for token, and its loss mask must cover exactly each reply's tokens and EOS.
pub(crate) fn check_train_matches_client(tok: &ByteBpeTokenizer, c: &Conv, doc: &[u16], mask: &[u8]) -> Res<()> {
    let bad = |what: &str| Err(format!("{} {}: {what}", c.id, c.version));
    let (p1, _) = encode_prompt(tok, &[("user", c.user1.as_str())])?;
    let (p3, _) = encode_prompt(
        tok,
        &[("user", c.user1.as_str()), ("assistant", c.trained_fact.as_str()), ("user", c.q2.as_str())],
    )?;
    if !doc.starts_with(&p1) || !doc.starts_with(&p3) || mask.len() != doc.len() {
        return bad("a client prefix is not a prefix of the training document");
    }
    let e1 = p1.len() + doc[p1.len()..].iter().position(|&t| t == EOS_ID).ok_or("no EOS after turn 1")?;
    let reply_text = |span: &[u16]| {
        let ids: Vec<u32> = span.iter().map(|&t| u32::from(t)).collect();
        let raw = tok.decode(&ids);
        raw.strip_prefix(' ').unwrap_or(&raw).to_owned()
    };
    if e1 + 1 > p3.len() {
        return bad("turn 1 EOS lies past the turn-2 prefix");
    }
    let ones = |r: std::ops::Range<usize>| mask[r].iter().all(|&m| m == 1);
    let zeros = |r: std::ops::Range<usize>| mask[r].iter().all(|&m| m == 0);
    if !zeros(0..p1.len()) || !ones(p1.len()..e1 + 1) || !zeros(e1 + 1..p3.len()) || !ones(p3.len()..doc.len()) {
        return bad("the loss mask is not exactly the two replies and their EOS");
    }
    if reply_text(&doc[p1.len()..e1]) != c.trained_fact || reply_text(&doc[p3.len()..doc.len() - 1]) != c.partner {
        return bad("a masked span does not decode to its reply");
    }
    if doc[doc.len() - 1] != EOS_ID {
        return bad("document does not end in EOS after turn 2");
    }
    Ok(())
}

/// One self-fed reply, greedy, the client's stop rules: EOS ends it, BOS is invalid, `cap` tokens.
/// Records the read at every step that chose a token: `(position, value pos, weight)` triples.
pub(crate) struct Reply {
    pub prompt: Vec<u16>,
    pub emitted: Vec<u16>,
    pub stop: &'static str,
    pub text: String,
    /// Per prompt/generated position: the CPU's greedy choice (the token predicted next).
    pub greedy: Vec<u16>,
    /// Per position: the read's picked entry positions and weights (empty without the read).
    pub reads: Vec<Vec<(usize, i32)>>,
    /// Per position: the copy gate `g` (Q15; `0` without a pointer, claude-459).
    pub gates: Vec<i32>,
    /// Per position: the advancing copy's cursor as passage positions and weights, the votes
    /// the copy used at that step when non-empty (claude-465). Diagnostic only: it is a pure
    /// function of the state the digest already pins, and it is kept out of the digest.
    pub cursors: Vec<Vec<(usize, i32)>>,
    /// Per position, per read head (head 0 first): the head's picked entry positions and
    /// weights, and its gate (claude-474). Diagnostic only, kept out of the digest.
    pub heads: Vec<Vec<(Vec<(usize, i32)>, i32)>>,
    pub steps: usize,
    /// Wall time of the emission loop only (decode, not prompt prefill).
    pub decode_ns: u128,
}

pub(crate) fn reply(prepared: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, prompt: Vec<u16>, cap: usize) -> Res<Reply> {
    let mut s = prepared.new_session();
    let mut greedy = Vec::new();
    let mut reads = Vec::new();
    let mut gates = Vec::new();
    let mut cursors = Vec::new();
    let mut heads = Vec::new();
    let mut record = |s: &uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4FastSession, g: u16| {
        greedy.push(g);
        reads.push(match s.kv_last.as_ref() {
            Some(k) => k.picked.iter().zip(&k.p).map(|(&e, &p)| (s.kv_mem.entry_step[e], p)).collect(),
            None => Vec::new(),
        });
        // The sum of every read head's gate (claude-474); one head is its `g`.
        gates.push(s.kv_last.as_ref().map_or(0, |k| k.g + k.extra.iter().map(|h| h.g).sum::<i32>()));
        heads.push(match s.kv_last.as_ref() {
            Some(k) => (0..k.heads())
                .map(|h| {
                    let (picked, p, _, g, _, _) = k.head(h);
                    (picked.iter().zip(p).map(|(&e, &w)| (s.kv_mem.entry_step[e], w)).collect(), g)
                })
                .collect(),
            None => Vec::new(),
        });
        cursors.push(match s.kv_last.as_ref() {
            Some(k) => k.cursor.iter().map(|&(e, w)| (s.kv_mem.entry_step[e], w)).collect(),
            None => Vec::new(),
        });
    };
    let mut next = 0u16;
    for &t in &prompt {
        next = prepared.step_greedy(t, &mut s).map_err(|e| e.to_string())?;
        record(&s, next);
    }
    let mut emitted = Vec::new();
    let mut stop = "cap";
    let t_dec = Instant::now();
    for _ in 0..cap {
        if next == EOS_ID {
            stop = "eos";
            break;
        }
        if next == BOS_ID {
            stop = "invalid_bos";
            break;
        }
        emitted.push(next);
        next = prepared.step_greedy(next, &mut s).map_err(|e| e.to_string())?;
        record(&s, next);
    }
    let decode_ns = t_dec.elapsed().as_nanos();
    let ids: Vec<u32> = emitted.iter().map(|&t| u32::from(t)).collect();
    let raw = tok.decode(&ids);
    let text = raw.strip_prefix(' ').unwrap_or(&raw).to_owned();
    let steps = prompt.len() + emitted.len();
    Ok(Reply { prompt, emitted, stop, text, greedy, reads, gates, cursors, heads, steps, decode_ns })
}

pub(crate) fn reads_json(r: &Reply, tok: &ByteBpeTokenizer, fact_pos: &[usize]) -> Value {
    // Reads at the steps that chose the reply's tokens: the last prompt step and each emitted one.
    let seq: Vec<u16> = r.prompt.iter().chain(&r.emitted).copied().collect();
    let first = r.prompt.len() - 1;
    let rows: Vec<Value> = (first..r.reads.len())
        .map(|pos| {
            let picks = &r.reads[pos];
            let fact_mass: i32 = picks.iter().filter(|(v, _)| fact_pos.contains(v)).map(|&(_, p)| p).sum();
            json!({
                "pos": pos,
                "chose": tok.decode(&[u32::from(r.greedy[pos])]),
                "fact_mass_q15": fact_mass,
                "picks": picks.iter().map(|&(v, p)| json!([v, tok.decode(&[u32::from(seq[v])]), p])).collect::<Vec<_>>(),
                "gate": r.gates[pos],
                "cursor": r.cursors[pos].iter().map(|&(v, w)| json!([v, tok.decode(&[u32::from(seq[v])]), w])).collect::<Vec<_>>(),
            })
        })
        .collect();
    json!(rows)
}

/// `gate0-replay`: every conversation self-fed through the prepared CPU path (the client's
/// operator); `--gpu` also runs the CUDA eval kernel over the same sequences and counts diffs.
pub fn cmd_gate0_replay(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let passages = PathBuf::from(flag_val(args, "--passages")?);
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let cap: usize = opt_flag(args, "--cap").and_then(|s| s.parse().ok()).unwrap_or(48);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let bytes = fs::read(&ckpt).map_err(|e| format!("read {}: {e}", ckpt.display()))?;
    let ckpt_sha = sha256_hex(&bytes);
    let model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let convs = load_convs(&passages, false)?;

    let t0 = Instant::now();
    let mut steps = 0usize;
    let (mut dec_tokens, mut dec_ns) = (0usize, 0u128);
    let mut results = Vec::new();
    let mut seqs: Vec<Reply> = Vec::new();
    let (mut fact_hits, mut partner_hits, mut eos) = (0, 0, 0);
    for c in &convs {
        let (p1, u1) = encode_prompt(&tok, &[("user", c.user1.as_str())])?;
        let (doc, mask) = encode_training(&tok, c)?;
        check_train_matches_client(&tok, c, &doc, &mask)?;
        let fp1 = fact_positions(&tok, &p1, &u1, &c.user1, &c.fact_words)?;
        let r1 = reply(&prepared, &tok, p1, cap)?;
        let turns2 = [("user", c.user1.as_str()), ("assistant", r1.text.as_str()), ("user", c.q2.as_str())];
        let (p2, _) = encode_prompt(&tok, &turns2)?;
        // The passage sits at the same positions in the second prompt (same prefix).
        let r2 = reply(&prepared, &tok, p2, cap)?;
        steps += r1.steps + r2.steps;
        dec_tokens += r1.emitted.len() + r2.emitted.len();
        dec_ns += r1.decode_ns + r2.decode_ns;
        let h1 = r1.stop == "eos" && r1.text == c.fact;
        let h2 = r2.stop == "eos" && r2.text == c.partner;
        fact_hits += usize::from(h1);
        partner_hits += usize::from(h2);
        eos += usize::from(r1.stop == "eos") + usize::from(r2.stop == "eos");
        results.push(json!({
            "id": c.id, "version": c.version,
            "user1": c.user1, "fact_expected": c.fact, "fact_reply": r1.text, "fact_stop": r1.stop, "fact_hit": h1,
            "q2": c.q2, "partner_expected": c.partner, "partner_reply": r2.text, "partner_stop": r2.stop, "partner_hit": h2,
            "fact_positions": fp1,
            "fact_reads": reads_json(&r1, &tok, &fp1),
            "partner_reads": reads_json(&r2, &tok, &fp1),
            "fact_ids": r1.emitted, "partner_ids": r2.emitted,
        }));
        seqs.push(r1);
        seqs.push(r2);
    }
    let secs_ms = t0.elapsed().as_millis().max(1);
    // One digest over every token id, greedy choice and read choice, for cross-machine replay.
    let mut canon = Vec::new();
    for r in &seqs {
        canon.push(json!([r.prompt, r.emitted, r.stop, r.greedy, r.reads]));
    }
    let digest = sha256_hex(serde_json::to_string(&canon).map_err(|e| e.to_string())?.as_bytes());

    let mut gpu_json = Value::Null;
    if has_flag(args, "--gpu") {
        // Negative gate: change every reply's recorded stop decision; the GPU check must see it.
        if has_flag(args, "--neg-corrupt-stop") {
            for r in seqs.iter_mut() {
                if let Some(g) = r.greedy.last_mut() {
                    *g ^= 7;
                }
            }
        }
        gpu_json = gpu_replay(&model, &seqs)?;
    }
    let report = json!({
        "unit": "claude-457", "what": "gate0-replay",
        "checkpoint_sha256": ckpt_sha, "has_read": model.kv.is_some(), "cap": cap,
        "fact_hits": fact_hits, "partner_hits": partner_hits, "eos_count": eos, "replies": 2 * convs.len(),
        "cpu_steps": steps, "cpu_ms": secs_ms as u64, "cpu_tok_per_s_x1000": (steps as u128 * 1_000_000 / secs_ms) as u64,
        "decode_tokens": dec_tokens, "decode_ns": dec_ns as u64,
        "decode_tok_per_s_x1000": (dec_tokens as u128 * 1_000_000_000_000 / dec_ns.max(1)) as u64,
        "threads": "one: the prepared path runs on the calling thread",
        "artifact_bytes": bytes.len(),
        "replay_digest": digest,
        "gpu": gpu_json,
        "conversations": results,
    });
    fs::write(&out, serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0-replay] ckpt={ckpt_sha} fact={fact_hits}/20 partner={partner_hits}/20 eos={eos}/40 digest={digest} all_steps_tok/s={:.1} decode_tok/s={:.1}",
        steps as f64 * 1000.0 / secs_ms as f64,
        dec_tokens as f64 * 1e9 / dec_ns.max(1) as f64
    );
    Ok(())
}

#[cfg(feature = "cuda")]
pub(crate) fn gpu_replay(model: &ButterflyV4Model, seqs: &[Reply]) -> Res<Value> {
    use uor_r4_native_vector::butterfly_kvread::KV_TOP_K;
    // Each sequence ends with the CPU's last greedy choice (the stop decision: EOS, BOS or the
    // proposal after the cap), so the GPU checks every choice the CPU made, the stop included.
    let full: Vec<Vec<u16>> = seqs
        .iter()
        .map(|r| r.prompt.iter().chain(&r.emitted).chain(r.greedy.last()).copied().collect())
        .collect();
    let max_len = full.iter().map(Vec::len).max().unwrap_or(1);
    let adam = uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(model);
    let gpu = crate::cuda_backend::gpu::CudaV4ButterflyEngine::new(model, &adam, 1, max_len)?;
    let (mut ft, mut fm, mut offs, mut lens) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for s in &full {
        offs.push(ft.len() as u64);
        lens.push(s.len() as u32);
        ft.extend_from_slice(s);
        fm.extend(std::iter::repeat(1u8).take(s.len()));
    }
    let (_m, g, reads) = gpu.eval_records_with_reads(&ft, &fm, &offs, &lens, true)?;
    let (mut tok_diffs, mut read_diffs, mut checked) = (0usize, 0usize, 0usize);
    let mut gate_diffs = 0usize;
    for (i, (s, r)) in full.iter().zip(seqs).enumerate() {
        let off = offs[i] as usize;
        // The GPU predicts position `pos + 1` from `pos`; the CPU recorded the same choice at `pos`.
        for pos in 0..s.len() - 1 {
            checked += 1;
            if g[off + pos + 1] != r.greedy[pos] {
                tok_diffs += 1;
            }
            if model.kv.is_some() {
                // Every read head (claude-474): rows `(record, position, head)`; the CPU's per-head
                // picks and gates are `r.heads[pos]`, head 0 first. A position counts once.
                let hn = reads.heads;
                let (mut rd, mut gd) = (r.heads[pos].len() != hn, false);
                let mut gsum = 0i32;
                for (h, (cpu, cg)) in r.heads[pos].iter().enumerate().take(hn) {
                    let rh = (i * reads.max_seq + pos) * hn + h;
                    let (row, nsel) = (rh * KV_TOP_K, reads.nsel[rh] as usize);
                    // GPU entry `e` holds the value of position `e + 1` (one record, no mid-sequence BOS).
                    if nsel != cpu.len()
                        || (0..nsel).any(|k| reads.picked[row + k] as usize + 1 != cpu[k].0 || reads.p[row + k] != cpu[k].1)
                    {
                        rd = true;
                    }
                    if !reads.g.is_empty() {
                        gd |= reads.g[rh] != *cg;
                        gsum += reads.g[rh];
                    }
                }
                gd |= !reads.g.is_empty() && gsum != r.gates[pos];
                read_diffs += usize::from(rd || r.heads[pos].first().map(|x| &x.0) != Some(&r.reads[pos]));
                gate_diffs += usize::from(gd);
            }
        }
    }
    println!("[gate0-replay gpu] heads={} positions={checked} token_diffs={tok_diffs} read_diffs={read_diffs} gate_diffs={gate_diffs} gates_checked={}", reads.heads, !reads.g.is_empty());
    Ok(json!({"heads": reads.heads, "positions": checked, "token_diffs": tok_diffs, "read_diffs": read_diffs, "gate_diffs": gate_diffs, "gates_checked": !reads.g.is_empty()}))
}

#[cfg(not(feature = "cuda"))]
pub(crate) fn gpu_replay(_model: &ButterflyV4Model, _seqs: &[Reply]) -> Res<Value> {
    Err("rebuild with --features cuda for --gpu".to_owned())
}

/// `gate0-train`: fine-tune saved `f0` on the 20 conversations, one full batch per step, the SFT
/// learning-rate schedule, the 4x-EOS weight; `--arm kv|nokv|swap`.
#[cfg(feature = "cuda")]
pub fn cmd_gate0_train(args: &[String]) -> Res<()> {
    let base = PathBuf::from(flag_val(args, "--base")?);
    let base_pin = flag_val(args, "--base-sha256")?;
    let passages = PathBuf::from(flag_val(args, "--passages")?);
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let arm = flag_val(args, "--arm")?;
    let out_ckpt = PathBuf::from(flag_val(args, "--out-ckpt")?);
    let out_report = PathBuf::from(flag_val(args, "--out-report")?);
    let steps: u64 = opt_flag(args, "--steps").and_then(|s| s.parse().ok()).unwrap_or(600);
    let lr_q8: i32 = opt_flag(args, "--lr-q8").and_then(|s| s.parse().ok()).unwrap_or(8_192);
    let eos_shift: u32 = opt_flag(args, "--sft-eos-shift").and_then(|s| s.parse().ok()).unwrap_or(2);
    let wd_shift: u32 = opt_flag(args, "--wd-shift").and_then(|s| s.parse().ok()).unwrap_or(20);
    let eps: u64 = opt_flag(args, "--eps").and_then(|s| s.parse().ok()).unwrap_or(16);
    let seed: u64 = opt_flag(args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(20_261_130);
    if !matches!(arm.as_str(), "kv" | "nokv" | "swap") {
        return Err(format!("--arm: expected kv, nokv or swap, got {arm}"));
    }
    for p in [&out_ckpt, &out_report] {
        if p.exists() {
            return Err(format!("refusing to overwrite {}", p.display()));
        }
    }
    let base_bytes = read_and_pin(&base, Some(base_pin.as_str()), "base checkpoint")?;
    let mut model = ButterflyV4Model::from_bytes(&base_bytes).map_err(|e| e.to_string())?;
    if model.kv.is_some() {
        return Err("the base already carries a read".to_owned());
    }
    if arm != "nokv" {
        model.enable_kv_read(seed ^ KV_SEED_SALT).map_err(|e| e.to_string())?;
    }
    let mut adam = uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(&model);

    let convs = load_convs(&passages, arm == "swap")?;
    let docs: Vec<(Vec<u16>, Vec<u8>)> = convs.iter().map(|c| encode_training(&tok, c)).collect::<Res<_>>()?;
    for (c, (t, m)) in convs.iter().zip(&docs) {
        check_train_matches_client(&tok, c, t, m)?;
    }
    let stride = docs.iter().map(|d| d.0.len()).max().unwrap_or(2);
    let batch = docs.len();
    let mut toks = vec![0u16; batch * stride];
    let mut mask = vec![0u8; batch * stride];
    let mut lens = vec![0u32; batch];
    for (b, (t, m)) in docs.iter().enumerate() {
        toks[b * stride..b * stride + t.len()].copy_from_slice(t);
        mask[b * stride..b * stride + m.len()].copy_from_slice(m);
        lens[b] = t.len() as u32;
    }
    let supervised: usize = docs.iter().map(|d| d.1.iter().filter(|&&x| x == 1).count()).sum();
    println!(
        "[gate0-train] arm={arm} base={base_pin} params={} convs={batch} stride={stride} supervised={supervised} steps={steps} lr_q8={lr_q8}",
        model.param_count()
    );

    let mut gpu = crate::cuda_backend::gpu::CudaV4ButterflyEngine::new(&model, &adam, batch, stride - 1)?;
    let t0 = Instant::now();
    let mut curve = Vec::new();
    for step in 1..=steps {
        gpu.zero_grads()?;
        gpu.reset_stream_states()?;
        let (loss, sup) = gpu.accumulate_batch(&toks, &mask, &lens, stride, true, eos_shift)?;
        let lr = crate::schedule_lr_q8_v4(true, step, steps, lr_q8);
        let step_seed = seed ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        gpu.apply_adamw_step(step_seed, lr, wd_shift, eps, true, true)?;
        let mean = (loss / u128::from(sup.max(1))) as u64;
        if step == 1 || step % 25 == 0 || step == steps {
            println!("  [gate0-train {arm} {step}/{steps}] loss_q15={mean} lr_q8={lr}");
            curve.push(json!({"step": step, "loss_q15": mean, "lr_q8": lr}));
        }
    }
    gpu.download_into(&mut model, &mut adam)?;
    model.step += steps;
    let bytes = model.to_bytes();
    let back = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    if back.to_bytes() != bytes {
        return Err("saved bytes do not round-trip".to_owned());
    }
    let sha = sha256_hex(&bytes);
    fs::write(&out_ckpt, &bytes).map_err(|e| format!("write {}: {e}", out_ckpt.display()))?;
    let o_gain = model.kv.as_ref().map(|k| {
        let nz = k.o_gain_q12.iter().filter(|&&g| g != 0).count();
        let max = k.o_gain_q12.iter().map(|&g| i32::from(g).abs()).max().unwrap_or(0);
        json!({"nonzero": nz, "max_abs_q12": max})
    });
    let report = json!({
        "unit": "claude-457", "what": "gate0-train", "arm": arm,
        "base_sha256": base_pin, "checkpoint_sha256": sha, "artifact_bytes": bytes.len(),
        "params": model.param_count(), "steps": steps, "lr_q8_init": lr_q8, "sft_eos_shift": eos_shift,
        "wd_shift": wd_shift, "eps": eps, "seed": seed, "batch": batch, "stride": stride,
        "supervised_tokens": supervised, "seconds": t0.elapsed().as_secs(),
        "curve": curve, "o_gain": o_gain,
        "training_docs_sha256": sha256_hex(&docs.iter().flat_map(|d| d.0.iter().flat_map(|t| t.to_le_bytes())).collect::<Vec<u8>>()),
    });
    fs::write(&out_report, serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out_report.display()))?;
    println!("[gate0-train] saved {} sha256={sha} seconds={}", out_ckpt.display(), t0.elapsed().as_secs());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn conversations_switch_only_the_fact_and_swap_exchanges_it() {
        // The kit is a copy of claude-457's; the passages stay in claude-457's folder.
        let p = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../end-to-end-integration/claude-457/gate0/passages.json");
        let plain = load_convs(&p, false).unwrap();
        let swap = load_convs(&p, true).unwrap();
        assert_eq!(plain.len(), 20);
        for pair in plain.chunks(2).zip(swap.chunks(2)) {
            let ((o, e), (so, se)) = ((&pair.0[0], &pair.0[1]), (&pair.1[0], &pair.1[1]));
            assert_ne!(o.fact, e.fact);
            assert_eq!(o.partner, e.partner);
            assert_eq!(o.trained_fact, o.fact);
            assert_eq!(so.trained_fact, e.fact);
            assert_eq!(se.trained_fact, o.fact);
            assert_eq!(so.fact, o.fact);
            assert!(e.user1.contains(&e.fact_words) && !e.user1.contains(&o.fact_words));
        }
    }
}
