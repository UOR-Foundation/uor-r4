//! AR-019j locked prior generic token-matching pointer under compositional tests.
//! Positive-control candidate, not a native GLM learning claim.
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
fn emit(r: &Row, c: Cfg) -> Value {
    let found = lookup(&r.tokens, c);
    let copied = found.map_or(r.native, |x| x.2);
    json!({"stage":"row","panel":r.panel,"article":r.article,"reverse":r.rev,"swap":r.swap,"side":r.side,"text":r.text,"tokens":r.tokens,"prefix_sha256":sha(&pack(&r.tokens)),"target":r.target,"native_greedy":r.native,"original_native_correct":r.native==r.target,"candidate_token":copied,"candidate_correct":copied==r.target,"abstained":found.is_none(),"matched_source_start":found.map(|x|x.0),"copied_source_step":found.map(|x|x.1),"chosen_q":c.q,"chosen_len":c.len,"chosen_d":c.d,"choose_last":c.last,"native_reference_fast_exact":true,"writer_lag_exact":true})
}

const NOVEL: [(&str, &str, &str, &str); 4] = [
    ("Helena", "Marvin", "stone", "cup"),
    ("Saskia", "Timothy", "book", "rope"),
    ("Beatrice", "Nolan", "pencil", "apple"),
    ("Fiona", "Roderick", "flower", "candle"),
];
const PANELS: [&str; 6] = [
    "control",
    "variable_clause",
    "passive_voice",
    "pronoun_reference",
    "two_hop_container",
    "repeated_actor_distractors",
];
const CLAUSES: [&str; 4] = [
    "after a pause",
    "after crossing the quiet bridge",
    "who had traveled from the village",
    "after returning from the busy railway station",
];
const CONFIG: Cfg = Cfg {
    q: 8,
    len: 3,
    d: 2,
    last: false,
};

fn stress_row(
    tok: &ByteBpeTokenizer,
    model: &ButterflyV4Model,
    prep: &ButterflyV4Prepared,
    article: usize,
    rev: bool,
    swap: bool,
    side: usize,
    panel: &str,
) -> Row {
    let (a, b, v, w) = NOVEL[article];
    let actors = [a, b];
    let values = [v, w];
    let v0 = values[usize::from(swap)];
    let v1 = values[1 ^ usize::from(swap)];
    let canonical0 = format!("{a} carried the {v0}.");
    let canonical1 = format!("{b} carried the {v1}.");
    let canonical = if rev {
        format!("{canonical1} {canonical0}")
    } else {
        format!("{canonical0} {canonical1}")
    };
    let (facts, question) = match panel {
        "control" => (canonical, format!("What did {} carry?", actors[side])),
        "variable_clause" => {
            let clause = CLAUSES[article];
            let f0 = format!("{a}, {clause}, carried the {v0}.");
            let f1 = format!("{b}, {clause}, carried the {v1}.");
            (
                if rev {
                    format!("{f1} {f0}")
                } else {
                    format!("{f0} {f1}")
                },
                format!("What did {} carry?", actors[side]),
            )
        }
        "passive_voice" => {
            let f0 = format!("The {v0} was carefully carried by {a}.");
            let f1 = format!("The {v1} was carefully carried by {b}.");
            (
                if rev {
                    format!("{f1} {f0}")
                } else {
                    format!("{f0} {f1}")
                },
                format!("What did {} carry?", actors[side]),
            )
        }
        "pronoun_reference" => {
            let cue = if side == 0 {
                "She later returned home."
            } else {
                "He later returned home."
            };
            let pronoun = if side == 0 { "she" } else { "he" };
            (
                format!("{canonical} {cue}"),
                format!("What did {pronoun} carry?"),
            )
        }
        "two_hop_container" => {
            let f0 = format!("{a} carried the box. The box contained the {v0}.");
            let f1 = format!("{b} carried the bag. The bag contained the {v1}.");
            let where_ = if side == 0 { "box" } else { "bag" };
            (
                if rev {
                    format!("{f1} {f0}")
                } else {
                    format!("{f0} {f1}")
                },
                format!(
                    "What was inside the {where_} that {} carried?",
                    actors[side]
                ),
            )
        }
        "repeated_actor_distractors" => (
            format!("{a} admired the map. {b} admired the chair. {canonical}"),
            format!("What did {} carry?", actors[side]),
        ),
        _ => panic!("unregistered panel"),
    };
    let text = format!("{facts} {question}");
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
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
    let target = ids(tok, &format!(" {}", values[side ^ usize::from(swap)]));
    assert_eq!(target.len(), 1);
    let native = original_native(model, prep, &tokens);
    Row {
        panel: panel.to_string(),
        article,
        rev,
        swap,
        side,
        text,
        tokens,
        target: target[0],
        native,
    }
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3);
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), MODEL);
    assert_eq!(sha(&tb), TOKENIZER);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar019j/compositional-binding/1","model_sha256":MODEL,
         "tokenizer_sha256":TOKENIZER,"frozen_config":{"q":8,"len":3,"d":2,"last":false},
         "fixtures":NOVEL,"panels":PANELS,"clauses":CLAUSES,
         "s21_test_unopened":true,"no_training":true,"no_source_oracle":true})
    );
    let mut rows = Vec::new();
    let mut eligible = Vec::new();
    for (article, &(a, b, v, w)) in NOVEL.iter().enumerate() {
        let val0 = ids(&tok, &format!(" {v}"));
        let val1 = ids(&tok, &format!(" {w}"));
        let accept = val0.len() == 1 && val1.len() == 1;
        println!(
            "{}",
            json!({"stage":"eligibility","article":article,
           "actors":[a,b],"values":[v,w],"value0_tokens":val0,
           "value1_tokens":val1,"accepted":accept,"no_substitution":true})
        );
        if !accept {
            continue;
        }
        eligible.push(article);
        for panel in PANELS {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in 0..2 {
                        rows.push(stress_row(
                            &tok, &model, &prep, article, rev, swap, side, panel,
                        ));
                    }
                }
            }
        }
    }
    for r in &rows {
        println!("{}", emit(r, CONFIG));
    }
    let mut sums = Vec::new();
    for panel in PANELS {
        let v = rows.iter().filter(|r| r.panel == panel).collect::<Vec<_>>();
        let mut first = 0;
        let mut second = 0;
        let mut correct = 0;
        let mut nat = 0;
        let mut abst = 0;
        let mut pair = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        for r in &v {
            let found = lookup(&r.tokens, CONFIG);
            let guess = found.map_or(r.native, |x| x.2);
            let hit = guess == r.target;
            correct += usize::from(hit);
            nat += usize::from(r.native == r.target);
            abst += usize::from(found.is_none());
            if hit {
                if r.side == usize::from(r.rev) {
                    first += 1;
                } else {
                    second += 1;
                }
            }
            pair.entry((r.article, r.rev, r.swap)).or_insert([false; 2])[r.side] = hit;
        }
        let reciprocal = pair.values().filter(|p| p[0] && p[1]).count();
        sums.push(json!({"panel":panel,"n":v.len(),"original_correct":nat,
            "candidate_correct":correct,"first_correct":first,"second_correct":second,
            "reciprocal":reciprocal,"reciprocal_opportunities":pair.len(),"abstentions":abst}));
    }
    assert_eq!(sha(&model.to_bytes()), MODEL);
    println!(
        "{}",
        json!({"stage":"summary","accepted_articles":eligible,
         "rejected_articles":(0..4).filter(|x|!eligible.contains(x)).collect::<Vec<_>>(),
         "native_prefixes":rows.len(),
         "native_steps":rows.iter().map(|r|r.tokens.len()).sum::<usize>(),
         "panel_results":sums,"locked_config":true,
         "frozen_model_unchanged":true,"s21_test_unopened":true})
    );
}
