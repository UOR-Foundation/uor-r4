// Detached decoding of sealed outputs. No model state or scoring enters this check.
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn rows(file: &str) -> Vec<Value> {
    fs::read_to_string(file)
        .unwrap()
        .lines()
        .map(|s| serde_json::from_str(s).unwrap())
        .collect()
}

fn ids(json: &Value) -> Vec<u32> {
    json.as_array()
        .unwrap()
        .iter()
        .map(|v| {
            let id = u32::try_from(v.as_u64().unwrap()).unwrap();
            assert!((1..4096).contains(&id));
            id
        })
        .collect()
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    assert!(args.len() == 3 || args.len() == 5);
    let bytes = fs::read(&args[0]).unwrap();
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).unwrap();
    let mut targets = BTreeMap::new();
    let mut example = None;
    for row in rows(&args[1]).into_iter().chain(rows(&args[2])) {
        let target = ids(&row["target_ids"]);
        assert_eq!(target.last(), Some(&1));
        assert!(!target[..target.len() - 1].contains(&1));
        if row["pair"] == 2 && row["supported"] == true && row["variant"] == "constructed_edit" {
            assert_eq!(target[9..11], [68, 382]);
            let mut alternative = target.clone();
            alternative[9..11].copy_from_slice(&[1000, 85]);
            assert_ne!(alternative, target);
            let visible = |ids: &[u32]| tokenizer.decode_bytes(&ids[..ids.len() - 1]);
            assert_eq!(visible(&target), visible(&alternative));
            assert_eq!(tokenizer.decode_bytes(&[68, 382]), b"bes");
            assert_eq!(tokenizer.decode_bytes(&[1000, 85]), b"bes");
            assert_eq!(tokenizer.decode_bytes(&[68, 85]), b"bs");
            example = Some(
                json!({"offset":9,"reference":[68,382],"equivalent":[1000,85],
                "shared_bytes":"bes","full_visible_reply_and_terminal_eos_equal":true}),
            );
        }
        assert!(
            targets
                .insert(row["id"].as_str().unwrap().to_owned(), target)
                .is_none()
        );
    }
    assert_eq!(targets.len(), 16);
    let mut out = json!({"paired_segmentation_witness":example.unwrap()});
    if args.len() == 5 {
        let mut seen = BTreeSet::new();
        let mut exact_text = 0;
        let mut exact_text_eos = 0;
        for (index, path) in args[3..].iter().enumerate() {
            for row in rows(path) {
                let train = row[if index == 0 { "arm" } else { "train_arm" }]
                    .as_str()
                    .unwrap();
                if index == 0 && train == "frozen" {
                    continue;
                }
                let serve = if index == 0 {
                    train
                } else {
                    row["serve_mode"].as_str().unwrap()
                };
                assert!(
                    ["exposed", "masked"].contains(&train)
                        && ["exposed", "masked"].contains(&serve)
                );
                assert_eq!(index == 0, train == serve);
                let id = row["id"].as_str().unwrap();
                let seed = row["seed"].as_u64().unwrap();
                assert!([441600, 441601].contains(&seed));
                assert!(seen.insert((seed, train.to_owned(), serve.to_owned(), id.to_owned())));
                let target = &targets[id];
                let obs = &row["ordinary"];
                let reply = ids(&obs["generated_ids"]);
                let eos = reply.last() == Some(&1);
                assert_eq!(eos, obs["stop"] == "eos");
                let body = if eos {
                    &reply[..reply.len() - 1]
                } else {
                    &reply[..]
                };
                assert_eq!(tokenizer.decode(body), obs["text"].as_str().unwrap());
                let same = tokenizer.decode_bytes(body)
                    == tokenizer.decode_bytes(&target[..target.len() - 1]);
                exact_text += usize::from(same);
                exact_text_eos += usize::from(same && eos);
            }
        }
        assert_eq!(seen.len(), 128);
        out["ordinary_outputs"] = json!({"unique_rows":seen.len(),"exact_visible_bytes":exact_text,
            "exact_visible_bytes_and_natural_eos":exact_text_eos});
    }
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
