//! AR-019i locked AR019h rule on novel identities, predicates, distractors.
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
const PANELS: [&str; 5] = [
    "original",
    "alternate_question",
    "different_predicate",
    "distractor_before",
    "distractor_middle",
];
const CONFIG: Cfg = Cfg {
    q: 8,
    len: 3,
    d: 2,
    last: false,
};
fn stress_row(
    tok: &ByteBpeTokenizer,
    m: &ButterflyV4Model,
    prep: &ButterflyV4Prepared,
    article: usize,
    rev: bool,
    swap: bool,
    side: usize,
    panel: &str,
) -> Row {
    let (a, b, v, w) = NOVEL[article];
    let names = [a, b];
    let values = [v, w];
    let pred = if panel == "different_predicate" {
        "found"
    } else {
        "carried"
    };
    let f0 = format!("{} {} the {}.", a, pred, values[usize::from(swap)]);
    let f1 = format!("{} {} the {}.", b, pred, values[1 ^ usize::from(swap)]);
    let (f, f2) = if rev { (f1, f0) } else { (f0, f1) };
    let facts = match panel {
        "distractor_before" => format!("Iris carried the map. {f} {f2}"),
        "distractor_middle" => format!("{f} Iris carried the map. {f2}"),
        _ => format!("{f} {f2}"),
    };
    let question = match panel {
        "alternate_question" => format!("Which object did {} carry?", names[side]),
        "different_predicate" => format!("What did {} find?", names[side]),
        _ => format!("What did {} carry?", names[side]),
    };
    let text = format!("{facts} {question}");
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = proto.bind(tok).unwrap();
    let encoded = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let tokens = encoded
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&tokens[..4], &[0, 55, 2728, 28]);
    let target = ids(tok, &format!(" {}", values[side ^ usize::from(swap)]));
    assert_eq!(target.len(), 1);
    let native = original_native(m, prep, &tokens);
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
        json!({"stage":"seal","schema":"ar019i/novel-template-stress/1","model_sha256":MODEL,"tokenizer_sha256":TOKENIZER,"locked_config":{"q":8,"len":3,"d":2,"last":false},"fixture_actor_value_pairs":NOVEL,"panels":PANELS,"S21_TEST_unopened":true,"no_new_training":true})
    );
    let mut rows = Vec::new();
    let mut eligible = Vec::new();
    for (article, &(a, b, v, w)) in NOVEL.iter().enumerate() {
        let val0 = ids(&tok, &format!(" {v}"));
        let val1 = ids(&tok, &format!(" {w}"));
        let accept = val0.len() == 1 && val1.len() == 1;
        println!(
            "{}",
            json!({"stage":"eligibility","article":article,"actors":[a,b],"values":[v,w],"value0_tokens":val0,"value1_tokens":val1,"accepted":accept,"no_substitution":true})
        );
        if !accept {
            continue;
        }
        eligible.push(article);
        for panel in PANELS {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in 0..2 {
                        let r = stress_row(&tok, &model, &prep, article, rev, swap, side, panel);
                        rows.push(r);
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
        let mut pairs = std::collections::BTreeMap::<(usize, bool, bool), [bool; 2]>::new();
        for r in &v {
            let found = lookup(&r.tokens, CONFIG);
            let pred = found.map_or(r.native, |z| z.2);
            let hit = pred == r.target;
            correct += usize::from(hit);
            nat += usize::from(r.native == r.target);
            if hit {
                if r.side == usize::from(r.rev) {
                    first += 1;
                } else {
                    second += 1;
                }
            }
            pairs
                .entry((r.article, r.rev, r.swap))
                .or_insert([false; 2])[r.side] = hit;
        }
        let reciproc = pairs.values().filter(|v| v[0] && v[1]).count();
        sums.push(json!({"panel":panel,"n":v.len(),"original_greedy_correct":nat,"candidate_correct":correct,"first_correct":first,"second_correct":second,"reciprocal":reciproc,"reciprocal_opportunities":pairs.len()}));
    }
    assert_eq!(sha(&model.to_bytes()), MODEL);
    println!(
        "{}",
        json!({"stage":"summary","accepted_articles":eligible,"rejected_articles":(0..4).filter(|x|!eligible.contains(x)).collect::<Vec<_>>(),"native_prefixes":rows.len(),"native_steps":rows.iter().map(|r|r.tokens.len()).sum::<usize>(),"panels":sums,"locked_global_parameters":true,"model_unchanged":true,"S21_TEST_unopened":true})
    );
}
