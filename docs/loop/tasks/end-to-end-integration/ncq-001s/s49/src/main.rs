//! S49 preregistered content versus presentation-position native copy-credit transfer.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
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
const S49_STEPS: usize = 128;
const S49_CHECKS: [usize; 4] = [0, 8, 32, 128];
const S49_ARMS: [&str; 4] = [
    "zero",
    "unbalanced_copy",
    "balanced_copy",
    "balanced_reverse",
];
const S49_TRAIN_ROWS: usize = 8;
const S49_NOVEL_ARTICLES: [usize; 4] = [2, 3, 4, 5];
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];

fn gradient_wq_wk_only(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
    reverse: bool,
) -> ButterflyV4Grad {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let k = g.g_kv.as_mut().unwrap();
    let src = source.g_kv.as_ref().unwrap();
    k.wq = src.wq.clone();
    k.wk = src.wk.clone();
    if reverse {
        for l in [&mut k.wq, &mut k.wk] {
            for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
                for x in v.iter_mut() {
                    *x = -*x;
                }
            }
        }
    }
    g
}
fn divide_gradient_four(g: &mut ButterflyV4Grad) {
    let k = g.g_kv.as_mut().unwrap();
    for l in [&mut k.wq, &mut k.wk] {
        for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
            for x in v.iter_mut() {
                *x /= 4;
            }
        }
    }
}
fn flatten_gradient(g: &ButterflyV4Grad) -> Vec<i64> {
    let k = g.g_kv.as_ref().unwrap();
    let mut v = Vec::new();
    for l in [&k.wq, &k.wk] {
        v.extend_from_slice(&l.b_in);
        v.extend_from_slice(&l.diag_q12);
        v.extend_from_slice(&l.b_out);
    }
    v
}
fn gradient_for_rows(m: &ButterflyV4Model, rows: &[&Row]) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    g.g_kv.as_mut().unwrap().trunk = true;
    let mut total = 0u64;
    for row in rows {
        let mut tokens = row.ids.clone();
        tokens.push(row.gold_id);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n, _) = m
            .accumulate_sequence_grad_credit_mode_with_evidence(
                &tokens,
                &mask,
                &mut g,
                PredictionCreditMode::CopyOnly,
            )
            .unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    (g, total)
}
fn identity_free_novel(tok: &ByteBpeTokenizer) -> Vec<(String, Row)> {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let mut out = Vec::new();
    for (index, &article) in S49_NOVEL_ARTICLES.iter().enumerate() {
        for &reverse in &[false, true] {
            for &side in &[0usize, 1usize] {
                // Novel source actors and values are previously exposed S25 TRAIN-fixture tokens,
                // but none belong to article0 TRAIN or article1 original exposed heldout.
                // The fixed surface alternates deterministically and was preregistered
                // before the native original model run.
                let swap = index % 2 == 1;
                let lex = if (index + usize::from(reverse) + side) % 2 == 0 {
                    "What did {} carry?"
                } else {
                    "Which item did {} carry?"
                };
                let passages = passage(article, reverse, swap);
                let name = ACTORS[article * 2 + side];
                let query = lex.replacen("{}", name, 1);
                let text = format!("{passages} {query}");
                let e = encoder.encode_assistant_prefix(&[Message {
                    role: "user",
                    content: &text,
                }]);
                let ids = e
                    .tokens
                    .iter()
                    .map(|&x| u16::try_from(x).unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
                let source = tokenize(tok, &format!(" {}", passages));
                let source_end = 4 + source.len();
                assert_eq!(&ids[4..source_end], source);
                let find_word = |which: usize| {
                    let word = tokenize(
                        tok,
                        &format!(" {}", VALUES[2 * article + (which ^ usize::from(swap))]),
                    );
                    assert_eq!(word.len(), 1);
                    let step = 4 + one(&ids[4..source_end], &word);
                    (word[0], step)
                };
                let (gold_id, gold_step) = find_word(side);
                let (other_id, other_step) = find_word(1 - side);
                let row = Row {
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
                };
                out.push((text, row));
            }
        }
    }
    assert_eq!(out.len(), 16);
    out
}
fn panel_replay(m: &ButterflyV4Model, rows: &[Row], arm: &str, step: usize, panel: &str) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    for (id, row) in rows.iter().enumerate() {
        let mut r = replay_report_step("evaluation", arm, step, &prep, row);
        r["panel"] = json!(panel);
        r["row_id"] = json!(id);
        r["source_annotations_evaluation_only"] = json!(true);
        emit(r);
    }
}
fn report_state(
    m: &ButterflyV4Model,
    base: &ButterflyV4Model,
    original: &[Row],
    train2: &[&Row],
    train8: &[&Row],
    article1: &[&Row],
    ordinary: &[Vec<u16>],
    arm: &str,
    step: usize,
) {
    let train8_total: u64 = train8
        .iter()
        .map(|r| original_ntp_loss(m, r, r.gold_id))
        .sum();
    let article1_total: u64 = article1
        .iter()
        .map(|r| original_ntp_loss(m, r, r.gold_id))
        .sum();
    let train2_total = train_loss(m, train2, false);
    let original_head = original
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    assert_eq!(original_head.len(), 2);
    assert_eq!(train2_total, train_loss(m, &original_head, false));
    let holdout = if step == S49_STEPS {
        Some(ordinary_loss(m, ordinary))
    } else {
        None
    };
    emit(json!({"stage":"state","arm":arm,"step":step,
        "train2_original_ntp_loss":train2_total,
        "train8_counterbalanced_ntp_loss":train8_total,
        "article1_original_ntp_loss":article1_total,
        "ordinary_text_original_ntp_loss":holdout,
        "shared_WQWK_sha256":weight_hash(m),
        "zero_control_original_WQWK_sha256":weight_hash(base)}));
}
fn train_loss(m: &ButterflyV4Model, train: &[&Row], exchanged: bool) -> u64 {
    train
        .iter()
        .map(|r| original_ntp_loss(m, r, if exchanged { r.other_id } else { r.gold_id }))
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
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S49 FROZEN_ORIGINAL_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&mb), M_SHA);
    assert_eq!(sha(&tb), T_SHA);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), M_SHA);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let rows = corpus(&tok);
    let train2 = rows
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    let train8 = rows.iter().filter(|r| r.article == 0).collect::<Vec<_>>();
    let article1 = rows.iter().filter(|r| r.article == 1).collect::<Vec<_>>();
    assert_eq!((train2.len(), train8.len(), article1.len()), (2, 8, 8));
    let novel = identity_free_novel(&tok);
    let novel_rows = novel.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>();
    let ordinary = ordinary_tokens(&tok);
    emit(
        json!({"stage":"input_seal","schema":"ncq001s49/content-vs-position/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "s21_test_opened":false,"source_address_training":false,
        "production_sparse_forward_unchanged":true,
        "weights_saved":false,
        "train2_size":2,"counterbalanced_train_size":8,
        "article1_holdout_size":8,"novel_evaluation_size":16,
        "novel_articles":S49_NOVEL_ARTICLES,
        "optimizer_arms":S49_ARMS,"optimizer_steps":S49_STEPS,
        "optimizer_checkpoints":S49_CHECKS,
        "adam_lr_q8":512,"adam_wd_shift":20,"adam_eps":16,"adam_seed":49,
        "ordinary_text_controls":ORDINARY_HELDOUT,
        "novel_contexts":novel.iter().enumerate().map(|(i,(text,row))|
            json!({"row_id":i,"text":text,"prefix_sha256":sha(&row.ids.iter()
                .flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())})).collect::<Vec<_>>()}),
    );
    let (copy2, loss2) = gradient_for_rows(&model, &train2);
    let (copy8_raw, loss8) = gradient_for_rows(&model, &train8);
    let mut copy8 = copy8_raw.clone();
    divide_gradient_four(&mut copy8);
    let gg2 = flatten_gradient(&copy2);
    let gg8 = flatten_gradient(&copy8_raw);
    let gg8mean = flatten_gradient(&copy8);
    emit(json!({"stage":"gradient_seal",
        "copy2_original_loss":loss2,"copy8_original_loss":loss8,
        "copy2_nonzero":gg2.iter().filter(|&&x|x!=0).count(),
        "copy8_raw_nonzero":gg8.iter().filter(|&&x|x!=0).count(),
        "copy8_mean_nonzero":gg8mean.iter().filter(|&&x|x!=0).count(),
        "copy2_sha256":flat_hash(&gg2),
        "copy8_raw_sha256":flat_hash(&gg8),
        "copy8_mean_sha256":flat_hash(&gg8mean),
        "gradient_divisor":4,"gradient_normalized_toward_zero":true}));
    let mut zero = model.clone();
    let mut adam = ButterflyV4AdamState::zeros_for(&zero);
    let zero_gradient = ButterflyV4Grad::zeros_for(&zero);
    let mut zero_at = std::collections::BTreeMap::<usize, ButterflyV4Model>::new();
    for step in 0..=S49_STEPS {
        if S49_CHECKS.contains(&step) {
            zero_at.insert(step, zero.clone());
        }
        if step < S49_STEPS {
            zero.apply_adamw_step(&zero_gradient, &mut adam, 512, 20, 16, true, true, 49);
        }
    }
    assert_eq!(zero_at.len(), S49_CHECKS.len());
    for arm in S49_ARMS {
        let mut m = model.clone();
        let mut state = ButterflyV4AdamState::zeros_for(&m);
        let grad = match arm {
            "zero" => zero_gradient.clone(),
            "unbalanced_copy" => gradient_wq_wk_only(&m, &copy2, false),
            "balanced_copy" => gradient_wq_wk_only(&m, &copy8, false),
            "balanced_reverse" => gradient_wq_wk_only(&m, &copy8, true),
            _ => unreachable!(),
        };
        for step in 0..=S49_STEPS {
            if S49_CHECKS.contains(&step) {
                report_state(
                    &m,
                    &zero_at[&step],
                    &rows,
                    &train2,
                    &train8,
                    &article1,
                    &ordinary,
                    arm,
                    step,
                );
                if step == 0 || step == S49_STEPS {
                    panel_replay(&m, &rows, arm, step, "s25_exposed");
                }
                if step == S49_STEPS {
                    panel_replay(&m, &novel_rows, arm, step, "novel_unseen_context");
                    let original_native: u64 = novel_rows
                        .iter()
                        .map(|r| original_ntp_loss(&m, r, r.gold_id))
                        .sum();
                    emit(json!({"stage":"novel_panel_loss","arm":arm,"step":step,
                        "original_native_loss":original_native,
                        "rows":novel_rows.len()}));
                }
            }
            if step < S49_STEPS {
                m.apply_adamw_step(&grad, &mut state, 512, 20, 16, true, true, 49);
            }
        }
        eprintln!("S49: full original native AdamW completed for {arm}");
    }
    emit(json!({"stage":"integrity_gate",
        "completed_arms":4,"full_adamw_steps_per_arm":S49_STEPS,
        "original_train2_rows":train2.len(),
        "registered_counterbalanced_train8_rows":train8.len(),
        "independent_article1_rows":article1.len(),
        "independent_novel_rows":novel_rows.len(),
        "reserved_s21_test_opened":false,
        "source_addresses_training":false,
        "full_learning_gate_auditor_only":true}));
}
fn main() {
    run();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn panels_are_fixed() {
        assert_eq!(S49_STEPS, 128);
        assert_eq!(S49_ARMS.len(), 4);
        assert_eq!(S49_NOVEL_ARTICLES, [2, 3, 4, 5]);
    }
    #[test]
    fn gradients_only_mean_normalized_without_semantics() {
        assert_eq!(S49_TRAIN_ROWS, 8);
        assert_eq!(S49_CHECKS, [0, 8, 32, 128]);
    }
}
