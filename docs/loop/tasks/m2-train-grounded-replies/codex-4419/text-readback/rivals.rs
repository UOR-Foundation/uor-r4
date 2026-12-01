// Compare final saved teacher decisions with the bytes remaining in their reference.
// Every proposed alternate path is decoded explicitly from the original vocabulary.
use serde_json::{Value, json};
use std::{collections::BTreeMap, env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(args.len(), 6);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[0]).unwrap()).unwrap();
    let mut singles = BTreeMap::new();
    for id in 2..4096 {
        let bytes = tok.decode_bytes(&[id]);
        if let [byte] = bytes.as_slice() {
            singles.entry(*byte).or_insert(id);
        }
    }
    assert_eq!(singles.len(), 256);
    let mut targets = BTreeMap::new();
    for line in fs::read_to_string(&args[1]).unwrap().lines() {
        let row: Value = serde_json::from_str(line).unwrap();
        let ids: Vec<u32> = serde_json::from_value(row["target_ids"].clone()).unwrap();
        assert_eq!(ids.last(), Some(&1));
        assert!(!ids[..ids.len() - 1].contains(&1));
        assert!(
            targets
                .insert(row["id"].as_str().unwrap().to_owned(), ids)
                .is_none()
        );
    }
    assert_eq!(targets.len(), 8);
    let mut results = Vec::new();
    for tape in &args[2..] {
        let mut offsets = BTreeMap::<String, usize>::new();
        let mut counts = [[0usize; 3]; 2];
        for line in fs::read_to_string(tape).unwrap().lines() {
            let row: Value = serde_json::from_str(line).unwrap();
            let id = row["turn_id"].as_str().unwrap();
            let Some(target) = targets.get(id) else {
                continue;
            };
            let off = offsets.entry(id.to_owned()).or_default();
            let end = target.len() - 1;
            let gold = target[*off];
            assert_eq!(row["target"], gold);
            let remaining = tok.decode_bytes(&target[*off..end]);
            for (i, key) in ["token", "rival"].iter().enumerate() {
                let candidate = u32::try_from(row["evaluation"][key].as_u64().unwrap()).unwrap();
                assert!((1..4096).contains(&candidate));
                if candidate == gold {
                    assert_eq!(i, 0);
                    counts[i][0] += 1;
                } else {
                    let b = tok.decode_bytes(&[candidate]);
                    if candidate != 1 && !b.is_empty() && remaining.starts_with(&b) {
                        let mut path = target[..*off].to_vec();
                        path.push(candidate);
                        path.extend(remaining[b.len()..].iter().map(|c| singles[c]));
                        assert_eq!(tok.decode_bytes(&path), tok.decode_bytes(&target[..end]));
                        path.push(1);
                        assert_ne!(&path, target);
                        counts[i][1] += 1;
                    } else {
                        counts[i][2] += 1;
                    }
                }
            }
            *off += 1;
        }
        assert!(
            targets
                .iter()
                .all(|(id, t)| offsets.get(id) == Some(&t.len()))
        );
        assert_eq!(counts[0].iter().sum::<usize>(), 141);
        assert_eq!(counts[1].iter().sum::<usize>(), 141);
        let describe = |c: [usize; 3]| {
            json!({"same_original_id":c[0],"different_id_can_complete_same_bytes":c[1],
                                         "different_id_cannot_complete_same_bytes":c[2]})
        };
        results.push(
            json!({"tape":std::path::Path::new(tape).file_name().unwrap().to_str(),
             "winner":describe(counts[0]),"recorded_rival":describe(counts[1])}),
        );
    }
    println!("{}", serde_json::to_string_pretty(&results).unwrap());
}
