//! AR-019g: preregistered target-blind integer delta-query physical KV candidate scoring.
#[path = "../../../s56/src/roster.rs"]
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const KS: [usize; 3] = [8, 16, 32];
const AS: [i64; 5] = [-2, -1, 0, 1, 2];
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
const ORDINARY: [&str; 16] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
    "Evening shadows stretched across the quiet garden",
    "A silver train passed through the station",
    "Several clouds drifted beyond the ridge",
    "The small orchard bloomed after winter",
    "Warm sunlight reached the kitchen floor",
    "An old notebook rested on the desk",
    "The distant harbor welcomed the fishing boats",
    "Fresh snow covered the narrow village road",
    "A careful artist mixed colors beside the window",
    "Beneath the bridge a clear stream flowed",
    "A gentle breeze moved the tall grasses",
    "Many travelers crossed the stone courtyard",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn pack(x: &[u16]) -> Vec<u8> {
    x.iter().flat_map(|v| v.to_le_bytes()).collect()
}
fn ids(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
struct Prefix {
    panel: &'static str,
    article: usize,
    rev: bool,
    swap: bool,
    side: usize,
    txt: String,
    tokens: Vec<u16>,
    target: u16,
}
fn ctx(
    tok: &ByteBpeTokenizer,
    article: usize,
    side: usize,
    rev: bool,
    swap: bool,
    lexical: bool,
    panel: &'static str,
) -> Prefix {
    let source = passage(article, rev, swap);
    let query = if lexical {
        format!("Which item did {} carry?", ACTORS[2 * article + side])
    } else {
        format!("What did {} carry?", ACTORS[2 * article + side])
    };
    let txt = format!("{source} {query}");
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = proto.bind(tok).unwrap();
    let encoded = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &txt,
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let tokens = encoded
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&tokens[..4], &[0, 55, 2728, 28]);
    let target = ids(
        tok,
        &format!(" {}", VALUES[2 * article + (side ^ usize::from(swap))]),
    );
    assert_eq!(target.len(), 1);
    Prefix {
        panel,
        article,
        rev,
        swap,
        side,
        txt,
        tokens,
        target: target[0],
    }
}
fn run_one(model: &ButterflyV4Model, prep: &ButterflyV4Prepared, p: &Prefix) -> Value {
    let mut slow = model.new_session();
    let mut fast = prep.new_session();
    let mut qs = Vec::<[i32; KV_KEY_DIM]>::new();
    let mut writers = Vec::<[i32; KV_KEY_DIM]>::new();
    let mut pred = 0;
    for &token in &p.tokens {
        let out = model.step(token, &mut slow).unwrap();
        pred = prep.step_greedy(token, &mut fast).unwrap();
        assert_eq!(out.greedy_token, pred);
        assert_eq!(out.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(out.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(slow.carry, fast.carry);
        assert_eq!(slow.kv_mem, fast.kv_mem);
        let cache = fast.kv_last.as_ref().expect("native KV read");
        qs.push(cache.q_out[..KV_KEY_DIM].try_into().unwrap());
        writers.push(cache.c_out[..KV_KEY_DIM].try_into().unwrap());
    }
    let mem = &fast.kv_mem;
    let n = p.tokens.len();
    let q = qs[n - 1];
    let mut visible_keys = Vec::new();
    let mut visible_tokens = Vec::new();
    let mut visible_steps = Vec::new();
    let mut visible_entries = Vec::new();
    for e in mem.start..mem.keys.len() {
        let step = mem.entry_step[e];
        assert!(step > 0 && step < n);
        assert_eq!(mem.keys[e], writers[step - 1]);
        visible_entries.push(e);
        visible_tokens.push(mem.tokens[e]);
        visible_steps.push(step);
        visible_keys.push(mem.keys[e]);
    }
    assert!(!visible_keys.is_empty());
    let mut variants = Vec::<Value>::new();
    for k in KS {
        let anchor = qs[(n - 1).saturating_sub(k)];
        for a in AS {
            let effective: [i32; KV_KEY_DIM] = std::array::from_fn(|j| {
                let z = i64::from(q[j]) + a * (i64::from(q[j]) - i64::from(anchor[j]));
                z.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
            });
            if a == 0 {
                assert_eq!(effective, q);
            }
            let scores = visible_keys
                .iter()
                .map(|key| kv_score(&effective, key))
                .collect::<Vec<_>>();
            let mut ordered = (0..visible_keys.len()).collect::<Vec<_>>();
            ordered.sort_by_key(|&j| (-i64::from(scores[j]), j));
            let best = ordered[0];
            if a == 0 {
                assert_eq!(kv_top_k(&scores)[0], (best, scores[best]));
            }
            let rank = ordered
                .iter()
                .position(|&j| visible_tokens[j] == p.target)
                .map(|x| x + 1);
            variants.push(json!({"k":k,"a":a,"anchor_q64":anchor.to_vec(),"effective_q64":effective.to_vec(),"elected_entry":visible_entries[best],"elected_token":visible_tokens[best],"elected_score":scores[best],"target_rank":rank,"copy_correct":visible_tokens[best]==p.target}));
        }
    }
    json!({"stage":"prefix","panel":p.panel,"article":p.article,"reverse":p.rev,"swap":p.swap,"side":p.side,"text":p.txt,"prefix_len":n,"prefix_sha256":sha(&pack(&p.tokens)),"target":p.target,"original_native_greedy":pred,"native_original_correct":pred==p.target,"query_final_q64":q.to_vec(),"visible_entry_ids":visible_entries,"visible_steps":visible_steps,"visible_tokens":visible_tokens,"visible_keys_q64":visible_keys.iter().map(|x|x.to_vec()).collect::<Vec<_>>(),"variants":variants,"native_reference_prepared_exact":true,"physical_writer_lag_exact":true})
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 3);
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&mb), M_SHA);
    assert_eq!(sha(&tb), T_SHA);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    let prep = ButterflyV4Prepared::from_model(&model).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar019g/native-query-delta/1","model_sha256":M_SHA,"tokenizer_sha256":T_SHA,"train_articles":TRAIN,"heldout_articles":STRICT,"anchor_k":KS,"factor_a":AS,"no_training_model_weights":true,"calibration_only_next_token_labels":true,"s21_test_unopened":true})
    );
    let mut rows = Vec::new();
    for (panel, articles, lexical) in [
        ("train24", TRAIN.as_slice(), false),
        ("strict24", STRICT.as_slice(), false),
        ("rephrase24", STRICT.as_slice(), true),
        ("extra8", [6].as_slice(), false),
    ] {
        for &article in articles {
            for rev in [false, true] {
                for swap in [false, true] {
                    for side in 0..2 {
                        let p = ctx(&tok, article, side, rev, swap, lexical, panel);
                        rows.push(run_one(&model, &prep, &p));
                    }
                }
            }
        }
    }
    for (id, word) in ORDINARY.iter().enumerate() {
        let seq = ids(&tok, word);
        assert!(seq.len() > 2 && seq.len() < 128);
        let p = Prefix {
            panel: "ordinary16",
            article: id,
            rev: false,
            swap: false,
            side: 0,
            txt: (*word).to_string(),
            target: *seq.last().unwrap(),
            tokens: seq[..seq.len() - 1].to_vec(),
        };
        rows.push(run_one(&model, &prep, &p));
    }
    assert_eq!(rows.len(), 96);
    for r in &rows {
        println!("{}", r);
    }
    let mut table = Vec::new();
    for k in KS {
        for a in AS {
            let mut rr = 0.0f64;
            let mut hits = 0usize;
            for r in rows.iter().filter(|r| r["panel"] == "train24") {
                let v = r["variants"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .find(|v| v["k"] == k && v["a"] == a)
                    .unwrap();
                if let Some(rank) = v["target_rank"].as_u64() {
                    rr += 1.0 / rank as f64;
                }
                hits += usize::from(v["copy_correct"].as_bool().unwrap());
            }
            table.push((k, a, rr, hits));
        }
    }
    let best = table
        .iter()
        .max_by(|x, y| {
            x.2.total_cmp(&y.2)
                .then(x.3.cmp(&y.3))
                .then(y.1.abs().cmp(&x.1.abs()))
                .then(y.0.cmp(&x.0))
                .then(y.1.cmp(&x.1))
        })
        .unwrap();
    println!(
        "{}",
        json!({"stage":"calibration","chosen_k":best.0,"chosen_a":best.1,"train_reciprocal_rank_sum":best.2,"train_copy_top1_correct":best.3,"table":table.iter().map(|(k,a,mrr,correct)|json!({"k":k,"a":a,"train_rr_sum":mrr,"train_copy_correct":correct})).collect::<Vec<_>>(),"train_labels_only":true})
    );
    println!(
        "{}",
        json!({"stage":"summary","original_prefixes":96,"trained_scalar_calibration_only":true,"frozen_model_sha256":M_SHA,"source_address_labels_not_used_for_selection":true,"s21_test_sealed":true})
    );
}
