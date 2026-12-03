//! S40 registered signed integer error-feedback for general geometric learning.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, KvReadGrad, KV_KEY_DIM},
    butterfly_rotor::{ButterflyLinearGrad,ButterflyLinear,splitmix64,ACT_CLAMP},
    butterfly_rotor_v4::{
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared, V4ErrorFeedbackState,
    },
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


const S40_MAGNITUDES:[i64;5]=[0,1,4,16,256];
const S40_SEEDS:[u64;4]=[40,41,42,43];
fn native_step(m:&mut ButterflyV4Model,g:&ButterflyV4Grad,
   a:&mut ButterflyV4AdamState,feedback:&V4ErrorFeedbackState,
   arm:&str,seed:u64){
    if arm=="feedback"{
        m.apply_adamw_step_error_feedback(g,a,feedback,512,20,16,true,true,seed);
    }else{
        m.apply_adamw_step(g,a,512,20,16,true,true,seed);
    }
}
fn linear_fixture(dim:usize)->Vec<Vec<i32>>{
    (0..16).map(|i|{
        let amp=if i%2==0{1024i32}else{16384};
        (0..dim).map(|j|{
            let v=splitmix64((i as u64+1).wrapping_mul(0x9E3779B97F4A7C15)^((j as u64+1)*31));
            (v%(2*amp as u64+1)) as i32-amp
        }).collect::<Vec<_>>()
    }).collect()
}
fn loss_and_geometry_grad(m:&ButterflyV4Model,teacher:&ButterflyLinear,inputs:&[Vec<i32>],enabled:bool)->(i128,ButterflyV4Grad,usize){
    let mut g=ButterflyV4Grad::zeros_for(m);
    let mut loss=0i128;
    let student=&m.kv.as_ref().unwrap().wq;
    for x in inputs {
        let (pred,z)=student.forward(x).unwrap();
        let target=teacher.forward(x).unwrap().0;
        let mut dy=Vec::with_capacity(pred.len());
        for (&v,&t) in pred.iter().zip(&target){
            let d=i64::from(v)-i64::from(t);
            loss+=i128::from(d)*i128::from(d);
            dy.push(d.clamp(-i64::from(ACT_CLAMP),i64::from(ACT_CLAMP)) as i32);
        }
        if enabled {
            student.backward(&pred,&z,&dy,&mut g.g_kv.as_mut().unwrap().wq).unwrap();
        }
    }
    (loss,g,inputs.len())
}
fn ntp_gradient_simple(m:&ButterflyV4Model,train:&[&Row],enabled:bool)->(ButterflyV4Grad,u64,usize){
    let mut g=ButterflyV4Grad::zeros_for(m);
    g.g_kv.as_mut().unwrap().trunk=true;
    let mut total=0u64;
    for row in train{
        if !enabled {continue;}
        let mut tokens=row.ids.clone();tokens.push(row.gold_id);
        let mut mask=vec![0u8;tokens.len()];*mask.last_mut().unwrap()=1;
        let (loss,count)=m.accumulate_sequence_grad(&tokens,&mask,&mut g).unwrap();
        assert_eq!(count,1);
        total+=loss;
    }
    (g,total,if enabled{train.len()}else{0})
}
fn main(){
    let args:Vec<String>=std::env::args().collect();
    assert_eq!(args.len(),3,"S40 FROZEN_CHECKPOINT TOKENIZER");
    let model_bytes=fs::read(&args[1]).unwrap();
    let tok_bytes=fs::read(&args[2]).unwrap();
    const M_SHA:&str="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA:&str="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&model_bytes),M_SHA);assert_eq!(sha(&tok_bytes),T_SHA);
    let orig=ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&orig.to_bytes()),M_SHA);
    emit(json!({"stage":"inputs","schema":"ncq001s40/integer-error-feedback/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "sealed_s21_test_opened":false,"semantic_source_oracle":false,
        "original_serving_forward_unchanged":true,
        "registered_seeds":S40_SEEDS,"registered_magnitudes":S40_MAGNITUDES,
        "micro_steps":32,"fitting_steps":8,"fitting_examples":16,
        "lr_q8":512,"wd_shift":20,"eps":16,
        "first_moment_scale":256,"second_moment_scale":256,
        "weight_step_residual_scale":256}));
    let mut micro_at_end=Vec::new();
    for seed in S40_SEEDS{
        for arm in ["legacy","feedback"] {
            let mut zero=orig.clone();
            let mut adam=ButterflyV4AdamState::zeros_for(&zero);
            let feedback=V4ErrorFeedbackState::new();
            let mut zero_weights=Vec::with_capacity(33);
            zero_weights.push(zero.kv.as_ref().unwrap().wq.b_in.shears[0]);
            for epoch in 1..=32 {
                let grad=ButterflyV4Grad::zeros_for(&zero);
                native_step(&mut zero,&grad,&mut adam,&feedback,arm,seed);
                let now=zero.kv.as_ref().unwrap().wq.b_in.shears[0];
                zero_weights.push(now);
                emit(json!({"stage":"micro_zero","arm":arm,"seed":seed,
                    "step":epoch,"wq_first_shear":now,
                    "feedback_moment":feedback.last_active_coordinate().map(|(_,m,_,_)|m)}));
            }
            for magnitude in S40_MAGNITUDES {
                for sign in [-1i64,1i64] {
                    let mut model=orig.clone();
                    let mut adam=ButterflyV4AdamState::zeros_for(&model);
                    let feedback=V4ErrorFeedbackState::new();
                    for epoch in 1..=32 {
                        let mut grad=ButterflyV4Grad::zeros_for(&model);
                        grad.g_kv.as_mut().unwrap().wq.b_in[0]=sign*magnitude;
                        let before=model.kv.as_ref().unwrap().wq.b_in.shears[0];
                        native_step(&mut model,&grad,&mut adam,&feedback,arm,seed);
                        let after=model.kv.as_ref().unwrap().wq.b_in.shears[0];
                        let relative=i32::from(after)-i32::from(zero_weights[epoch]);
                        let first=if arm=="feedback" {
                            feedback.last_active_coordinate().map(|(_,m,_,_)|m).unwrap_or(0)
                        }else{i64::from(adam.kv.as_ref().unwrap().wq.m_b_in[0])};
                        let second=if arm=="feedback" {
                            feedback.last_active_coordinate().map(|(_,_,v,_)|v).unwrap_or(0)
                        }else{u128::from(adam.kv.as_ref().unwrap().wq.v_b_in[0])};
                        let residual=if arm=="feedback" {
                            feedback.last_active_coordinate().map(|(_,_,_,r)|r).unwrap_or(0)
                        }else{0};
                        emit(json!({"stage":"micro","seed":seed,"arm":arm,
                            "step":epoch,"magnitude":magnitude,"sign":sign,
                            "before":before,"after":after,"zero_after":zero_weights[epoch],
                            "net_vs_zero":relative,"first_moment":first.to_string(),
                            "second_moment":second.to_string(),
                            "step_residual":residual}));
                        if epoch==32{micro_at_end.push((seed,arm,magnitude,sign,relative));}
                    }
                }
            }
            eprintln!("S40: seed={seed} arm={arm} native microstudy complete");
        }
    }
    let get=|seed:u64,arm:&str,mag:i64,sign:i64|->i32{
        micro_at_end.iter().find(|x|x.0==seed && x.1==arm && x.2==mag && x.3==sign)
            .map(|x|x.4).unwrap()
    };
    let mut small_symmetric=0usize;
    let mut large_symmetric=0usize;
    let mut no_zero_drift=true;
    for seed in S40_SEEDS {
        for arm in ["legacy","feedback"] {
            no_zero_drift &= get(seed,arm,0,-1)==0 && get(seed,arm,0,1)==0;
        }
        let small_plus=get(seed,"feedback",4,1);
        let small_minus=get(seed,"feedback",4,-1);
        if small_plus<0 && small_minus>0 && (small_plus+small_minus).abs()<=2 {
            small_symmetric+=1;
        }
        if [4i64,16,256].iter().all(|&mag|{
            let p=get(seed,"feedback",mag,1);
            let n=get(seed,"feedback",mag,-1);
            p<0 && n>0 && (p+n).abs()<=2
        }) {large_symmetric+=1;}
    }
    let micro_pass=no_zero_drift && small_symmetric>=3 && large_symmetric>=3;
    emit(json!({"stage":"micro_gate","pass":micro_pass,
        "no_zero_drift":no_zero_drift,
        "small_gradient_signed_symmetric_seeds":small_symmetric,
        "all_magnitudes_signed_symmetric_seeds":large_symmetric,
        "required_seeds":3,"tested_seeds":4}));
    if !micro_pass {
        emit(json!({"stage":"fit_gate","performed":false,"pass":false,
            "reason":"micro signed-symmetry gate failed"}));
        emit(json!({"stage":"ntp_gate","performed":false,"pass":false,
            "reason":"micro signed-symmetry gate failed"}));
        return;
    }
    // Only now use task-independent native butterfly fitting, four fixed teachers.
    let inputs=linear_fixture(orig.cfg.dim);
    let mut scores=Vec::new();
    for seed in S40_SEEDS {
        let teacher=ButterflyLinear::new_seeded(orig.cfg.dim,seed ^ 0xABCD,12288).unwrap();
        for arm in ["legacy","feedback","zero"] {
            let mut model=orig.clone();
            let mut adam=ButterflyV4AdamState::zeros_for(&model);
            let feedback=V4ErrorFeedbackState::new();
            let (initial,_,_)=loss_and_geometry_grad(&model,&teacher,&inputs,false);
            for epoch in 1..=8{
                let (before,grad,count)=loss_and_geometry_grad(
                    &model,&teacher,&inputs,arm!="zero");
                let g=grad.g_kv.as_ref().unwrap();
                let nonzero=g.wq.b_in.iter().chain(&g.wq.diag_q12)
                    .chain(&g.wq.b_out).filter(|&&v|v!=0).count();
                let geo_before=weight_hash(&model);
                native_step(&mut model,&grad,&mut adam,&feedback,arm,seed);
                let (after,_,_)=loss_and_geometry_grad(&model,&teacher,&inputs,false);
                emit(json!({"stage":"fit","seed":seed,"arm":arm,"step":epoch,
                    "examples":count,"initial_loss_squared":initial.to_string(),
                    "before_loss_squared":before.to_string(),
                    "after_loss_squared":after.to_string(),
                    "wq_nonzero":nonzero,
                    "geometry_before":geo_before,"geometry_after":weight_hash(&model)}));
                if epoch==8{scores.push((seed,arm,after));}
            }
            eprintln!("S40: seed={seed} arm={arm} fitting complete");
        }
    }
    let score=|seed:u64,arm:&str|->i128{
        scores.iter().find(|x|x.0==seed&&x.1==arm).unwrap().2
    };
    let mut beats_zero=0usize;
    let mut at_least_legacy=0usize;
    let mut aggregate_legacy=0i128;
    let mut aggregate_feedback=0i128;
    for seed in S40_SEEDS {
        let f=score(seed,"feedback");
        let l=score(seed,"legacy");
        let z=score(seed,"zero");
        if f<z{beats_zero+=1;}
        if f<=l{at_least_legacy+=1;}
        aggregate_legacy+=l;
        aggregate_feedback+=f;
    }
    let fit_pass=beats_zero==4 && at_least_legacy>=3
        && aggregate_feedback<=aggregate_legacy;
    emit(json!({"stage":"fit_gate","performed":true,"pass":fit_pass,
        "feedback_better_than_zero_count":beats_zero,
        "feedback_noninferior_legacy_count":at_least_legacy,
        "feedback_aggregate_squared_loss":aggregate_feedback.to_string(),
        "legacy_aggregate_squared_loss":aggregate_legacy.to_string()}));
    let next=micro_pass && fit_pass;
    emit(json!({"stage":"ntp_gate","performed":next,"pass":next,
        "reason":"original native NTP is only reached if both mechanistic gates pass"}));
    if !next{return;}
    let tok=ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let rows=corpus(&tok);
    let train=rows.iter().filter(|r|r.article==0&&!r.reverse&&!r.swap).collect::<Vec<_>>();
    assert_eq!(train.len(),2);
    for arm in ["legacy","feedback","zero"] {
        let mut model=orig.clone();
        let mut adam=ButterflyV4AdamState::zeros_for(&model);
        let feedback=V4ErrorFeedbackState::new();
        for epoch in 1..=8 {
            let (g,loss,supervised)=ntp_gradient_simple(&model,&train,arm!="zero");
            let flat=combine(g.g_kv.as_ref().unwrap());
            native_step(&mut model,&g,&mut adam,&feedback,arm,40);
            emit(json!({"stage":"ntp","arm":arm,"step":epoch,"loss":loss,
                "supervised_tokens":supervised,
                "wq_wk_nonzero":flat.iter().filter(|&&v|v!=0).count(),
                "geometry_hash":weight_hash(&model)}));
            let prep=ButterflyV4Prepared::from_model(&model).unwrap();
            for row in &rows{emit(replay_report_step("ntp_replay",arm,epoch,&prep,row));}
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
