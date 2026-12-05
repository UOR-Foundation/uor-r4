//! AR-021 read-only native per-token Q/K receipt capture; no training/reranking.
//! No original model training/serving changes. No source-address supervised gradients.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_native_vector::{
    butterfly_rotor::{quat_conj_q15, quat_mul_q15},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const DATA: &str = "dc7a0698bc20c40c627f9937a92ef42204d366cb27b6ff0b65f27b8fb6ad054a";
const DIM: usize = 64;
const CHANNELS: usize = 5;
const W: usize = DIM * CHANNELS;
const EPOCHS: usize = 12;
const MARGIN: i64 = 64;
const PANELS: [&str; 6] = [
    "control",
    "variable_clause",
    "passive_voice",
    "pronoun_reference",
    "two_hop_container",
    "repeated_actor_distractors",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn bytes(v: &[i32]) -> Vec<u8> {
    v.iter().flat_map(|n| n.to_le_bytes()).collect()
}
fn qarray(v: &[i32]) -> [i32; DIM] {
    v[..DIM].try_into().unwrap()
}
fn compress(v: i32) -> i32 {
    if v >= 0 {
        (i64::from(v) + 512).div_euclid(1024) as i32
    } else {
        -((-(i64::from(v)) + 512).div_euclid(1024) as i32)
    }
}
fn feats(qfinal: &[i32; DIM], qsrc: &[i32; DIM], key: &[i32; DIM]) -> [i32; W] {
    let mut ret = [0i32; W];
    for j in 0..DIM {
        ret[j] = compress(key[j]);
        ret[DIM + j] = compress(qfinal[j]);
        ret[2 * DIM + j] = compress(qsrc[j]);
        ret[4 * DIM + j] = compress(qfinal[j].saturating_sub(qsrc[j]));
    }
    for lane in 0..16 {
        let start = 4 * lane;
        let prod = quat_mul_q15(
            qfinal[start..start + 4].try_into().unwrap(),
            quat_conj_q15(key[start..start + 4].try_into().unwrap()),
        );
        for j in 0..4 {
            ret[3 * DIM + start + j] = compress(prod[j]);
        }
    }
    ret
}
#[derive(Clone)]
struct Candidate {
    step: usize,
    token: u16,
    features: [i32; W],
}
#[derive(Clone)]
struct Row {
    panel: String,
    article: usize,
    rev: bool,
    swap: bool,
    side: usize,
    target: u16,
    native: u16,
    original_copy: u16,
    prefix_sha: String,
    candidates: Vec<Candidate>,
    all_steps: usize,
    q_trace: Vec<[i32; DIM]>,
    k_trace: Vec<[i32; DIM]>,
    physical_steps: Vec<usize>,
    physical_tokens: Vec<u16>,
    physical_keys: Vec<[i32; DIM]>,
}
fn make_row(
    model: &ButterflyV4Model,
    prep: &ButterflyV4Prepared,
    x: &Value,
    words: &BTreeSet<u16>,
) -> Row {
    let tokens = x["tokens"]
        .as_array()
        .unwrap()
        .iter()
        .map(|i| i.as_u64().unwrap() as u16)
        .collect::<Vec<_>>();
    let p = x["panel"].as_str().unwrap().to_string();
    assert!(PANELS.contains(&p.as_str()));
    let qend = tokens.iter().rposition(|&i| i == 33).unwrap();
    let qstart = tokens[..qend].iter().rposition(|&i| i == 16).unwrap() + 1;
    let mut slow = model.new_session();
    let mut fast = prep.new_session();
    let mut qs = Vec::<[i32; DIM]>::new();
    let mut writers = Vec::<[i32; DIM]>::new();
    let mut greedy = 0;
    for (step, &t) in tokens.iter().enumerate() {
        let r = model.step(t, &mut slow).unwrap();
        greedy = prep.step_greedy(t, &mut fast).unwrap();
        assert_eq!(r.greedy_token, greedy);
        assert_eq!(r.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(r.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(slow.carry, fast.carry);
        assert_eq!(slow.kv_mem, fast.kv_mem);
        let c = fast.kv_last.as_ref().unwrap();
        qs.push(qarray(&c.q_out));
        writers.push(qarray(&c.c_out));
        assert_eq!(slow.kv_mem.keys.len(), step);
        if step > 0 {
            assert_eq!(slow.kv_mem.keys[step - 1], writers[step - 1]);
        }
    }
    assert_eq!(greedy, x["native_greedy"].as_u64().unwrap() as u16);
    let qfinal = qs[tokens.len() - 1];
    let mut candidates = Vec::new();
    for entry in slow.kv_mem.start..slow.kv_mem.keys.len() {
        let step = slow.kv_mem.entry_step[entry];
        if step >= qstart || step < 4 || !words.contains(&slow.kv_mem.tokens[entry]) {
            continue;
        }
        let key = slow.kv_mem.keys[entry];
        let qsrc = qs[step];
        candidates.push(Candidate {
            step,
            token: slow.kv_mem.tokens[entry],
            features: feats(&qfinal, &qsrc, &key),
        });
    }
    Row {
        panel: p,
        article: x["article"].as_u64().unwrap() as usize,
        rev: x["reverse"].as_bool().unwrap(),
        swap: x["swap"].as_bool().unwrap(),
        side: x["side"].as_u64().unwrap() as usize,
        target: x["target"].as_u64().unwrap() as u16,
        native: greedy,
        original_copy: x["candidate_token"].as_u64().unwrap() as u16,
        prefix_sha: x["prefix_sha256"].as_str().unwrap().to_string(),
        candidates,
        all_steps: tokens.len(),
        q_trace: qs,
        k_trace: writers,
        physical_steps: slow.kv_mem.entry_step[slow.kv_mem.start..].to_vec(),
        physical_tokens: slow.kv_mem.tokens[slow.kv_mem.start..].to_vec(),
        physical_keys: slow.kv_mem.keys[slow.kv_mem.start..].to_vec(),
    }
}
fn score(w: &[i32; W], c: &Candidate) -> i64 {
    w.iter()
        .zip(&c.features)
        .map(|(&wi, &fi)| i64::from(wi) * i64::from(fi))
        .sum()
}
fn winner(w: &[i32; W], cs: &[Candidate]) -> Option<usize> {
    let mut best = None;
    let mut top = i64::MIN;
    for (i, c) in cs.iter().enumerate() {
        let x = score(w, c);
        if x > top {
            top = x;
            best = Some(i);
        }
    }
    best
}
fn hinge(w: &[i32; W], cs: &[Candidate], target: u16) -> Option<(i64, usize, usize)> {
    let (mut pos, mut neg) = (None, None);
    let (mut sp, mut sn) = (i64::MIN, i64::MIN);
    for (i, c) in cs.iter().enumerate() {
        let sc = score(w, c);
        if c.token == target {
            if sc > sp {
                sp = sc;
                pos = Some(i)
            }
        } else if sc > sn {
            sn = sc;
            neg = Some(i)
        }
    }
    Some(((MARGIN + sn - sp).max(0), pos?, neg?))
}
fn train(rows: &[Row], wrong: bool) -> ([i32; W], Vec<Value>) {
    let mut w = [0; W];
    let mut trajectory = Vec::new();
    let pairs = rows
        .iter()
        .filter(|r| r.article < 2)
        .map(|r| {
            (
                (r.panel.clone(), r.article, r.rev, r.swap, r.side),
                r.target,
            )
        })
        .collect::<BTreeMap<_, _>>();
    assert_eq!(pairs.len(), 96);
    for epoch in 0..EPOCHS {
        let (mut total, mut updates, mut missing) = (0i64, 0usize, 0usize);
        for r in rows.iter().filter(|r| r.article < 2) {
            let target = if wrong {
                pairs[&(r.panel.clone(), r.article, r.rev, r.swap, 1 - r.side)]
            } else {
                r.target
            };
            if let Some((loss, p, n)) = hinge(&w, &r.candidates, target) {
                total += loss;
                if loss > 0 {
                    for j in 0..W {
                        let delta = r.candidates[p].features[j] - r.candidates[n].features[j];
                        w[j] = (w[j] + delta).clamp(-512, 512);
                    }
                    updates += 1;
                }
            } else {
                missing += 1;
            }
        }
        trajectory.push(json!({"epoch":epoch+1,"training_loss":total,"updates":updates,"missing_positive":missing}));
    }
    (w, trajectory)
}
fn eval(name: &str, w: &[i32; W], r: &Row) -> Value {
    let choice = winner(w, &r.candidates);
    let guess = choice.map_or(r.native, |i| r.candidates[i].token);
    let marginal = hinge(w, &r.candidates, r.target).map(|(loss, _, _)| loss);
    json!({"stage":"decision","arm":name,"panel":r.panel,"article":r.article,"reverse":r.rev,"swap":r.swap,"side":r.side,"target":r.target,"native_greedy":r.native,"fixed_offset_token":r.original_copy,"prefix_sha256":r.prefix_sha,"candidate_count":r.candidates.len(),"selected_step":choice.map(|i|r.candidates[i].step),"selected_token":guess,"selected_score":choice.map(|i|score(w,&r.candidates[i])),"correct":guess==r.target,"margin_loss":marginal})
}

fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 4);
    let data = fs::read(&args[1]).unwrap();
    let original = fs::read(&args[2]).unwrap();
    let tokenizer = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&data), DATA);
    assert_eq!(sha(&original), MODEL);
    assert_eq!(sha(&tokenizer), TOK);
    let t: Value = serde_json::from_slice(&tokenizer).unwrap();
    let words = t["model"]["vocab"]
        .as_object()
        .unwrap()
        .iter()
        .filter_map(|(s, id)| {
            if s.starts_with("Ġ") {
                id.as_u64().map(|u| u as u16)
            } else {
                None
            }
        })
        .collect::<BTreeSet<_>>();
    let model = ButterflyV4Model::from_bytes(&original).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar021/read-only-original-native-QK-state/1","data_sha256":DATA,"model_sha256":MODEL,"tokenizer_sha256":TOK,"no_optimizer_training":true,"all_reference_prepared_comparisons":true,"S21_TEST_unopened":true})
    );
    let arr = data
        .split(|&c| c == 10)
        .filter(|s| !s.is_empty())
        .map(|s| serde_json::from_slice::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(arr.len(), 198);
    let mut count = 0;
    let mut steps = 0;
    for x in arr.iter().filter(|x| x["stage"] == "row") {
        let r = make_row(&model, &prep, x, &words);
        count += 1;
        steps += r.all_steps;
        println!(
            "{}",
            json!({"stage":"state","panel":r.panel,"article":r.article,"reverse":r.rev,"swap":r.swap,"side":r.side,"target":r.target,"greedy":r.native,"original_fixed_copy":r.original_copy,"prefix_sha256":r.prefix_sha,"q_trace":r.q_trace.iter().map(|v|v.to_vec()).collect::<Vec<_>>(),"writer_key_trace":r.k_trace.iter().map(|v|v.to_vec()).collect::<Vec<_>>(),"physical_steps":r.physical_steps,"physical_tokens":r.physical_tokens,"physical_keys":r.physical_keys.iter().map(|v|v.to_vec()).collect::<Vec<_>>(),"candidate_steps":r.candidates.iter().map(|c|c.step).collect::<Vec<_>>(),"candidate_tokens":r.candidates.iter().map(|c|c.token).collect::<Vec<_>>(),"candidate_features_sha256":r.candidates.iter().map(|c|sha(&bytes(&c.features))).collect::<Vec<_>>(),"native_reference_prepared_exact":true,"native_writer_key_previous_step_exact":true})
        );
    }
    assert_eq!(count, 192);
    assert_eq!(steps, 8208);
    assert_eq!(sha(&model.to_bytes()), MODEL);
    println!(
        "{}",
        json!({"stage":"summary","native_prefixes":count,"original_input_steps":steps,"original_model_unchanged":true,"S21_TEST_unopened":true})
    );
}
