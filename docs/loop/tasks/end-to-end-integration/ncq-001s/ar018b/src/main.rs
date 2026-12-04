//! AR-018b native frozen UORBFY04 geometric corpus tracing.
//! Pure read-only Mac CPU replay. No model train, tokenizer change, or S21 TEST.
use ncq_ar018b_native_corpus_fractal::{
    sha, token_bytes, Manifest, BOOKS, MODEL_SHA, NUM_TOKENS, TOKENIZER_SHA,
};
use serde_json::json;
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};

fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        4,
        "ncq-ar018b-native-corpus-fractal ORIGINAL_UORBFY04 MANIFEST.json ORIGINAL_TOKENIZER"
    );
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[3]).unwrap();
    assert_eq!(sha(&mb), MODEL_SHA);
    assert_eq!(sha(&tb), TOKENIZER_SHA);
    let manifest_bytes = fs::read(&args[2]).unwrap();
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes).unwrap();
    assert_eq!(manifest.frozen_model_sha256, MODEL_SHA);
    assert_eq!(manifest.original_tokenizer_sha256, TOKENIZER_SHA);
    assert_eq!(manifest.documents.len(), 8);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), MODEL_SHA);
    let prepared = ButterflyV4Prepared::from_model(&model).unwrap();
    let dim = model.cfg.dim;
    let only = env::var("AR018B_ONLY")
        .ok()
        .map(|s| s.parse::<u32>().unwrap());
    if let Some(id) = only {
        assert!(BOOKS.contains(&id));
    }
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar018b/multi-document-native-geometry/1",
   "model_sha256":MODEL_SHA,"tokenizer_sha256":TOKENIZER_SHA,
   "manifest_sha256":sha(&manifest_bytes),"ambient_hidden_dim":dim,
   "documents":manifest.documents.len(),"only":only,
   "sample_steps":NUM_TOKENS,"conditions":["ordered","token_shuffled","block16_shuffled"],
   "all_native_reference_prepared_parity":true,"checkpoint_unchanged":true,
   "S21_test_sealed":true,"no_training":true})
    );
    let mut completed = 0usize;
    let mut source_count = 0usize;
    for doc in &manifest.documents {
        assert!(BOOKS.contains(&doc.gutenberg_id));
        if only.is_some_and(|id| id != doc.gutenberg_id) {
            continue;
        }
        assert_eq!(doc.variants.len(), 3);
        for v in &doc.variants {
            assert_eq!(v.tokens.len(), NUM_TOKENS);
            assert_eq!(sha(&token_bytes(&v.tokens)), v.sequence_sha256);
            let mut original = model.new_session();
            let mut faster = prepared.new_session();
            let mut last_key: Option<Vec<i32>> = None;
            for (position, &tok) in v.tokens.iter().enumerate() {
                let slot = usize::from(model.vocab_perm[usize::from(tok)]);
                let emb = model.embeddings[slot * dim..(slot + 1) * dim]
                    .iter()
                    .map(|&x| i32::from(x))
                    .collect::<Vec<_>>();
                let ref_out = model.step(tok, &mut original).unwrap();
                let fast = prepared.step_greedy(tok, &mut faster).unwrap();
                assert_eq!(ref_out.greedy_token, fast);
                assert_eq!(ref_out.hidden_coarse_q15, faster.last_hidden_coarse_q15());
                assert_eq!(ref_out.hidden_fine_q15, faster.last_hidden_fine_q15());
                assert_eq!(original.carry, faster.carry);
                assert_eq!(original.kv_mem, faster.kv_mem);
                let cache = faster.kv_last.as_ref().expect("frozen original KV read");
                assert!(cache.q_out.len() >= 64 && cache.c_out.len() >= 64);
                let candidate = cache.c_out[..64].to_vec();
                let memory = &original.kv_mem;
                let committed = memory.keys.last().map(|x| x.to_vec());
                assert_eq!(
                    memory.keys.len(),
                    position,
                    "one-token delayed original memory append must hold"
                );
                assert_eq!(
                    committed, last_key,
                    "original WK candidate must become physical stored key only next step"
                );
                last_key = Some(candidate.clone());
                assert_eq!(original.tokens_seen as usize, position + 1);
                let carry = original
                    .carry
                    .last()
                    .expect("original recurrent state")
                    .clone();
                println!(
                    "{}",
                    json!({"stage":"state","book":doc.gutenberg_id,
       "condition":v.condition,"position":position,"token_id":tok,
       "native_greedy":fast,"input_embedding":emb,
       "last_layer_carry":carry,
       "hidden_coarse":ref_out.hidden_coarse_q15,
       "hidden_fine":ref_out.hidden_fine_q15,
       "reader_q64":cache.q_out[..64].to_vec(),
       "writer_candidate_k64":candidate,
       "committed_prev_k64":committed,
       "lexical_coarse64":ref_out.coarse_scores.to_vec(),
       "native_memory_visible":memory.visible(),
       "writer_one_step_lag_verified":true})
                );
                source_count += 1;
            }
            completed += 1;
            eprintln!(
                "TRACED book={} condition={} steps={} total_steps={}",
                doc.gutenberg_id, v.condition, NUM_TOKENS, source_count
            );
        }
    }
    let expected = if only.is_some() {
        NUM_TOKENS * 3
    } else {
        BOOKS.len() * 3 * NUM_TOKENS
    };
    assert_eq!(source_count, expected);
    assert_eq!(sha(&model.to_bytes()), MODEL_SHA);
    println!(
        "{}",
        json!({"stage":"summary","streams":completed,
    "native_original_steps":source_count,"model_sha256":MODEL_SHA,
    "frozen_checkpoint_unchanged":true,"S21_test_unopened":true,
    "native_production_code_unchanged":true})
    );
}
