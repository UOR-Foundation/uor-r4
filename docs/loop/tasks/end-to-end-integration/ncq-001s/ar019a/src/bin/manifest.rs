use ncq_ar019a_scale_causal_falsifier::{
    sha, variants, Document, Manifest, BOOKS, MODEL_SHA, ORIGINAL_MANIFEST_SHA, RANDOM_BOOKS,
    TOKENIZER_SHA,
};
use serde_json::Value;
use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        4,
        "build_manifest ORIGINAL_AR018B_MANIFEST ORIGINAL_TOKENIZER OUTPUT"
    );
    let source = fs::read(&args[1]).unwrap();
    assert_eq!(sha(&source), ORIGINAL_MANIFEST_SHA);
    let old: Value = serde_json::from_slice(&source).unwrap();
    let tokbytes = fs::read(&args[2]).unwrap();
    assert_eq!(sha(&tokbytes), TOKENIZER_SHA);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokbytes).unwrap();
    let mut docs = Vec::new();
    for id in BOOKS {
        let d = old["documents"]
            .as_array()
            .unwrap()
            .iter()
            .find(|d| d["gutenberg_id"] == id)
            .unwrap();
        let prior = d["variants"].as_array().unwrap();
        let get = |name: &str| {
            prior.iter().find(|x| x["condition"] == name).unwrap()["tokens"]
                .as_array()
                .unwrap()
                .iter()
                .map(|x| x.as_u64().unwrap() as u16)
                .collect::<Vec<_>>()
        };
        let base = get("ordered");
        let tokens = variants(
            &tokenizer,
            id,
            &base,
            &get("token_shuffled"),
            &get("block16_shuffled"),
        );
        for v in &tokens {
            println!(
                "book={id} condition={} groups={} evaluable={} first_tokens={:?}",
                v.condition,
                v.group_count,
                v.evaluable,
                &v.tokens[..6]
            );
        }
        docs.push(Document {
            book: id,
            variants: tokens,
        });
    }
    let manifest = Manifest {
        schema: "ar019a/native-scale-falsifier/1".to_owned(),
        prior_manifest_sha256: ORIGINAL_MANIFEST_SHA.to_owned(),
        tokenizer_sha256: TOKENIZER_SHA.to_owned(),
        pretrained_model_sha256: MODEL_SHA.to_owned(),
        random_book_ids: RANDOM_BOOKS.to_vec(),
        documents: docs,
    };
    let output = serde_json::to_vec(&manifest).unwrap();
    fs::write(&args[3], &output).unwrap();
    println!("MANIFEST_SHA256={} bytes={}", sha(&output), output.len());
}
