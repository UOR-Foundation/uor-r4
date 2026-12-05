//! AR-019h: general BPE ngram equality kernel with trained discrete offsets.
//! Positive-control candidate, not a native GLM learning claim.
#[path = "../../../s49/src/roster.rs"]
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
const ORDINARY: [&str; 16] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
    "Evening shadows stretched across the quiet garden",
    "A silver train passed through the station",
    "Several clouds drifted beyond the ridge",
    "The small orchard bloomed after winter",
    "Warm sunlight reached the kitchen floor",
    "An old notebook rested on the desk",
    "The distant harbor welcomed the fishing boats",
    "Fresh snow covered the narrow village road",
    "A careful artist mixed colors beside the window",
    "Beneath the bridge a clear stream flowed",
    "A gentle breeze moved the tall grasses",
    "Many travelers crossed the stone courtyard",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn pack(x: &[u16]) -> Vec<u8> {
    x.iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn ids(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cfg {
    q: usize,
    len: usize,
    d: usize,
    last: bool,
}
struct Row {
    panel: String,
    article: usize,
    rev: bool,
    swap: bool,
    side: usize,
    text: String,
    tokens: Vec<u16>,
    target: u16,
    native: u16,
}
fn lookup(seq: &[u16], cfg: Cfg) -> Option<(usize, usize, u16)> {
    let n = seq.len();
    let end = n.checked_sub(1 + cfg.q)?;
    let start = end.checked_add(1)?.checked_sub(cfg.len)?;
    if start == 0 {
        return None;
    }
    let mut candidates = Vec::new();
    for j in 0..start {
        let e = j + cfg.len;
        let value = e + cfg.d;
        if value >= start || e > start {
            continue;
        }
        if seq[j..e] == seq[start..=end] {
            candidates.push((j, value, seq[value]));
        }
    }
    if cfg.last {
        candidates.pop()
    } else {
        candidates.into_iter().next()
    }
}
fn prefix(
    t: &ByteBpeTokenizer,
    article: usize,
    side: usize,
    rev: bool,
    swap: bool,
    lexical: bool,
    panel: &str,
) -> (String, Vec<u16>, u16) {
    let source = passage(article, rev, swap);
    let query = if lexical {
        format!("Which item did {} carry?", ACTORS[2 * article + side])
    } else {
        format!("What did {} carry?", ACTORS[2 * article + side])
    };
    let text = format!("{source} {query}");
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let enc = proto.bind(t).unwrap();
    let e = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let tokens = e
        .tokens
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&tokens[..4], &[0, 55, 2728, 28]);
    let target = ids(
        t,
        &format!(" {}", VALUES[2 * article + (side ^ usize::from(swap))]),
    );
    assert_eq!(target.len(), 1);
    let _ = panel;
    (text, tokens, target[0])
}
fn original_native(m: &ButterflyV4Model, prep: &ButterflyV4Prepared, tokens: &[u16]) -> u16 {
    let mut slow = m.new_session();
    let mut fast = prep.new_session();
    let mut greedy = 0;
    let mut prev = None;
    for (i, &tok) in tokens.iter().enumerate() {
        let out = m.step(tok, &mut slow).unwrap();
        greedy = prep.step_greedy(tok, &mut fast).unwrap();
        assert_eq!(out.greedy_token, greedy);
        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(slow.kv_mem, fast.kv_mem);
        assert_eq!(slow.carry, fast.carry);
        let cache = fast.kv_last.as_ref().unwrap();
        let mem = &fast.kv_mem;
        assert_eq!(mem.keys.len(), i);
        assert_eq!(mem.keys.last().copied(), prev);
        prev = Some(cache.c_out[..64].try_into().unwrap());
    }
    greedy
}
fn scores(rows: &[Row], c: Cfg) -> (usize, usize, usize, usize) {
    let mut total = 0;
    let mut second = 0;
    let mut nonabstain = 0;
    let mut episodes = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
    for r in rows.iter().filter(|r| r.panel == "train24") {
        let found = lookup(&r.tokens, c);
        nonabstain += usize::from(found.is_some());
        let guess = found.map_or(r.native, |f| f.2);
        let correct = guess == r.target;
        total += usize::from(correct);
        second += usize::from(correct && r.side != usize::from(r.rev));
        episodes
            .entry((r.article, r.rev, r.swap))
            .or_insert([false; 2])[r.side] = correct;
    }
    let reciprocal = episodes.values().filter(|a| a[0] && a[1]).count();
    assert_eq!(episodes.len(), 12);
    (reciprocal, total, second, nonabstain)
}
fn emit(r: &Row, c: Cfg) -> Value {
    let found = lookup(&r.tokens, c);
    let copied = found.map_or(r.native, |x| x.2);
    json!({"stage":"row","panel":r.panel,"article":r.article,"reverse":r.rev,"swap":r.swap,"side":r.side,"text":r.text,"tokens":r.tokens,"prefix_sha256":sha(&pack(&r.tokens)),"target":r.target,"native_greedy":r.native,"original_native_correct":r.native==r.target,"candidate_token":copied,"candidate_correct":copied==r.target,"abstained":found.is_none(),"matched_source_start":found.map(|x|x.0),"copied_source_step":found.map(|x|x.1),"chosen_q":c.q,"chosen_len":c.len,"chosen_d":c.d,"choose_last":c.last,"native_reference_fast_exact":true,"writer_lag_exact":true})
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    assert_eq!(a.len(), 3);
    let b = fs::read(&a[1]).unwrap();
    let t = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&b), MODEL);
    assert_eq!(sha(&t), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&b).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&t).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar019h/generic-sequence-association/1","model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,"train_articles":TRAIN,"heldout_articles":STRICT,"max_q":20,"ngram_lengths":[1,2,3,4],"max_d":8,"tie":["first","last"],"no_grammar_rules":true,"only_next_BPE_labels_for_scalar_calibration":true,"S21_TEST_unopened":true})
    );
    let mut rows = Vec::<Row>::new();
    for (panel, articles, lexical) in [
        ("train24", TRAIN.as_slice(), false),
        ("strict24", STRICT.as_slice(), false),
        ("rephrase24", STRICT.as_slice(), true),
        ("extra8", [6].as_slice(), false),
    ] {
        for &article in articles {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in 0..2 {
                        let (text, tokens, target) =
                            prefix(&tok, article, side, rev, swap, lexical, panel);
                        let native = original_native(&model, &prep, &tokens);
                        rows.push(Row {
                            panel: panel.to_string(),
                            article,
                            rev,
                            swap,
                            side,
                            text,
                            tokens,
                            target,
                            native,
                        });
                    }
                }
            }
        }
    }
    for (article, s) in ORDINARY.iter().enumerate() {
        let all = ids(&tok, s);
        assert!(all.len() > 2 && all.len() < 128);
        let tokens = all[..all.len() - 1].to_vec();
        let target = *all.last().unwrap();
        let native = original_native(&model, &prep, &tokens);
        rows.push(Row {
            panel: "ordinary16".to_string(),
            article,
            rev: false,
            swap: false,
            side: 0,
            text: (*s).to_string(),
            tokens,
            target,
            native,
        });
    }
    assert_eq!(rows.len(), 96);
    let mut choices = Vec::<(Cfg, (usize, usize, usize, usize))>::new();
    for q in 0..=20 {
        for len in 1..=4 {
            for d in 0..=8 {
                for last in [false, true] {
                    let c = Cfg { q, len, d, last };
                    choices.push((c, scores(&rows, c)));
                }
            }
        }
    }
    assert_eq!(choices.len(), 1512);
    let best = choices
        .iter()
        .max_by_key(|(cfg, s)| {
            (
                s.0,
                s.1,
                s.2,
                s.3,
                cfg.len,
                std::cmp::Reverse(cfg.d),
                std::cmp::Reverse(cfg.q),
                std::cmp::Reverse(cfg.last),
            )
        })
        .unwrap();
    println!(
        "{}",
        json!({"stage":"calibration","chosen_q":best.0.q,"chosen_len":best.0.len,"chosen_d":best.0.d,"choose_last":best.0.last,"train_reciprocal_episodes":best.1.0,"train_correct":best.1.1,"train_second_correct":best.1.2,"train_nonabstain":best.1.3,"configs_tested":choices.len(),"train_only":true})
    );
    let mut steps = 0;
    for row in &rows {
        steps += row.tokens.len();
        println!("{}", emit(row, best.0));
    }
    assert_eq!(sha(&model.to_bytes()), MODEL);
    println!(
        "{}",
        json!({"stage":"summary","prefixes":rows.len(),"native_input_steps":steps,"configs":1512,"frozen_model_unchanged":true,"symbolic_control_only":true,"S21_TEST_unopened":true})
    );
}
