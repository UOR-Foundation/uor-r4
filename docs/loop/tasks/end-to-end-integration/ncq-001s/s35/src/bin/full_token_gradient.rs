//! S35E registered dense native next-token gradient, no optimizer and no source addresses.
#[path = "../roster.rs"]
#[allow(dead_code)]
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_rotor::ButterflyLinearGrad,
    butterfly_rotor_v4::{ButterflyV4Grad, ButterflyV4Model},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn linear(g: &ButterflyLinearGrad) -> Vec<i64> {
    g.b_in
        .iter()
        .chain(&g.diag_q12)
        .chain(&g.b_out)
        .copied()
        .collect()
}
fn stats(xs: &[i64]) -> Value {
    let nz = xs.iter().filter(|&&x| x != 0).count();
    let l2 = xs.iter().fold(0i128, |s, &x| {
        s.saturating_add(i128::from(x) * i128::from(x))
    });
    json!({"dimension":xs.len(),"nonzero":nz,"l2_sq":l2.to_string()})
}
fn flat_pair(g: &ButterflyV4Grad) -> Vec<i64> {
    let r = g.g_kv.as_ref().unwrap();
    let mut z = linear(&r.wq);
    z.extend(linear(&r.wk));
    z
}
fn vec_hash(xs: &[i64]) -> String {
    let mut h = Sha256::new();
    for x in xs {
        h.update(x.to_le_bytes());
    }
    format!("{:x}", h.finalize())
}
fn native_one(
    m: &ButterflyV4Model,
    t: &ByteBpeTokenizer,
    side: usize,
    exchanged: bool,
    g: &mut ButterflyV4Grad,
) -> Value {
    let protocol = DialogueProtocol::literal_roles_v2(t).unwrap();
    let prefix = text(0, side, false, false);
    let enc = protocol
        .bind(t)
        .unwrap()
        .encode_assistant_prefix(&[Message {
            role: "user",
            content: &prefix,
        }]);
    assert_eq!(enc.special_token_occurrences, 0);
    let mut ids = enc
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let v = VALUES[side ^ usize::from(exchanged)];
    let tid = t.encode(&format!(" {v}"));
    assert_eq!(tid.len(), 1);
    let y = u16::try_from(tid[0]).unwrap();
    ids.push(y);
    let mut mask = vec![1u8; ids.len()];
    mask[0] = 0;
    assert_eq!(
        mask.iter().skip(1).filter(|&&x| x == 1).count(),
        ids.len() - 1
    );
    let (loss, sup) = m.accumulate_sequence_grad(&ids, &mask, g).unwrap();
    assert_eq!(sup, (ids.len() - 1) as u64);
    json!({"actor":ACTORS[side],"side":side,"exchanged_target":exchanged,"target_id":y,
          "mask":"all-next-token-targets","loss":loss,"supervised_tokens":sup,
          "sequence_len":ids.len()})
}
fn gradient(
    m: &ButterflyV4Model,
    t: &ByteBpeTokenizer,
    exchanged: bool,
) -> (ButterflyV4Grad, Value) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    g.g_kv.as_mut().unwrap().trunk = true;
    let mut details = Vec::new();
    for side in 0..2 {
        details.push(native_one(m, t, side, exchanged, &mut g));
    }
    let r = g.g_kv.as_ref().unwrap();
    let mut copy = r.copy_w.clone();
    copy.extend(&r.copy_b);
    for v in r.copy_w_x.iter().chain(&r.copy_b_x) {
        copy.extend(v)
    }
    let gradsha = vec_hash(&flat_pair(&g));
    let summary = json!({"exchanged_answer_target":exchanged,
       "source_address_credit_used":false,
       "native_full_teacher_forced_loss_sum":details.iter().map(|x|x["loss"].as_u64().unwrap()).sum::<u64>(),
       "native_full_teacher_forced_supervised_tokens":details.iter().map(|x|x["supervised_tokens"].as_u64().unwrap()).sum::<u64>(),
       "details":details,"native_kv_wq":stats(&linear(&r.wq)),"native_kv_wk":stats(&linear(&r.wk)),
       "native_kv_wv":stats(&linear(&r.wv)),"native_kv_copy":stats(&copy),
       "native_kv_norm":stats(&r.norm),"head_coarse":stats(&g.g_coarse_centroids),
       "head_fine":stats(&g.g_readout_emb),"input_embeddings":stats(&g.g_embeddings),
       "wq_wk_gradient_sha256":gradsha,"trunk_gradient_enabled":r.trunk});
    (g, summary)
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    assert_eq!(args.len(), 3);
    let b = fs::read(&args[1]).unwrap();
    let mbytes = fs::read(&args[2]).unwrap();
    assert_eq!(
        sha(&b),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    assert_eq!(
        sha(&mbytes),
        "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
    );
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&b).unwrap();
    let m = ButterflyV4Model::from_bytes(&mbytes).unwrap();
    let (g_correct, c) = gradient(&m, &t, false);
    let (g_exchanged, e) = gradient(&m, &t, true);
    let a = flat_pair(&g_correct);
    let b = flat_pair(&g_exchanged);
    let mut dot = 0i128;
    let mut a2 = 0i128;
    let mut b2 = 0i128;
    let mut delta = 0usize;
    for (x, y) in a.iter().zip(&b) {
        let xx = i128::from(*x);
        let yy = i128::from(*y);
        dot = dot.saturating_add(xx * yy);
        a2 = a2.saturating_add(xx * xx);
        b2 = b2.saturating_add(yy * yy);
        if x != y {
            delta += 1
        }
    }
    println!(
        "{}",
        json!({"schema":"ncq001s35e/dense-next-token-native-gradient/1",
     "original_model_sha256":sha(&mbytes),"original_tokenizer_sha256":sha(&fs::read(&args[1]).unwrap()),
     "correct":c,"exchanged":e,"correct_exchanged_wq_wk_difference_coordinates":delta,
     "joint_wq_wk_gradient_dot":dot.to_string(),
     "correct_geometry_l2_sq":a2.to_string(),"exchanged_geometry_l2_sq":b2.to_string(),
     "cosine_defined":a2>0&&b2>0,
     "native_model_updated":false,"source_oracle_credit_used":false,
     "original_S21_TEST_opened":false})
    );
}
