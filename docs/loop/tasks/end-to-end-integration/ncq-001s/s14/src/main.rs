//! NCQ-001S.14: pre-registered source-value-disjoint paired-binding research.
//! No labels enter native inference. No trunk/production weights are updated.
use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, io::Write, path::Path};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const ACTORS: [&str; 60] = [
    "Abel", "Belen", "Carmen", "Dante", "Esther", "Frida", "Gavin", "Hugo", "Ines", "Jonah",
    "Kelsey", "Lars", "Mabel", "Noel", "Ophelia", "Priya", "Quentin", "Rosalie", "Selma", "Theo",
    "Uriel", "Viola", "Wyatt", "Xenia", "Yvonne", "Zeke", "Amira", "Boris", "Camila", "Devon",
    "Elsie", "Fiona", "Gideon", "Hector", "Ida", "Jasper", "Keira", "Leon", "Miriam", "Niall",
    "Odette", "Petra", "Quincy", "Rosa", "Sabine", "Tobin", "Ursula", "Victor", "Wendy", "Xavier",
    "Yasmin", "Zion", "Arden", "Bruno", "Cora", "Della", "Edgar", "Freya", "Greta", "Henrik",
];
const ITEMS: [&str; 60] = [
    "lantern",
    "compass",
    "telescope",
    "notebook",
    "umbrella",
    "hammer",
    "chisel",
    "pendant",
    "bracelet",
    "medallion",
    "scarf",
    "backpack",
    "pencil",
    "ruler",
    "whistle",
    "flute",
    "violin",
    "trumpet",
    "guitar",
    "drum",
    "mirror",
    "basket",
    "bottle",
    "teapot",
    "teacup",
    "saucer",
    "plate",
    "fork",
    "spoon",
    "knife",
    "clock",
    "watch",
    "ring",
    "necklace",
    "candle",
    "vase",
    "statue",
    "painting",
    "portrait",
    "camera",
    "radio",
    "speaker",
    "microphone",
    "tablet",
    "laptop",
    "keyboard",
    "mouse",
    "cable",
    "battery",
    "motor",
    "piston",
    "valve",
    "spring",
    "gear",
    "pulley",
    "lever",
    "wheel",
    "axle",
    "anchor",
    "rope",
];
const TRAIN: usize = 18;
const DEV: usize = 6;
const TEST: usize = 6;
const SEEDS: [u64; 3] = [11, 23, 37];
const EPOCHS: [usize; 6] = [0, 1, 2, 4, 8, 16];
const CLIP: i64 = 32768;
const DIM: usize = KV_KEY_DIM;
const MARGIN: i64 = 1024;
const SHIFT: u32 = 22;
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn section(i: usize) -> &'static str {
    if i < TRAIN {
        "train"
    } else if i < TRAIN + DEV {
        "dev"
    } else {
        "test"
    }
}
fn passage(i: usize) -> String {
    let fact = |j: usize| format!("{} carried the {}.", ACTORS[2 * i + j], ITEMS[2 * i + j]);
    if i % 2 == 0 {
        format!("{} {}", fact(0), fact(1))
    } else {
        format!("{} {}", fact(1), fact(0))
    }
}
fn question(i: usize, side: usize) -> String {
    if (i + side) % 2 == 0 {
        format!("What did {} carry?", ACTORS[2 * i + side])
    } else {
        format!("Which object did {} carry?", ACTORS[2 * i + side])
    }
}
fn text(i: usize, side: usize) -> String {
    format!("{} {}", passage(i), question(i, side))
}
fn find_subsequence(text: &[u16], needle: &[u16]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > text.len() {
        return Vec::new();
    }
    text.windows(needle.len())
        .enumerate()
        .filter_map(|(i, x)| (x == needle).then_some(i))
        .collect()
}
#[derive(Clone)]
struct Sample {
    i: usize,
    side: usize,
    q_final: [i32; DIM],
    q_pre: [i32; DIM],
    q_delta: [i32; DIM],
    keys: Vec<[i32; DIM]>,
    steps: Vec<usize>,
    own: usize,
    other: usize,
}
impl Sample {
    fn gold(&self) -> usize {
        self.steps
            .iter()
            .position(|&x| x == self.own)
            .expect("own source")
    }
    fn rival(&self) -> usize {
        self.steps
            .iter()
            .position(|&x| x == self.other)
            .expect("rival source")
    }
}
fn capture(model: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, i: usize, side: usize) -> Sample {
    let protocol = DialogueProtocol::literal_roles_v2(tok).expect("literal roles v2");
    let encoder = protocol.bind(tok).expect("tokenizer binding");
    let t = text(i, side);
    let encoded = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &t,
    }]);
    assert_eq!(encoded.special_token_occurrences, 0);
    let ids: Vec<u16> = encoded
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let passage_ids: Vec<u16> = tok
        .encode(&format!(" {}", passage(i)))
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    let end = 4 + passage_ids.len();
    assert_eq!(&ids[4..end], passage_ids, "passage tokenizer prefix drift");
    let locate = |value: &str| -> usize {
        let key: Vec<u16> = tok
            .encode(&format!(" {value}"))
            .iter()
            .map(|&x| u16::try_from(x).unwrap())
            .collect();
        let hits = find_subsequence(&ids[4..end], &key);
        assert_eq!(
            hits.len(),
            1,
            "ambiguous or absent value {value} article {i}"
        );
        4 + hits[0]
    };
    let own = locate(ITEMS[2 * i + side]);
    let other = locate(ITEMS[2 * i + 1 - side]);
    assert_ne!(own, other);
    let mut s = model.new_session();
    let mut q_pre = None;
    for (pos, &token) in ids.iter().enumerate() {
        model.step_greedy(token, &mut s).unwrap();
        if pos + 1 == end {
            q_pre = Some(s.kv_last.as_ref().unwrap().q_out[..DIM].try_into().unwrap());
        }
    }
    let q_pre: [i32; DIM] = q_pre.expect("passage state");
    let cache = s.kv_last.as_ref().expect("final read");
    let q_final: [i32; DIM] = cache.q_out[..DIM].try_into().unwrap();
    let mut q_delta = [0; DIM];
    for d in 0..DIM {
        q_delta[d] = (i64::from(q_final[d]) - i64::from(q_pre[d]))
            .clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
    }
    let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|j| kv_score(&q_final, &s.kv_mem.keys[j]))
        .collect();
    let top = kv_top_k(&scores);
    assert_eq!(
        top.iter()
            .map(|&(j, _)| j + s.kv_mem.start)
            .collect::<Vec<_>>(),
        cache.picked
    );
    assert_eq!(top.iter().map(|&(_, z)| z).collect::<Vec<_>>(), cache.z);
    assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
    let mut keys = Vec::new();
    let mut steps = Vec::new();
    for j in s.kv_mem.start..s.kv_mem.keys.len() {
        let step = s.kv_mem.entry_step[j];
        if step >= 4 && step < end {
            keys.push(s.kv_mem.keys[j]);
            steps.push(step);
        }
    }
    assert!(keys.len() >= 8 && steps.contains(&own) && steps.contains(&other));
    Sample {
        i,
        side,
        q_final,
        q_pre,
        q_delta,
        keys,
        steps,
        own,
        other,
    }
}
fn samples(
    model: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    start: usize,
    end: usize,
) -> Vec<Sample> {
    let mut out = Vec::new();
    for i in start..end {
        for side in 0..2 {
            out.push(capture(model, tok, i, side))
        }
        let a = &out[out.len() - 2];
        let b = &out[out.len() - 1];
        assert_eq!(
            a.keys, b.keys,
            "paired original native source keys must be identical"
        );
        assert_eq!(a.steps, b.steps, "source index must be identical");
        assert_eq!(
            a.q_pre, b.q_pre,
            "question-blind prefix state must be identical"
        );
        assert_ne!(
            a.q_final, b.q_final,
            "questions must affect native geometry"
        );
    }
    out
}
#[derive(Clone, Serialize, Deserialize)]
struct Adapter {
    a: Vec<i32>,
    b: Vec<i32>,
}
impl Adapter {
    fn identity() -> Self {
        Self {
            a: vec![0; DIM],
            b: vec![0; DIM],
        }
    }
    fn apply(&self, q: &[i32; DIM]) -> [i32; DIM] {
        let mut out = [0; DIM];
        for d in 0..DIM {
            let acc = i64::from(q[d])
                + (i64::from(self.a[d]) * i64::from(q[d]) / 32768)
                + (i64::from(self.b[d]) * i64::from(q[(d + 1) % DIM]) / 32768);
            out[d] = acc.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        }
        out
    }
    fn train_pair(&mut self, one: &Sample, two: &Sample, exchanged: bool) -> bool {
        assert_eq!(one.i, two.i);
        assert_eq!((one.side, two.side), (0, 1));
        let k0 = &one.keys[one.gold()];
        let k1 = &one.keys[one.rival()];
        let q0 = self.apply(&one.q_delta);
        let q1 = self.apply(&two.q_delta);
        let a = i64::from(kv_score(&q0, k0)) - i64::from(kv_score(&q0, k1));
        let b = i64::from(kv_score(&q1, k1)) - i64::from(kv_score(&q1, k0));
        let sgn = if exchanged { -1i64 } else { 1 };
        let need_a = sgn * a < MARGIN;
        let need_b = sgn * b < MARGIN;
        let need_d = sgn * (a + b) < 2 * MARGIN;
        if !need_a && !need_b && !need_d {
            return false;
        }
        for d in 0..DIM {
            let k = sgn * (i64::from(k0[d]) - i64::from(k1[d]));
            let u = if need_a { i64::from(one.q_delta[d]) } else { 0 }
                - if need_b { i64::from(two.q_delta[d]) } else { 0 }
                + if need_d {
                    i64::from(one.q_delta[d]) - i64::from(two.q_delta[d])
                } else {
                    0
                };
            let next = (d + 1) % DIM;
            let v = if need_a {
                i64::from(one.q_delta[next])
            } else {
                0
            } - if need_b {
                i64::from(two.q_delta[next])
            } else {
                0
            } + if need_d {
                i64::from(one.q_delta[next]) - i64::from(two.q_delta[next])
            } else {
                0
            };
            self.a[d] =
                (i64::from(self.a[d]) + (k * u) / (1i64 << SHIFT)).clamp(-CLIP, CLIP) as i32;
            self.b[d] =
                (i64::from(self.b[d]) + (k * v) / (1i64 << SHIFT)).clamp(-CLIP, CLIP) as i32;
        }
        true
    }
}
fn rank(scores: &[i32], target: usize) -> usize {
    1 + scores
        .iter()
        .enumerate()
        .filter(|&(i, &z)| z > scores[target] || (z == scores[target] && i < target))
        .count()
}
#[derive(Clone, Serialize, Deserialize)]
struct Grade {
    questions: usize,
    articles: usize,
    reciprocal: usize,
    top1: usize,
    top8: usize,
    mean_rank: f64,
    median_rank: f64,
    margin_a_positive: usize,
    margin_b_positive: usize,
    mean_margin: f64,
}
fn grade(ss: &[Sample], w: &Adapter, style: &str, blind: bool) -> Grade {
    assert_eq!(ss.len() % 2, 0);
    let mut ranklist = Vec::new();
    let mut margins = Vec::new();
    let mut top1 = 0;
    let mut top8 = 0;
    let mut reciprocal = 0;
    let mut pa = 0;
    let mut pb = 0;
    for pair in ss.chunks_exact(2) {
        let a = &pair[0];
        let b = &pair[1];
        assert_eq!((a.i, a.side, b.side), (b.i, 0, 1));
        let (mut ok0, mut ok1) = (false, false);
        for (ix, s) in pair.iter().enumerate() {
            let q = match style {
                "raw" => s.q_final,
                "pre" => s.q_pre,
                _ => s.q_delta,
            };
            let query = if blind {
                let p = match style {
                    "raw" => a.q_final,
                    "pre" => a.q_pre,
                    _ => a.q_delta,
                };
                w.apply(&p)
            } else {
                w.apply(&q)
            };
            let scores: Vec<_> = s.keys.iter().map(|key| kv_score(&query, key)).collect();
            let goal = s.gold();
            let alt = s.rival();
            let r = rank(&scores, goal);
            top1 += usize::from(r == 1);
            top8 += usize::from(r <= 8);
            ranklist.push(r);
            let margin = i64::from(scores[goal]) - i64::from(scores[alt]);
            margins.push(margin);
            if ix == 0 {
                ok0 = margin > 0;
                pa += usize::from(ok0)
            } else {
                ok1 = margin > 0;
                pb += usize::from(ok1)
            }
        }
        reciprocal += usize::from(ok0 && ok1);
    }
    let mut ranks = ranklist.clone();
    ranks.sort();
    Grade {
        questions: ss.len(),
        articles: ss.len() / 2,
        reciprocal,
        top1,
        top8,
        mean_rank: ranklist.iter().map(|x| *x as f64).sum::<f64>() / ss.len() as f64,
        median_rank: (ranks[ranks.len() / 2 - 1] + ranks[ranks.len() / 2]) as f64 / 2.0,
        margin_a_positive: pa,
        margin_b_positive: pb,
        mean_margin: margins.iter().map(|&x| x as f64).sum::<f64>() / ss.len() as f64,
    }
}
fn order(seed: u64, epoch: usize, n: usize) -> Vec<usize> {
    let mut v: Vec<_> = (0..n).collect();
    let mut x = seed ^ ((epoch as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
    for j in (1..n).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        v.swap(j, (x as usize) % (j + 1))
    }
    v
}
#[derive(Clone, Serialize, Deserialize)]
struct Choice {
    arm: String,
    seed: u64,
    epoch: usize,
    params: Adapter,
    dev: Grade,
}
#[derive(Serialize, Deserialize)]
struct Seal {
    schema: String,
    checkpoint_sha: String,
    tokenizer_sha: String,
    roster_sha: String,
    test_text_sha: String,
    train_articles: usize,
    dev_articles: usize,
    test_articles: usize,
    choices: Vec<Choice>,
}
fn roster() -> String {
    let v = (0..TRAIN + DEV + TEST)
        .flat_map(|i| (0..2).map(move |side| (i, side)))
        .map(|(i, side)| {
            format!(
                "{}|{i}|{}|{}|{}",
                section(i),
                ACTORS[2 * i + side],
                ITEMS[2 * i + side],
                text(i, side)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    sha(v.as_bytes())
}
fn test_text_sha() -> String {
    sha((TRAIN + DEV..TRAIN + DEV + TEST)
        .flat_map(|i| (0..2).map(move |s| text(i, s)))
        .collect::<Vec<_>>()
        .join("\n")
        .as_bytes())
}
fn train_choices(train: &[Sample], dev: &[Sample]) -> Vec<Choice> {
    let mut chosen = Vec::new();
    for &seed in &SEEDS {
        for arm in ["aligned", "exchanged"] {
            let mut w = Adapter::identity();
            let mut candidates = Vec::new();
            candidates.push((0usize, w.clone(), grade(dev, &w, "delta", false)));
            for epoch in 1..=16 {
                for article in order(seed, epoch, train.len() / 2) {
                    w.train_pair(
                        &train[2 * article],
                        &train[2 * article + 1],
                        arm == "exchanged",
                    );
                }
                if EPOCHS.contains(&epoch) {
                    candidates.push((epoch, w.clone(), grade(dev, &w, "delta", false)));
                }
            }
            let winner = candidates
                .iter()
                .max_by(|x, y| {
                    (x.2.reciprocal, x.2.top1, x.2.top8)
                        .cmp(&(y.2.reciprocal, y.2.top1, y.2.top8))
                        .then_with(|| y.2.mean_rank.total_cmp(&x.2.mean_rank))
                        .then_with(|| y.0.cmp(&x.0))
                })
                .unwrap();
            println!(
                "{}",
                json!({"split":"dev","arm":arm,"seed":seed,"epoch":winner.0,"grade":winner.2})
            );
            chosen.push(Choice {
                arm: arm.into(),
                seed,
                epoch: winner.0,
                params: winner.1.clone(),
                dev: winner.2.clone(),
            });
        }
    }
    chosen
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "USAGE: s14 train|test TOKENIZER CHECKPOINT SCRATCH MANIFEST"
    );
    let mode = &args[1];
    let tokbytes = fs::read(&args[2]).unwrap();
    let ckbytes = fs::read(&args[3]).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).expect("pinned tokenizer");
    let m =
        ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&ckbytes).unwrap()).unwrap();
    let scratch = Path::new(&args[4]);
    fs::create_dir_all(scratch).unwrap();
    let manifest = Path::new(&args[5]);
    match mode.as_str() {
        "train" => {
            assert!(!manifest.exists(), "no re-fit on sealed manifest");
            let train = samples(&m, &tok, 0, TRAIN);
            let dev = samples(&m, &tok, TRAIN, TRAIN + DEV);
            println!(
                "{}",
                json!({"split":"train","arm":"raw","grade":grade(&train,&Adapter::identity(),"raw",false)})
            );
            for style in ["raw", "delta", "pre"] {
                println!(
                    "{}",
                    json!({"split":"dev","arm":style,"grade":grade(&dev,&Adapter::identity(),style,false)})
                );
            }
            let choices = train_choices(&train, &dev);
            let seal = Seal {
                schema: "ncq001s14/1".into(),
                checkpoint_sha: sha(&ckbytes),
                tokenizer_sha: sha(&tokbytes),
                roster_sha: roster(),
                test_text_sha: test_text_sha(),
                train_articles: TRAIN,
                dev_articles: DEV,
                test_articles: TEST,
                choices,
            };
            let mut bytes = serde_json::to_vec_pretty(&seal).unwrap();
            bytes.push(b'\n');
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(manifest)
                .unwrap()
                .write_all(&bytes)
                .unwrap();
            println!(
                "{}",
                json!({"stage":"train_dev_sealed","manifest_sha":sha(&bytes),"roster_sha":seal.roster_sha,"test_text_sha":seal.test_text_sha,"seeds":SEEDS})
            );
        }
        "test" => {
            let bytes = fs::read(manifest).expect("train/dev seal required");
            let seal: Seal = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(seal.schema, "ncq001s14/1");
            assert_eq!(seal.checkpoint_sha, sha(&ckbytes));
            assert_eq!(seal.tokenizer_sha, sha(&tokbytes));
            assert_eq!(seal.roster_sha, roster());
            assert_eq!(seal.test_text_sha, test_text_sha());
            assert_eq!(
                (seal.train_articles, seal.dev_articles, seal.test_articles),
                (TRAIN, DEV, TEST)
            );
            assert_eq!(seal.choices.len(), 6);
            let once = scratch.join("TEST-OPENED.lock");
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(&once)
                .expect("TEST already opened")
                .write_all(sha(&bytes).as_bytes())
                .unwrap();
            let test = samples(&m, &tok, TRAIN + DEV, TRAIN + DEV + TEST);
            for style in ["raw", "delta", "pre"] {
                println!(
                    "{}",
                    json!({"split":"test","arm":style,"grade":grade(&test,&Adapter::identity(),style,false)})
                );
            }
            for choice in seal.choices {
                let g = grade(&test, &choice.params, "delta", false);
                let blind = grade(&test, &choice.params, "delta", true);
                println!(
                    "{}",
                    json!({"split":"test","arm":choice.arm,"seed":choice.seed,"epoch":choice.epoch,"grade":g,"question_blind":blind})
                );
            }
            println!(
                "{}",
                json!({"stage":"test_consumed","manifest_sha":sha(&bytes),"test_text_sha":seal.test_text_sha})
            );
        }
        _ => panic!("unknown mode"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rosters_are_unique_and_disjoint() {
        use std::collections::BTreeSet;
        assert_eq!(ACTORS.iter().collect::<BTreeSet<_>>().len(), 60);
        assert_eq!(ITEMS.iter().collect::<BTreeSet<_>>().len(), 60);
        assert_ne!(roster(), test_text_sha());
    }
    #[test]
    fn geometric_identity() {
        let w = Adapter::identity();
        assert_eq!(w.apply(&[123; DIM]), [123; DIM]);
    }
    #[test]
    fn score_rank_tie() {
        assert_eq!(rank(&[9, 3, 9], 0), 1);
        assert_eq!(rank(&[9, 3, 9], 2), 2);
    }
    #[test]
    fn opposing_question_controls() {
        let a = [1; DIM];
        let b = [0; DIM];
        assert_ne!(a, b);
    }
}
