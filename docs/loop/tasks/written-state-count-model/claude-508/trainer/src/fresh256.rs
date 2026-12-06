//! claude-461: score one saved `UORBFY04` file on the frozen M2 panel `m2-fresh256` through the
//! client's own operator (the prepared CPU path, greedy, cap 48), with the panel's grader
//! unchanged: `FrozenAnswers::accepts` on the reply text (one leading space stripped, as
//! `DialogueProtocol::reply_text` does) and a natural EOS. Three arms, as claude-454 ran them:
//! `active` (every context turn, then the question), `no_memory` (the question alone) and
//! `role_swapped` (the context of this case with its pair mate's question). `--conv-dir` writes
//! the active arm's conversations as client files, so the ordinary client can be compared.

use crate::gate0::{encode_prompt, gpu_replay, load_tokenizer, reply, Reply};
use crate::{flag_val, has_flag, opt_flag, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use uor_r4_core::answer_oracle::FrozenAnswers;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::ByteBpeTokenizer;

/// The panel's pinned files (docs/harness/panels/m2-fresh256.json).
const PIN_INPUTS: &str = "1de2fc28607eff6bc412eee41a259d806ee1479b7c925059f00e9d3b54afa99a";
const PIN_LABELS: &str = "3b5c54771b8dc62e3c30aef2b30de28c09dfe79625f333854af046e6e354e2be";

pub(crate) struct Case {
    pub id: String,
    pub pair_id: String,
    pub context: Vec<String>,
    pub query: String,
    pub answers: FrozenAnswers,
}

fn read_pinned(path: &PathBuf, pin: &str) -> Res<Vec<u8>> {
    let b = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let got = sha256_hex(&b);
    if got != pin {
        return Err(format!("{}: sha256 {got}, pinned {pin}", path.display()));
    }
    Ok(b)
}

fn ids(v: &Value) -> Res<Vec<u32>> {
    v.as_array()
        .ok_or("expected a token id array")?
        .iter()
        .map(|x| {
            x.as_u64()
                .map(|n| n as u32)
                .ok_or_else(|| "bad token id".to_owned())
        })
        .collect()
}

/// m2-fresh256's pins, the default of every loader.
pub(crate) const M2_FRESH256_PINS: (&str, &str) = (PIN_INPUTS, PIN_LABELS);

pub(crate) fn load_cases(
    inputs: &PathBuf,
    labels: &PathBuf,
    tok: &ByteBpeTokenizer,
    pins: (&str, &str),
) -> Res<(Vec<Case>, BTreeMap<&'static str, usize>)> {
    let mut forms = BTreeMap::new();
    let iv: Value =
        serde_json::from_slice(&read_pinned(inputs, pins.0)?).map_err(|e| e.to_string())?;
    let lv: Value =
        serde_json::from_slice(&read_pinned(labels, pins.1)?).map_err(|e| e.to_string())?;
    let (ic, lc) = (
        iv["cases"].as_array().ok_or("inputs.cases")?,
        lv["cases"].as_array().ok_or("labels.cases")?,
    );
    if ic.len() != 256 || lc.len() != 256 {
        return Err("expected 256 cases".to_owned());
    }
    let mut out = Vec::with_capacity(256);
    for (i, l) in ic.iter().zip(lc) {
        if i["id"] != l["id"] {
            return Err(format!("id mismatch at {}", i["id"]));
        }
        if !i["actual_prefix_ids"].as_array().is_some_and(Vec::is_empty) {
            return Err(format!(
                "{}: a non-empty reply prefix is not supported",
                i["id"]
            ));
        }
        let mut context = Vec::new();
        for seg in i["segments"].as_array().ok_or("segments")? {
            if seg["kind"] == "Context" {
                // The panel builders write `role: 1` for a user context turn ("context_role_user": 1).
                if seg["role"] != 1 {
                    return Err(format!("{}: context role {}", i["id"], seg["role"]));
                }
                context.push(decode_content(tok, &ids(&seg["token_ids"])?, &mut forms)?);
            }
        }
        out.push(Case {
            id: i["id"].as_str().ok_or("id")?.to_owned(),
            pair_id: l["pair_id"].as_str().ok_or("pair_id")?.to_owned(),
            context,
            query: decode_content(tok, &ids(&i["query_ids"])?, &mut forms)?,
            answers: serde_json::from_value(l["answers"].clone()).map_err(|e| e.to_string())?,
        });
    }
    // Pairs are adjacent (the role-swapped arm takes the mate at index ^ 1).
    for k in (0..out.len()).step_by(2) {
        if out[k].pair_id != out[k + 1].pair_id {
            return Err(format!("cases {k} and {} are not one pair", k + 1));
        }
    }
    Ok((out, forms))
}

/// Panel turns are stored as token ids. The client's encoder writes content as " {content}", so
/// the decoded text must re-encode to the same ids either with that space or, as the panel
/// builders store a bare turn, without it (checked, fail closed; each form is counted).
fn decode_content(
    tok: &ByteBpeTokenizer,
    t: &[u32],
    forms: &mut BTreeMap<&'static str, usize>,
) -> Res<String> {
    let raw = tok.decode(t);
    let s = raw.strip_prefix(' ').unwrap_or(&raw).to_owned();
    let form = if tok.encode(&format!(" {s}")) == t {
        "with_leading_space"
    } else if tok.encode(&s) == t {
        "bare"
    } else {
        return Err(format!(
            "panel turn `{s}` does not round-trip through the tokenizer"
        ));
    };
    *forms.entry(form).or_default() += 1;
    Ok(s)
}

fn turns<'a>(context: &'a [String], query: &'a str) -> Vec<(&'static str, &'a str)> {
    context
        .iter()
        .map(|c| ("user", c.as_str()))
        .chain([("user", query)])
        .collect()
}

/// The context turn that tells `answers`' value: the one turn whose text holds an accepted
/// value (without its final full stop) as whole words; `None` when no turn or several do.
fn told_turn(context: &[String], answers: &FrozenAnswers) -> Option<usize> {
    let hits: Vec<usize> = (0..context.len())
        .filter(|&i| {
            answers.accepted.iter().any(|a| {
                let v = a.trim_end_matches('\n').trim_end_matches('.');
                crate::gate0b::contains_words(&context[i], v)
            })
        })
        .collect();
    (hits.len() == 1).then(|| hits[0])
}

/// Per-head read diagnostics for one active row (claude-474, design item 9; never in the
/// digest). For each head: its gate at the first reply step, and the summed weight (Q15) its
/// picks put, over every reply step, on entries inside the asked told turn, the other told
/// turn and everywhere else. Turn spans come from the client's own encoder: the user range of
/// the prompt cut after each context turn, checked to be a prefix of the full prompt.
fn head_diag(tok: &ByteBpeTokenizer, cases: &[Case], k: usize, prompt: &[u16], r: &Reply) -> Res<Value> {
    let c = &cases[k];
    let t = turns(&c.context, &c.query);
    let mut spans = Vec::with_capacity(c.context.len());
    for i in 0..c.context.len() {
        let (p, range) = encode_prompt(tok, &t[..=i])?;
        if !prompt.starts_with(&p[..range.end]) {
            return Err(format!("{}: context turn {i} is not a prefix of the prompt", c.id));
        }
        spans.push(range);
    }
    let asked = told_turn(&c.context, &c.answers);
    let other = told_turn(&c.context, &cases[k ^ 1].answers).filter(|&o| Some(o) != asked);
    let class = |pos: usize| -> usize {
        match spans.iter().position(|s| s.contains(&pos)) {
            Some(i) if Some(i) == asked => 0,
            Some(i) if Some(i) == other => 1,
            _ => 2,
        }
    };
    let first = prompt.len() - 1;
    let nh = r.heads.get(first).map_or(0, Vec::len);
    let mut out = Vec::with_capacity(nh);
    for h in 0..nh {
        let mut share = [0i64; 3];
        for step in r.heads.iter().skip(first).take(r.emitted.len()) {
            if let Some((picks, _)) = step.get(h) {
                for &(pos, w) in picks {
                    share[class(pos)] += i64::from(w);
                }
            }
        }
        out.push(json!({"g_first": r.heads[first][h].1, "p_asked": share[0], "p_other": share[1], "p_rest": share[2]}));
    }
    Ok(json!({"asked_turn": asked, "other_turn": other, "heads": out}))
}

/// The panel's pins and name. Another sealed panel in the same schema is read only under
/// its own explicit pins (claude-469); with none of the three flags they are m2-fresh256's.
fn panel_pins(args: &[String]) -> Res<(String, String, String)> {
    match (
        opt_flag(args, "--pin-inputs"),
        opt_flag(args, "--pin-labels"),
        opt_flag(args, "--panel-name"),
    ) {
        (None, None, None) => Ok((
            PIN_INPUTS.to_owned(),
            PIN_LABELS.to_owned(),
            "m2-fresh256".to_owned(),
        )),
        (Some(i), Some(l), Some(n))
            if !n.is_empty()
                && [&i, &l]
                    .iter()
                    .all(|s| s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())) =>
        {
            Ok((i, l, n))
        }
        _ => {
            Err("--pin-inputs, --pin-labels and --panel-name go together (64-hex pins)".to_owned())
        }
    }
}

/// `fresh256-replay --ckpt F --inputs inputs.json --labels labels.json --tokenizer T --out O
/// [--conv-dir D] [--gpu] [--unit U]`.
/// [--pin-inputs SHA --pin-labels SHA --panel-name NAME] reads another panel in the same
/// schema under its own pins (all three or none).
pub fn cmd_fresh256_replay(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let unit = opt_flag(args, "--unit").unwrap_or_else(|| "claude-461".to_owned());
    let conv_dir = opt_flag(args, "--conv-dir").map(PathBuf::from);
    if out.exists() || conv_dir.as_ref().is_some_and(|d| d.exists()) {
        return Err("refusing to overwrite an existing output".to_owned());
    }
    let (pin_inputs, pin_labels, panel_name) = panel_pins(args)?;
    let (cases, forms) = load_cases(
        &PathBuf::from(flag_val(args, "--inputs")?),
        &PathBuf::from(flag_val(args, "--labels")?),
        &tok,
        (&pin_inputs, &pin_labels),
    )?;
    let bytes = fs::read(&ckpt).map_err(|e| format!("read {}: {e}", ckpt.display()))?;
    let model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    if let Some(d) = &conv_dir {
        fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    let mut arms = serde_json::Map::new();
    let mut all: Vec<Reply> = Vec::new();
    let (mut dec_tokens, mut dec_ns) = (0usize, 0u128);
    for arm in ["active", "no_memory", "role_swapped"] {
        let (mut complete, mut eos, mut value_in_reply) = (0usize, 0usize, 0usize);
        let mut by_pair: BTreeMap<&str, Vec<(bool, Vec<u16>)>> = BTreeMap::new();
        let mut rows = Vec::new();
        let mut wording: BTreeMap<String, Vec<[i64; 5]>> = BTreeMap::new();
        for (k, c) in cases.iter().enumerate() {
            let t = match arm {
                "active" => turns(&c.context, &c.query),
                "no_memory" => turns(&[], &c.query),
                _ => turns(&c.context, &cases[k ^ 1].query),
            };
            let (prompt, _) = encode_prompt(&tok, &t)?;
            if arm == "active" {
                if let Some(d) = &conv_dir {
                    let conv: Vec<Value> = t
                        .iter()
                        .map(|(r, s)| json!({"role": r, "content": s}))
                        .collect();
                    fs::write(
                        d.join(format!("{:03}.json", k)),
                        serde_json::to_vec(&conv).map_err(|e| e.to_string())?,
                    )
                    .map_err(|e| e.to_string())?;
                }
            }
            let r = reply(&prepared, &tok, prompt.clone(), 48)?;
            let diag = if arm == "active" { head_diag(&tok, &cases, k, &prompt, &r)? } else { Value::Null };
            if let Some(hs) = diag["heads"].as_array() {
                let w = wording.entry(c.query.clone()).or_insert_with(|| vec![[0; 5]; hs.len()]);
                for (h, x) in hs.iter().enumerate() {
                    let f = |n: &str| x[n].as_i64().unwrap_or(0);
                    let s = [1, f("g_first"), f("p_asked"), f("p_other"), f("p_rest")];
                    for j in 0..5 {
                        w[h][j] += s[j];
                    }
                }
            }
            let ok = r.stop == "eos" && c.answers.accepts(&r.text);
            // Diagnostic only (not the grader): an accepted answer's value text, without its
            // final full stop, appears in the reply as whole words.
            let has_value = c.answers.accepted.iter().any(|a| {
                let v = a.trim_end_matches('\n').trim_end_matches('.');
                crate::gate0b::contains_words(&r.text, v)
            });
            complete += usize::from(ok);
            eos += usize::from(r.stop == "eos");
            value_in_reply += usize::from(has_value);
            dec_tokens += r.emitted.len();
            dec_ns += r.decode_ns;
            by_pair
                .entry(c.pair_id.as_str())
                .or_default()
                .push((ok, r.emitted.clone()));
            rows.push(json!({"k": k, "id": c.id, "reply": r.text, "stop": r.stop, "complete": ok, "value_in_reply": has_value,
                "accepted": c.answers.accepted, "read_heads": diag}));
            all.push(r);
        }
        let pairs = by_pair
            .values()
            .filter(|v| v.len() == 2 && v[0].0 && v[1].0 && v[0].1 != v[1].1)
            .count();
        arms.insert(arm.to_owned(), json!({
            "rows": cases.len(), "complete": complete, "pairs_both_complete_distinct": pairs, "eos": eos,
            "value_in_reply": value_in_reply, "replies": rows,
            "read_heads_by_wording": wording.iter().map(|(q, hs)| json!({"wording": q, "heads": hs.iter().map(|s| json!({"rows": s[0], "g_first_sum": s[1], "p_asked": s[2], "p_other": s[3], "p_rest": s[4]})).collect::<Vec<_>>()})).collect::<Vec<_>>(),
        }));
        println!("[fresh256-replay] arm={arm} complete={complete}/256 pairs={pairs}/128 eos={eos} value_in_reply={value_in_reply}");
    }
    let canon: Vec<Value> = all
        .iter()
        .map(|r| json!([r.prompt, r.emitted, r.stop, r.greedy, r.reads, r.gates]))
        .collect();
    let digest = sha256_hex(
        serde_json::to_string(&canon)
            .map_err(|e| e.to_string())?
            .as_bytes(),
    );
    let gpu = if has_flag(args, "--gpu") {
        gpu_replay(&model, &all)?
    } else {
        Value::Null
    };
    let (mut gs, mut gn) = (0i64, 0i64);
    for r in all.iter().take(cases.len()) {
        for &g in r
            .gates
            .iter()
            .skip(r.prompt.len() - 1)
            .take(r.emitted.len())
        {
            (gs, gn) = (gs + i64::from(g), gn + 1);
        }
    }
    let report = json!({
        "unit": unit, "what": "fresh256-replay", "panel": panel_name, "inputs_sha256": pin_inputs,
        "labels_sha256": pin_labels, "checkpoint_sha256": sha256_hex(&bytes), "cap": 48,
        "grader": "FrozenAnswers::accepts on the reply text (one leading space stripped) and a natural EOS",
        "active_reply_mean_g": if gn == 0 { Value::Null } else { json!(gs / gn) },
        "decode_tokens": dec_tokens, "decode_tok_per_s_x1000": (dec_tokens as u128 * 1_000_000_000_000 / dec_ns.max(1)) as u64,
        "panel_turn_token_forms": forms, "replay_digest": digest, "gpu": gpu, "arms": arms,
    });
    fs::write(
        &out,
        serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    println!("[fresh256-replay] digest={digest}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{panel_pins, turns, PIN_INPUTS, PIN_LABELS};

    fn a(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn panel_pins_default_to_m2_fresh256_and_take_others_only_whole() {
        let (i, l, n) = panel_pins(&a(&["--ckpt", "x"])).unwrap();
        assert_eq!(
            (i.as_str(), l.as_str(), n.as_str()),
            (PIN_INPUTS, PIN_LABELS, "m2-fresh256")
        );
        let h = "ab".repeat(32);
        let g = "cd".repeat(32);
        let (i, l, n) = panel_pins(&a(&[
            "--pin-inputs",
            &h,
            "--pin-labels",
            &g,
            "--panel-name",
            "p",
        ]))
        .unwrap();
        assert_eq!((i, l, n), (h.clone(), g.clone(), "p".to_owned()));
        assert!(panel_pins(&a(&["--pin-inputs", &h, "--pin-labels", &g])).is_err());
        assert!(panel_pins(&a(&["--pin-inputs", &h])).is_err());
        assert!(panel_pins(&a(&[
            "--pin-inputs",
            "abc",
            "--pin-labels",
            &g,
            "--panel-name",
            "p"
        ]))
        .is_err());
        assert!(panel_pins(&a(&[
            "--pin-inputs",
            &h,
            "--pin-labels",
            &g,
            "--panel-name",
            ""
        ]))
        .is_err());
    }

    #[test]
    fn turns_put_every_context_turn_then_the_question_as_user_messages() {
        let ctx = vec![
            "My job is basalt loggia.".to_owned(),
            "My home is in Lisbon.".to_owned(),
        ];
        assert_eq!(
            turns(&ctx, "What is my job?"),
            vec![
                ("user", "My job is basalt loggia."),
                ("user", "My home is in Lisbon."),
                ("user", "What is my job?")
            ]
        );
        assert_eq!(
            turns(&[], "What is my job?"),
            vec![("user", "What is my job?")]
        );
    }
}
