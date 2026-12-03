//! S42 preregistered original NTP objective-aligned sparse support experiment.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KvReadGrad, KV_KEY_DIM},
    butterfly_rotor::{ButterflyLinearGrad, ACT_CLAMP},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
        ButterflyV4Session, V4ResearchNativeProbe,
    },
    prediction_competition::{PredictionCompetitionEvidence, PredictionCreditMode},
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
const LOCAL_KEY_DELTA: i64 = 8192;
const MAX_BOUNDARY_KEY_DELTA: i64 = 1 << 20;
const BOUNDARY_PADDING_SCORE: i64 = 512;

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
fn prefix_session(m: &ButterflyV4Model, row: &Row) -> ButterflyV4Session {
    let mut session = m.new_session();
    assert!(row.ids.len() > 1);
    for &token in &row.ids[..row.ids.len() - 1] {
        m.step(token, &mut session).unwrap();
    }
    session
}
fn key_delta_step(session: &mut ButterflyV4Session, entry: usize, d: usize, delta: i64) {
    let next = session.kv_mem.keys.len();
    let target = if entry < next {
        &mut session.kv_mem.keys[entry][d]
    } else if entry == next {
        &mut session
            .kv_mem
            .prev_key
            .as_mut()
            .expect("causal final query current pending key")[d]
    } else {
        panic!("invalid original causal KV index")
    };
    *target =
        (i64::from(*target) + delta).clamp(-i64::from(ACT_CLAMP), i64::from(ACT_CLAMP)) as i32;
}
fn boundary_key_delta(score: i32, cutoff: i32, q: i32) -> i64 {
    let distance = (i64::from(score) - i64::from(cutoff)).abs() + BOUNDARY_PADDING_SCORE;
    let denom = i64::from(q).abs().max(1);
    ((distance.saturating_mul(1i64 << 18) + denom - 1) / denom).clamp(1, MAX_BOUNDARY_KEY_DELTA)
}
fn original_score(probe: &V4ResearchNativeProbe, entry: usize) -> i32 {
    probe
        .head0_scores
        .iter()
        .find(|(e, _)| *e == entry)
        .unwrap()
        .1
}
fn intervention(
    m: &ButterflyV4Model,
    session: &ButterflyV4Session,
    query: u16,
    target: u16,
    entry: usize,
    coordinate: usize,
    key_amount: i64,
    sign: i64,
) -> V4ResearchNativeProbe {
    let mut test = session.clone();
    key_delta_step(&mut test, entry, coordinate, key_amount * sign);
    m.research_native_target_loss_probe(query, target, &mut test)
        .unwrap()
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
fn geometric_grad_only(
    m: &ButterflyV4Model,
    grad: &ButterflyV4Grad,
    reverse: bool,
) -> ButterflyV4Grad {
    let mut isolated = ButterflyV4Grad::zeros_for(m);
    let source = grad.g_kv.as_ref().unwrap();
    let target = isolated.g_kv.as_mut().unwrap();
    target.wq = source.wq.clone();
    target.wk = source.wk.clone();
    if reverse {
        for l in [&mut target.wq, &mut target.wk] {
            for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
                for x in v.iter_mut() {
                    *x = -*x;
                }
            }
        }
    }
    isolated
}
fn evaluate_model(m: &ButterflyV4Model, rows: &[Row], stage: &str, arm: &str, step: usize) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    for (ri, row) in rows.iter().enumerate() {
        let native_loss = original_ntp_loss(m, row, row.gold_id);
        let mut r = replay_report_step(stage, arm, step, &prep, row);
        r["row_id"] = json!(ri);
        r["real_ntp_loss"] = json!(native_loss);
        emit(r);
    }
}
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S42 FROZEN_CHECKPOINT TOKENIZER");
    let model_bytes = fs::read(&args[1]).unwrap();
    let tok_bytes = fs::read(&args[2]).unwrap();
    const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&model_bytes), M_SHA, "frozen checkpoint");
    assert_eq!(sha(&tok_bytes), T_SHA, "frozen tokenizer");
    let orig = ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&orig.to_bytes()), M_SHA, "lossless original model");
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let rows = corpus(&tokenizer);
    assert_eq!(rows.len(), 16);
    emit(
        json!({"stage":"inputs","schema":"ncq001s42/support-objective/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_s21_test_opened":false,"original_sparse_forward_unchanged":true,
        "source_addresses_used_for_training":false,
        "evaluation_historically_exposed":true,"rows":16,"target_labels":["correct","exchanged"],
        "credit_modes":MODES,"key_scales":["local","boundary"],
        "small_key_step":LOCAL_KEY_DELTA,
        "boundary_padding_score":BOUNDARY_PADDING_SCORE,
        "boundary_key_step_cap":MAX_BOUNDARY_KEY_DELTA,
        "key_probe_signs":[-1,1],
        "train_examples":2,"optimizer_steps":4,
        "optimizer_lr_q8":512,"optimizer_wd_shift":20,"optimizer_eps":16,
        "optimizer_seed":42}),
    );
    let mut parity = 0usize;
    let mut interventions = 0usize;
    for (row_id, row) in rows.iter().enumerate() {
        let before = prefix_session(&orig, row);
        let query = *row.ids.last().unwrap();
        for (label, target) in [("correct", row.gold_id), ("exchanged", row.other_id)] {
            let mut base_state = before.clone();
            let base = orig
                .research_native_target_loss_probe(query, target, &mut base_state)
                .unwrap();
            let native = original_ntp_loss(&orig, row, target);
            assert_eq!(base.loss, native, "S42 exact loss/score parity");
            parity += 1;
            let mut credits: Vec<(String, PredictionCompetitionEvidence, usize, String)> =
                Vec::new();
            for mode in MODES {
                let mut tokens = row.ids.clone();
                tokens.push(target);
                let mut mask = vec![0u8; tokens.len()];
                *mask.last_mut().unwrap() = 1;
                let mut grad = ButterflyV4Grad::zeros_for(&orig);
                grad.g_kv.as_mut().unwrap().trunk = true;
                let md = match mode {
                    "read_only" => PredictionCreditMode::ReadOnly,
                    "copy_only" => PredictionCreditMode::CopyOnly,
                    _ => PredictionCreditMode::Combined,
                };
                let (l, n, ev) = orig
                    .accumulate_sequence_grad_credit_mode_with_evidence(
                        &tokens, &mask, &mut grad, md,
                    )
                    .unwrap();
                assert_eq!(l, native);
                assert_eq!(n, 1);
                let flat = combine(grad.g_kv.as_ref().unwrap());
                let nz = flat.iter().filter(|&&x| x != 0).count();
                emit(json!({"stage":"gradient","row_id":row_id,"label":label,
                    "mode":mode,"original_native_loss":l,"supervised_tokens":n,
                    "visible":ev.visible,"off_support":ev.off_support,
                    "read_nonzero":ev.read_nonzero,"copy_nonzero":ev.copy_nonzero,
                    "centered_nonzero":ev.centered_nonzero,
                    "wq_wk_nonzero":nz,"gradient_sha256":flat_hash(&flat)}));
                credits.push((mode.to_owned(), ev, nz, flat_hash(&flat)));
            }
            let cutoff = base
                .head0_picked
                .last()
                .map(|&e| original_score(&base, e))
                .expect("nonempty native top8");
            let (coord, &q) = base
                .query_head0
                .iter()
                .enumerate()
                .max_by_key(|(_, v)| i64::from(**v).abs())
                .unwrap();
            assert_ne!(q, 0, "nonzero original head0 query");
            let coordinate_sign = i64::from(q).signum();
            let causal_entries = base.head0_scores.len();
            let off_support = base
                .head0_scores
                .iter()
                .filter(|(e, _)| !base.head0_picked.contains(e))
                .count();
            emit(json!({"stage":"loss_parity","row_id":row_id,"label":label,
                "row":row.context(),"query_token":query,"target_token":target,
                "probe_loss":base.loss,"native_original_loss":native,
                "coarse_loss":base.coarse_loss,"fine_loss":base.fine_loss,
                "visible_candidates":causal_entries,"off_support":off_support,
                "head0_top8":base.head0_picked,
                "positive_support":base.head0_positive,
                "query_max_coord":coord,"query_coord_value":q,
                "cutoff_score":cutoff,"exact_loss_parity":true}));
            for (entry, score) in &base.head0_scores {
                let e = *entry;
                let base_selected = base.head0_picked.contains(&e);
                let base_positive = base.head0_positive.contains(&e);
                let boundary = boundary_key_delta(*score, cutoff, q);
                let mut probe_results = BTreeMap::new();
                for (scale, amount) in [("local", LOCAL_KEY_DELTA), ("boundary", boundary)] {
                    let plus = intervention(
                        &orig,
                        &before,
                        query,
                        target,
                        e,
                        coord,
                        amount,
                        coordinate_sign,
                    );
                    let minus = intervention(
                        &orig,
                        &before,
                        query,
                        target,
                        e,
                        coord,
                        amount,
                        -coordinate_sign,
                    );
                    assert_eq!(plus.head0_scores.len(), base.head0_scores.len());
                    assert_eq!(minus.head0_scores.len(), base.head0_scores.len());
                    let sp = original_score(&plus, e);
                    let sm = original_score(&minus, e);
                    let fp = i128::from(plus.loss) - i128::from(minus.loss);
                    let cross_plus = plus.head0_picked.contains(&e) != base_selected;
                    let cross_minus = minus.head0_picked.contains(&e) != base_selected;
                    probe_results.insert(scale.to_owned(),json!({
                        "requested_key_step":amount,"actual_score_plus":sp,
                        "actual_score_minus":sm,"loss_plus":plus.loss,
                        "loss_minus":minus.loss,"loss_difference":fp.to_string(),
                        "plus_selected":plus.head0_picked.contains(&e),
                        "minus_selected":minus.head0_picked.contains(&e),
                        "plus_positive":plus.head0_positive.contains(&e),
                        "minus_positive":minus.head0_positive.contains(&e),
                        "selection_crossed":cross_plus||cross_minus,
                        "positive_support_changed":(plus.head0_positive.contains(&e)!=base_positive)
                            || (minus.head0_positive.contains(&e)!=base_positive)
                    }));
                }
                let mut adjoints = BTreeMap::new();
                for (mode, ev, _, _) in &credits {
                    let c = ev
                        .candidates
                        .iter()
                        .find(|c| c.head == 0 && c.entry == e)
                        .expect("each original visible candidate is credited");
                    assert_eq!(c.selected, base_selected);
                    adjoints.insert(
                        mode.to_owned(),
                        json!({
                            "read":c.read,"copy":c.copy,"centered":c.centered,
                            "selected":c.selected
                        }),
                    );
                }
                emit(json!({"stage":"key_intervention","row_id":row_id,
                    "label":label,"entry":e,"base_score":score,"base_loss":native,
                    "selected":base_selected,"positive_sparse_support":base_positive,
                    "head0_cutoff_score":cutoff,"query_max_coordinate":coord,
                    "query_coordinate_sign":coordinate_sign,"boundary_key_step_capped":boundary==MAX_BOUNDARY_KEY_DELTA,
                    "scales":probe_results,"credit":adjoints}));
                interventions += 1;
            }
        }
        eprintln!("S42: key interventions complete for exposed row {row_id}");
    }
    emit(
        json!({"stage":"intervention_gate","loss_parity_cases":parity,
        "causal_candidate_label_cases":interventions,
        "baseline_exact_loss_parity":parity==32,
        "zero_source_oracle":true,"original_s21_test_opened":false}),
    );
    evaluate_model(&orig, &rows, "model_replay", "frozen", 0);
    let train = rows
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    assert_eq!(train.len(), 2);
    // Twelve registered modes/labels/sign controls, plus exact native zero-gradient AdamW.
    for mode in MODES {
        for (label, exchanged) in [("correct", false), ("exchanged", true)] {
            for direction in ["descent", "reverse"] {
                let arm = format!("{mode}_{label}_{direction}");
                let mut model = orig.clone();
                let mut adam = ButterflyV4AdamState::zeros_for(&model);
                for step in 1..=4 {
                    let (full, loss, count) =
                        original_gradient_for_two(&model, &train, exchanged, mode);
                    assert_eq!(count, 2);
                    let flat = combine(full.g_kv.as_ref().unwrap());
                    let moved_grad = geometric_grad_only(&model, &full, direction == "reverse");
                    let old_hash = weight_hash(&model);
                    model.apply_adamw_step(&moved_grad, &mut adam, 512, 20, 16, true, true, 42);
                    emit(
                        json!({"stage":"optimizer_step","arm":arm,"step":step,"mode":mode,
                        "label":label,"direction":direction,"train_loss_before":loss,
                        "supervised_tokens":count,"wq_wk_gradient_nonzero":flat.iter().filter(|&&x|x!=0).count(),
                        "wq_wk_gradient_sha256":flat_hash(&flat),
                        "geometry_before_sha256":old_hash,
                        "geometry_after_sha256":weight_hash(&model),
                        "all_non_wq_wk_gradients_zero":true}),
                    );
                    if step == 1 || step == 4 {
                        evaluate_model(&model, &rows, "model_replay", &arm, step);
                    }
                }
                eprintln!("S42: WQ/WK-only optimizer arm {arm} complete");
            }
        }
    }
    {
        let arm = "zero_gradient_adamw";
        let mut model = orig.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&model);
        for step in 1..=4 {
            let g = ButterflyV4Grad::zeros_for(&model);
            model.apply_adamw_step(&g, &mut adam, 512, 20, 16, true, true, 42);
            emit(json!({"stage":"optimizer_step","arm":arm,"step":step,
                "mode":"zero","label":"none","direction":"zero",
                "supervised_tokens":0,"train_loss_before":0,
                "wq_wk_gradient_nonzero":0,"all_non_wq_wk_gradients_zero":true,
                "geometry_after_sha256":weight_hash(&model)}));
            if step == 1 || step == 4 {
                evaluate_model(&model, &rows, "model_replay", arm, step);
            }
        }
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
    fn boundary_key_delta_uses_only_current_score_and_query() {
        assert_eq!(boundary_key_delta(100, 100, 1 << 18), 512);
        assert_eq!(boundary_key_delta(100, 200, 1 << 18), 612);
        assert_eq!(boundary_key_delta(100, 200, 0), MAX_BOUNDARY_KEY_DELTA);
    }
    #[test]
    fn symmetric_key_step_uses_signed_arithmetic() {
        assert_eq!(LOCAL_KEY_DELTA, 8192);
        assert_eq!((-(1i64 << 18)).signum(), -1);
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
