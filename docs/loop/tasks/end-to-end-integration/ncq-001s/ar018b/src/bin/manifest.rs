use ncq_ar018b_native_corpus_fractal::{
    sha, variants, Document, Manifest, BOOKS, MODEL_SHA, NUM_TOKENS, TOKENIZER_SHA,
};
use std::{env, fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;
fn main() {
    let a = env::args().collect::<Vec<_>>();
    assert_eq!(
        a.len(),
        4,
        "manifest GUTENBERG_FOLDER ORIGINAL_TOKENIZER OUTPUT_JSON"
    );
    let tokenizer = fs::read(&a[2]).unwrap();
    assert_eq!(sha(&tokenizer), TOKENIZER_SHA);
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer).unwrap();
    let mut documents = Vec::new();
    for id in BOOKS {
        let path = Path::new(&a[1]).join(format!("{id}.txt"));
        let source = fs::read(&path).unwrap();
        assert!(source.len() > 20_000);
        let source_sha256 = sha(&source);
        let data = String::from_utf8_lossy(&source);
        let marker = data
            .find("*** START OF")
            .expect("Gutenberg START marker required");
        let body_start = marker + data[marker..].find('\n').unwrap() + 1;
        let body = &data[body_start..];
        let mut offset = body.len() / 5;
        while !body.is_char_boundary(offset) {
            offset += 1;
        }
        let end = usize::min(body.len(), offset + 12_000);
        let mut end = end;
        while !body.is_char_boundary(end) {
            end -= 1;
        }
        let sample = &body[offset..end];
        let ids = t.encode(sample);
        assert!(
            ids.len() > NUM_TOKENS * 2,
            "window must contain ample BPE text"
        );
        let tokens = ids
            .iter()
            .take(NUM_TOKENS)
            .map(|&v| u16::try_from(v).unwrap())
            .collect::<Vec<_>>();
        assert!(!tokens.iter().all(|&v| v == 0));
        println!(
            "corpus id={id} source={} window={} tokens={} first_ids={:?}",
            source.len(),
            sample.len(),
            ids.len(),
            &tokens[..8]
        );
        documents.push(Document {
            gutenberg_id: id,
            source_url: format!("https://www.gutenberg.org/cache/epub/{id}/pg{id}.txt"),
            source_sha256,
            selection_offset_bytes: body_start + offset,
            sample_window_sha256: sha(sample.as_bytes()),
            encoded_window_tokens: ids.len(),
            variants: variants(&tokens, id),
        });
    }
    let m = Manifest {
        schema: "ar018b/gutenberg-public-domain-v1".to_owned(),
        frozen_model_sha256: MODEL_SHA.to_owned(),
        original_tokenizer_sha256: TOKENIZER_SHA.to_owned(),
        documents,
    };
    let bytes = serde_json::to_vec(&m).unwrap();
    fs::write(&a[3], &bytes).unwrap();
    println!(
        "manifest_sha256={} bytes={} docs={}",
        sha(&bytes),
        bytes.len(),
        m.documents.len()
    );
}
