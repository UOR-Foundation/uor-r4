//! S35 registered real native autoregressive next-token gradient audit.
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
    source_credit::{project_source_credit, source_credit},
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
fn kv_grads(g: &KvReadGrad) -> Value {
    let mut all_copy = g.copy_w.clone();
    all_copy.extend(&g.copy_b);
    for z in &g.copy_w_x {
        all_copy.extend(z)
    }
    for z in &g.copy_b_x {
        all_copy.extend(z)
    }
    json!({"wq":norms(&grad_words(&g.wq)),"wk":norms(&grad_words(&g.wk)),
           "wv":norms(&grad_words(&g.wv)),"copy":norms(&all_copy),
           "norm":norms(&g.norm),"o_gain":norms(&g.o_gain),"trunk_enabled":g.trunk})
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
    rank: usize,
    picked: bool,
    sparse_positive: bool,
    predicted: u16,
    source_key_lag: bool,
    mem: uor_r4_native_vector::butterfly_kvread::KvMemory,
    history: Vec<uor_r4_native_vector::butterfly_kvread::KvStepCache>,
    gold_entry: usize,
    other_entry: usize,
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
        rank,
        picked,
        sparse_positive,
        predicted,
        source_key_lag: keylag,
        mem: sess.kv_mem,
        history,
        gold_entry,
        other_entry,
    }
}
fn source_oracle(m: &ButterflyV4Model, row: &Row, swap: bool) -> (KvReadGrad, Value) {
    let prep = ButterflyV4Prepared::from_model(m).unwrap();
    let r = replay(&prep, row);
    let target = if swap { r.other_entry } else { r.gold_entry };
    let mut entries = [r.gold_entry, r.other_entry];
    entries.sort_unstable();
    let last = r.history.last().unwrap();
    let credit = source_credit(&r.mem, last, target, &entries).unwrap();
    let kv = m.kv.as_ref().unwrap();
    let mut grad = KvReadGrad::zeros_for(kv);
    project_source_credit(
        kv,
        &credit,
        last,
        &r.history[credit.gold_key_step],
        &r.history[credit.rival_key_step],
        &mut grad,
    )
    .unwrap();
    let geo = kv_grads(&grad);
    (
        grad,
        json!({"source_oracle_only":true,"exchanged_target":swap,
                "hinge_loss":credit.loss,"gold_source_entry":credit.gold_entry,
                "rival_source_entry":credit.rival_entry,
                "source_key_lag":true,"geometric_grad":geo}),
    )
}
fn ntp_gradient(
    m: &ButterflyV4Model,
    rows: &[&Row],
    exchanged: bool,
    enabled: bool,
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
        if enabled {
            *mask.last_mut().unwrap() = 1;
        }
        assert_eq!(
            mask.iter().map(|&v| usize::from(v)).sum::<usize>(),
            usize::from(enabled)
        );
        let (l, n) = m
            .accumulate_sequence_grad(&tokens, &mask, &mut grad)
            .unwrap();
        assert_eq!(n, u64::from(enabled), "exact next-token target mask");
        loss = loss.saturating_add(l);
        sup += n;
        details.push(json!({"row":row.context(),"target_token":target,
            "is_original_correct_answer":!exchanged,"mask_supervised_last_only":enabled,
            "native_ntp_loss":l,"native_supervised_tokens":n,"sequence_len":tokens.len()}));
    }
    (grad, loss, sup, details)
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "usage: S35 PINNED_TOKENIZER PINNED_V4_MODEL");
    let tok_bytes = fs::read(&args[1]).unwrap();
    let mbytes = fs::read(&args[2]).unwrap();
    assert_eq!(
        sha(&tok_bytes),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        sha(&mbytes),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let orig = ButterflyV4Model::from_bytes(&mbytes).unwrap();
    let rows = corpus(&tok);
    let train: Vec<_> = rows
        .iter()
        .filter(|r| r.article == 0 && !r.reverse && !r.swap)
        .collect();
    assert_eq!(train.len(), 2);
    let baseline_sha = sha(&orig.to_bytes());
    assert_eq!(
        baseline_sha,
        sha(&mbytes),
        "lossless initial native checkpoint model"
    );
    let baseline_geom = weight_hash(&orig);
    let eval_rows = rows.iter().collect::<Vec<_>>();
    let mut reports = Vec::new();
    let original_prep = ButterflyV4Prepared::from_model(&orig).unwrap();
    for row in &eval_rows {
        let r = replay(&original_prep, row);
        reports.push(
            json!({"stage":"baseline","arm":"frozen","row":row.context(),
            "gold_source_score":r.score_gold,"other_source_score":r.score_other,
            "gold_minus_rival":i64::from(r.score_gold)-i64::from(r.score_other),
            "full_first_head_gold_rank":r.rank,"gold_in_head0_top8":r.picked,
            "gold_positive_head0_sparsemax":r.sparse_positive,
            "predicted_next_token":r.predicted,"next_token_correct":r.predicted==row.gold_id,
            "source_key_lag":r.source_key_lag}),
        );
    }
    let (source_correct, oracle_correct) = source_oracle(&orig, train[0], false);
    let (source_wrong, oracle_wrong) = source_oracle(&orig, train[0], true);
    let source_c = combine(&source_correct);
    let source_e = combine(&source_wrong);
    reports.push(
        json!({"stage":"source_hinge_oracle_comparison","row":train[0].context(),
        "correct":oracle_correct,"exchanged":oracle_wrong,
        "oracle_correct_vs_exchanged_geometry":geometry_dot(&source_c,&source_e)}),
    );
    // All three arms are evaluated at the SAME immutable original V4 parameters.
    for arm in ["correct", "exchanged", "disabled"] {
        let enabled = arm != "disabled";
        let (grad, loss, sup, details) = ntp_gradient(&orig, &train, arm == "exchanged", enabled);
        let kv = grad.g_kv.as_ref().unwrap();
        let gvec = combine(kv);
        reports.push(json!({"stage":"real_native_ntp_gradient","arm":arm,
            "loss_sum":loss,"supervised_tokens":sup,
            "training_examples":details,"native_kv":kv_grads(kv),
            "head_coarse":norms(&grad.g_coarse_centroids),
            "head_fine":norms(&grad.g_readout_emb),
            "input_embeddings":norms(&grad.g_embeddings),
            "head_projection_coarse":norms(&grad_words(&grad.g_head_proj_coarse)),
            "head_projection_fine":norms(&grad_words(&grad.g_head_proj_fine)),
            "native_ntp_vs_correct_source_oracle":geometry_dot(&gvec,&source_c),
            "native_ntp_vs_exchanged_source_oracle":geometry_dot(&gvec,&source_e)}));
        let mut learned = orig.clone();
        if enabled {
            let mut adam = ButterflyV4AdamState::zeros_for(&learned);
            learned.apply_adamw_step(&grad, &mut adam, 512, 20, 16, true, true, 35);
        }
        let after_model_sha = sha(&learned.to_bytes());
        let after_geom_sha = weight_hash(&learned);
        assert_eq!(after_model_sha == baseline_sha, !enabled);
        reports.push(json!({"stage":"one_native_full_adamw_step","arm":arm,
            "initial_model_sha256":baseline_sha,"initial_wq_wk_sha256":baseline_geom,
            "after_model_sha256":after_model_sha,"after_wq_wk_sha256":after_geom_sha,
            "model_changed":after_model_sha!=baseline_sha,
            "geometric_wq_wk_changed":after_geom_sha!=baseline_geom,
            "exact_native_full_optimizer_applied":enabled,
            "training_supervised_tokens":sup,"train_loss_sum":loss,
            "fixed_lr_q8":512,"fixed_wd_shift":20,"fixed_eps":16,"fixed_seed":35}));
        let prepared = ButterflyV4Prepared::from_model(&learned).unwrap();
        for row in &eval_rows {
            let r = replay(&prepared, row);
            reports.push(
                json!({"stage":"after_native_step","arm":arm,"row":row.context(),
                "split":if row.article==0&&!row.reverse&&!row.swap{"train"}
                        else if row.article==0{"same_actor_counterfactual"}
                        else{"different_actor_article"},
                "gold_source_score":r.score_gold,"other_source_score":r.score_other,
                "gold_minus_rival":i64::from(r.score_gold)-i64::from(r.score_other),
                "full_first_head_gold_rank":r.rank,"gold_in_head0_top8":r.picked,
                "gold_positive_head0_sparsemax":r.sparse_positive,
                "predicted_next_token":r.predicted,"next_token_correct":r.predicted==row.gold_id,
                "source_key_lag":r.source_key_lag}),
            );
        }
    }
    for row in reports {
        println!("{}", row);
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
