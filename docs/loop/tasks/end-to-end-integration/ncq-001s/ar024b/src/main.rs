//! AR024b exact original native BPTT credit availability, read-only research trace.
//! Compare identical frozen original full next-BPE loss and 22,528-D WQ/WK gradients
//! against the sealed AR024 originally executed receipt. No training/serving changes.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
#[path = "../../s49/src/roster.rs"]
mod roster;
use roster::*;
const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn hash_i64(v: &[i64]) -> String {
    sha(&v.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>())
}
fn flatten(g: &ButterflyV4Grad) -> Vec<i64> {
    let k = g.g_kv.as_ref().unwrap();
    let mut v = Vec::new();
    for l in [&k.wq, &k.wk] {
        v.extend_from_slice(&l.b_in);
        v.extend_from_slice(&l.diag_q12);
        v.extend_from_slice(&l.b_out);
    }
    v
}
fn param_nz(g: &ButterflyV4Grad) -> Value {
    let k = g.g_kv.as_ref().unwrap();
    let count = |a: &[i64]| a.iter().filter(|&&x| x != 0).count();
    let lin = |l: &uor_r4_native_vector::butterfly_rotor::ButterflyLinearGrad| {
        count(&l.b_in) + count(&l.diag_q12) + count(&l.b_out)
    };
    json!({"wq":lin(&k.wq),"wk":lin(&k.wk),"wv":lin(&k.wv),
   "copy_gate":count(&k.copy_w)+count(&k.copy_b)+k.copy_w_x.iter().map(|v|count(v)).sum::<usize>()+k.copy_b_x.iter().map(|v|count(v)).sum::<usize>(),
   "read_output_gain":count(&k.o_gain),"read_norm":count(&k.norm)})
}
fn main() {
    let a = env::args().collect::<Vec<_>>();
    assert_eq!(a.len(), 3);
    let modelbytes = fs::read(&a[1]).unwrap();
    let tokbytes = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&modelbytes), M);
    assert_eq!(sha(&tokbytes), T);
    let model = ButterflyV4Model::from_bytes(&modelbytes).unwrap();
    let fast = ButterflyV4Prepared::from_model(&model).unwrap();
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let proto = DialogueProtocol::literal_roles_v2(&tokenizer).unwrap();
    let enc = proto.bind(&tokenizer).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar024b/original-backward-support/1",
   "frozen_model_sha256":M,"tokenizer_sha256":T,"articles":[0,2,3],
   "factor_order":["article","reverse","swap","side"],"rows":24,
   "actual_original_BPTT":true,"read_only_original_native_trace":true,
   "S21_TEST_unopened":true,"no_optimizer":true})
    );
    let mut total = 0;
    let mut zero = 0;
    for article in [0, 2, 3] {
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in 0..2 {
                    let text = roster::text(article, side, reverse, swap);
                    let prefix = enc.encode_assistant_prefix(&[Message {
                        role: "user",
                        content: &text,
                    }]);
                    assert_eq!(prefix.special_token_occurrences, 0);
                    let ids = prefix
                        .tokens
                        .iter()
                        .map(|&x| u16::try_from(x).unwrap())
                        .collect::<Vec<_>>();
                    let targetstr =
                        format!(" {}", VALUES[article * 2 + (side ^ usize::from(swap))]);
                    let gold = tokenizer.encode(&targetstr);
                    assert_eq!(gold.len(), 1);
                    let target = u16::try_from(gold[0]).unwrap();
                    let mut full = ids.clone();
                    full.push(target);
                    let mut mask = vec![0u8; full.len()];
                    *mask.last_mut().unwrap() = 1;
                    let mut original = ButterflyV4Grad::zeros_for(&model);
                    let (original_loss, orig_count) = model
                        .accumulate_sequence_grad(&full, &mask, &mut original)
                        .unwrap();
                    assert_eq!(orig_count, 1);
                    let mut traced = ButterflyV4Grad::zeros_for(&model);
                    let (trace_loss, trace_count, trace) = model
                        .research_original_gradient_support_trace(&full, &mask, &mut traced)
                        .unwrap();
                    assert_eq!(original_loss, trace_loss);
                    assert_eq!(orig_count, trace_count);
                    let ov = flatten(&original);
                    let tv = flatten(&traced);
                    assert_eq!(
                        ov, tv,
                        "the instrumented ORIGINAL gradient must be byte identical"
                    );
                    total += 1;
                    zero += usize::from(ov.iter().all(|&v| v == 0));
                    let mut s = model.new_session();
                    let mut f = fast.new_session();
                    let mut last_pre: Option<[i32; 64]> = None;
                    let mut parity = 0;
                    for (i, &id) in ids.iter().enumerate() {
                        let x = model.step(id, &mut s).unwrap();
                        let y = fast.step_greedy(id, &mut f).unwrap();
                        assert_eq!(x.greedy_token, y);
                        assert_eq!(x.hidden_coarse_q15, f.last_hidden_coarse_q15());
                        assert_eq!(x.hidden_fine_q15, f.last_hidden_fine_q15());
                        assert_eq!(s.carry, f.carry);
                        assert_eq!(s.kv_mem, f.kv_mem);
                        assert_eq!(s.kv_mem.keys.len(), i);
                        if i > 0 {
                            assert_eq!(s.kv_mem.keys[i - 1], last_pre.unwrap());
                        }
                        last_pre =
                            Some(f.kv_last.as_ref().unwrap().c_out[..64].try_into().unwrap());
                        parity += 1;
                    }
                    let last = f.kv_last.as_ref().unwrap();
                    let target_pos = ids
                        .iter()
                        .enumerate()
                        .filter_map(|(i, &tok)| (tok == target).then_some(i))
                        .collect::<Vec<_>>();
                    assert_eq!(target_pos.len(), 1);
                    let step = target_pos[0];
                    let picked_steps = last
                        .picked
                        .iter()
                        .map(|&entry| s.kv_mem.entry_step[entry])
                        .collect::<Vec<_>>();
                    let target_picked = picked_steps.contains(&step);
                    let final_trace = trace.iter().find(|x| x.final_supervised);
                    assert!(final_trace.is_some());
                    let trace_records=trace.iter().map(|e|json!({
       "step":e.step,"final_supervised":e.final_supervised,
       "picked":e.picked,"sparse_support":e.sparse_support,
       "copy_grad_present":e.copy_grad_present,
       "copy_dp_nonzero":e.copy_dp_nonzero,"copy_dg_nonzero":e.copy_dg_nonzero,
       "gate_q15":e.gate_q15,"cursor_nonempty":e.cursor_nonempty,
       "dx_nonzero":e.dx_nonzero,"dr_nonzero":e.dr_nonzero,
       "read_dp_nonzero":e.read_dp_nonzero,"combined_dp_nonzero":e.combined_dp_nonzero,
       "dz_nonzero":e.dz_nonzero,
       "q_product_pre_nonzero":e.q_product_pre_nonzero,
       "q_product_post_nonzero":e.q_product_post_nonzero,
       "k_product_pre_nonzero":e.k_product_pre_nonzero,
       "k_product_post_nonzero":e.k_product_post_nonzero,
       "dq_full_nonzero":e.dq_full_nonzero,
       "dc_full_nonzero":e.dc_full_nonzero,
       "wq_param_nonzero_after":e.wq_param_nonzero_after,
       "wk_param_nonzero_after":e.wk_param_nonzero_after,
     })).collect::<Vec<_>>();
                    println!(
                        "{}",
                        json!({"stage":"case","article":article,"reverse":reverse,"swap":swap,"side":side,
       "text":text,"prefix_sha256":sha(&ids.iter().flat_map(|i|i.to_le_bytes()).collect::<Vec<_>>()),
       "target":target,"original_masked_NTP":original_loss,
       "full_source_gradient_sha256":hash_i64(&ov),
       "original_instrumented_source_gradient_sha256":hash_i64(&tv),
       "original_source_grad_zero":ov.iter().all(|&v|v==0),
       "gradient_dim":ov.len(),"parameter_grad_nz":param_nz(&original),
       "physical_target_source_step":step,"source_picked_head0":target_picked,
       "source_positive_head0":last.picked.iter().zip(&last.p).any(|(&e,&p)|p>0&&s.kv_mem.entry_step[e]==step),
       "forward_head0_picks":last.picked.len(),"forward_head0_support":last.p.iter().filter(|&&p|p>0).count(),
       "forward_copy_gate_q15":last.g,"forward_copy_gate_pre":last.g_pre,
       "forward_cursor_nonempty":!last.cursor.is_empty(),
       "original_forward_reference_prepared_parity_steps":parity,
       "original_full_NTP_and_22528D_gradient_exact":true,
       "backward_trace":trace_records})
                    );
                }
            }
        }
    }
    assert_eq!(total, 24);
    assert_eq!(zero, 12);
    assert_eq!(sha(&model.to_bytes()), M);
    println!(
        "{}",
        json!({"stage":"summary","original_cases":total,"original_WQWK_zero_cases":zero,
   "original_input_step_parity_and_writer_lag":true,
   "unmodified_native_full_NTP_22528D_gradient_parity":true,
   "frozen_original_model_unchanged":true,"S21_TEST_unopened":true,"no_model_promoted":true})
    );
}
