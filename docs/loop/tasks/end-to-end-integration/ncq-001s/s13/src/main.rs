use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::Path};
use uor_r4_native_vector::{
    butterfly_kvread::{kv_score, kv_sparsemax, kv_top_k, KV_KEY_DIM},
    butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared},
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

const PERSONS: [&str; 60] = [
    "Mara", "Niko", "Lena", "Orin", "Iris", "Davin", "Elena", "Roman", "Cleo", "Harun", "Mina",
    "Soren", "Talia", "Jules", "Ada", "Felix", "Rhea", "Kiran", "Nora", "Elias", "Alma", "Milo",
    "Sasha", "Emil", "Faye", "Linus", "Dina", "Rowan", "Gia", "Anton", "Vera", "Samir", "Hazel",
    "Dario", "Oona", "Caleb", "Livia", "Otto", "Leila", "Marco", "Nadia", "Silas", "Rina", "Alden",
    "Uma", "Pascal", "Willa", "Tomas", "Esme", "Rafi", "Pia", "Bram", "Yara", "Lucian", "Asha",
    "Nolan", "Zara", "Evan", "Noemi", "Tariq",
];
const VALUES: [&str; 60] = [
    "amber",
    "cobalt",
    "ivory",
    "opal",
    "cedar",
    "granite",
    "velvet",
    "linen",
    "copper",
    "silver",
    "bronze",
    "marble",
    "coral",
    "saffron",
    "indigo",
    "violet",
    "crimson",
    "scarlet",
    "pearl",
    "quartz",
    "bamboo",
    "leather",
    "cotton",
    "wool",
    "jade",
    "onyx",
    "topaz",
    "ruby",
    "emerald",
    "sapphire",
    "birch",
    "maple",
    "clay",
    "slate",
    "chalk",
    "papyrus",
    "moss",
    "sandstone",
    "flint",
    "basalt",
    "obsidian",
    "pumice",
    "willow",
    "spruce",
    "elm",
    "ash",
    "teak",
    "pine",
    "cinnamon",
    "nutmeg",
    "ginger",
    "clove",
    "mint",
    "thyme",
    "basil",
    "sage",
    "rosemary",
    "cumin",
    "parsley",
    "anise",
];
const EPOCHS: [usize; 6] = [0, 1, 2, 4, 8, 16];
const SEEDS: [u64; 3] = [11, 23, 37];
const TRAIN_ARTICLES: usize = 18;
const DEV_ARTICLES: usize = 6;
const TEST_ARTICLES: usize = 6;
const CLIP: i32 = 32_768;

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn split(article: usize) -> &'static str {
    if article < TRAIN_ARTICLES {
        "train"
    } else if article < TRAIN_ARTICLES + DEV_ARTICLES {
        "dev"
    } else {
        "test"
    }
}
fn passage(i: usize) -> String {
    format!(
        "{} carried the {}. {} carried the {}.",
        PERSONS[2 * i],
        VALUES[2 * i],
        PERSONS[2 * i + 1],
        VALUES[2 * i + 1]
    )
}
fn question(i: usize, side: usize) -> String {
    // Ordinary natural-language questions with the answer absent from the question.
    if (i + side) % 2 == 0 {
        format!("What did {} carry?", PERSONS[2 * i + side])
    } else {
        format!("Which item did {} carry?", PERSONS[2 * i + side])
    }
}
fn sample_text(i: usize, side: usize) -> String {
    format!("{} {}", passage(i), question(i, side))
}
fn token_indices(haystack: &[u16], needle: &[u16]) -> Vec<usize> {
    if needle.is_empty() || needle.len() > haystack.len() {
        return vec![];
    }
    haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(i, x)| (x == needle).then_some(i))
        .collect()
}
#[derive(Clone)]
struct Sample {
    article: usize,
    side: usize,
    q: [i32; KV_KEY_DIM],
    keys: Vec<[i32; KV_KEY_DIM]>,
    steps: Vec<usize>,
    gold: usize,
    other: usize,
    source_count: usize,
    tokens: usize,
}
impl Sample {
    fn gold_addr(&self) -> usize {
        self.steps.iter().position(|&x| x == self.gold).unwrap()
    }
    fn other_addr(&self) -> usize {
        self.steps.iter().position(|&x| x == self.other).unwrap()
    }
}
fn capture(model: &ButterflyV4Prepared, tok: &ByteBpeTokenizer, i: usize, side: usize) -> Sample {
    let protocol = DialogueProtocol::literal_roles_v2(tok).expect("protocol");
    let encoder = protocol.bind(tok).expect("protocol tokenizer match");
    let text = sample_text(i, side);
    let prefix = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(prefix.tokens[..4], [0, 55, 2728, 28]);
    assert_eq!(prefix.special_token_occurrences, 0);
    let ids: Vec<u16> = prefix
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    let source = tok.encode(&format!(" {}", passage(i)));
    let source_tokens: Vec<u16> = source
        .into_iter()
        .map(|x| u16::try_from(x).unwrap())
        .collect();
    let start = 4;
    assert_eq!(&ids[start..start + source_tokens.len()], source_tokens);
    let source_end = start + source_tokens.len();
    let locate = |word: &str| {
        let n: Vec<u16> = tok
            .encode(&format!(" {word}"))
            .into_iter()
            .map(|x| u16::try_from(x).unwrap())
            .collect();
        let matches = token_indices(&ids[4..source_end], &n);
        assert_eq!(
            matches.len(),
            1,
            "ambiguous/missing value {word} in article {i}: {matches:?}"
        );
        4 + matches[0]
    };
    let gold = locate(VALUES[2 * i + side]);
    let other = locate(VALUES[2 * i + (1 - side)]);
    assert_ne!(gold, other);
    let mut s = model.new_session();
    for &x in &ids {
        model.step_greedy(x, &mut s).unwrap();
    }
    let cache = s.kv_last.as_ref().expect("native read cache");
    let q: [i32; KV_KEY_DIM] = cache.q_out[..KV_KEY_DIM].try_into().unwrap();
    let all: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|idx| kv_score(&q, &s.kv_mem.keys[idx]))
        .collect();
    let top = kv_top_k(&all);
    assert_eq!(
        top.iter()
            .map(|&(a, _)| a + s.kv_mem.start)
            .collect::<Vec<_>>(),
        cache.picked
    );
    assert_eq!(top.iter().map(|&(_, v)| v).collect::<Vec<_>>(), cache.z);
    assert_eq!(kv_sparsemax(&cache.z).0, cache.p);
    let mut keys = vec![];
    let mut steps = vec![];
    for idx in s.kv_mem.start..s.kv_mem.keys.len() {
        let st = s.kv_mem.entry_step[idx];
        if st >= 4 && st < source_end {
            keys.push(s.kv_mem.keys[idx]);
            steps.push(st);
        }
    }
    assert!(steps.contains(&gold) && steps.contains(&other) && keys.len() > 8);
    Sample {
        article: i,
        side,
        q,
        keys,
        steps,
        gold,
        other,
        source_count: source_end - 4,
        tokens: ids.len(),
    }
}
fn samples(
    model: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    start: usize,
    end: usize,
) -> Vec<Sample> {
    (start..end)
        .flat_map(|i| (0..2).map(move |side| (i, side)))
        .map(|(i, side)| capture(model, tok, i, side))
        .collect()
}
#[derive(Clone, Serialize, Deserialize)]
struct Adapter {
    a: Vec<i32>,
    b: Vec<i32>,
    c: Vec<i32>,
}
impl Adapter {
    fn identity() -> Self {
        Self {
            a: vec![0; 64],
            b: vec![0; 64],
            c: vec![0; 64],
        }
    }
    fn apply(&self, q: &[i32; KV_KEY_DIM]) -> [i32; KV_KEY_DIM] {
        let mut out = [0; KV_KEY_DIM];
        for d in 0..64 {
            let next = (d + 1) % 64;
            let x = i64::from(q[d])
                + (i64::from(self.a[d]) * i64::from(q[d]) / 32768)
                + (i64::from(self.b[d]) * i64::from(q[next]) / 32768)
                + i64::from(self.c[d]);
            out[d] = x.clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32;
        }
        out
    }
    fn update(&mut self, s: &Sample, target: usize) -> bool {
        let q = self.apply(&s.q);
        let scores: Vec<i32> = s.keys.iter().map(|k| kv_score(&q, k)).collect();
        let gold = scores[target];
        let rival = (0..scores.len())
            .filter(|&i| i != target)
            .max_by(|&a, &b| scores[a].cmp(&scores[b]).then_with(|| b.cmp(&a)))
            .unwrap();
        if gold >= scores[rival] + 1024 {
            return false;
        }
        for d in 0..64 {
            let z = i64::from(s.keys[target][d]) - i64::from(s.keys[rival][d]);
            let delta = z / 512; // bounded fixed-rate integer surrogate, no derivative through top-K
            let a = delta * i64::from(s.q[d]) / 32768;
            let b = delta * i64::from(s.q[(d + 1) % 64]) / 32768;
            self.a[d] = (i64::from(self.a[d]) + a).clamp(-i64::from(CLIP), i64::from(CLIP)) as i32;
            self.b[d] = (i64::from(self.b[d]) + b).clamp(-i64::from(CLIP), i64::from(CLIP)) as i32;
            self.c[d] =
                (i64::from(self.c[d]) + delta).clamp(-i64::from(CLIP), i64::from(CLIP)) as i32;
        }
        true
    }
}
fn rank(scores: &[i32], index: usize) -> usize {
    1 + scores
        .iter()
        .enumerate()
        .filter(|&(i, &v)| v > scores[index] || (v == scores[index] && i < index))
        .count()
}
#[derive(Clone, Serialize)]
struct Grade {
    n: usize,
    top8: usize,
    first: usize,
    both_reciprocal: usize,
    median_rank: f64,
    mean_rank: f64,
    margins_mean: f64,
}
fn grade(ss: &[Sample], w: &Adapter, question_blind: bool) -> Grade {
    let mut ranks = vec![];
    let mut margins = vec![];
    let mut first = 0;
    let mut top8 = 0;
    let mut correct = vec![];
    for s in ss {
        let q = if question_blind {
            // non-question control: same fixed q for paired facts
            let pos = ss
                .iter()
                .find(|x| x.article == s.article && x.side == 0)
                .unwrap();
            &pos.q
        } else {
            &s.q
        };
        let query = w.apply(q);
        let scores: Vec<i32> = s.keys.iter().map(|k| kv_score(&query, k)).collect();
        let g = s.gold_addr();
        let o = s.other_addr();
        let r = rank(&scores, g);
        ranks.push(r);
        top8 += usize::from(r <= 8);
        first += usize::from(r == 1);
        margins.push(i64::from(scores[g]) - i64::from(scores[o]));
        correct.push(scores[g] > scores[o]);
    }
    let both = correct.chunks_exact(2).filter(|x| x[0] && x[1]).count();
    let mut sorted = ranks.clone();
    sorted.sort();
    Grade {
        n: ss.len(),
        top8,
        first,
        both_reciprocal: both,
        median_rank: if sorted.len() % 2 == 0 {
            (sorted[sorted.len() / 2 - 1] + sorted[sorted.len() / 2]) as f64 / 2.0
        } else {
            sorted[sorted.len() / 2] as f64
        },
        mean_rank: ranks.iter().map(|&r| r as f64).sum::<f64>() / ss.len() as f64,
        margins_mean: margins.iter().map(|&x| x as f64).sum::<f64>() / ss.len() as f64,
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Chosen {
    seed: u64,
    arm: String,
    epoch: usize,
    params: Adapter,
    dev_top8: usize,
    dev_first: usize,
    dev_both: usize,
    dev_mean_rank: f64,
}
#[derive(Serialize, Deserialize)]
struct Seal {
    schema: String,
    tokenizer_sha: String,
    checkpoint_sha: String,
    roster_sha: String,
    test_text_sha: String,
    train_articles: usize,
    dev_articles: usize,
    test_articles: usize,
    choices: Vec<Chosen>,
}
fn roster() -> String {
    let x = (0..TRAIN_ARTICLES + DEV_ARTICLES + TEST_ARTICLES)
        .flat_map(|i| (0..2).map(move |side| (i, side)))
        .map(|(i, s)| {
            format!(
                "{}|{}|{}|{}|{}|{}",
                split(i),
                i,
                PERSONS[2 * i + s],
                VALUES[2 * i + s],
                question(i, s),
                sample_text(i, s)
            )
        })
        .collect::<Vec<_>>()
        .join("\n");
    sha(x.as_bytes())
}
fn test_seal() -> String {
    let text = (TRAIN_ARTICLES + DEV_ARTICLES..TRAIN_ARTICLES + DEV_ARTICLES + TEST_ARTICLES)
        .flat_map(|i| (0..2).map(move |s| (i, s)))
        .map(|(i, s)| sample_text(i, s))
        .collect::<Vec<_>>()
        .join("\n");
    sha(text.as_bytes())
}
fn step_train(w: &mut Adapter, train: &[Sample], exchanged: bool, epoch: usize, seed: u64) {
    let mut order: Vec<usize> = (0..train.len()).collect();
    let mut x = seed ^ ((epoch as u64 + 1).wrapping_mul(0x9e3779b97f4a7c15));
    for j in (1..order.len()).rev() {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        order.swap(j, (x as usize) % (j + 1));
    }
    for idx in order {
        let s = &train[idx];
        let target = if exchanged {
            s.other_addr()
        } else {
            s.gold_addr()
        };
        w.update(s, target);
    }
}
fn compute_choices(train: &[Sample], dev: &[Sample]) -> Vec<Chosen> {
    let mut choices = vec![];
    for &seed in &SEEDS {
        for arm in ["aligned", "exchanged"] {
            let mut w = Adapter::identity();
            let mut snapshots = vec![(0usize, w.clone(), grade(dev, &w, false))];
            for epoch in 1..=16 {
                step_train(&mut w, train, arm == "exchanged", epoch, seed);
                if EPOCHS.contains(&epoch) {
                    snapshots.push((epoch, w.clone(), grade(dev, &w, false)));
                }
            }
            let &(epoch, ref params, ref g) = snapshots
                .iter()
                .max_by(|a, b| {
                    (a.2.top8, a.2.both_reciprocal, a.2.first)
                        .cmp(&(b.2.top8, b.2.both_reciprocal, b.2.first))
                        .then_with(|| b.2.mean_rank.total_cmp(&a.2.mean_rank))
                        .then_with(|| b.0.cmp(&a.0))
                })
                .unwrap();
            println!(
                "{}",
                json!({"split":"dev","seed":seed,"arm":arm,"selected_epoch":epoch,"grade":g})
            );
            choices.push(Chosen {
                seed,
                arm: arm.into(),
                epoch,
                params: params.clone(),
                dev_top8: g.top8,
                dev_first: g.first,
                dev_both: g.both_reciprocal,
                dev_mean_rank: g.mean_rank,
            });
        }
    }
    choices
}
fn main() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(
        args.len(),
        6,
        "USAGE: ... train|test TOKENIZER CHECKPOINT OUTDIR manifest.json"
    );
    let mode = &args[1];
    let tok_bytes = fs::read(&args[2]).unwrap();
    let ck_bytes = fs::read(&args[3]).unwrap();
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).expect("tokenizer");
    let model =
        ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&ck_bytes).unwrap()).unwrap();
    let dir = Path::new(&args[4]);
    fs::create_dir_all(dir).unwrap();
    let manifest = Path::new(&args[5]);
    match mode.as_str() {
        "train" => {
            assert!(!manifest.exists(), "preexisting lock: refuse refit");
            let train = samples(&model, &tok, 0, TRAIN_ARTICLES);
            let dev = samples(&model, &tok, TRAIN_ARTICLES, TRAIN_ARTICLES + DEV_ARTICLES);
            assert_eq!((train.len(), dev.len()), (36, 12));
            let frozen_train = grade(&train, &Adapter::identity(), false);
            let frozen_dev = grade(&dev, &Adapter::identity(), false);
            println!(
                "{}",
                json!({"split":"train","arm":"frozen","grade":frozen_train})
            );
            println!(
                "{}",
                json!({"split":"dev","arm":"frozen","grade":frozen_dev})
            );
            let choices = compute_choices(&train, &dev);
            let seal = Seal {
                schema: "ncq001s13/1".into(),
                tokenizer_sha: sha(&tok_bytes),
                checkpoint_sha: sha(&ck_bytes),
                roster_sha: roster(),
                test_text_sha: test_seal(),
                train_articles: TRAIN_ARTICLES,
                dev_articles: DEV_ARTICLES,
                test_articles: TEST_ARTICLES,
                choices,
            };
            let mut output = serde_json::to_vec_pretty(&seal).unwrap();
            output.push(b'\n');
            use std::io::Write;
            fs::OpenOptions::new()
                .create_new(true)
                .write(true)
                .open(manifest)
                .unwrap()
                .write_all(&output)
                .unwrap();
            println!(
                "{}",
                json!({"stage":"locked","manifest_sha":sha(&output),"roster_sha":seal.roster_sha,"test_text_sha":seal.test_text_sha,"choices":seal.choices.len()})
            );
        }
        "test" => {
            let bytes = fs::read(manifest).expect("train stage must precede TEST");
            let seal: Seal = serde_json::from_slice(&bytes).unwrap();
            assert_eq!(
                (
                    seal.schema.as_str(),
                    seal.tokenizer_sha.as_str(),
                    seal.checkpoint_sha.as_str()
                ),
                (
                    "ncq001s13/1",
                    sha(&tok_bytes).as_str(),
                    sha(&ck_bytes).as_str()
                )
            );
            assert_eq!(seal.roster_sha, roster());
            assert_eq!(seal.test_text_sha, test_seal());
            let test_done = dir.join("TEST-OPENED.lock");
            use std::io::Write;
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&test_done)
                .expect("TEST was already opened; no re-testing")
                .write_all(sha(&bytes).as_bytes())
                .unwrap();
            let test = samples(
                &model,
                &tok,
                TRAIN_ARTICLES + DEV_ARTICLES,
                TRAIN_ARTICLES + DEV_ARTICLES + TEST_ARTICLES,
            );
            assert_eq!(test.len(), 12);
            let identity = Adapter::identity();
            println!(
                "{}",
                json!({"split":"test","arm":"frozen","grade":grade(&test,&identity,false)})
            );
            for c in seal.choices {
                let g = grade(&test, &c.params, false);
                let blind = grade(&test, &c.params, true);
                println!(
                    "{}",
                    json!({"split":"test","arm":c.arm,"seed":c.seed,"epoch":c.epoch,"grade":g,"question_blind_control":blind})
                );
            }
            println!(
                "{}",
                json!({"stage":"test_consumed","test_text_sha":seal.test_text_sha,"manifest_sha":sha(&bytes)})
            );
        }
        _ => panic!("mode must be train or test"),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rank_stable_ties() {
        assert_eq!(rank(&[4, 3, 4], 0), 1);
        assert_eq!(rank(&[4, 3, 4], 2), 2);
    }
    #[test]
    fn dataset_split_values() {
        use std::collections::BTreeSet;
        assert_eq!(PERSONS.iter().copied().collect::<BTreeSet<_>>().len(), 60);
        assert_eq!(VALUES.iter().copied().collect::<BTreeSet<_>>().len(), 60);
        assert_ne!(roster(), test_seal());
    }
    #[test]
    fn adapter_identity() {
        let w = Adapter::identity();
        let q = [19; KV_KEY_DIM];
        assert_eq!(w.apply(&q), q);
    }
}
