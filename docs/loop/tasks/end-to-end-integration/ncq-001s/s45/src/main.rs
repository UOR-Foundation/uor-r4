//! S45 preregistered structured optimizer-reachable WQ/WK geometry.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::splitmix64,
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
const S45_SEEDS: [u64; 4] = [45, 46, 47, 48];
const S45_AMPS: [i32; 4] = [1, 8, 64, 512];
const S45_GROUPS: [&str; 4] = ["wq_b_in", "wq_diag", "wk_b_in", "wk_diag"];
const S45_OPT_GRADS: [i64; 3] = [4, 64, 256];
const S45_COORDS: usize = 64;
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];

fn sign_s45(seed: u64, index: usize) -> i64 {
    let key = seed ^ (index as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15);
    if splitmix64(key) & 1 == 0 {
        -1
    } else {
        1
    }
}
fn selected_group_params<'a>(m: &'a ButterflyV4Model, name: &str) -> &'a [i16] {
    let k = m.kv.as_ref().unwrap();
    match name {
        "wq_b_in" => &k.wq.b_in.shears,
        "wq_diag" => &k.wq.diag_q12,
        "wk_b_in" => &k.wk.b_in.shears,
        "wk_diag" => &k.wk.diag_q12,
        _ => panic!("unregistered group"),
    }
}
fn selected_group_params_mut<'a>(m: &'a mut ButterflyV4Model, name: &str) -> &'a mut [i16] {
    let k = m.kv.as_mut().unwrap();
    match name {
        "wq_b_in" => &mut k.wq.b_in.shears,
        "wq_diag" => &mut k.wq.diag_q12,
        "wk_b_in" => &mut k.wk.b_in.shears,
        "wk_diag" => &mut k.wk.diag_q12,
        _ => panic!("unregistered group"),
    }
}
fn selected_group_grad<'a>(g: &'a ButterflyV4Grad, name: &str) -> &'a [i64] {
    let k = g.g_kv.as_ref().unwrap();
    match name {
        "wq_b_in" => &k.wq.b_in,
        "wq_diag" => &k.wq.diag_q12,
        "wk_b_in" => &k.wk.b_in,
        "wk_diag" => &k.wk.diag_q12,
        _ => panic!("unregistered group"),
    }
}
fn selected_group_grad_mut<'a>(g: &'a mut ButterflyV4Grad, name: &str) -> &'a mut [i64] {
    let k = g.g_kv.as_mut().unwrap();
    match name {
        "wq_b_in" => &mut k.wq.b_in,
        "wq_diag" => &mut k.wq.diag_q12,
        "wk_b_in" => &mut k.wk.b_in,
        "wk_diag" => &mut k.wk.diag_q12,
        _ => panic!("unregistered group"),
    }
}
fn direct_group(
    m: &mut ButterflyV4Model,
    name: &str,
    seed: u64,
    amplitude: i32,
    sign: i64,
) -> (usize, i128, i128, usize) {
    let mut count = 0usize;
    let mut l1 = 0i128;
    let mut l2 = 0i128;
    let mut clipped = 0usize;
    let group = selected_group_params_mut(m, name);
    assert!(group.len() >= S45_COORDS);
    for i in 0..S45_COORDS {
        let prior = i64::from(group[i]);
        let bound = if name.ends_with("_diag") {
            16384i64
        } else {
            32767i64
        };
        let requested = prior + i64::from(amplitude) * sign * sign_s45(seed, i);
        let next = requested.clamp(-bound, bound);
        group[i] = next as i16;
        clipped += usize::from(requested != next);
        let diff = next - prior;
        count += usize::from(diff != 0);
        l1 += i128::from(diff.abs());
        l2 += i128::from(diff) * i128::from(diff);
    }
    (count, l1, l2, clipped)
}
fn synth_group_grad(
    m: &ButterflyV4Model,
    name: &str,
    seed: u64,
    mag: i64,
    sign: i64,
) -> ButterflyV4Grad {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    let part = selected_group_grad_mut(&mut grad, name);
    assert!(part.len() >= S45_COORDS);
    for i in 0..S45_COORDS {
        part[i] = mag * sign * sign_s45(seed, i);
    }
    grad
}
fn group_metrics(
    before: &ButterflyV4Model,
    after: &ButterflyV4Model,
    name: &str,
) -> (usize, i128, i128) {
    let old = selected_group_params(before, name);
    let new = selected_group_params(after, name);
    let mut count = 0;
    let mut l1 = 0i128;
    let mut l2 = 0i128;
    for (&a, &b) in old.iter().zip(new) {
        let delta = i128::from(b) - i128::from(a);
        count += usize::from(delta != 0);
        l1 += delta.abs();
        l2 += delta * delta;
    }
    (count, l1, l2)
}
fn group_dot(grad: &ButterflyV4Grad, name: &str, seed: u64) -> i128 {
    selected_group_grad(grad, name)
        .iter()
        .take(S45_COORDS)
        .enumerate()
        .map(|(i, &v)| i128::from(v) * i128::from(sign_s45(seed, i)))
        .sum()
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
    assert_eq!(args.len(), 3, "S45 ORIGINAL_MODEL TOKENIZER");
    let model_bytes = fs::read(&args[1]).unwrap();
    let tokenizer_bytes = fs::read(&args[2]).unwrap();
    const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&model_bytes), M_SHA);
    assert_eq!(sha(&tokenizer_bytes), T_SHA);
    let orig = ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&orig.to_bytes()), M_SHA);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).unwrap();
    let rows = corpus(&tok);
    let train = rows
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    assert_eq!(train.len(), 2);
    let ordinary = ordinary_tokens(&tok);
    let frozen_loss = train_loss(&orig, &train, false);
    let frozen_article1 = article1_loss(&orig, &rows);
    let frozen_ordinary = ordinary_loss(&orig, &ordinary);
    emit(
        json!({"stage":"input_seal","schema":"ncq001s45/reachable-geometry/1",
       "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
       "s21_sealed_test_opened":false,"source_oracle_training":false,
       "original_forward_unchanged":true,
       "groups":S45_GROUPS,"seeds":S45_SEEDS,"amplitudes":S45_AMPS,
       "optimizer_grad_magnitudes":S45_OPT_GRADS,"first_coordinates":S45_COORDS,
       "original_optimizer_lr_q8":512,"original_optimizer_wd_shift":20,
       "original_optimizer_eps":16,"original_optimizer_seed":45,
       "frozen_correct_train_loss":frozen_loss,
       "frozen_article1_loss":frozen_article1,
       "frozen_ordinary_loss":frozen_ordinary,
       "ordinary_heldout_examples":ORDINARY_HELDOUT,
       "source_address_annotations_evaluation_only":true}),
    );
    let mut native_grad = ButterflyV4Grad::zeros_for(&orig);
    native_grad.g_kv.as_mut().unwrap().trunk = true;
    let mut actual_loss = 0u64;
    for row in &train {
        let mut tokens = row.ids.clone();
        tokens.push(row.gold_id);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let (l, n) = orig
            .accumulate_sequence_grad(&tokens, &mask, &mut native_grad)
            .unwrap();
        assert_eq!(n, 1);
        actual_loss += l;
    }
    assert_eq!(actual_loss, frozen_loss);
    let (surrogate, surrogate_loss, count) =
        original_gradient_for_two(&orig, &train, false, "read_only");
    assert_eq!(count, 2);
    assert_eq!(surrogate_loss, frozen_loss);
    for group in S45_GROUPS {
        let direct = selected_group_grad(&native_grad, group);
        let alt = selected_group_grad(&surrogate, group);
        emit(json!({"stage":"gradient_baseline","group":group,
            "native_ntp_nonzero":direct.iter().filter(|&&x|x!=0).count(),
            "surrogate_nonzero":alt.iter().filter(|&&x|x!=0).count(),
            "native_sha256":flat_hash(direct),
            "surrogate_sha256":flat_hash(alt)}));
    }
    let mut direct_small_nonflat = 0usize;
    let mut gradient_matches = 0usize;
    for group in S45_GROUPS {
        for &seed in &S45_SEEDS {
            for &amplitude in &S45_AMPS {
                let mut plus = orig.clone();
                let mut minus = orig.clone();
                let (positive_moved, positive_l1, positive_l2, positive_clamps) =
                    direct_group(&mut plus, group, seed, amplitude, 1);
                let (negative_moved, negative_l1, negative_l2, negative_clamps) =
                    direct_group(&mut minus, group, seed, amplitude, -1);
                let loss_plus = train_loss(&plus, &train, false);
                let loss_minus = train_loss(&minus, &train, false);
                let diff = i128::from(loss_plus) - i128::from(loss_minus);
                if amplitude <= 64 && diff != 0 {
                    direct_small_nonflat += 1;
                }
                let pred = group_dot(&surrogate, group, seed);
                let orig_pred = group_dot(&native_grad, group, seed);
                if amplitude == 512 && pred != 0 && diff != 0 && pred.signum() == diff.signum() {
                    gradient_matches += 1;
                }
                let a1plus = article1_loss(&plus, &rows);
                let a1minus = article1_loss(&minus, &rows);
                let ord_plus = if amplitude == 512 {
                    Some(ordinary_loss(&plus, &ordinary))
                } else {
                    None
                };
                let ord_minus = if amplitude == 512 {
                    Some(ordinary_loss(&minus, &ordinary))
                } else {
                    None
                };
                emit(json!({"stage":"direct_pair","group":group,"seed":seed,
                    "amplitude":amplitude,"positive_loss":loss_plus,
                    "negative_loss":loss_minus,"native_loss_difference":diff.to_string(),
                    "article1_plus":a1plus,"article1_minus":a1minus,
                    "ordinary_plus":ord_plus,"ordinary_minus":ord_minus,
                    "positive_changed":positive_moved,"negative_changed":negative_moved,
                    "positive_l1":positive_l1.to_string(),"negative_l1":negative_l1.to_string(),
                    "positive_l2":positive_l2.to_string(),"negative_l2":negative_l2.to_string(),
                    "positive_clamped":positive_clamps,"negative_clamped":negative_clamps,
                    "surrogate_dot":pred.to_string(),"native_dot":orig_pred.to_string()}));
                if amplitude == 512 {
                    for (tag, m) in [("plus", &plus), ("minus", &minus)] {
                        for row in &train {
                            let prep = ButterflyV4Prepared::from_model(m).unwrap();
                            let v = replay_report_step(
                                "train_support",
                                &format!("{group}_{seed}_{tag}"),
                                0,
                                &prep,
                                row,
                            );
                            emit(v);
                        }
                    }
                }
                if amplitude == 512 && seed == 45 {
                    replay_only(&plus, &rows, &format!("{group}_45_plus_512"), 0);
                    replay_only(&minus, &rows, &format!("{group}_45_minus_512"), 0);
                }
            }
        }
        eprintln!("S45: structured direct group {group} completed");
    }
    let mut zero = orig.clone();
    let mut zero_adam = ButterflyV4AdamState::zeros_for(&zero);
    let no_gradient = ButterflyV4Grad::zeros_for(&zero);
    zero.apply_adamw_step(&no_gradient, &mut zero_adam, 512, 20, 16, true, true, 45);
    let zero_loss = train_loss(&zero, &train, false);
    let zero_article1 = article1_loss(&zero, &rows);
    let zero_ordinary = ordinary_loss(&zero, &ordinary);
    emit(
        json!({"stage":"zero_optimizer","correct_train_loss":zero_loss,
        "article1_loss":zero_article1,"ordinary_loss":zero_ordinary,
        "geometry_hash":weight_hash(&zero)}),
    );
    let mut opt_real_change = 0usize;
    let mut opt_support_change = 0usize;
    for group in S45_GROUPS {
        for &seed in &S45_SEEDS {
            for &magnitude in &S45_OPT_GRADS {
                for direction in [-1i64, 1i64] {
                    let mut model = orig.clone();
                    let mut adam = ButterflyV4AdamState::zeros_for(&model);
                    let gradient = synth_group_grad(&model, group, seed, magnitude, direction);
                    model.apply_adamw_step(&gradient, &mut adam, 512, 20, 16, true, true, 45);
                    let (count, l1, l2) = group_metrics(&zero, &model, group);
                    let train_result = train_loss(&model, &train, false);
                    let article1_result = article1_loss(&model, &rows);
                    let native_changed = train_result != zero_loss;
                    opt_real_change += usize::from(native_changed);
                    let mut changed_support = 0usize;
                    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
                    let zero_prep = ButterflyV4Prepared::from_model(&zero).unwrap();
                    for row in &train {
                        let changed = replay(&prep, row);
                        let control = replay(&zero_prep, row);
                        changed_support += usize::from(
                            changed.picked != control.picked
                                || changed.sparse_positive != control.sparse_positive,
                        );
                    }
                    opt_support_change += usize::from(changed_support > 0);
                    emit(json!({"stage":"optimizer_trial","group":group,"seed":seed,
                        "raw_gradient_magnitude":magnitude,"direction":direction,
                        "changed_parameters_vs_zero":count,
                        "parameter_l1_vs_zero":l1.to_string(),
                        "parameter_l2_vs_zero":l2.to_string(),
                        "correct_train_loss":train_result,"article1_loss":article1_result,
                        "zero_correct_train_loss":zero_loss,
                        "loss_changed_vs_zero":native_changed,
                        "train_source_support_changes":changed_support,
                        "geometry_hash":weight_hash(&model)}));
                }
            }
        }
        eprintln!("S45: actual full native optimizer group {group} completed");
    }
    let gate = opt_real_change > 0 || opt_support_change > 0;
    let small_gate = direct_small_nonflat >= 2;
    emit(json!({"stage":"mechanism_gate",
       "optimizer_trials_with_true_loss_changes":opt_real_change,
       "optimizer_trials_with_source_support_changes":opt_support_change,
       "direct_pairs_nonflat_amplitude_le_64":direct_small_nonflat,
       "surrogate_matching_amplitude512":gradient_matches,
       "optimizer_reachable_objective_or_support":gate,
       "small_direct_objective_reachable":small_gate,
       "pass":gate&&small_gate}));
    emit(
        json!({"stage":"learning_gate","performed":false,"pass":false,
        "reason":"S45 is a general mechanistic native reachability audit; original WQ/WK NTP gradient is separately measured; no new trained semantic rule promoted"}),
    );
}
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signed_dot_and_zero_gradient() {
        assert_eq!([0i64,0,-3,4].iter().filter(|&&x|x!=0).count(),2);
        assert_eq!(geometry_dot(&[1, 2], &[-1, -2])["same_descent_sign"], false);
    }
    #[test]
    fn structured_directions_are_reproducible() {
        assert_eq!(sign_s45(45, 0), sign_s45(45, 0));
        assert_eq!(sign_s45(48, 63), sign_s45(48, 63));
        assert_eq!(S45_COORDS, 64);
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
