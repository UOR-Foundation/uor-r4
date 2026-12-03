//! S37 preregistered eight-step native geometric credit-path ablations.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KvReadGrad, KV_KEY_DIM},
    butterfly_rotor::ButterflyLinearGrad,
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
fn ntp_gradient(
    m: &ButterflyV4Model,
    rows: &[&Row],
    exchanged: bool,
    mode: &str,
) -> (ButterflyV4Grad, u64, u64, Vec<Value>) {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    grad.g_kv.as_mut().unwrap().trunk = true;
    let mut loss = 0u64;
    let mut sup = 0u64;
    let mut details = Vec::new();
    for row in rows {
        let target = if exchanged { row.other_id } else { row.gold_id };
        let mut tokens = row.ids.clone();
        tokens.push(target);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let (l, n, ev) = match mode {
            "original_native" => {
                let (l, n) = m
                    .accumulate_sequence_grad(&tokens, &mask, &mut grad)
                    .unwrap();
                (l, n, None)
            }
            "read_only" | "copy_only" | "combined" => {
                let c = match mode {
                    "read_only" => PredictionCreditMode::ReadOnly,
                    "copy_only" => PredictionCreditMode::CopyOnly,
                    _ => PredictionCreditMode::Combined,
                };
                let (l, n, ev) = m
                    .accumulate_sequence_grad_credit_mode_with_evidence(
                        &tokens, &mask, &mut grad, c,
                    )
                    .unwrap();
                (
                    l,
                    n,
                    Some(json!({"visible":ev.visible,"off_support":ev.off_support,
                    "read_nonzero":ev.read_nonzero,"copy_nonzero":ev.copy_nonzero,
                    "centered_nonzero":ev.centered_nonzero})),
                )
            }
            _ => panic!("unknown registered credit mode"),
        };
        assert_eq!(n, 1, "fixed target-only supervision");
        loss += l;
        sup += n;
        details.push(json!({"target":target,"row":row.context(),
            "candidate_evidence":ev,"loss":l,"supervised_tokens":n}));
    }
    (grad, loss, sup, details)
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

fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S37 TOKENIZER FROZEN_CHECKPOINT");
    let tok_bytes = fs::read(&args[1]).unwrap();
    let model_bytes = fs::read(&args[2]).unwrap();
    const TOKENIZER_HASH: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    const MODEL_HASH: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    assert_eq!(sha(&tok_bytes), TOKENIZER_HASH);
    assert_eq!(sha(&model_bytes), MODEL_HASH);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let orig = ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&orig.to_bytes()), MODEL_HASH);
    let corpus = corpus(&tokenizer);
    let train = corpus
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect::<Vec<_>>();
    assert_eq!(train.len(), 2);
    let original_geometry = weight_hash(&orig);
    emit(
        json!({"schema":"ncq001s37/credit-ablation/1","stage":"inputs",
      "frozen_checkpoint_sha256":MODEL_HASH,"tokenizer_sha256":TOKENIZER_HASH,
      "original_geometry_sha256":original_geometry,"original_s21_test_opened":false,
      "train_examples":2,"evaluation_exposed_prompts":16,"optimizer_steps":8,
      "lr_q8":512,"wd_shift":20,"eps":16,"seed":37,"sparse_skip":true,
      "learn_pkm_keys":true,"original_forward_unchanged":true,
      "source_oracle_used_for_training":false,
      "candidate_surrogate_upscale_q12":uor_r4_native_vector::prediction_competition::PREDICTION_COMPETITION_UPSCALE_Q12}),
    );
    let base = ButterflyV4Prepared::from_model(&orig).unwrap();
    for row in &corpus {
        emit(replay_report("replay", "frozen", &base, row));
    }
    eprintln!("S37 baseline replay complete");
    // In each arm a fresh original model and fresh AdamW moments. 8 actual
    // consecutive optimizer updates on the same two supervised next-token targets.
    for (arm, mode, exchanged, enabled) in [
        ("read_only", "read_only", false, true),
        ("copy_only", "copy_only", false, true),
        ("combined", "combined", false, true),
        ("original_native", "original_native", false, true),
        ("combined_exchanged", "combined", true, true),
        ("zero_gradient_adamw", "combined", false, false),
    ] {
        let mut model = orig.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&model);
        for step in 1..=8 {
            let (gradient, loss, supervised, details) = if enabled {
                ntp_gradient(&model, &train, exchanged, mode)
            } else {
                let mut g = ButterflyV4Grad::zeros_for(&model);
                g.g_kv.as_mut().unwrap().trunk = true;
                (g, 0u64, 0u64, Vec::new())
            };
            assert_eq!(supervised, if enabled { 2 } else { 0 });
            let flat = combine(gradient.g_kv.as_ref().unwrap());
            let geometry_before = weight_hash(&model);
            emit(
                json!({"stage":"train_gradient","arm":arm,"credit_mode":mode,
                "step":step,"exchanged_answer":exchanged,"enabled":enabled,
                "loss_sum":loss,"supervised_tokens":supervised,
                "wq_wk_nonzero":flat.iter().filter(|&&x|x!=0).count(),
                "wq_wk_gradient_sha256":flat_hash(&flat),
                "geometry_before_sha256":geometry_before,"details":details}),
            );
            model.apply_adamw_step(&gradient, &mut adam, 512, 20, 16, true, true, 37);
            emit(json!({"stage":"optimizer","arm":arm,"step":step,
                "geometry_before_sha256":geometry_before,
                "geometry_after_sha256":weight_hash(&model),
                "native_full_adamw":true,"zero_gradient_optimizer":!enabled}));
            let prep = ButterflyV4Prepared::from_model(&model).unwrap();
            for row in &corpus {
                emit(replay_report_step("replay", arm, step, &prep, row));
            }
            eprintln!(
                "S37 arm={arm} step={step} loss={loss} geometry={}",
                &weight_hash(&model)[..12]
            );
        }
    }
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
    fn original_roster_has_registered_pairs() {
        assert_eq!(ARTICLES, 7);
        assert_eq!(ACTORS[0], "Adela");
        assert_eq!(ACTORS[1], "Annika");
        assert_eq!(VALUES[0], "arrow");
        assert_eq!(VALUES[1], "balloon");
    }
}
