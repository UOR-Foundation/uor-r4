//! AR-012: causal, actor-agnostic native-integer Q8 selector.
#![recursion_limit = "512"]
mod roster;
mod selector;
use roster::*;
use selector::{fold, Prototype};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, fs};
use uor_r4_native_vector::{
    butterfly_rotor::Q15_ONE,
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TRAIN: [usize; 3] = [0, 2, 3];
const STRICT: [usize; 3] = [1, 4, 5];
const EXTRA: [usize; 1] = [6];
const ORIGINAL_AR011: &str = "1689d6f7fa36cfea41338c8aaa30246622922e82b152802ec6191254a908de90";
const Q8: [[i32; 4]; 8] = [
    [Q15_ONE, 0, 0, 0],
    [-Q15_ONE, 0, 0, 0],
    [0, Q15_ONE, 0, 0],
    [0, -Q15_ONE, 0, 0],
    [0, 0, Q15_ONE, 0],
    [0, 0, -Q15_ONE, 0],
    [0, 0, 0, Q15_ONE],
    [0, 0, 0, -Q15_ONE],
];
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
const ARMS: [&str; 6] = [
    "learned_seed5",
    "learned_seed13",
    "shuffled_credit_seed5",
    "no_update_seed5",
    "fixed_frame0",
    "fixed_frame2",
];
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn token_ids(t: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    t.encode(s)
        .iter()
        .map(|&v| u16::try_from(v).unwrap())
        .collect()
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let found = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect::<Vec<_>>();
    assert_eq!(found.len(), 1, "source span must be uniquely observable");
    found[0]
}
struct Fixture {
    ids: Vec<u16>,
    steps: [usize; 2],
    expected: u16,
}
fn fixture(t: &ByteBpeTokenizer, a: usize, swap: bool, reverse: bool, side: usize) -> Fixture {
    let proto = DialogueProtocol::literal_roles_v2(t).unwrap();
    let body = text(a, side, reverse, swap);
    let e = proto.bind(t).unwrap().encode_assistant_prefix(&[Message {
        role: "user",
        content: &body,
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let ids = e
        .tokens
        .iter()
        .map(|&i| u16::try_from(i).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let pass = token_ids(t, &format!(" {}", passage(a, reverse, swap)));
    let source_end = 4 + pass.len();
    assert_eq!(&ids[4..source_end], pass);
    let steps = std::array::from_fn(|j| {
        let actor = token_ids(t, &format!(" {}", ACTORS[2 * a + j]));
        let value = token_ids(t, &format!(" {}", VALUES[2 * a + (j ^ usize::from(swap))]));
        assert_eq!(value.len(), 1);
        let astep = 4 + one(&ids[4..source_end], &actor);
        let vstep = 4 + one(&ids[4..source_end], &value);
        assert!(astep + actor.len() < vstep);
        vstep
    });
    let qactor = token_ids(t, &format!(" {}", ACTORS[2 * a + side]));
    assert_eq!(
        qactor.last(),
        token_ids(t, &format!(" {}", ACTORS[2 * a + 1 - side])).last()
    );
    assert!(source_end + one(&ids[source_end..], &qactor) + qactor.len() <= ids.len());
    let expected = token_ids(
        t,
        &format!(" {}", VALUES[2 * a + (side ^ usize::from(swap))]),
    )[0];
    Fixture {
        ids,
        steps,
        expected,
    }
}
#[derive(Clone)]
struct Training {
    article: usize,
    swap: bool,
    reverse: bool,
    side: usize,
    x: [i32; 4],
    losses: [u64; 8],
    key: String,
}
fn read_training(path: &str) -> Vec<Training> {
    let bytes = fs::read(path).unwrap();
    assert_eq!(
        sha(&bytes),
        ORIGINAL_AR011,
        "frozen original full next-BPE evidence seal"
    );
    let all = String::from_utf8(bytes)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str::<Value>(s).unwrap())
        .collect::<Vec<_>>();
    let seal = all
        .iter()
        .filter(|r| r["stage"] == "seal")
        .collect::<Vec<_>>();
    assert_eq!(seal.len(), 1);
    assert_eq!(seal[0]["model_sha256"], M);
    assert_eq!(seal[0]["tokenizer_sha256"], T);
    assert_eq!(seal[0]["no_training"], true);
    let mut found = Vec::new();
    for row in all.iter().filter(|r| r["stage"] == "row") {
        let a = row["article"].as_u64().unwrap() as usize;
        assert!(TRAIN.contains(&a));
        let q = row["original_query64"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| i32::try_from(x.as_i64().unwrap()).unwrap())
            .collect::<Vec<_>>();
        let arr: [i32; 64] = q.try_into().unwrap();
        let losses: [u64; 8] = std::array::from_fn(|f| {
            row["frame_native_total_next_bpe_losses"][f]
                .as_u64()
                .unwrap()
        });
        assert_eq!(losses[0], row["native_original_loss"].as_u64().unwrap());
        found.push(Training {
            article: a,
            swap: row["swap"].as_bool().unwrap(),
            reverse: row["reverse"].as_bool().unwrap(),
            side: row["side"].as_u64().unwrap() as usize,
            x: fold(&arr),
            losses,
            key: row["prefix_sha256"].as_str().unwrap().into(),
        });
    }
    found.sort_by_key(|r| (r.article, r.swap, r.reverse, r.side));
    assert_eq!(found.len(), 24);
    found
}
struct SelectorArms {
    protos: [Prototype; 4],
}
impl SelectorArms {
    fn choose(&self, x: &[i32; 4], reverse: Option<bool>) -> [usize; 6] {
        let _ = reverse; // Do not let source order enter the learned frame classifier.
        [
            self.protos[0].route(x),
            self.protos[1].route(x),
            self.protos[2].route(x),
            self.protos[3].route(x),
            0,
            2,
        ]
    }
}
fn fit(rows: &[Training]) -> SelectorArms {
    let mut arms = SelectorArms {
        protos: [
            Prototype::new(5),
            Prototype::new(13),
            Prototype::new(5),
            Prototype::new(5),
        ],
    };
    for (k, p) in arms.protos.iter_mut().take(3).enumerate() {
        for epoch in 0..4 {
            for r in rows {
                let credit = p.credit(&r.x, &r.losses, k == 2);
                println!(
                    "{}",
                    json!({"stage":"training_credit","arm":ARMS[k],
       "epoch":epoch,"article":r.article,"swap":r.swap,"reverse":r.reverse,
       "side":r.side,"prefix_sha256":r.key,"feature4":r.x,
       "credit":credit,"no_future_token_in_feature":true,
       "source_address_used":false})
                );
            }
        }
    }
    for (k, p) in arms.protos.iter().enumerate() {
        let mut total = 0u64;
        let mut choice_counts = [0usize; 8];
        for row in rows {
            let choice = p.route(&row.x);
            total += row.losses[choice];
            choice_counts[choice] += 1;
        }
        println!(
            "{}",
            json!({"stage":"train_arm","arm":ARMS[k],"seed":if k==1{13}else{5},
   "shuffled_credit":k==2,"updates":p.updates,
   "weight_matrix8x4":p.w,"weight_sha256":p.seal(),
   "training_native_candidate_loss_sum":total,
   "training_frame_histogram":choice_counts,
   "no_target_in_features":true})
        );
    }
    for frame in [0usize, 2] {
        println!(
            "{}",
            json!({"stage":"train_constant","frame":frame,
   "training_loss_sum":rows.iter().map(|r|r.losses[frame]).sum::<u64>()})
        );
    }
    arms
}
fn session_before(
    m: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    ids: &[u16],
) -> (
    u16,
    u16,
    uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Session,
) {
    assert!(!ids.is_empty());
    let last = *ids.last().unwrap();
    let mut state = m.new_session();
    let mut fast = p.new_session();
    for &tok in &ids[..ids.len() - 1] {
        let reference = m.step(tok, &mut state).unwrap();
        let predicted = p.step_greedy(tok, &mut fast).unwrap();
        assert_eq!(reference.greedy_token, predicted);
        assert_eq!(reference.hidden_coarse_q15, fast.last_hidden_coarse_q15());
        assert_eq!(reference.hidden_fine_q15, fast.last_hidden_fine_q15());
        assert_eq!(state.carry, fast.carry);
        assert_eq!(state.kv_mem, fast.kv_mem);
    }
    let before = state.clone();
    let baseline = m.step(last, &mut state).unwrap();
    let fast_prediction = p.step_greedy(last, &mut fast).unwrap();
    assert_eq!(baseline.greedy_token, fast_prediction);
    assert_eq!(baseline.hidden_coarse_q15, fast.last_hidden_coarse_q15());
    assert_eq!(baseline.hidden_fine_q15, fast.last_hidden_fine_q15());
    assert_eq!(state.carry, fast.carry);
    assert_eq!(state.kv_mem, fast.kv_mem);
    (last, baseline.greedy_token, before)
}
fn evaluate_one(
    m: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    selectors: &SelectorArms,
    panel: &str,
    article: i32,
    swap: bool,
    reverse: bool,
    side: i32,
    ids: &[u16],
    expected: u16,
    source_steps: Option<[usize; 2]>,
) {
    let (last, original_greedy, before) = session_before(m, p, ids);
    let sham = m.research_gate_counterfactual(last, &before, 0, 0).unwrap();
    assert_eq!(sham.greedy_token, original_greedy);
    let feature = fold(&sham.query_head0);
    let frames = selectors.choose(&feature, Some(reverse));
    let mut outcomes = BTreeMap::<usize, (u64, u16, Option<[i32; 2]>, Option<[bool; 2]>)>::new();
    for &frame in &frames {
        if outcomes.contains_key(&frame) {
            continue;
        }
        let loss = m
            .research_native_frame_loss_probe(last, expected, &before, Q8[frame])
            .unwrap();
        let greedy = m
            .research_native_frame_greedy(last, &before, Q8[frame])
            .unwrap();
        if frame == 0 {
            assert_eq!(greedy.greedy_token, original_greedy);
        }
        let src = source_steps.map(|steps| {
            let entries: [usize; 2] = std::array::from_fn(|j| {
                (before.kv_mem.start..before.kv_mem.keys.len())
                    .find(|&e| before.kv_mem.entry_step[e] == steps[j])
                    .unwrap()
            });
            [
                loss.head0_scores
                    .iter()
                    .find(|&&(e, _)| e == entries[0])
                    .unwrap()
                    .1,
                loss.head0_scores
                    .iter()
                    .find(|&&(e, _)| e == entries[1])
                    .unwrap()
                    .1,
            ]
        });
        let support = source_steps.map(|steps| {
            let entries: [usize; 2] = std::array::from_fn(|j| {
                (before.kv_mem.start..before.kv_mem.keys.len())
                    .find(|&e| before.kv_mem.entry_step[e] == steps[j])
                    .unwrap()
            });
            [
                loss.head0_positive.contains(&entries[0]),
                loss.head0_positive.contains(&entries[1]),
            ]
        });
        outcomes.insert(frame, (loss.loss, greedy.greedy_token, src, support));
    }
    let mut rows = Vec::new();
    for (k, &frame) in frames.iter().enumerate() {
        let (loss, greedy, src, support) = outcomes.get(&frame).unwrap();
        rows.push(
            json!({"arm":ARMS[k],"frame":frame,"actual_next_bpe_loss":loss,
   "actual_native_greedy_token":greedy,
   "source_actor_scores":src,"source_positive_sparse_support":support,
   "correct_next_bpe":*greedy==expected}),
        );
    }
    let first = source_steps.map(|steps| usize::from(steps[1] < steps[0]));
    let source_keys = source_steps.map(|steps| {
        let entry: [usize; 2] = std::array::from_fn(|j| {
            (before.kv_mem.start..before.kv_mem.keys.len())
                .find(|&e| before.kv_mem.entry_step[e] == steps[j])
                .unwrap()
        });
        [
            before.kv_mem.keys[entry[0]].to_vec(),
            before.kv_mem.keys[entry[1]].to_vec(),
        ]
    });
    println!(
        "{}",
        json!({"stage":"evaluation_row","panel":panel,"article":article,
   "swap":swap,"reverse":reverse,"side":side,
   "input_sha256":sha(&ids.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),
   "expected":expected,"native_original_greedy":original_greedy,
   "native_causal_query64":sham.query_head0.to_vec(),
   "frame_feature4":feature,"frame_selection_made_without_target":true,
   "original_fast_reference_parity_all_tokens":true,
   "first_physical_source_actor":first,
   "source_steps":source_steps,
   "source_actor_keys64":source_keys,
   "outcomes":rows})
    );
}
fn evaluate(
    m: &ButterflyV4Model,
    p: &ButterflyV4Prepared,
    t: &ByteBpeTokenizer,
    selectors: &SelectorArms,
) {
    for (panel, articles) in [
        ("strict24", STRICT.as_slice()),
        ("extra8", EXTRA.as_slice()),
    ] {
        for &a in articles {
            for sw in [false, true] {
                for rev in [false, true] {
                    for side in 0..2 {
                        let f = fixture(t, a, sw, rev, side);
                        evaluate_one(
                            m,
                            p,
                            selectors,
                            panel,
                            a as i32,
                            sw,
                            rev,
                            side as i32,
                            &f.ids,
                            f.expected,
                            Some(f.steps),
                        );
                    }
                }
            }
        }
    }
    for (j, phrase) in ORDINARY.iter().enumerate() {
        let ids = token_ids(t, phrase);
        assert!(ids.len() > 2);
        let expected = *ids.last().unwrap();
        evaluate_one(
            m,
            p,
            selectors,
            if j < 4 { "ordinary4" } else { "ordinary12" },
            -1,
            false,
            false,
            j as i32,
            &ids[..ids.len() - 1],
            expected,
            None,
        );
    }
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 4, "AR012 ORIGINAL_AR011_JSONL MODEL TOKENIZER");
    let train = read_training(&args[1]);
    let mb = fs::read(&args[2]).unwrap();
    let tb = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let m = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&m.to_bytes()), M);
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let p = ButterflyV4Prepared::from_model(&m).unwrap();
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar012/causal-q8-prototype/1",
  "original_AR011_sha256":ORIGINAL_AR011,"original_model_sha256":M,
  "original_tokenizer_sha256":T,"training_articles":TRAIN,
  "gradient_unseen_articles":STRICT,"extra_articles":EXTRA,
  "optimizer_seeds":[5,13],"native_training_epochs":4,
  "Q8_candidates":8,"local_quaternion_feature_width":4,
  "source_address_credit":false,"future_target_in_selector":false,
  "research_only":true,"checkpoint_written":false,"sealed_S21_not_opened":true})
    );
    let selector = fit(&train);
    if let Ok(tag) = env::var("AR012_SINGLE_ROW") {
        assert_eq!(
            tag, "strict_article1_swap0_reverse0_side0",
            "only designated causal native replay permitted"
        );
        let f = fixture(&t, 1, false, false, 0);
        evaluate_one(
            &m,
            &p,
            &selector,
            "strict24",
            1,
            false,
            false,
            0,
            &f.ids,
            f.expected,
            Some(f.steps),
        );
        return;
    }
    evaluate(&m, &p, &t, &selector);
    println!(
        "{}",
        json!({"stage":"summary","training_rows":train.len(),
  "strict_original_rows":24,"extra_original_rows":8,"ordinary_rows":16,
  "model_unchanged_sha256":sha(&m.to_bytes()),"trained_new_production_model":false,
  "no_oracle_frame_at_inference":true,"S21_unopened":true})
    );
}
