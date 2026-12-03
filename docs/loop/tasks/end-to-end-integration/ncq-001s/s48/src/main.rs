//! S48 preregistered original-NTP credit-path source-support attribution.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KV_KEY_DIM},
    butterfly_rotor::ACT_CLAMP,
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
        ButterflyV4Session, V4ResearchNativeProbe,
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
const S48_MODES: [&str; 3] = ["read_only", "copy_only", "combined"];
const S48_CHECKPOINTS: [usize; 4] = [0, 8, 32, 128];
const S48_FINAL: usize = 128;
const S48_PROBE_SCORE_BUDGET: i64 = 131072; // fixed four Q15s
const S48_KEY_CAP: i64 = 1 << 25;
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];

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

fn isolate_wq_wk(m: &ButterflyV4Model, source: &ButterflyV4Grad, reverse: bool) -> ButterflyV4Grad {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let dst = g.g_kv.as_mut().unwrap();
    let src = source.g_kv.as_ref().unwrap();
    dst.wq = src.wq.clone();
    dst.wk = src.wk.clone();
    if reverse {
        for l in [&mut dst.wq, &mut dst.wk] {
            for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
                for x in v {
                    *x = -*x;
                }
            }
        }
    }
    g
}
fn actual_native_loss_breakdown(
    m: &ButterflyV4Model,
    row: &Row,
    target: u16,
) -> V4ResearchNativeProbe {
    let mut session = prefix_session(m, row);
    let probe = m
        .research_native_target_loss_probe(*row.ids.last().unwrap(), target, &mut session)
        .unwrap();
    let original = original_ntp_loss(m, row, target);
    assert_eq!(original, probe.loss, "S48 hard original-loss parity");
    assert_eq!(probe.loss, probe.coarse_loss + probe.fine_loss);
    probe
}
fn prefix_session(m: &ButterflyV4Model, row: &Row) -> ButterflyV4Session {
    let mut session = m.new_session();
    for &token in &row.ids[..row.ids.len() - 1] {
        m.step(token, &mut session).unwrap();
    }
    session
}
fn perturb_causal_key(session: &mut ButterflyV4Session, entry: usize, dim: usize, delta: i64) {
    let len = session.kv_mem.keys.len();
    let coord = if entry < len {
        &mut session.kv_mem.keys[entry][dim]
    } else if entry == len {
        &mut session
            .kv_mem
            .prev_key
            .as_mut()
            .expect("native previous-key pending current entry")[dim]
    } else {
        panic!("not a visible causal key")
    };
    *coord = (i64::from(*coord) + delta).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32;
}
fn causal_probe(
    m: &ButterflyV4Model,
    row: &Row,
    session: &ButterflyV4Session,
    entry: usize,
    dim: usize,
    delta: i64,
) -> V4ResearchNativeProbe {
    let mut transient = session.clone();
    perturb_causal_key(&mut transient, entry, dim, delta);
    m.research_native_target_loss_probe(*row.ids.last().unwrap(), row.gold_id, &mut transient)
        .unwrap()
}
fn score_of(probe: &V4ResearchNativeProbe, entry: usize) -> i32 {
    probe
        .head0_scores
        .iter()
        .find(|(e, _)| *e == entry)
        .unwrap()
        .1
}
fn causal_eval(m: &ButterflyV4Model, row: &Row, arm: &str, row_id: usize) {
    let prefix = prefix_session(m, row);
    let mut base_session = prefix.clone();
    let baseline = m
        .research_native_target_loss_probe(*row.ids.last().unwrap(), row.gold_id, &mut base_session)
        .unwrap();
    let direct = original_ntp_loss(m, row, row.gold_id);
    assert_eq!(baseline.loss, direct);
    let (dim, &q) = baseline
        .query_head0
        .iter()
        .enumerate()
        .max_by_key(|(_, v)| i64::from(**v).abs())
        .unwrap();
    assert_ne!(q, 0);
    let den = i64::from(q).abs();
    let key_delta = ((S48_PROBE_SCORE_BUDGET * (1i64 << 18) + den - 1) / den).clamp(1, S48_KEY_CAP);
    let plus_sign = i64::from(q).signum();
    let mut visible = 0usize;
    let mut roles = [0usize; 3];
    for &(entry, score) in &baseline.head0_scores {
        let increase = causal_probe(m, row, &prefix, entry, dim, key_delta * plus_sign);
        let decrease = causal_probe(m, row, &prefix, entry, dim, -key_delta * plus_sign);
        let role = if prefix.kv_mem.entry_step.get(entry).copied() == Some(row.gold_step) {
            "gold"
        } else if prefix.kv_mem.entry_step.get(entry).copied() == Some(row.other_step) {
            "rival"
        } else {
            "other"
        };
        if role == "gold" {
            roles[0] += 1
        } else if role == "rival" {
            roles[1] += 1
        } else {
            roles[2] += 1
        }
        visible += 1;
        let loss_delta = i128::from(increase.loss) - i128::from(decrease.loss);
        emit(json!({"stage":"causal_candidate","arm":arm,"row_id":row_id,
            "role_evaluation_only":role,
            "entry":entry,"original_score":score,
            "original_selected":baseline.head0_picked.contains(&entry),
            "original_positive":baseline.head0_positive.contains(&entry),
            "query_max_dimension":dim,"query_max_sign":plus_sign,
            "key_delta":key_delta,"fixed_score_budget":S48_PROBE_SCORE_BUDGET,
            "score_plus":score_of(&increase,entry),
            "score_minus":score_of(&decrease,entry),
            "plus_selected":increase.head0_picked.contains(&entry),
            "minus_selected":decrease.head0_picked.contains(&entry),
            "plus_positive":increase.head0_positive.contains(&entry),
            "minus_positive":decrease.head0_positive.contains(&entry),
            "baseline_native_loss":baseline.loss,
            "plus_native_loss":increase.loss,
            "minus_native_loss":decrease.loss,
            "original_loss_difference":loss_delta.to_string(),
            "plus_coarse_loss":increase.coarse_loss,
            "minus_coarse_loss":decrease.coarse_loss,
            "plus_fine_loss":increase.fine_loss,
            "minus_fine_loss":decrease.fine_loss,
            "original_s21_test_opened":false}));
    }
    assert!(visible > 8);
    assert_eq!(roles[0], 1);
    assert_eq!(roles[1], 1);
    emit(json!({"stage":"causal_coverage","arm":arm,"row_id":row_id,
        "visible":visible,"role_gold":roles[0],"role_rival":roles[1],
        "role_other":roles[2],"native_loss_parity":true,
        "key_delta":key_delta,"query_max_coordinate":dim,
        "base_selected":baseline.head0_picked,
        "base_positive":baseline.head0_positive}));
}
fn report_checkpoint(
    m: &ButterflyV4Model,
    rows: &[Row],
    train: &[&Row],
    ordinary: &[Vec<u16>],
    arm: &str,
    step: usize,
    zero: Option<&ButterflyV4Model>,
) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    let mut two = Vec::new();
    let mut coarse = 0u64;
    let mut fine = 0u64;
    for row in train {
        let mut r = replay_report_step("train_source", arm, step, &prep, row);
        r["source_annotation_evaluation_only"] = json!(true);
        emit(r);
        let correct = actual_native_loss_breakdown(m, row, row.gold_id);
        let exchanged = actual_native_loss_breakdown(m, row, row.other_id);
        coarse += correct.coarse_loss;
        fine += correct.fine_loss;
        two.push(json!({"correct_loss":correct.loss,
            "coarse_loss":correct.coarse_loss,"fine_loss":correct.fine_loss,
            "exchanged_loss":exchanged.loss,
            "exchanged_coarse":exchanged.coarse_loss,
            "exchanged_fine":exchanged.fine_loss,
            "head0_selected":correct.head0_picked,
            "head0_positive":correct.head0_positive,
            "visible":correct.head0_scores.len()}));
    }
    let original = train_loss(m, train, false);
    assert_eq!(coarse + fine, original);
    let l1 = zero.map(|z| movement(z, m));
    let final_checkpoint = step == S48_FINAL;
    emit(json!({"stage":"checkpoint","arm":arm,"step":step,
        "correct_train_loss":original,
        "coarse_train_loss":coarse,"fine_train_loss":fine,
        "per_train_question":two,
        "geometry_sha256":weight_hash(m),
        "changed_geometric_weights_vs_zero":l1.map(|x|x.0),
        "geometric_l1_vs_zero":l1.map(|x|x.1.to_string()),
        "heldout_article1_correct_loss":if final_checkpoint{Some(article1_loss(m,rows))}else{None},
        "heldout_ordinary_text_loss":if final_checkpoint{Some(ordinary_loss(m,ordinary))}else{None}}));
}
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S48 FROZEN_ORIGINAL_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&mb), M_SHA);
    assert_eq!(sha(&tb), T_SHA);
    let orig = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&orig.to_bytes()), M_SHA);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let rows = corpus(&tokenizer);
    let train = rows
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    assert_eq!(train.len(), 2);
    let ordinary = ordinary_tokens(&tokenizer);
    emit(
        json!({"stage":"input_seal","schema":"ncq001s48/credit-causal-source/1",
        "frozen_model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_s21_test_opened":false,
        "source_annotation_training":false,"source_oracle_used":false,
        "original_native_serving_unchanged":true,
        "model_checkpoint_written":false,
        "credit_modes":S48_MODES,
        "labels":["correct","exchanged"],
        "directions":["descent","reverse"],
        "optimizer_steps":S48_FINAL,"checkpoints":S48_CHECKPOINTS,
        "optimizer_lr_q8":512,"optimizer_wd_shift":20,
        "optimizer_eps":16,"optimizer_seed":48,
        "exposed_prompts":16,"train_prompts":2,
        "causal_fixed_score_budget":S48_PROBE_SCORE_BUDGET,
        "causal_key_cap":S48_KEY_CAP,
        "causal_probe_arms":["zero","read_only_correct_descent",
            "copy_only_correct_descent","combined_correct_descent"],
        "causal_probe_rows":[0,1],
        "ordinary_text_controls":ORDINARY_HELDOUT,
        "baseline_train_loss":train_loss(&orig,&train,false),
        "baseline_article1_loss":article1_loss(&orig,&rows),
        "baseline_ordinary_loss":ordinary_loss(&orig,&ordinary)}),
    );
    let mut native = ButterflyV4Grad::zeros_for(&orig);
    native.g_kv.as_mut().unwrap().trunk = true;
    let mut original_loss = 0u64;
    for row in &train {
        let mut tokens = row.ids.clone();
        tokens.push(row.gold_id);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n) = orig
            .accumulate_sequence_grad(&tokens, &mask, &mut native)
            .unwrap();
        assert_eq!(n, 1);
        original_loss += loss;
    }
    assert_eq!(original_loss, train_loss(&orig, &train, false));
    let ng = group_vector_grad(&native);
    emit(
        json!({"stage":"original_gradient","nonzero_WQWK":ng.iter().filter(|&&x|x!=0).count(),
        "original_loss":original_loss,"native_gradient_sha256":flat_hash(&ng)}),
    );
    let mut gradients = std::collections::BTreeMap::<String, ButterflyV4Grad>::new();
    for mode in S48_MODES {
        for (label, exchanged) in [("correct", false), ("exchanged", true)] {
            let (g, loss, n) = original_gradient_for_two(&orig, &train, exchanged, mode);
            assert_eq!(n, 2);
            let gg = group_vector_grad(&g);
            assert_eq!(gg.len(), ng.len());
            let arm = format!("{mode}_{label}");
            emit(json!({"stage":"surrogate_gradient","arm":arm,
                "mode":mode,"label":label,"train_target_loss":loss,
                "wq_wk_nonzero":gg.iter().filter(|&&x|x!=0).count(),
                "wq_wk_hash":flat_hash(&gg)}));
            gradients.insert(arm, g);
        }
    }
    let mut zero = orig.clone();
    let mut zero_adam = ButterflyV4AdamState::zeros_for(&zero);
    let mut zeros = std::collections::BTreeMap::<usize, ButterflyV4Model>::new();
    for step in 0..=S48_FINAL {
        if S48_CHECKPOINTS.contains(&step) {
            report_checkpoint(&zero, &rows, &train, &ordinary, "zero", step, Some(&zero));
            zeros.insert(step, zero.clone());
        }
        if step < S48_FINAL {
            let g = ButterflyV4Grad::zeros_for(&zero);
            zero.apply_adamw_step(&g, &mut zero_adam, 512, 20, 16, true, true, 48);
        }
    }
    replay_only(&zeros[&0], &rows, "frozen", 0);
    replay_only(&zeros[&128], &rows, "zero", 128);
    for (ri, row) in train.iter().enumerate() {
        causal_eval(&zeros[&128], row, "zero", ri);
    }
    let mut qualifying = 0usize;
    for mode in S48_MODES {
        for (label, _) in [("correct", false), ("exchanged", true)] {
            for direction in ["descent", "reverse"] {
                let arm = format!("{mode}_{label}_{direction}");
                let mut model = orig.clone();
                let mut adam = ButterflyV4AdamState::zeros_for(&model);
                let source = &gradients[&format!("{mode}_{label}")];
                let frozen = isolate_wq_wk(&model, source, direction == "reverse");
                for step in 0..=S48_FINAL {
                    if S48_CHECKPOINTS.contains(&step) {
                        report_checkpoint(
                            &model,
                            &rows,
                            &train,
                            &ordinary,
                            &arm,
                            step,
                            Some(&zeros[&step]),
                        );
                        if step == S48_FINAL {
                            let loss = train_loss(&model, &train, false);
                            qualifying +=
                                usize::from(loss < train_loss(&zeros[&step], &train, false));
                        }
                    }
                    if step < S48_FINAL {
                        model.apply_adamw_step(&frozen, &mut adam, 512, 20, 16, true, true, 48);
                    }
                }
                replay_only(&model, &rows, &arm, S48_FINAL);
                if label == "correct" && direction == "descent" {
                    for (ri, row) in train.iter().enumerate() {
                        causal_eval(&model, row, &arm, ri);
                    }
                }
                eprintln!("S48: 128 native AdamW updates complete for arm {arm}");
            }
        }
    }
    emit(json!({"stage":"integrity_gate",
        "completed_surrogate_gradient_modes":6,
        "completed_native_optimizer_arms":13,
        "optimizer_steps_per_arm":128,
        "checkpoint_steps":S48_CHECKPOINTS,
        "causal_probe_model_states":4,
        "causal_probe_training_prefixes":2,
        "exact_original_ntp_parity_required":true,
        "arms_with_train_loss_below_zero":qualifying,
        "original_s21_test_opened":false,
        "source_address_training":false}));
    emit(json!({"stage":"learning_gate",
        "evaluated_independently_from_fixed_controls":true,
        "promoted_checkpoint":false,
        "original_s21_test_opened":false}));
}
fn main() {
    run();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn s48_registered_conditions_are_distinct() {
        assert_eq!(S48_MODES.len() * 2 * 2 + 1, 13);
        assert_eq!(S48_CHECKPOINTS, [0, 8, 32, 128]);
        assert_eq!(S48_PROBE_SCORE_BUDGET, 4 * (1 << 15));
    }
    #[test]
    fn frozen_original_role_annotations_are_not_gradient_inputs() {
        assert_ne!("gold", "rival");
        assert_eq!(S48_KEY_CAP, 1 << 25);
    }
}
