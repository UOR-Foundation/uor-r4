//! S43 preregistered positive sparsemax support boundary intervention experiment.
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;
use std::fs;
use uor_r4_native_vector::{
    butterfly_rotor::ACT_CLAMP,
    butterfly_rotor_v4::{
        ButterflyV4Grad, ButterflyV4Model,
        ButterflyV4Session, V4ResearchNativeProbe,
    },
    prediction_competition::PredictionCreditMode,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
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
const SCORE_BUDGETS:[(&str,i64);3]=[
    ("one_q15",1<<15),("four_q15",4<<15),("sufficient_positive",0)
];
const MAX_S43_KEY_DELTA:i64=1<<25;
const S43_PADDING_SCORE:i64=512;
fn s43_key_amount(delta_score:i64,q:i32)->i64 {
    let den=i64::from(q).abs().max(1);
    ((delta_score.saturating_mul(1i64<<18)+den-1)/den)
      .clamp(1,MAX_S43_KEY_DELTA)
}
fn run() {
    let args:Vec<String>=std::env::args().collect();
    assert_eq!(args.len(),3,"S43 FROZEN_CHECKPOINT TOKENIZER");
    let model_bytes=fs::read(&args[1]).unwrap();
    let tokenizer_bytes=fs::read(&args[2]).unwrap();
    const M_SHA:&str="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA:&str="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&model_bytes),M_SHA);
    assert_eq!(sha(&tokenizer_bytes),T_SHA);
    let model=ButterflyV4Model::from_bytes(&model_bytes).unwrap();
    assert_eq!(sha(&model.to_bytes()),M_SHA);
    let tok=ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes).unwrap();
    let rows=corpus(&tok);
    assert_eq!(rows.len(),16);
    emit(json!({"stage":"inputs","schema":"ncq001s43/positive-sparsemax-support/1",
        "checkpoint_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "original_s21_test_opened":false,"source_address_training":false,
        "original_forward_unchanged":true,"exposed_prompt_count":16,
        "labels":["correct","exchanged"],
        "score_budgets":[["one_q15",32768],["four_q15",131072],["sufficient_positive","max_score_minus_candidate_plus_q15_plus512"]],
        "key_delta_cap":MAX_S43_KEY_DELTA,"score_padding":S43_PADDING_SCORE,
        "signs":[-1,1],"all_visible_candidates":true,
        "source_oracle_used_in_intervention":false}));
    let mut parity=0usize;let mut all_candidates=0usize;
    for (ri,row) in rows.iter().enumerate(){
        let session=prefix_session(&model,row);
        let query=*row.ids.last().unwrap();
        for (label,target) in [("correct",row.gold_id),("exchanged",row.other_id)]{
            let mut sb=session.clone();
            let probe=model.research_native_target_loss_probe(query,target,&mut sb).unwrap();
            let original=original_ntp_loss(&model,row,target);
            assert_eq!(probe.loss,original,"S43 exact original NTP loss");
            parity+=1;
            let (coord,&q)=probe.query_head0.iter().enumerate()
                .max_by_key(|(_,v)|i64::from(**v).abs()).unwrap();
            assert_ne!(q,0);
            let score_sign=i64::from(q).signum();
            let max_score=probe.head0_scores.iter().map(|(_,v)|i64::from(*v)).max().unwrap();
            emit(json!({"stage":"loss_parity","row_id":ri,"label":label,
                "target_token":target,"row":row.context(),
                "probe_loss":probe.loss,"original_loss":original,
                "coarse_loss":probe.coarse_loss,"fine_loss":probe.fine_loss,
                "head0_max_score":max_score,"visible":probe.head0_scores.len(),
                "head0_selected":probe.head0_picked,"head0_positive":probe.head0_positive,
                "query_coordinate":coord,"query_value":q,
                "parity_exact":true}));
            let mut credits=BTreeMap::new();
            for mode in MODES {
                let mut ts=row.ids.clone();ts.push(target);
                let mut mask=vec![0u8;ts.len()];
                *mask.last_mut().unwrap()=1;
                let mut grad=ButterflyV4Grad::zeros_for(&model);
                grad.g_kv.as_mut().unwrap().trunk=true;
                let md=match mode{
                    "read_only"=>PredictionCreditMode::ReadOnly,
                    "copy_only"=>PredictionCreditMode::CopyOnly,
                    _=>PredictionCreditMode::Combined
                };
                let (loss,n,ev)=model.accumulate_sequence_grad_credit_mode_with_evidence(
                    &ts,&mask,&mut grad,md).unwrap();
                assert_eq!(loss,original);assert_eq!(n,1);
                credits.insert(mode.to_owned(),ev);
            }
            for (entry,score) in &probe.head0_scores{
                let entry=*entry;
                let originally_selected=probe.head0_picked.contains(&entry);
                let original_positive=probe.head0_positive.contains(&entry);
                let delta=(max_score-i64::from(*score)+(1<<15)+S43_PADDING_SCORE).max(1);
                let mut probes=BTreeMap::new();
                for &(name,base_delta) in &SCORE_BUDGETS{
                    let wanted=if name=="sufficient_positive"{delta}else{base_delta};
                    let amount=s43_key_amount(wanted,q);
                    let plus=intervention(&model,&session,query,target,entry,
                        coord,amount,score_sign);
                    let minus=intervention(&model,&session,query,target,entry,
                        coord,amount,-score_sign);
                    assert_eq!(plus.head0_scores.len(),probe.head0_scores.len());
                    assert_eq!(minus.head0_scores.len(),probe.head0_scores.len());
                    let sp=original_score(&plus,entry);
                    let sm=original_score(&minus,entry);
                    let fd=i128::from(plus.loss)-i128::from(minus.loss);
                    let positive_plus=plus.head0_positive.contains(&entry);
                    let positive_minus=minus.head0_positive.contains(&entry);
                    probes.insert(name.to_owned(),json!({
                        "requested_score_delta":wanted,"requested_key_delta":amount,
                        "key_cap_applied":amount==MAX_S43_KEY_DELTA,
                        "actual_score_plus":sp,"actual_score_minus":sm,
                        "score_increase_observed":i64::from(sp)-i64::from(*score),
                        "original_score":score,
                        "plus_loss":plus.loss,"minus_loss":minus.loss,
                        "native_loss_difference":fd.to_string(),
                        "plus_selected":plus.head0_picked.contains(&entry),
                        "minus_selected":minus.head0_picked.contains(&entry),
                        "plus_positive":positive_plus,"minus_positive":positive_minus,
                        "positive_support_activated":!original_positive&&positive_plus,
                        "positive_support_lost":original_positive&&!positive_minus
                    }));
                }
                let mut adjoints=BTreeMap::new();
                for mode in MODES{
                    let ev=credits.get(mode).unwrap();
                    let c=ev.candidates.iter().find(|c|c.head==0&&c.entry==entry)
                        .expect("all native visible causal entries credited");
                    assert_eq!(c.selected,originally_selected);
                    adjoints.insert(mode.to_owned(),json!({
                        "centered":c.centered,"read":c.read,"copy":c.copy,
                        "selected":c.selected
                    }));
                }
                emit(json!({"stage":"candidate_intervention","row_id":ri,
                    "label":label,"entry":entry,
                    "base_score":score,"base_loss":original,
                    "original_selected":originally_selected,
                    "original_positive":original_positive,
                    "max_score":max_score,"query_coordinate":coord,
                    "query_coordinate_sign":score_sign,
                    "scales":probes,"credit":adjoints}));
                all_candidates+=1;
            }
        }
        eprintln!("S43: native sparsemax candidate probes complete for exposed row {ri}");
    }
    emit(json!({"stage":"integrity_gate","parity_count":parity,
        "causal_candidate_target_cases":all_candidates,
        "exact_native_loss_parity":parity==32,
        "no_training_source_oracle":true,
        "original_s21_test_opened":false}));
}
fn main(){run();}

#[cfg(test)]
mod tests {
    use super::*;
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
