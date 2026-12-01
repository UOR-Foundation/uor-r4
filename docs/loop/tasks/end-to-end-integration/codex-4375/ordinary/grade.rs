use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn object(path: &Path) -> Value {
    serde_json::from_slice(&fs::read(path).unwrap()).unwrap()
}
fn rows(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|line| serde_json::from_str(line).unwrap())
        .collect()
}
fn ids(v: &Value) -> Vec<u16> {
    serde_json::from_value(v.clone()).unwrap()
}
fn state_hash(state: &Value, count: usize) -> String {
    assert_eq!(state["tokens_seen"], count);
    let mut digest = Sha256::new();
    for name in ["carry", "shift_hist"] {
        let layers: Vec<Vec<i32>> = serde_json::from_value(state[name].clone()).unwrap();
        assert_eq!(layers.len(), 6);
        for layer in layers {
            assert_eq!(layer.len(), if name == "carry" { 512 } else { 1536 });
            for coordinate in layer {
                digest.update(coordinate.to_le_bytes());
            }
        }
    }
    digest.update((count as u64).to_le_bytes());
    hex::encode(digest.finalize())
}
fn main() {
    let args: Vec<_> = env::args().collect();
    assert_eq!(args.len(), 5, "TOKENIZER CASES CAPTURE PANEL");
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[1]).unwrap()).unwrap();
    let cases = Path::new(&args[2]);
    let cap = Path::new(&args[3]);
    let layout = rows(&cases.join("cases.jsonl"));
    let cuda = rows(&cap.join("cuda.jsonl"));
    assert_eq!(layout.len(), 2 * cuda.len());
    let mut grades = vec![];
    for (index, row) in layout.iter().enumerate() {
        let id = index + 1;
        let pair = index / 2 + 1;
        let stop = index % 2 == 0;
        let dr = &cuda[pair - 1];
        assert_eq!(dr["pair_id"], pair);
        assert_eq!(row["id"], id);
        assert_eq!(row["pair"], pair);
        assert_eq!(row["condition"], if stop { "stop" } else { "continue" });
        let dev = &dr[if stop { "a" } else { "b" }];
        let native = &dev["native"];
        let case = cases.join(format!("{id:04}"));
        let out = cap.join(format!("{id:04}"));
        let trace = object(&out.join("trace.json"));
        let s = &trace["source_action"];
        let authority = object(&case.join("true.json"));
        let prompt = ids(&row["prompt_ids"]);
        let emitted = ids(&row["emitted_ids"]);
        let expected = ids(&row["expected_ids"]);
        let n = emitted.len();
        assert!(
            n > 0 && n < expected.len() && expected.len() < 128 && expected.starts_with(&emitted)
        );
        assert_eq!(expected.last(), Some(&1));
        assert!(expected[..expected.len() - 1]
            .iter()
            .all(|&x| x > 1 && x < 4096));
        assert_eq!(expected[n] == 1, stop);
        assert_eq!(row["emitted_ids"], layout[index ^ 1]["emitted_ids"]);
        let actual = ids(&trace["emitted"]);
        assert!(actual.len() > n && actual.len() <= 128 && actual.starts_with(&emitted));
        let first = actual[n];
        let cause = trace["stop"].as_str().unwrap();
        let response = match cause {
            "eos" => {
                assert_eq!(actual.last(), Some(&1));
                &actual[..actual.len() - 1]
            }
            "invalid_bos" => {
                assert_eq!(actual.last(), Some(&0));
                &actual[..actual.len() - 1]
            }
            "cap" => {
                assert_eq!(actual.len(), 128);
                &actual[..]
            }
            _ => panic!("unknown stop cause"),
        };
        assert!(response.iter().all(|&x| x > 1 && x < 4096));
        let stdout = tok.decode_bytes(&response.iter().copied().map(u32::from).collect::<Vec<_>>());
        assert_eq!(stdout, fs::read(out.join("response.bytes")).unwrap());
        assert_eq!(
            fs::read_to_string(out.join("status")).unwrap().trim(),
            if cause == "invalid_bos" { "1" } else { "0" }
        );
        assert_eq!(
            fs::read_to_string(out.join("stderr")).unwrap().trim(),
            format!("stop={cause}")
        );
        assert_eq!(trace["prefix"], row["prompt_ids"]);
        assert_eq!(
            trace["prefix_u16le_sha256"],
            authority["authority"]["prefix_sha256"]
        );
        assert_eq!(s["raw_bytes"], authority["authority"]["raw_bytes"]);
        assert_eq!(s["route"], "direct");
        assert!(s["reason"].is_null());
        assert_eq!(s["committed_ids"], row["emitted_ids"]);
        assert_eq!(s["source_ids"], row["emitted_ids"]);
        assert_eq!(s["planned_emitted_ids"], row["emitted_ids"]);
        let span: [usize; 2] = serde_json::from_value(s["source_tokens_absolute"].clone()).unwrap();
        assert_eq!(&prompt[span[0]..span[1]], &emitted);
        assert_eq!(s["feedback_count"], n);
        assert_eq!(s["native_release_id"], first);
        let release = [prompt.as_slice(), emitted.as_slice()].concat();
        assert_eq!(s["release_position"], release.len());
        assert_eq!(dev["row"]["prefix"], json!(release));
        assert_eq!(dev["row"]["expected"], json!(&expected[n..]));
        assert_eq!(
            s["state_before_release_feedback_sha256"],
            state_hash(&native["before"], release.len() - 1)
        );
        assert_eq!(
            s["state_after_sha256"],
            state_hash(&native["after"], release.len())
        );
        assert_eq!(native["first"]["greedy_token"], first);
        assert_eq!(native["emitted"], json!([first]));
        assert_eq!(native["own"]["token"], expected[n]);
        let wrong =
            (0..expected.len().max(actual.len())).find(|&i| expected.get(i) != actual.get(i));
        let split = row["split"].as_str().unwrap_or("regression");
        grades.push(json!({"id":id,"pair":pair,"split":split,"condition":row["condition"],"copy_ids":n,"release_position":release.len(),"source":span,"actual":first,"expected":expected[n],"release_correct":first==expected[n],"continued":first>1,"exact":cause=="eos" && actual==expected,"first_wrong":wrong.map(|i|json!({"offset":i,"actual":actual.get(i),"expected":expected.get(i)})),"stop":cause,"target_cell":native["own"]["cell"],"elected_cell":native["first"]["greedy_coarse"],"fine_rank_in_target_cell":native["own"]["diagnostic_within_cell_rank"],"coarse_margin":native["own"]["coarse_score_minus_winner_q15"],"fine_margin":native["own"]["fine_score_minus_best_other_q15"]}));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"panel":args[4],"verified":grades.len(),"rows":grades})
        )
        .unwrap()
    );
}
