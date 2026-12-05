//! S47 preregistered native cumulative AdamW geometric trust-region.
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
const S47_SEEDS: [u64; 2] = [46, 47];
const S47_MASKS: [&str; 2] = ["joint_full", "joint_b_out"];
const S47_MAGNITUDES: [i64; 2] = [64, 256];
const S47_DIRECT: [i32; 2] = [64, 512];
const S47_CHECKPOINTS: [usize; 5] = [0, 1, 8, 32, 128];
const S47_FINAL: usize = 128;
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

fn s47_geometric_grad(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
    rev: bool,
) -> ButterflyV4Grad {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let k = g.g_kv.as_mut().unwrap();
    let s = source.g_kv.as_ref().unwrap();
    k.wq = s.wq.clone();
    k.wk = s.wk.clone();
    if rev {
        for linear in [&mut k.wq, &mut k.wk] {
            for v in [&mut linear.b_in, &mut linear.diag_q12, &mut linear.b_out] {
                for x in v.iter_mut() {
                    *x = -*x;
                }
            }
        }
    }
    g
}
fn projection_against_zero(
    zero: &ButterflyV4Model,
    m: &ButterflyV4Model,
    mask: &str,
    seed: u64,
    polarity: i64,
) -> (usize, i128, i128, i128, usize) {
    let base = group_vector_parameters(zero);
    let cur = group_vector_parameters(m);
    let select = mask_at(zero, mask);
    assert_eq!(base.len(), cur.len());
    assert_eq!(base.len(), select.len());
    let mut moved = 0usize;
    let mut l1 = 0i128;
    let mut l2 = 0i128;
    let mut projection = 0i128;
    let mut opposite = 0usize;
    for i in 0..base.len() {
        if !select[i] {
            continue;
        }
        let delta = i128::from(cur[i]) - i128::from(base[i]);
        moved += usize::from(delta != 0);
        l1 += delta.abs();
        l2 += delta * delta;
        projection += delta * i128::from(polarity * sign_s46(seed, i));
        opposite +=
            usize::from(delta != 0 && delta.signum() != i128::from(polarity * sign_s46(seed, i)));
    }
    (moved, l1, l2, projection, opposite)
}
fn checkpoint_receipt(
    model: &ButterflyV4Model,
    reference: &ButterflyV4Model,
    rows: &[Row],
    train: &[&Row],
    ordinary: &[Vec<u16>],
    arm: &str,
    step: usize,
    kind: &str,
    mask: Option<&str>,
    seed: Option<u64>,
    polarity: Option<i64>,
    reference_l1: Option<i128>,
) {
    let loss = train_loss(model, train, false);
    let support = support_eval(model, train);
    let movement = movement(reference, model);
    let projected = match (mask, seed, polarity) {
        (Some(mask), Some(seed), Some(pol)) => {
            Some(projection_against_zero(reference, model, mask, seed, pol))
        }
        _ => None,
    };
    let reference25 = match (projected, reference_l1) {
        (Some((_, l1, _, proj, _)), Some(ref_l1)) => Some(l1 * 4 >= ref_l1 && proj > 0),
        _ => None,
    };
    let should_hold = step == S47_FINAL;
    emit(
        json!({"stage":"optimizer_checkpoint","arm":arm,"kind":kind,"step":step,
        "mask":mask,"seed":seed,"polarity":polarity,
        "correct_train_loss":loss,"train_support":support,
        "heldout_article1_loss":if should_hold{Some(article1_loss(model,rows))}else{None},
        "ordinary_holdout_loss":if should_hold{Some(ordinary_loss(model,ordinary))}else{None},
        "geometry_hash":weight_hash(model),
        "moved_all_vs_zero":movement.0,
        "l1_all_vs_zero":movement.1.to_string(),
        "l2_all_vs_zero":movement.2.to_string(),
        "selected_moved":projected.map(|v|v.0),
        "selected_l1":projected.map(|v|v.1.to_string()),
        "selected_l2":projected.map(|v|v.2.to_string()),
        "selected_signed_projection":projected.map(|v|v.3.to_string()),
        "selected_opposite_sign_count":projected.map(|v|v.4),
        "direct512_reference_l1":reference_l1.map(|v|v.to_string()),
        "selected_reached_25pct_reference_and_signed":reference25}),
    );
}
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S47 ORIGINAL_MODEL TOKENIZER");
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
    let initial_loss = train_loss(&orig, &train, false);
    let initial_article1 = article1_loss(&orig, &rows);
    let initial_ordinary = ordinary_loss(&orig, &ordinary);
    emit(
        json!({"stage":"input_seal","schema":"ncq001s47/cumulative-native-trust-region/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_s21_test_opened":false,"no_source_address_training":true,
        "original_sparse_forward_unchanged":true,"model_checkpoint_saved":false,
        "masks":S47_MASKS,"seeds":S47_SEEDS,
        "optimizer_gradient_magnitudes":S47_MAGNITUDES,
        "parameter_polarities":[1,-1],"direct_amplitudes":S47_DIRECT,
        "checkpoint_steps":S47_CHECKPOINTS,"total_optimizer_steps":S47_FINAL,
        "original_optimizer_lr_q8":512,"wd_shift":20,"eps":16,"seed":47,
        "train_examples":2,"s25_exposed_replay_rows":16,
        "ordinary_text_controls":ORDINARY_HELDOUT,
        "original_train_loss":initial_loss,
        "original_article1_loss":initial_article1,
        "original_ordinary_loss":initial_ordinary,
        "source_annotations_training":false}),
    );
    let mut native = ButterflyV4Grad::zeros_for(&orig);
    native.g_kv.as_mut().unwrap().trunk = true;
    let mut total = 0u64;
    for row in &train {
        let mut ts = row.ids.clone();
        ts.push(row.gold_id);
        let mut mask = vec![0u8; ts.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n) = orig
            .accumulate_sequence_grad(&ts, &mask, &mut native)
            .unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    assert_eq!(total, initial_loss);
    let (research, rloss, n) = original_gradient_for_two(&orig, &train, false, "read_only");
    assert_eq!((rloss, n), (initial_loss, 2));
    let ng = group_vector_grad(&native);
    let rg = group_vector_grad(&research);
    emit(
        json!({"stage":"native_gradients","original_nz":ng.iter().filter(|&&x|x!=0).count(),
        "read_only_surrogate_nz":rg.iter().filter(|&&x|x!=0).count(),
        "original_gradient_sha256":flat_hash(&ng),
        "research_gradient_sha256":flat_hash(&rg)}),
    );
    let mut direct512_l1 = std::collections::BTreeMap::<String, i128>::new();
    for mask in S47_MASKS {
        for &seed in &S47_SEEDS {
            for &amp in &S47_DIRECT {
                let mut plus = orig.clone();
                let mut minus = orig.clone();
                let pm = apply_direct(&mut plus, seed, mask, amp, 1);
                let mm = apply_direct(&mut minus, seed, mask, amp, -1);
                if amp == 512 {
                    direct512_l1.insert(format!("{mask}_{seed}"), pm.1);
                }
                emit(json!({"stage":"direct_reference","mask":mask,"seed":seed,
                    "amplitude":amp,"loss_plus":train_loss(&plus,&train,false),
                    "loss_minus":train_loss(&minus,&train,false),
                    "support_plus":support_eval(&plus,&train),
                    "support_minus":support_eval(&minus,&train),
                    "plus_moved":pm.0,"plus_l1":pm.1.to_string(),
                    "plus_l2":pm.2.to_string(),"plus_clipped":pm.3,
                    "minus_moved":mm.0,"minus_l1":mm.1.to_string(),
                    "minus_l2":mm.2.to_string(),"minus_clipped":mm.3}));
            }
        }
    }
    let mut controls = std::collections::BTreeMap::<usize, ButterflyV4Model>::new();
    let mut zero = orig.clone();
    let mut za = ButterflyV4AdamState::zeros_for(&zero);
    for step in 0..=S47_FINAL {
        if S47_CHECKPOINTS.contains(&step) {
            checkpoint_receipt(
                &zero,
                &zero,
                &rows,
                &train,
                &ordinary,
                "zero_gradient",
                step,
                "zero",
                None,
                None,
                None,
                None,
            );
            controls.insert(step, zero.clone());
        }
        if step < S47_FINAL {
            let g = ButterflyV4Grad::zeros_for(&zero);
            zero.apply_adamw_step(&g, &mut za, 512, 20, 16, true, true, 47);
        }
    }
    assert_eq!(controls.len(), S47_CHECKPOINTS.len());
    let mut objective_changed = 0usize;
    let mut support_changed = 0usize;
    let mut qualifying_objective_active = 0usize;
    let mut arm_count = 0usize;
    for mask in S47_MASKS {
        for &seed in &S47_SEEDS {
            for &mag in &S47_MAGNITUDES {
                for pol in [1i64, -1i64] {
                    let arm = format!("{mask}_{seed}_{mag}_{pol}");
                    let mut model = orig.clone();
                    let mut opt = ButterflyV4AdamState::zeros_for(&model);
                    let frozen_gradient = synth_grad(&model, seed, mask, mag, -pol);
                    let reference_l1 = direct512_l1[&format!("{mask}_{seed}")];
                    for step in 0..=S47_FINAL {
                        if S47_CHECKPOINTS.contains(&step) {
                            let c = &controls[&step];
                            let loss = train_loss(&model, &train, false);
                            let zero_loss = train_loss(c, &train, false);
                            let support = support_eval(&model, &train);
                            let zero_support = support_eval(c, &train);
                            let projection = projection_against_zero(c, &model, mask, seed, pol);
                            let active = loss != zero_loss || support != zero_support;
                            objective_changed += usize::from(loss != zero_loss);
                            support_changed += usize::from(support != zero_support);
                            qualifying_objective_active += usize::from(
                                active && projection.3 > 0 && projection.1 * 4 >= reference_l1,
                            );
                            emit(json!({"stage":"optimizer_delta","arm":arm,"step":step,
                                "zero_train_loss":zero_loss,
                                "loss_changed_vs_zero":loss!=zero_loss,
                                "support_changed_vs_zero":support!=zero_support,
                                "selected_direct512_reference_l1":reference_l1.to_string(),
                                "selected_signed_projection":projection.3.to_string(),
                                "selected_l1":projection.1.to_string(),
                                "qualified_reachability_at_checkpoint":active&&
                                    projection.3>0&&projection.1*4>=reference_l1}));
                            checkpoint_receipt(
                                &model,
                                c,
                                &rows,
                                &train,
                                &ordinary,
                                &arm,
                                step,
                                "synthetic",
                                Some(mask),
                                Some(seed),
                                Some(pol),
                                Some(reference_l1),
                            );
                        }
                        if step < S47_FINAL {
                            // Polarity refers to *desired* parameter direction,
                            // hence native AdamW receives negative of that sign.
                            model.apply_adamw_step(
                                &frozen_gradient,
                                &mut opt,
                                512,
                                20,
                                16,
                                true,
                                true,
                                47,
                            );
                        }
                    }
                    if mask == "joint_full" && seed == 46 && mag == 256 {
                        replay_only(&model, &rows, &arm, S47_FINAL);
                    }
                    arm_count += 1;
                    eprintln!("S47: cumulative native optimizer arm {arm} done");
                }
            }
        }
    }
    for reverse in [false, true] {
        let arm = if reverse {
            "read_only_reverse"
        } else {
            "read_only_descent"
        };
        let mut model = orig.clone();
        let mut opt = ButterflyV4AdamState::zeros_for(&model);
        let frozen_gradient = s47_geometric_grad(&model, &research, reverse);
        for step in 0..=S47_FINAL {
            if S47_CHECKPOINTS.contains(&step) {
                let zero = &controls[&step];
                let active = train_loss(&model, &train, false) != train_loss(zero, &train, false)
                    || support_eval(&model, &train) != support_eval(zero, &train);
                emit(json!({"stage":"read_credit_delta","arm":arm,"step":step,
                    "active_vs_zero":active}));
                checkpoint_receipt(
                    &model,
                    zero,
                    &rows,
                    &train,
                    &ordinary,
                    arm,
                    step,
                    "answer_contingent_read_credit",
                    None,
                    None,
                    None,
                    None,
                );
            }
            if step < S47_FINAL {
                model.apply_adamw_step(&frozen_gradient, &mut opt, 512, 20, 16, true, true, 47);
            }
        }
        replay_only(&model, &rows, arm, S47_FINAL);
        eprintln!("S47: frozen correct-label read-credit control {arm} done");
    }
    replay_only(&controls[&S47_FINAL], &rows, "zero_gradient", S47_FINAL);
    let reach_gate = qualifying_objective_active > 0;
    emit(
        json!({"stage":"reachability_gate","synthetic_arms":arm_count,
        "checkpoints_per_arm":S47_CHECKPOINTS.len(),
        "native_loss_changed_checkpoints":objective_changed,
        "positive_support_changed_checkpoints":support_changed,
        "qualified_active_checkpoint_count":qualifying_objective_active,
        "pass":reach_gate}),
    );
    // Native learning is evaluated independently in the offline read-only
    // auditor from the original arm/zero/reversal/heldout/source receipts.
    emit(
        json!({"stage":"learning_gate","evaluated_by_readonly_auditor":true,
        "promoted_checkpoint":false,"sealed_S21_used":false}),
    );
}
fn main() {
    run();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fixed_schedule_and_masks() {
        assert_eq!(S47_CHECKPOINTS, [0, 1, 8, 32, 128]);
        assert_eq!(S47_SEEDS, [46, 47]);
        assert!(mask_group("joint_full", 0, 0));
        assert!(mask_group("joint_full", 1, 2));
        assert!(mask_group("joint_b_out", 0, 2));
        assert!(!mask_group("joint_b_out", 0, 0));
    }
    #[test]
    fn coherent_direction_is_label_blind() {
        assert_eq!(sign_s46(46, 1), sign_s46(46, 1));
        assert!(sign_s46(47, 19234).abs() == 1);
    }
}
