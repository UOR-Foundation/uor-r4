//! S41 objective-aligned, native geometric parameter-update audit.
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


const S41_SEEDS:[u64;4]=[40,41,42,43];
const S41_LRS:[i32;3]=[128,512,2048];
const S41_GROUPS:[&str;3]=["b_in","diag_q12","b_out"];
fn params<'a>(lin:&'a ButterflyLinear,part:&str)->&'a [i16]{
    match part{"b_in"=>&lin.b_in.shears,"diag_q12"=>&lin.diag_q12,
        "b_out"=>&lin.b_out.shears,_=>panic!("bad registered group")}
}
fn params_mut<'a>(lin:&'a mut ButterflyLinear,part:&str)->&'a mut [i16]{
    match part{"b_in"=>&mut lin.b_in.shears,"diag_q12"=>&mut lin.diag_q12,
        "b_out"=>&mut lin.b_out.shears,_=>panic!("bad registered group")}
}
fn group_grad<'a>(g:&'a ButterflyLinearGrad,part:&str)->&'a [i64]{
    match part{"b_in"=>&g.b_in,"diag_q12"=>&g.diag_q12,
        "b_out"=>&g.b_out,_=>panic!("bad registered group")}
}
fn group_grad_mut<'a>(g:&'a mut ButterflyLinearGrad,part:&str)->&'a mut [i64]{
    match part{"b_in"=>&mut g.b_in,"diag_q12"=>&mut g.diag_q12,
        "b_out"=>&mut g.b_out,_=>panic!("bad registered group")}
}
fn objective(lin:&ButterflyLinear,teacher:&ButterflyLinear,inputs:&[Vec<i32>])->i128{
    let mut sq=0i128;
    for x in inputs{
        let y=lin.forward(x).unwrap().0;
        let target=teacher.forward(x).unwrap().0;
        for (&v,&t) in y.iter().zip(target.iter()){
            let e=i128::from(v)-i128::from(t);
            sq+=e*e;
        }
    }
    sq
}
fn reverse_vec(xs:&mut [i64]){for x in xs{*x=-*x;}}
fn reverse_linear(g:&mut ButterflyLinearGrad){
    reverse_vec(&mut g.b_in);
    reverse_vec(&mut g.diag_q12);
    reverse_vec(&mut g.b_out);
}
fn reverse_diag(g:&mut uor_r4_native_vector::butterfly_rotor_v4::DiagOutButterflyGrad){
    reverse_vec(&mut g.g_diag);reverse_vec(&mut g.g_b_out);
}
fn reverse_full_gradient(g:&mut ButterflyV4Grad){
    for v in [&mut g.g_embeddings,&mut g.g_readout_emb,&mut g.g_coarse_centroids,
              &mut g.g_final_norm,&mut g.g_lookback_emb]{
        reverse_vec(v);
    }
    for l in [&mut g.g_head_proj_coarse,&mut g.g_head_proj_fine]{
        reverse_linear(l);
    }
    for layer in &mut g.g_layers{
        for v in [&mut layer.g_norm1,&mut layer.g_shift_mix,&mut layer.g_gate_bias,
                  &mut layer.g_attn_b_in,&mut layer.g_norm2,&mut layer.g_ffn_b_in,
                  &mut layer.g_pkm_key_a,&mut layer.g_pkm_key_b,&mut layer.g_pkm_values]{
            reverse_vec(v);
        }
        for d in [&mut layer.g_rotor,&mut layer.g_key,&mut layer.g_value,&mut layer.g_query]{
            reverse_diag(d);
        }
        for d in layer.g_ffn_up.iter_mut().chain(&mut layer.g_ffn_gate)
            .chain(&mut layer.g_ffn_out) {reverse_diag(d);}
    }
    if let Some(k)=&mut g.g_kv{
        for v in [&mut k.norm,&mut k.o_gain,&mut k.copy_w,&mut k.copy_b]{
            reverse_vec(v);
        }
        for l in [&mut k.wq,&mut k.wk,&mut k.wv]{reverse_linear(l);}
        for v in k.copy_w_x.iter_mut().chain(&mut k.copy_b_x){reverse_vec(v);}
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
    assert_eq!(args.len(),3,"S41 FROZEN_CHECKPOINT TOKENIZER");
    let model_bytes=fs::read(&args[1]).unwrap();
    let tok_bytes=fs::read(&args[2]).unwrap();
    const M_SHA:&str="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA:&str="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&model_bytes),M_SHA);assert_eq!(sha(&tok_bytes),T_SHA);
    let orig=ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&orig.to_bytes()),M_SHA);
    emit(json!({"stage":"inputs","schema":"ncq001s41/geometry-update-calibration/1",
        "checkpoint_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_s21_test_opened":false,"semantic_training_or_source_oracle":false,
        "original_sparse_forward_unchanged":true,
        "teacher_seeds":S41_SEEDS,"groups":S41_GROUPS,"learning_rates_q8":S41_LRS,
        "finite_difference_coordinates_per_group":4,"finite_difference_step":64,
        "optimizer_steps_per_trial":1,"optimizer_seed":41,
        "wd_shift":20,"eps":16,"sparse_skip":true,"learn_pkm_keys":true,
        "synthetic_features":16}));
    let inputs=linear_fixture(orig.cfg.dim);
    let mut trials:Vec<(u64,&str,i32,&str,i128,i128,usize)>=Vec::new();
    let mut derivatives:Vec<(u64,&str,usize,bool,bool)>=Vec::new();
    for seed in S41_SEEDS{
        let teacher=ButterflyLinear::new_seeded(orig.cfg.dim,seed ^ 0xABCD,12288).unwrap();
        let (before,full_grad,count)=loss_and_geometry_grad(&orig,&teacher,&inputs,true);
        assert_eq!(count,16);
        assert_eq!(before,objective(&orig.kv.as_ref().unwrap().wq,&teacher,&inputs));
        let native_grad=&full_grad.g_kv.as_ref().unwrap().wq;
        for part in S41_GROUPS{
            let weights=params(&orig.kv.as_ref().unwrap().wq,part);
            let grads=group_grad(native_grad,part);
            assert_eq!(weights.len(),grads.len());
            for probe in 0..4{
                let at=probe*weights.len()/4;
                let w=i32::from(weights[at]);
                if w-64 < i32::from(i16::MIN) || w+64 > i32::from(i16::MAX){
                    emit(json!({"stage":"finite_difference","seed":seed,"group":part,
                        "probe":probe,"coordinate":at,"skipped_clamp_boundary":true}));
                    derivatives.push((seed,part,at,true,false));
                    continue;
                }
                let mut plus=orig.kv.as_ref().unwrap().wq.clone();
                let mut minus=plus.clone();
                params_mut(&mut plus,part)[at]=(w+64) as i16;
                params_mut(&mut minus,part)[at]=(w-64) as i16;
                let up=objective(&plus,&teacher,&inputs);
                let down=objective(&minus,&teacher,&inputs);
                let raw_grad=grads[at];
                let fd=up-down;
                let sign_agrees=raw_grad==0||fd==0||(raw_grad>0)==(fd>0);
                derivatives.push((seed,part,at,false,sign_agrees));
                emit(json!({"stage":"finite_difference","seed":seed,"group":part,
                    "probe":probe,"coordinate":at,"skipped_clamp_boundary":false,
                    "original_parameter":w,"native_backward_gradient":raw_grad,
                    "plus64_squared_loss":up.to_string(),
                    "minus64_squared_loss":down.to_string(),
                    "central_difference_sse":fd.to_string(),
                    "gradient_and_fd_sign_agree":sign_agrees}));
            }
            for lr in S41_LRS{
                for direction in ["descent","reverse","zero"]{
                    let mut model=orig.clone();
                    let mut adam=ButterflyV4AdamState::zeros_for(&model);
                    let mut g=ButterflyV4Grad::zeros_for(&model);
                    if direction!="zero"{
                        let dest=group_grad_mut(&mut g.g_kv.as_mut().unwrap().wq,part);
                        let sign=if direction=="reverse"{-1}else{1};
                        for (d,&x) in dest.iter_mut().zip(grads){*d=x*sign;}
                    }
                    let before_weights=params(&model.kv.as_ref().unwrap().wq,part).to_vec();
                    model.apply_adamw_step(&g,&mut adam,lr,20,16,true,true,41);
                    let after_weights=params(&model.kv.as_ref().unwrap().wq,part);
                    let mut grad_dot_step=0i128;
                    let mut l1=0i128;
                    let mut l2=0i128;
                    let mut moved=0usize;
                    for ((&w,&new),&gradient) in before_weights.iter().zip(after_weights)
                        .zip(grads){
                        let delta=i128::from(new)-i128::from(w);
                        grad_dot_step+=delta*i128::from(gradient);
                        l1+=delta.abs();
                        l2+=delta*delta;
                        moved+=usize::from(delta!=0);
                    }
                    let after=objective(&model.kv.as_ref().unwrap().wq,&teacher,&inputs);
                    emit(json!({"stage":"optimizer_trial","seed":seed,"group":part,
                        "lr_q8":lr,"direction":direction,
                        "native_full_optimizer":true,"original_initial_squared_loss":before.to_string(),
                        "after_squared_loss":after.to_string(),
                        "loss_change_vs_frozen":(after-before).to_string(),
                        "native_gradient_dot_weight_delta":grad_dot_step.to_string(),
                        "group_changed_coordinates":moved,
                        "group_weight_step_l1":l1.to_string(),
                        "group_weight_step_l2_squared":l2.to_string(),
                        "geometry_after_sha256":weight_hash(&model)}));
                    trials.push((seed,part,lr,direction,after,grad_dot_step,moved));
                }
            }
        }
        eprintln!("S41: seed={seed}: native finite probes and optimizer comparisons done");
    }
    let mut better_zero=0usize;
    let mut better_reverse=0usize;
    let mut desc_dots=Vec::new();
    let mut per_group=[0usize;3];
    for seed in S41_SEEDS{
        for (j,part) in S41_GROUPS.iter().enumerate(){
            for lr in S41_LRS{
                let get=|dir:&str|->(i128,i128,usize){
                    let r=trials.iter().find(|x|x.0==seed && x.1==*part &&
                        x.2==lr && x.3==dir).unwrap();
                    (r.4,r.5,r.6)
                };
                let desc=get("descent");let opposite=get("reverse");let zero=get("zero");
                if desc.0<zero.0{better_zero+=1;per_group[j]+=1;}
                if desc.0<opposite.0{better_reverse+=1;}
                desc_dots.push(desc.1);
                emit(json!({"stage":"paired_comparison","seed":seed,"group":part,
                    "lr_q8":lr,"descent_after_loss":desc.0.to_string(),
                    "reverse_after_loss":opposite.0.to_string(),
                    "zero_after_loss":zero.0.to_string(),
                    "descent_better_than_zero":desc.0<zero.0,
                    "descent_better_than_reverse":desc.0<opposite.0,
                    "descent_gradient_dot_delta":desc.1.to_string(),
                    "descent_changed_coordinates":desc.2}));
            }
        }
    }
    desc_dots.sort_unstable();
    let median_dot=(desc_dots[17]+desc_dots[18])/2;
    let direction_gate=better_zero>=24 && better_reverse>=24 && median_dot<0;
    let group_gate=per_group.iter().all(|&x|x>0);
    let finite_probe_sign_matches=derivatives.iter().filter(|x|!x.3 && x.4).count();
    let finite_probe_evaluated=derivatives.iter().filter(|x|!x.3).count();
    emit(json!({"stage":"mechanism_gate","directional_pass":direction_gate,
        "representation_pass":group_gate,"pass":direction_gate&&group_gate,
        "better_than_zero":better_zero,"better_than_reverse":better_reverse,
        "total_matched_trials":36,"median_gradient_dot_step":median_dot.to_string(),
        "group_better_zero_counts":per_group,
        "finite_difference_sign_matches":finite_probe_sign_matches,
        "finite_difference_evaluated":finite_probe_evaluated}));
    let proceed=direction_gate&&group_gate;
    emit(json!({"stage":"ntp_gate","performed":proceed,"pass":proceed,
        "reason":"only original next-token learning if task-independent geometric gates pass"}));
    if !proceed{return;}
    let tok=ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).unwrap();
    let rows=corpus(&tok);
    let train=rows.iter().filter(|r|r.article==0&&!r.reverse&&!r.swap).collect::<Vec<_>>();
    assert_eq!(train.len(),2);
    for direction in ["descent","reverse"]{
        let mut model=orig.clone();
        let mut adam=ButterflyV4AdamState::zeros_for(&model);
        for epoch in 1..=8{
            let (mut g,loss,supervised)=ntp_gradient_simple(&model,&train,true);
            let nz=combine(g.g_kv.as_ref().unwrap()).iter().filter(|&&v|v!=0).count();
            if direction=="reverse"{reverse_full_gradient(&mut g);}
            model.apply_adamw_step(&g,&mut adam,512,20,16,true,true,41);
            emit(json!({"stage":"ntp","direction":direction,"step":epoch,
                "loss_sum":loss,"supervised_tokens":supervised,
                "wq_wk_gradient_nonzero":nz,"geometry_hash":weight_hash(&model)}));
            let prep=ButterflyV4Prepared::from_model(&model).unwrap();
            for row in &rows{emit(replay_report_step("ntp_replay",direction,epoch,&prep,row));}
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

    #[test]
    fn native_group_partitions_are_exact_and_distinct() {
        let b=ButterflyLinear::new_seeded(64,41,12288).unwrap();
        let mut modified=b.clone();
        for part in S41_GROUPS {
            assert_eq!(params(&b,part).len(),group_grad(&b.zero_grad(),part).len());
            let prev=params(&modified,part)[0];
            params_mut(&mut modified,part)[0]=prev+1;
            assert_eq!(params(&modified,part)[0],prev+1);
        }
        assert_eq!(params(&b,"b_in")[0]+1,params(&modified,"b_in")[0]);
        assert_eq!(params(&b,"b_out")[0]+1,params(&modified,"b_out")[0]);
        assert_eq!(params(&b,"diag_q12")[0]+1,params(&modified,"diag_q12")[0]);
    }
    #[test]
    fn reversing_linear_native_gradients_twice_is_identity() {
        let mut g=ButterflyLinear::new_seeded(64,42,12288).unwrap().zero_grad();
        g.b_in[0]=123;
        g.diag_q12[2]=-17;
        g.b_out[3]=4;
        let initial=g.b_in.iter().chain(&g.diag_q12).chain(&g.b_out).copied().collect::<Vec<_>>();
        reverse_linear(&mut g);
        assert_eq!(g.b_in[0],-123);
        assert_eq!(g.diag_q12[2],17);
        reverse_linear(&mut g);
        let after=g.b_in.iter().chain(&g.diag_q12).chain(&g.b_out).copied().collect::<Vec<_>>();
        assert_eq!(after,initial);
    }

}
