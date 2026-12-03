//! S39 preregistered integer optimizer precision and general geometric fitting.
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
        ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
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


const MAGS:[i64;8]=[0,1,4,7,8,16,64,256];
fn step(m:&mut ButterflyV4Model,g:&ButterflyV4Grad,a:&mut ButterflyV4AdamState,arm:&str){
    if arm=="fractional" {m.apply_adamw_step_fractional(g,a,512,20,16,true,true,39);}
    else {m.apply_adamw_step(g,a,512,20,16,true,true,39);}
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
    assert_eq!(args.len(),3,"S39 FROZEN_CHECKPOINT TOKENIZER");
    let model_bytes=fs::read(&args[1]).unwrap();
    let tok_bytes=fs::read(&args[2]).unwrap();
    const M_SHA:&str="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA:&str="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&model_bytes),M_SHA);assert_eq!(sha(&tok_bytes),T_SHA);
    let orig=ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&orig.to_bytes()),M_SHA);
    emit(json!({"stage":"inputs","schema":"ncq001s39/fractional-optimizer/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,"sealed_s21_test_opened":false,
        "production_forward_unchanged":true,"semantic_source_oracle":false,
        "registered_magnitudes":MAGS,"signs":[-1,1],"steps":8,
        "lr_q8":512,"wd_shift":20,"eps":16,"seed":39,
        "fractional_first_moment_scale":8,"fractional_second_moment_scale":64,
        "fitting_examples":16,"fitting_steps":8,
        "fitting_student":"native KV WQ ButterflyLinear","fitting_teacher":"seeded ButterflyLinear"}));
    // Hardware-equivalent optimizer gradient injection, no labels or semantics.
    let mut zero=orig.clone();
    let mut az=ButterflyV4AdamState::zeros_for(&zero);
    let mut zero_weights=vec![0i16;9];
    zero_weights[0]=zero.kv.as_ref().unwrap().wq.b_in.shears[0];
    for epoch in 1..=8{
        let zg=ButterflyV4Grad::zeros_for(&zero);
        step(&mut zero,&zg,&mut az,"legacy");
        zero_weights[epoch]=zero.kv.as_ref().unwrap().wq.b_in.shears[0];
        emit(json!({"stage":"micro_zero","step":epoch,"after":zero_weights[epoch]}));
    }
    let mut gate_precise_moment=false;
    let mut gate_subthreshold_displacement=false;
    let mut gate_large_direction=true;
    for arm in ["legacy","fractional"] {
        for &mag in &MAGS{
            for sign in [-1i64,1i64]{
                let mut model=orig.clone();let mut adam=ButterflyV4AdamState::zeros_for(&model);
                for epoch in 1..=8{
                    let mut g=ButterflyV4Grad::zeros_for(&model);
                    g.g_kv.as_mut().unwrap().wq.b_in[0]=sign*mag;
                    let before=model.kv.as_ref().unwrap().wq.b_in.shears[0];
                    step(&mut model,&g,&mut adam,arm);
                    let after=model.kv.as_ref().unwrap().wq.b_in.shears[0];
                    let kv=adam.kv.as_ref().unwrap();
                    let relative=i32::from(after)-i32::from(zero_weights[epoch]);
                    if arm=="fractional" && mag==1 && kv.wq.m_b_in[0]!=0 {gate_precise_moment=true;}
                    if arm=="fractional" && (mag==1||mag==4) && relative!=0 {gate_subthreshold_displacement=true;}
                    if arm=="fractional" && mag>=64 && relative!=0 && i64::from(relative)*sign>0 {gate_large_direction=false;}
                    emit(json!({"stage":"micro","arm":arm,"step":epoch,"magnitude":mag,
                        "sign":sign,"before":before,"after":after,"zero_after":zero_weights[epoch],
                        "net_vs_zero":relative,"first_moment":kv.wq.m_b_in[0],
                        "second_moment":kv.wq.v_b_in[0]}));
                }
            }
        }
    }
    let micro_gate=gate_precise_moment&&gate_subthreshold_displacement&&gate_large_direction;
    emit(json!({"stage":"micro_gate","fractional_moment_detects_one":gate_precise_moment,
        "subthreshold_actual_weight_displacement":gate_subthreshold_displacement,
        "large_gradient_descent_direction":gate_large_direction,"pass":micro_gate}));
    // General geometric operator fitting, not text: 16 deterministic feature vectors.
    let dim=orig.cfg.dim;
    let inputs=linear_fixture(dim);
    let teacher=ButterflyLinear::new_seeded(dim,39^0xABCD,12288).unwrap();
    let mut fit_results=Vec::new();
    for arm in ["legacy","fractional","zero"]{
        let mut model=orig.clone();
        let mut adam=ButterflyV4AdamState::zeros_for(&model);
        let (initial,_,_)=loss_and_geometry_grad(&model,&teacher,&inputs,false);
        for epoch in 1..=8{
            let (before,grad,count)=loss_and_geometry_grad(&model,&teacher,&inputs,arm!="zero");
            let nonzero=grad.g_kv.as_ref().unwrap().wq.b_in.iter().filter(|&&v|v!=0).count()
                +grad.g_kv.as_ref().unwrap().wq.b_out.iter().filter(|&&v|v!=0).count()
                +grad.g_kv.as_ref().unwrap().wq.diag_q12.iter().filter(|&&v|v!=0).count();
            step(&mut model,&grad,&mut adam,arm);
            let (after,_,_)=loss_and_geometry_grad(&model,&teacher,&inputs,false);
            emit(json!({"stage":"fit","arm":arm,"step":epoch,"examples":count,
                "initial_loss_sq":initial.to_string(),"before_loss_sq":before.to_string(),
                "after_loss_sq":after.to_string(),"wq_gradient_nonzero":nonzero,
                "geometry_hash":weight_hash(&model)}));
            if epoch==8{fit_results.push((arm,initial,after));}
        }
    }
    let fit_legacy=fit_results.iter().find(|x|x.0=="legacy").unwrap().2;
    let fit_fractional=fit_results.iter().find(|x|x.0=="fractional").unwrap().2;
    let fit_zero=fit_results.iter().find(|x|x.0=="zero").unwrap().2;
    let fit_gate=fit_fractional<fit_zero && fit_fractional<=fit_legacy;
    emit(json!({"stage":"fit_gate","fractional_vs_zero":fit_fractional<fit_zero,
        "fractional_at_least_matches_legacy":fit_fractional<=fit_legacy,
        "legacy_final_sq_loss":fit_legacy.to_string(),
        "fractional_final_sq_loss":fit_fractional.to_string(),
        "zero_final_sq_loss":fit_zero.to_string(),"pass":fit_gate}));
    let proceed=micro_gate&&fit_gate;
    emit(json!({"stage":"ntp_gate","micro_gate":micro_gate,"fit_gate":fit_gate,
        "perform_exposed_ntp":proceed,"reason_if_skipped":"preregistered causal or general fitting gate failed"}));
    if !proceed{return;}
    // Only if task-independent gates pass: original NTP, no surrogate and no gold source address.
    let tok=ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let rows=corpus(&tok);
    let train=rows.iter().filter(|r|r.article==0&&!r.reverse&&!r.swap).collect::<Vec<_>>();
    assert_eq!(train.len(),2);
    for arm in ["legacy","fractional","zero"]{
        let mut model=orig.clone();let mut adam=ButterflyV4AdamState::zeros_for(&model);
        for epoch in 1..=8{
            let (g,loss,supervised)=ntp_gradient_simple(&model,&train,arm!="zero");
            let flat=combine(g.g_kv.as_ref().unwrap());
            step(&mut model,&g,&mut adam,arm);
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
