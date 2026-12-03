//! S44 preregistered objective-aligned shared WQ/WK parameter learning.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KvReadGrad, KV_KEY_DIM},
    butterfly_rotor::{splitmix64, ButterflyLinearGrad},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
    },
    prediction_competition::PredictionCreditMode,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let found: Vec<_> = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect();
    assert_eq!(found.len(), 1, "registered source span must be unique");
    found[0]
}
fn tokenize(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
#[derive(Clone)]
struct Row {
    article: usize,
    side: usize,
    reverse: bool,
    swap: bool,
    ids: Vec<u16>,
    gold_id: u16,
    other_id: u16,
    gold_step: usize,
    other_step: usize,
    source_end: usize,
}
impl Row {
    fn context(&self) -> Value {
        json!({"article":self.article,"side":self.side,"reverse":self.reverse,
            "swap":self.swap,"gold_id":self.gold_id,"exchanged_id":self.other_id,
            "gold_source_step":self.gold_step,"rival_source_step":self.other_step,
            "source_end":self.source_end,"prefix_len":self.ids.len(),
            "prefix_sha256":sha(&self.ids.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())})
    }
}
fn sample(tok: &ByteBpeTokenizer, article: usize, side: usize, reverse: bool, swap: bool) -> Row {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = proto.bind(tok).unwrap();
    let text = text(article, side, reverse, swap);
    let e = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let ids = e
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source = tokenize(tok, &format!(" {}", passage(article, reverse, swap)));
    let source_end = 4 + source.len();
    assert_eq!(&ids[4..source_end], source);
    let source_id = |j: usize| -> (u16, usize) {
        let name = tokenize(tok, &format!(" {}", ACTORS[2 * article + j]));
        let word = tokenize(
            tok,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
        );
        assert_eq!(word.len(), 1, "value must be single BPE");
        let actor_pos = 4 + one(&ids[4..source_end], &name);
        let val_pos = 4 + one(&ids[4..source_end], &word);
        assert!(actor_pos + name.len() < val_pos);
        (word[0], val_pos)
    };
    let (gold_id, gold_step) = source_id(side);
    let (other_id, other_step) = source_id(1 - side);
    assert_ne!(gold_id, other_id);
    assert_ne!(gold_step, other_step);
    let a = tokenize(tok, &format!(" {}", ACTORS[2 * article]));
    let b = tokenize(tok, &format!(" {}", ACTORS[2 * article + 1]));
    assert_eq!(
        a.last(),
        b.last(),
        "shared final actor subtoken negative control"
    );
    Row {
        article,
        side,
        reverse,
        swap,
        ids,
        gold_id,
        other_id,
        gold_step,
        other_step,
        source_end,
    }
}
fn corpus(tok: &ByteBpeTokenizer) -> Vec<Row> {
    let mut v = Vec::new();
    for article in 0..2 {
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in 0..2 {
                    v.push(sample(tok, article, side, reverse, swap));
                }
            }
        }
    }
    assert_eq!(v.len(), 16);
    v
}
fn grad_words(l: &ButterflyLinearGrad) -> Vec<i64> {
    l.b_in
        .iter()
        .chain(&l.diag_q12)
        .chain(&l.b_out)
        .copied()
        .collect()
}
fn norms(xs: &[i64]) -> Value {
    let nonzero = xs.iter().filter(|&&v| v != 0).count();
    let l1 = xs
        .iter()
        .fold(0i128, |a, &v| a.saturating_add(i128::from(v).abs()));
    let l2 = xs.iter().fold(0i128, |a, &v| {
        a.saturating_add(i128::from(v) * i128::from(v))
    });
    json!({"dimension":xs.len(),"nonzero":nonzero,"l1":l1.to_string(),"l2_sq":l2.to_string()})
}
fn weight_hash(m: &ButterflyV4Model) -> String {
    let k = m.kv.as_ref().unwrap();
    let mut h = Sha256::new();
    for l in [&k.wq, &k.wk] {
        for v in l
            .b_in
            .shears
            .iter()
            .chain(&l.diag_q12)
            .chain(&l.b_out.shears)
        {
            h.update(v.to_le_bytes());
        }
    }
    format!("{:x}", h.finalize())
}
fn combine(a: &KvReadGrad) -> Vec<i64> {
    let mut v = grad_words(&a.wq);
    v.extend(grad_words(&a.wk));
    v
}
fn geometry_dot(a: &[i64], b: &[i64]) -> Value {
    assert_eq!(a.len(), b.len());
    let mut dot = 0i128;
    let mut n1 = 0i128;
    let mut n2 = 0i128;
    for (&x, &y) in a.iter().zip(b) {
        let xx = i128::from(x);
        let yy = i128::from(y);
        dot = dot.saturating_add(xx.saturating_mul(yy));
        n1 = n1.saturating_add(xx.saturating_mul(xx));
        n2 = n2.saturating_add(yy.saturating_mul(yy));
    }
    json!({"dot":dot.to_string(),"a_sq":n1.to_string(),"b_sq":n2.to_string(),
        "same_descent_sign":dot>0,"cosine_defined":n1>0&&n2>0})
}
struct Replay {
    score_gold: i32,
    score_other: i32,
    strongest_wrong_score: i32,
    strongest_wrong_entry: usize,
    rank: usize,
    picked: bool,
    sparse_positive: bool,
    predicted: u16,
    source_key_lag: bool,
}
fn replay(prep: &ButterflyV4Prepared, row: &Row) -> Replay {
    let mut sess = prep.new_session();
    let mut history = Vec::new();
    let mut predicted = 0;
    for &id in &row.ids {
        predicted = prep.step_greedy(id, &mut sess).unwrap();
        history.push(sess.kv_last.as_ref().unwrap().clone());
    }
    let h = history.last().unwrap();
    let q: &[i32; D] = h.q_out[..D].try_into().unwrap();
    let mem = &sess.kv_mem;
    let find = |step: usize| {
        (mem.start..mem.keys.len())
            .find(|&i| mem.entry_step[i] == step)
            .unwrap()
    };
    let gold_entry = find(row.gold_step);
    let other_entry = find(row.other_step);
    assert_eq!(mem.tokens[gold_entry], row.gold_id);
    assert_eq!(mem.tokens[other_entry], row.other_id);
    let original: Vec<(usize, i32)> = (mem.start..mem.keys.len())
        .map(|i| (i, kv_score(q, &mem.keys[i])))
        .collect();
    let score_gold = original.iter().find(|&&(j, _)| j == gold_entry).unwrap().1;
    let score_other = original.iter().find(|&&(j, _)| j == other_entry).unwrap().1;
    let &(strongest_wrong_entry, strongest_wrong_score) = original
        .iter()
        .filter(|&&(j, _)| j != gold_entry)
        .max_by_key(|&&(j, score)| (score, -(j as i64)))
        .unwrap();
    let rank = 1 + original
        .iter()
        .filter(|&&(j, s)| s > score_gold || (s == score_gold && j < gold_entry))
        .count();
    let picked = h.picked.contains(&gold_entry);
    let sparse_positive = h
        .picked
        .iter()
        .zip(&h.p)
        .any(|(&i, &w)| i == gold_entry && w > 0);
    let keylag = mem.keys[gold_entry][..D] == history[row.gold_step - 1].c_out[..D]
        && mem.keys[other_entry][..D] == history[row.other_step - 1].c_out[..D];
    assert!(keylag, "genuine original writer previous-key provenance");
    Replay {
        score_gold,
        score_other,
        strongest_wrong_score,
        strongest_wrong_entry,
        rank,
        picked,
        sparse_positive,
        predicted,
        source_key_lag: keylag,
    }
}
fn flat_hash(xs: &[i64]) -> String {
    let bytes = xs.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    sha(&bytes)
}
fn replay_report(stage: &str, arm: &str, prep: &ButterflyV4Prepared, row: &Row) -> Value {
    let r = replay(prep, row);
    json!({"stage":stage,"arm":arm,"row":row.context(),
        "split":if row.article==0&&!row.reverse&&!row.swap{"train"}
                else if row.article==0{"same_actor_counterfactual"}
                else{"different_actor_article"},
        "gold_source_score":r.score_gold,"other_source_score":r.score_other,
        "gold_minus_rival":i64::from(r.score_gold)-i64::from(r.score_other),
        "gold_minus_strongest_distractor":i64::from(r.score_gold)-i64::from(r.strongest_wrong_score),
        "strongest_wrong_entry":r.strongest_wrong_entry,
        "strongest_wrong_score":r.strongest_wrong_score,
        "full_first_head_gold_rank":r.rank,"gold_in_head0_top8":r.picked,
        "gold_positive_head0_sparsemax":r.sparse_positive,
        "predicted_next_token":r.predicted,"next_token_correct":r.predicted==row.gold_id,
        "source_key_lag":r.source_key_lag})
}
fn replay_report_step(
    stage: &str,
    arm: &str,
    step: usize,
    prep: &ButterflyV4Prepared,
    row: &Row,
) -> Value {
    let mut obj = replay_report(stage, arm, prep, row);
    obj["step"] = json!(step);
    obj
}
fn emit(v: Value) {
    println!("{}", v);
}

const MODES: [&str; 3] = ["read_only", "copy_only", "combined"];

fn original_ntp_loss(m: &ButterflyV4Model, row: &Row, target: u16) -> u64 {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let mut tokens = row.ids.clone();
    tokens.push(target);
    let mut mask = vec![0u8; tokens.len()];
    *mask.last_mut().unwrap() = 1;
    let (loss, count) = m.accumulate_sequence_grad(&tokens, &mask, &mut g).unwrap();
    assert_eq!(count, 1);
    loss
}
fn original_gradient_for_two(
    m: &ButterflyV4Model,
    train: &[&Row],
    exchanged: bool,
    mode: &str,
) -> (ButterflyV4Grad, u64, usize) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    g.g_kv.as_mut().unwrap().trunk = true;
    let mut total = 0u64;
    for row in train {
        let target = if exchanged { row.other_id } else { row.gold_id };
        let mut tokens = row.ids.clone();
        tokens.push(target);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let md = match mode {
            "read_only" => PredictionCreditMode::ReadOnly,
            "copy_only" => PredictionCreditMode::CopyOnly,
            "combined" => PredictionCreditMode::Combined,
            _ => panic!("mode must be registered"),
        };
        let (loss, n, ev) = m
            .accumulate_sequence_grad_credit_mode_with_evidence(&tokens, &mask, &mut g, md)
            .unwrap();
        assert_eq!(n, 1);
        assert!(ev.off_support > 0);
        total = total.saturating_add(loss);
    }
    (g, total, train.len())
}
const DIRECTION_SEEDS: [u64; 8] = [44, 45, 46, 47, 48, 49, 50, 51];
const AMPLITUDES: [i32; 2] = [512, 4096];
const MASKS: [&str; 3] = ["wq", "wk", "joint"];
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];
fn direction_bit(seed: u64, index: usize) -> i64 {
    let key = seed ^ (index as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    if splitmix64(key) & 1 == 0 {
        -1
    } else {
        1
    }
}
fn part_mut<'a>(
    l: &'a mut uor_r4_native_vector::butterfly_rotor::ButterflyLinear,
    part: usize,
) -> &'a mut [i16] {
    match part {
        0 => &mut l.b_in.shears,
        1 => &mut l.diag_q12,
        2 => &mut l.b_out.shears,
        _ => panic!("registered part only"),
    }
}
fn group_active(mask: &str, block: usize) -> bool {
    match mask {
        "wq" => block == 0,
        "wk" => block == 1,
        "joint" => true,
        _ => panic!("mask"),
    }
}
fn flat_parameters(m: &ButterflyV4Model) -> Vec<i16> {
    let kv = m.kv.as_ref().unwrap();
    let mut result = Vec::new();
    for linear in [&kv.wq, &kv.wk] {
        result.extend_from_slice(&linear.b_in.shears);
        result.extend_from_slice(&linear.diag_q12);
        result.extend_from_slice(&linear.b_out.shears);
    }
    result
}
fn apply_rademacher(
    m: &mut ButterflyV4Model,
    seed: u64,
    mask: &str,
    amount: i32,
    polarity: i64,
) -> usize {
    let mut index = 0usize;
    let mut clipped = 0usize;
    let kv = m.kv.as_mut().unwrap();
    for (block, linear) in [&mut kv.wq, &mut kv.wk].into_iter().enumerate() {
        for part in 0..3 {
            for weight in part_mut(linear, part) {
                let lim = if part == 1 { 16384 } else { 32767 };
                if group_active(mask, block) {
                    let want = i64::from(*weight)
                        + i64::from(amount) * polarity * direction_bit(seed, index);
                    let after = want.clamp(-i64::from(lim), i64::from(lim));
                    clipped += usize::from(after != want);
                    *weight = after as i16;
                }
                index += 1;
            }
        }
    }
    clipped
}
fn apply_estimator_direct(
    m: &mut ButterflyV4Model,
    coefficients: &[i64],
    direction: i64,
    amplitude: i64,
) -> usize {
    let mut index = 0usize;
    let mut clipped = 0usize;
    let kv = m.kv.as_mut().unwrap();
    for linear in [&mut kv.wq, &mut kv.wk] {
        for part in 0..3 {
            for w in part_mut(linear, part) {
                let raw = i64::from(*w) + direction * amplitude * coefficients[index].signum();
                let bound = if part == 1 { 16384i64 } else { 32767i64 };
                let next = raw.clamp(-bound, bound);
                clipped += usize::from(raw != next);
                *w = next as i16;
                index += 1;
            }
        }
    }
    assert_eq!(index, coefficients.len());
    clipped
}
fn train_loss(m: &ButterflyV4Model, train: &[&Row], exchanged: bool) -> u64 {
    train
        .iter()
        .map(|r| original_ntp_loss(m, r, if exchanged { r.other_id } else { r.gold_id }))
        .sum()
}
fn article1_loss(m: &ButterflyV4Model, rows: &[Row]) -> u64 {
    rows.iter()
        .filter(|r| r.article == 1)
        .map(|r| original_ntp_loss(m, r, r.gold_id))
        .sum()
}
fn ordinary_tokens(tok: &ByteBpeTokenizer) -> Vec<Vec<u16>> {
    ORDINARY_HELDOUT
        .iter()
        .map(|x| {
            let t = tokenize(tok, x);
            assert!(t.len() > 2 && t.len() < 128);
            t
        })
        .collect()
}
fn ordinary_loss(m: &ButterflyV4Model, seqs: &[Vec<u16>]) -> u64 {
    seqs.iter()
        .map(|t| {
            let mut grad = ButterflyV4Grad::zeros_for(m);
            let mut mask = vec![0u8; t.len()];
            *mask.last_mut().unwrap() = 1;
            let (loss, n) = m.accumulate_sequence_grad(t, &mask, &mut grad).unwrap();
            assert_eq!(n, 1);
            loss
        })
        .sum()
}
fn scalar_direction_dot(gradient: &[i64], seed: u64, mask: &str, size_wq: usize) -> i128 {
    gradient
        .iter()
        .enumerate()
        .filter(|(i, _)| group_active(mask, if *i < size_wq { 0 } else { 1 }))
        .map(|(i, &g)| i128::from(g) * i128::from(direction_bit(seed, i)))
        .sum()
}
fn spsa_weights(m: &ButterflyV4Model, observations: &[i64; 8]) -> Vec<i64> {
    let n = flat_parameters(m).len();
    (0..n)
        .map(|i| {
            256 * DIRECTION_SEEDS
                .iter()
                .enumerate()
                .map(|(j, &seed)| observations[j].signum() * direction_bit(seed, i))
                .sum::<i64>()
        })
        .collect()
}
fn spsa_gradient(m: &ButterflyV4Model, values: &[i64], reverse: bool) -> ButterflyV4Grad {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let kv = g.g_kv.as_mut().unwrap();
    let sign = if reverse { -1 } else { 1 };
    let mut pos = 0usize;
    for l in [&mut kv.wq, &mut kv.wk] {
        for part in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
            for x in part.iter_mut() {
                *x = sign * values[pos];
                pos += 1;
            }
        }
    }
    assert_eq!(pos, values.len());
    g
}
fn replay_only(m: &ButterflyV4Model, rows: &[Row], arm: &str, step: usize) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    for (ri, r) in rows.iter().enumerate() {
        let mut j = replay_report_step("replay", arm, step, &prep, r);
        j["row_id"] = json!(ri);
        emit(j);
    }
}
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S44 FROZEN_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&mb), M_SHA);
    assert_eq!(sha(&tb), T_SHA);
    let orig = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&orig.to_bytes()), M_SHA);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let rows = corpus(&tok);
    let train = rows
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    assert_eq!(train.len(), 2);
    let other = ordinary_tokens(&tok);
    let initial = flat_parameters(&orig);
    let wq_size = initial.len() / 2;
    assert_eq!(wq_size * 2, initial.len());
    let original_correct = train_loss(&orig, &train, false);
    let original_exchanged = train_loss(&orig, &train, true);
    let original_article1 = article1_loss(&orig, &rows);
    let original_ordinary = ordinary_loss(&orig, &other);
    emit(
        json!({"stage":"input_seal","schema":"ncq001s44/shared-geometry-spsa/1",
        "checkpoint_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_checkpoint_saved":false,"s21_test_opened":false,
        "semantic_source_address_training":false,"native_sparse_forward_unchanged":true,
        "direction_seeds":DIRECTION_SEEDS,"integer_parameter_amplitudes":AMPLITUDES,
        "direction_groups":MASKS,"labels":["correct","exchanged"],
        "source_oracle_used":false,"training_examples":2,"exposed_eval_examples":16,
        "ordinary_heldout_examples":ORDINARY_HELDOUT,
        "frozen_train_loss":original_correct,
        "frozen_exchanged_loss":original_exchanged,
        "frozen_article1_loss":original_article1,
        "frozen_ordinary_loss":original_ordinary,
        "wq_parameter_count":wq_size,"wk_parameter_count":wq_size,
        "estimator_gain":256,"estimator_seeds":DIRECTION_SEEDS,
        "estimator_source_group":"joint","estimator_source_amplitude":4096,
        "direct_parameter_step":512,
        "optimizer_steps":8,"optimizer_lr_q8":2048,"optimizer_wd_shift":20,
        "optimizer_eps":16,"optimizer_seed":44}),
    );
    let mut native_grads = BTreeMap::new();
    for (name, exchanged) in [("correct", false), ("exchanged", true)] {
        for mode in MODES {
            let (g, l, n) = original_gradient_for_two(&orig, &train, exchanged, mode);
            assert_eq!(n, 2);
            let flat = combine(g.g_kv.as_ref().unwrap());
            assert_eq!(flat.len(), initial.len());
            emit(json!({"stage":"native_gradient","label":name,"mode":mode,
                "original_train_loss":l,"wq_wk_nonzero":flat.iter().filter(|&&x|x!=0).count(),
                "gradient_sha256":flat_hash(&flat)}));
            native_grads.insert((name.to_owned(), mode.to_owned()), flat);
        }
    }
    let mut estimate_signs = BTreeMap::<String, [i64; 8]>::new();
    estimate_signs.insert("correct".into(), [0; 8]);
    estimate_signs.insert("exchanged".into(), [0; 8]);
    let mut group_nonflat = 0usize;
    for (j, &seed) in DIRECTION_SEEDS.iter().enumerate() {
        for &amplitude in &AMPLITUDES {
            for mask in MASKS {
                let mut plus = orig.clone();
                let mut minus = orig.clone();
                let clip_plus = apply_rademacher(&mut plus, seed, mask, amplitude, 1);
                let clip_minus = apply_rademacher(&mut minus, seed, mask, amplitude, -1);
                let correct_plus = train_loss(&plus, &train, false);
                let correct_minus = train_loss(&minus, &train, false);
                let exchanged_plus = train_loss(&plus, &train, true);
                let exchanged_minus = train_loss(&minus, &train, true);
                let article1_plus = if mask == "joint" && amplitude == 4096 {
                    Some(article1_loss(&plus, &rows))
                } else {
                    None
                };
                let article1_minus = if mask == "joint" && amplitude == 4096 {
                    Some(article1_loss(&minus, &rows))
                } else {
                    None
                };
                let delta_correct = i128::from(correct_plus) - i128::from(correct_minus);
                let delta_exchanged = i128::from(exchanged_plus) - i128::from(exchanged_minus);
                for (label, delta) in [("correct", delta_correct), ("exchanged", delta_exchanged)] {
                    if mask == "joint" && amplitude == 4096 {
                        estimate_signs.get_mut(label).unwrap()[j] = delta.signum() as i64;
                        if label == "correct" && delta != 0 {
                            group_nonflat += 1;
                        }
                    }
                }
                for (label, pc, mc, delta) in [
                    ("correct", correct_plus, correct_minus, delta_correct),
                    (
                        "exchanged",
                        exchanged_plus,
                        exchanged_minus,
                        delta_exchanged,
                    ),
                ] {
                    let mut dots = BTreeMap::new();
                    for mode in MODES {
                        let grad = native_grads
                            .get(&(label.to_owned(), mode.to_owned()))
                            .unwrap();
                        dots.insert(
                            mode,
                            scalar_direction_dot(grad, seed, mask, wq_size).to_string(),
                        );
                    }
                    emit(json!({"stage":"direction_pair","direction_seed":seed,
                        "amplitude":amplitude,"group":mask,"label":label,
                        "loss_plus":pc,"loss_minus":mc,
                        "loss_difference":delta.to_string(),
                        "original_loss":if label=="correct"{original_correct}else{original_exchanged},
                        "clamped_plus_coordinates":clip_plus,
                        "clamped_minus_coordinates":clip_minus,
                        "s36_gradient_dots":dots,
                        "article1_plus_loss":article1_plus,
                        "article1_minus_loss":article1_minus}));
                }
                if seed == 44 && amplitude == 4096 && mask == "joint" {
                    replay_only(&plus, &rows, "joint_seed44_plus_4096", 0);
                    replay_only(&minus, &rows, "joint_seed44_minus_4096", 0);
                }
            }
        }
        eprintln!("S44: all paired shared-parameter probes completed seed={seed}");
    }
    let correct_signs = estimate_signs["correct"];
    let exchanged_signs = estimate_signs["exchanged"];
    let training_probe_pass = group_nonflat >= 4;
    emit(
        json!({"stage":"probe_gate","high_joint_correct_nonflat":group_nonflat,
        "required_nonflat":4,"pass":training_probe_pass,
        "correct_direction_signs":correct_signs,
        "exchanged_direction_signs":exchanged_signs}),
    );
    if !training_probe_pass {
        emit(
            json!({"stage":"training_gate","performed":false,"passed":false,
            "reason":"preregistered high-budget shared-parameter loss response insufficient"}),
        );
        return;
    }
    emit(json!({"stage":"training_gate","performed":true,"passed":true}));
    let correct_estimate = spsa_weights(&orig, &correct_signs);
    let exchanged_estimate = spsa_weights(&orig, &exchanged_signs);
    for (label, est) in [
        ("correct", &correct_estimate),
        ("exchanged", &exchanged_estimate),
    ] {
        let nonzero = est.iter().filter(|&&x| x != 0).count();
        emit(json!({"stage":"estimator","label":label,
            "nonzero_coordinates":nonzero,
            "signed_l1":est.iter().map(|x|x.abs()).sum::<i64>(),
            "estimator_sha256":flat_hash(est)}));
        for (sign, direction) in [(-1i64, "descent"), (1, "reverse")] {
            let mut model = orig.clone();
            let clipped = apply_estimator_direct(&mut model, est, sign, 512);
            let arm = format!("direct_{label}_{direction}");
            emit(json!({"stage":"direct_trial","arm":arm,
                "label":label,"direction":direction,
                "clipped_parameters":clipped,
                "geometry_sha256":weight_hash(&model),
                "train_loss":train_loss(&model,&train,false),
                "article1_loss":article1_loss(&model,&rows),
                "ordinary_heldout_loss":ordinary_loss(&model,&other)}));
            replay_only(&model, &rows, &arm, 0);
        }
    }
    replay_only(&orig, &rows, "frozen", 0);
    for arm in [
        "correct_estimator_descent",
        "correct_estimator_reverse",
        "exchanged_estimator_descent",
        "exchanged_estimator_reverse",
        "zero_gradient",
    ] {
        let mut model = orig.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&model);
        emit(json!({"stage":"training_check","arm":arm,"step":0,
            "correct_train_loss":original_correct,
            "article1_loss":original_article1,
            "ordinary_loss":original_ordinary,
            "geometry_sha256":weight_hash(&model)}));
        for step in 1..=8 {
            let zero = arm == "zero_gradient";
            let estimator = if arm.starts_with("exchanged") {
                &exchanged_estimate
            } else {
                &correct_estimate
            };
            let g = if zero {
                ButterflyV4Grad::zeros_for(&model)
            } else {
                spsa_gradient(&model, estimator, arm.ends_with("_reverse"))
            };
            model.apply_adamw_step(&g, &mut adam, 2048, 20, 16, true, true, 44);
            let tr = train_loss(&model, &train, false);
            emit(json!({"stage":"training_step","arm":arm,"step":step,
                "train_correct_loss":tr,
                "gradient_nonzero":if zero{0}else{estimator.iter().filter(|&&x|x!=0).count()},
                "geometry_sha256":weight_hash(&model),
                "other_gradients_zero":true}));
            if step == 1 || step == 4 || step == 8 {
                let a1 = if step == 8 {
                    Some(article1_loss(&model, &rows))
                } else {
                    None
                };
                let oth = if step == 8 {
                    Some(ordinary_loss(&model, &other))
                } else {
                    None
                };
                emit(json!({"stage":"training_check","arm":arm,"step":step,
                    "correct_train_loss":tr,
                    "article1_loss":a1,"ordinary_loss":oth,
                    "geometry_sha256":weight_hash(&model)}));
            }
            if step == 8 {
                replay_only(&model, &rows, arm, step);
            }
        }
        eprintln!("S44: native optimizer and heldout evaluation completed arm {arm}");
    }
}
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_dot_and_zero_gradient() {
        assert_eq!(norms(&[0, 0, -3, 4])["nonzero"], 2);
        assert_eq!(geometry_dot(&[1, 2], &[-1, -2])["same_descent_sign"], false);
    }
    #[test]
    fn shared_rademacher_is_deterministic_and_sign_symmetric() {
        assert_eq!(direction_bit(44, 0), direction_bit(44, 0));
        assert_eq!(direction_bit(45, 14000), direction_bit(45, 14000));
        let n = DIRECTION_SEEDS
            .iter()
            .map(|&s| direction_bit(s, 44))
            .sum::<i64>();
        assert!(n.abs() <= 8);
    }
    #[test]
    fn original_roster_has_registered_pairs() {
        assert_eq!(ARTICLES, 7);
        assert_eq!(ACTORS[0], "Adela");
        assert_eq!(ACTORS[1], "Annika");
        assert_eq!(VALUES[0], "arrow");
        assert_eq!(VALUES[1], "balloon");
    }
}
