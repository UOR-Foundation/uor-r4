//! S46 preregistered coordinated block-geometry native reachability.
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
const S46_SEEDS: [u64; 3] = [46, 47, 48];
const S46_AMPS: [i32; 3] = [64, 512, 4096];
const S46_MASKS: [&str; 4] = ["wq_full", "wk_full", "joint_full", "joint_b_out"];
const S46_RAW_GRADS: [i64; 3] = [4, 64, 256];
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];

fn sign_s46(seed: u64, ordinal: usize) -> i64 {
    let x = seed ^ (ordinal as u64 + 1).wrapping_mul(0x9E3779B97F4A7C15);
    if splitmix64(x) & 1 == 0 {
        -1
    } else {
        1
    }
}
fn mask_group(mask: &str, g: usize, part: usize) -> bool {
    match mask {
        "wq_full" => g == 0,
        "wk_full" => g == 1,
        "joint_full" => true,
        "joint_b_out" => part == 2,
        _ => panic!("unregistered S46 mask"),
    }
}
fn group_vector_parameters(m: &ButterflyV4Model) -> Vec<i16> {
    let kv = m.kv.as_ref().unwrap();
    let mut out = Vec::new();
    for l in [&kv.wq, &kv.wk] {
        out.extend_from_slice(&l.b_in.shears);
        out.extend_from_slice(&l.diag_q12);
        out.extend_from_slice(&l.b_out.shears);
    }
    out
}
fn group_vector_grad(m: &ButterflyV4Grad) -> Vec<i64> {
    let kv = m.g_kv.as_ref().unwrap();
    let mut out = Vec::new();
    for l in [&kv.wq, &kv.wk] {
        out.extend_from_slice(&l.b_in);
        out.extend_from_slice(&l.diag_q12);
        out.extend_from_slice(&l.b_out);
    }
    out
}
fn mask_at(m: &ButterflyV4Model, mask: &str) -> Vec<bool> {
    let kv = m.kv.as_ref().unwrap();
    let mut o = Vec::new();
    for g in 0..2 {
        let linear = if g == 0 { &kv.wq } else { &kv.wk };
        for part in 0..3 {
            let len = match part {
                0 => linear.b_in.shears.len(),
                1 => linear.diag_q12.len(),
                2 => linear.b_out.shears.len(),
                _ => unreachable!(),
            };
            o.extend(std::iter::repeat_n(mask_group(mask, g, part), len));
        }
    }
    o
}
fn apply_direct(
    m: &mut ButterflyV4Model,
    seed: u64,
    mask: &str,
    amount: i32,
    sign: i64,
) -> (usize, i128, i128, usize) {
    let selected = mask_at(m, mask);
    let kv = m.kv.as_mut().unwrap();
    let mut ordinal = 0usize;
    let mut moved = 0usize;
    let mut l1 = 0i128;
    let mut l2 = 0i128;
    let mut clipped = 0usize;
    for linear in [&mut kv.wq, &mut kv.wk] {
        for part in 0..3 {
            let v: &mut [i16] = match part {
                0 => &mut linear.b_in.shears,
                1 => &mut linear.diag_q12,
                2 => &mut linear.b_out.shears,
                _ => unreachable!(),
            };
            for weight in v {
                if selected[ordinal] {
                    let old = i64::from(*weight);
                    let want = old + i64::from(amount) * sign * sign_s46(seed, ordinal);
                    let lim = if part == 1 { 16384i64 } else { 32767i64 };
                    let next = want.clamp(-lim, lim);
                    clipped += usize::from(next != want);
                    let delta = next - old;
                    moved += usize::from(delta != 0);
                    l1 += i128::from(delta.abs());
                    l2 += i128::from(delta) * i128::from(delta);
                    *weight = next as i16;
                }
                ordinal += 1;
            }
        }
    }
    assert_eq!(ordinal, selected.len());
    (moved, l1, l2, clipped)
}
fn synth_grad(m: &ButterflyV4Model, seed: u64, mask: &str, mag: i64, sign: i64) -> ButterflyV4Grad {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    let selected = mask_at(m, mask);
    let mut ordinal = 0usize;
    let kv = grad.g_kv.as_mut().unwrap();
    for l in [&mut kv.wq, &mut kv.wk] {
        for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
            for g in v {
                if selected[ordinal] {
                    *g = mag * sign * sign_s46(seed, ordinal)
                }
                ordinal += 1;
            }
        }
    }
    assert_eq!(ordinal, selected.len());
    grad
}
fn movement(before: &ButterflyV4Model, after: &ButterflyV4Model) -> (usize, i128, i128) {
    let a = group_vector_parameters(before);
    let b = group_vector_parameters(after);
    assert_eq!(a.len(), b.len());
    let mut count = 0usize;
    let mut l1 = 0i128;
    let mut l2 = 0i128;
    for (&x, &y) in a.iter().zip(&b) {
        let d = i128::from(y) - i128::from(x);
        count += usize::from(d != 0);
        l1 += d.abs();
        l2 += d * d;
    }
    (count, l1, l2)
}
fn dot_sign(grad: &ButterflyV4Grad, m: &ButterflyV4Model, seed: u64, mask: &str) -> i128 {
    let g = group_vector_grad(grad);
    let select = mask_at(m, mask);
    assert_eq!(g.len(), select.len());
    g.iter()
        .enumerate()
        .filter(|(i, _)| select[*i])
        .map(|(i, &x)| i128::from(x) * i128::from(sign_s46(seed, i)))
        .sum()
}
fn support_eval(m: &ButterflyV4Model, train: &[&Row]) -> Vec<Value> {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    train
        .iter()
        .map(|r| {
            let z = replay(&prep, r);
            json!({"picked":z.picked,"positive":z.sparse_positive,
            "rank1":z.score_gold>=z.strongest_wrong_score,
            "correct_next":z.predicted==r.gold_id,
            "gold_positive":z.sparse_positive})
        })
        .collect()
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
    assert_eq!(args.len(), 3, "S46 ORIGINAL_MODEL TOKENIZER");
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
    let ordinary = ordinary_tokens(&tok);
    let initial_train = train_loss(&orig, &train, false);
    let frozen_a1 = article1_loss(&orig, &rows);
    let frozen_ordinary = ordinary_loss(&orig, &ordinary);
    let all_params = group_vector_parameters(&orig);
    emit(
        json!({"stage":"input_seal","schema":"ncq001s46/coordinated-geometric-support/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_s21_test_opened":false,"no_source_oracle_training":true,
        "original_sparse_serving_unchanged":true,
        "masks":S46_MASKS,"seeds":S46_SEEDS,"amplitudes":S46_AMPS,
        "raw_optimizer_gradients":S46_RAW_GRADS,"direction_both_signs":true,
        "optimizer_lr_q8":512,"optimizer_eps":16,"optimizer_wd_shift":20,
        "optimizer_seed":46,"shared_parameters":all_params.len(),
        "original_train_loss":initial_train,"original_article1_loss":frozen_a1,
        "original_ordinary_loss":frozen_ordinary,
        "ordinary_text_controls":ORDINARY_HELDOUT}),
    );
    let mut original = ButterflyV4Grad::zeros_for(&orig);
    original.g_kv.as_mut().unwrap().trunk = true;
    let mut accumulated = 0u64;
    for row in &train {
        let mut t = row.ids.clone();
        t.push(row.gold_id);
        let mut m = vec![0u8; t.len()];
        *m.last_mut().unwrap() = 1;
        let (loss, count) = orig
            .accumulate_sequence_grad(&t, &m, &mut original)
            .unwrap();
        assert_eq!(count, 1);
        accumulated += loss;
    }
    assert_eq!(accumulated, initial_train);
    let (surrogate, sloss, count) = original_gradient_for_two(&orig, &train, false, "read_only");
    assert_eq!((sloss, count), (initial_train, 2));
    let g0 = group_vector_grad(&original);
    let g1 = group_vector_grad(&surrogate);
    emit(json!({"stage":"gradient_baseline",
        "original_nonzero":g0.iter().filter(|&&x|x!=0).count(),
        "surrogate_nonzero":g1.iter().filter(|&&x|x!=0).count(),
        "original_sha256":flat_hash(&g0),"surrogate_sha256":flat_hash(&g1)}));
    let mut coordinated_nonflat = 0usize;
    let mut coordinated_small_nonflat = 0usize;
    let mut surrogate_matches = 0usize;
    for mask in S46_MASKS {
        for &seed in &S46_SEEDS {
            for &amount in &S46_AMPS {
                let mut plus = orig.clone();
                let mut minus = orig.clone();
                let plus_move = apply_direct(&mut plus, seed, mask, amount, 1);
                let minus_move = apply_direct(&mut minus, seed, mask, amount, -1);
                let lp = train_loss(&plus, &train, false);
                let lm = train_loss(&minus, &train, false);
                let diff = i128::from(lp) - i128::from(lm);
                let grad_dot = dot_sign(&surrogate, &orig, seed, mask);
                let orig_dot = dot_sign(&original, &orig, seed, mask);
                if mask == "joint_full" && diff != 0 {
                    coordinated_nonflat += 1;
                    if amount <= 512 {
                        coordinated_small_nonflat += 1;
                    }
                }
                if grad_dot != 0 && diff != 0 && grad_dot.signum() == diff.signum() {
                    surrogate_matches += 1;
                }
                let train_plus = support_eval(&plus, &train);
                let train_minus = support_eval(&minus, &train);
                let holdout_p = if amount == 4096 {
                    Some(article1_loss(&plus, &rows))
                } else {
                    None
                };
                let holdout_m = if amount == 4096 {
                    Some(article1_loss(&minus, &rows))
                } else {
                    None
                };
                let ordinary_p = if amount == 4096 && seed == 46 {
                    Some(ordinary_loss(&plus, &ordinary))
                } else {
                    None
                };
                let ordinary_m = if amount == 4096 && seed == 46 {
                    Some(ordinary_loss(&minus, &ordinary))
                } else {
                    None
                };
                emit(json!({"stage":"direct_pair","mask":mask,"seed":seed,
                    "amplitude":amount,"train_loss_plus":lp,"train_loss_minus":lm,
                    "original_loss_difference":diff.to_string(),
                    "plus_changed":plus_move.0,"plus_l1":plus_move.1.to_string(),
                    "plus_l2":plus_move.2.to_string(),"plus_clipped":plus_move.3,
                    "minus_changed":minus_move.0,"minus_l1":minus_move.1.to_string(),
                    "minus_l2":minus_move.2.to_string(),"minus_clipped":minus_move.3,
                    "read_only_gradient_dot":grad_dot.to_string(),
                    "original_gradient_dot":orig_dot.to_string(),
                    "train_support_plus":train_plus,"train_support_minus":train_minus,
                    "article1_plus_loss":holdout_p,"article1_minus_loss":holdout_m,
                    "ordinary_plus_loss":ordinary_p,"ordinary_minus_loss":ordinary_m}));
                if amount == 4096 && seed == 46 {
                    replay_only(&plus, &rows, &format!("{mask}_seed46_plus4096"), 0);
                    replay_only(&minus, &rows, &format!("{mask}_seed46_minus4096"), 0);
                }
            }
        }
        eprintln!("S46: registered coordinated direct mask {mask} complete");
    }
    let mut zero = orig.clone();
    let mut adam = ButterflyV4AdamState::zeros_for(&zero);
    let grad = ButterflyV4Grad::zeros_for(&zero);
    zero.apply_adamw_step(&grad, &mut adam, 512, 20, 16, true, true, 46);
    let zero_loss = train_loss(&zero, &train, false);
    let zero_support = support_eval(&zero, &train);
    emit(
        json!({"stage":"zero_optimizer","original_train_loss":zero_loss,
        "article1_loss":article1_loss(&zero,&rows),
        "zero_support":zero_support,"geometry_hash":weight_hash(&zero)}),
    );
    let mut optimizer_loss_changes = 0usize;
    let mut optimizer_support_changes = 0usize;
    let mut optimizer_moved = 0usize;
    for mask in S46_MASKS {
        for &seed in &S46_SEEDS {
            for &mag in &S46_RAW_GRADS {
                for direction in [-1i64, 1i64] {
                    let mut model = orig.clone();
                    let mut ad = ButterflyV4AdamState::zeros_for(&model);
                    let grad = synth_grad(&model, seed, mask, mag, direction);
                    model.apply_adamw_step(&grad, &mut ad, 512, 20, 16, true, true, 46);
                    let metrics = movement(&zero, &model);
                    optimizer_moved += usize::from(metrics.0 > 0);
                    let loss = train_loss(&model, &train, false);
                    let support = support_eval(&model, &train);
                    let changed = support != zero_support;
                    optimizer_support_changes += usize::from(changed);
                    optimizer_loss_changes += usize::from(loss != zero_loss);
                    emit(json!({"stage":"optimizer_trial","mask":mask,"seed":seed,
                        "raw_gradient_magnitude":mag,"direction":direction,
                        "weight_moved_vs_zero":metrics.0,
                        "weight_l1_vs_zero":metrics.1.to_string(),
                        "weight_l2_vs_zero":metrics.2.to_string(),
                        "train_loss":loss,"zero_train_loss":zero_loss,
                        "loss_changed_vs_zero":loss!=zero_loss,
                        "support_changed_vs_zero":changed,
                        "support":support,
                        "article1_loss":if mag==256{Some(article1_loss(&model,&rows))}else{None},
                        "geometry_hash":weight_hash(&model)}));
                }
            }
        }
        eprintln!("S46: original native AdamW coordinated mask {mask} complete");
    }
    let finite_mechanism = coordinated_nonflat >= 3 && coordinated_small_nonflat >= 1;
    let optimizer_mechanism = optimizer_loss_changes > 0 || optimizer_support_changes > 0;
    emit(
        json!({"stage":"mechanism_gate","finite_nonflat_joint":coordinated_nonflat,
        "finite_nonflat_joint_below_or_equal512":coordinated_small_nonflat,
        "surrogate_gradient_direction_matches":surrogate_matches,
        "optimizer_true_weight_moved":optimizer_moved,
        "optimizer_loss_changes":optimizer_loss_changes,
        "optimizer_support_changes":optimizer_support_changes,
        "finite_mechanism_pass":finite_mechanism,
        "native_optimizer_mechanism_pass":optimizer_mechanism,
        "pass":finite_mechanism&&optimizer_mechanism}),
    );
    emit(
        json!({"stage":"learning_gate","performed":false,"pass":false,
        "reason":"S46 causal optimizer-reachability experiment; no qualified original NTP-derived learning gradient after hard mechanistic gates"}),
    );
}
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn masks_partition_and_joint_selection() {
        for part in 0..3 {
            assert_eq!(mask_group("joint_full", 0, part), true);
            assert_eq!(mask_group("joint_full", 1, part), true);
            assert_eq!(mask_group("joint_b_out", 0, part), part == 2);
            assert_eq!(mask_group("joint_b_out", 1, part), part == 2);
            assert_eq!(mask_group("wq_full", 0, part), true);
            assert_eq!(mask_group("wq_full", 1, part), false);
            assert_eq!(mask_group("wk_full", 0, part), false);
            assert_eq!(mask_group("wk_full", 1, part), true);
        }
    }
    #[test]
    fn label_blind_direction_is_deterministic() {
        assert_eq!(sign_s46(46, 0), sign_s46(46, 0));
        assert_eq!(sign_s46(48, 12345), sign_s46(48, 12345));
        assert!(sign_s46(47, 999).abs() == 1);
    }
}
