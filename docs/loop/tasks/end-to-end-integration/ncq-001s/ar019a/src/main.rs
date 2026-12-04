//! Original native AR-019a causal scale falsification.
use ncq_ar019a_scale_causal_falsifier::{
    bytes, sha, Manifest, BOOKS, LOSS_PROBE_POS, MODEL_SHA, RANDOM_BOOKS, STEPS, TOKENIZER_SHA,
};
use serde_json::json;
use std::{env, fs};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4Config, ButterflyV4Model, ButterflyV4Prepared,
};

fn capture(
    model: &ButterflyV4Model,
    fast: &ButterflyV4Prepared,
    model_tag: &str,
    book: u32,
    condition: &str,
    tokens: &[u16],
    eligible: bool,
) -> (usize, u64, usize) {
    assert_eq!(tokens.len(), STEPS);
    let mut slow = model.new_session();
    let mut native = fast.new_session();
    let mut writer_prev: Option<Vec<i32>> = None;
    let mut correct = 0usize;
    let mut loss = 0u64;
    let mut probes = 0usize;
    for (pos, &token) in tokens.iter().enumerate() {
        let next = tokens.get(pos + 1).copied();
        let sampled = LOSS_PROBE_POS.contains(&pos);
        let measured = if sampled {
            let target = next.expect("loss probe must have a native next BPE");
            let mut scratch = slow.clone();
            let probe = model
                .research_native_target_loss_probe(token, target, &mut scratch)
                .expect("original native causal loss probe");
            Some((probe.loss, probe.coarse_loss, probe.fine_loss))
        } else {
            None
        };
        let out = model.step(token, &mut slow).unwrap();
        let predicted = fast.step_greedy(token, &mut native).unwrap();
        assert_eq!(
            out.greedy_token, predicted,
            "native reference/prepared greedy"
        );
        assert_eq!(out.hidden_coarse_q15, native.last_hidden_coarse_q15());
        assert_eq!(out.hidden_fine_q15, native.last_hidden_fine_q15());
        assert_eq!(slow.carry, native.carry);
        assert_eq!(slow.kv_mem, native.kv_mem);
        let last = native
            .kv_last
            .as_ref()
            .expect("registered original KV read");
        let q = last.q_out[..64].to_vec();
        let key = last.c_out[..64].to_vec();
        let committed = slow.kv_mem.keys.last().map(|a| a.to_vec());
        assert_eq!(committed, writer_prev);
        assert_eq!(slow.kv_mem.keys.len(), pos);
        writer_prev = Some(key.clone());
        let is_correct = next.is_some_and(|v| v == predicted);
        correct += usize::from(is_correct);
        if let Some((l, _, _)) = measured {
            loss = loss.saturating_add(l);
            probes += 1;
        }
        println!(
            "{}",
            json!({"stage":"state","model_tag":model_tag,
      "book":book,"condition":condition,"position":pos,
      "condition_evaluable":eligible,"token_id":token,
      "next_token_offline":next,"native_greedy":predicted,
      "native_next_token_correct":is_correct,
      "q64":q,"writer_k64":key,
      "coarse_hidden":out.hidden_coarse_q15,
      "fine_hidden":out.hidden_fine_q15,
      "committed_previous_writer_k64":committed,
      "original_native_hierarchical_loss_sampled":measured.map(|x|x.0),
      "sampled_original_native_coarse_loss":measured.map(|x|x.1),
      "sampled_original_native_fine_loss":measured.map(|x|x.2),
      "original_reference_prepared_exact":true,
      "writer_one_token_lag_exact":true})
        );
    }
    assert_eq!(probes, LOSS_PROBE_POS.len());
    println!(
        "{}",
        json!({"stage":"stream","model_tag":model_tag,
   "book":book,"condition":condition,"evaluable":eligible,
   "rows":STEPS,"native_next_token_correct_count":correct,
   "native_next_token_accuracy":(correct as f64)/255.0,
   "loss_probe_count":probes,"native_next_token_loss_sample_sum":loss})
    );
    eprintln!(
        "STREAM model={} book={} condition={} correct={}/255 probes={} sum={} evaluable={}",
        model_tag, book, condition, correct, probes, loss, eligible
    );
    (correct, loss, probes)
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(
        args.len(),
        3,
        "ar019a-native-runner FROZEN_UORBFY04 MANIFEST"
    );
    let source = fs::read(&args[1]).unwrap();
    assert_eq!(sha(&source), MODEL_SHA);
    let manifest_bytes = fs::read(&args[2]).unwrap();
    let manifest: Manifest = serde_json::from_slice(&manifest_bytes).unwrap();
    assert_eq!(manifest.schema, "ar019a/native-scale-falsifier/1");
    assert_eq!(manifest.documents.len(), BOOKS.len());
    assert_eq!(manifest.pretrained_model_sha256, MODEL_SHA);
    assert_eq!(manifest.tokenizer_sha256, TOKENIZER_SHA);
    let frozen = ButterflyV4Model::from_bytes(&source).unwrap();
    assert_eq!(sha(&frozen.to_bytes()), MODEL_SHA);
    let mut cfg = frozen.cfg;
    cfg.seed = 19_019_019;
    let mut untrained = ButterflyV4Model::new(ButterflyV4Config {
        seed: cfg.seed,
        ..cfg
    })
    .unwrap();
    untrained.set_vocab_perm(frozen.vocab_perm.clone()).unwrap();
    if frozen.kv.is_some() {
        untrained.enable_kv_read(19_019_201).unwrap();
        if frozen.kv.as_ref().unwrap().copy.is_some() {
            untrained.enable_copy_pointer().unwrap();
            if frozen.kv.as_ref().unwrap().copy.as_ref().unwrap().advance {
                untrained.enable_advancing_copy().unwrap();
            }
            let heads = frozen.kv.as_ref().unwrap().copy.as_ref().unwrap().heads();
            if heads > 1 {
                untrained.enable_kv_heads(heads).unwrap();
            }
        }
    }
    if frozen.has_lookback() {
        untrained.enable_lookback().unwrap();
    }
    assert_eq!(untrained.cfg.dim, frozen.cfg.dim);
    assert_eq!(untrained.cfg.layers, frozen.cfg.layers);
    assert_eq!(untrained.kv.is_some(), frozen.kv.is_some());
    assert_eq!(untrained.has_lookback(), frozen.has_lookback());
    let random_sha = sha(&untrained.to_bytes());
    assert_ne!(random_sha, MODEL_SHA);
    let frozen_fast = ButterflyV4Prepared::from_model(&frozen).unwrap();
    let random_fast = ButterflyV4Prepared::from_model(&untrained).unwrap();
    let only_book = env::var("AR019A_ONLY_BOOK")
        .ok()
        .map(|s| s.parse::<u32>().unwrap());
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar019a/scale-resolved-native-geometry/1",
   "frozen_model_sha256":MODEL_SHA,"untrained_model_sha256":random_sha,
   "untrained_seed":cfg.seed,
   "manifest_sha256":sha(&manifest_bytes),
   "original_manifest_sha256":manifest.prior_manifest_sha256,
   "frozen_dim":frozen.cfg.dim,"untrained_dim":untrained.cfg.dim,
   "untrained_kv_components_match":true,
   "book_ids":BOOKS,"random_book_ids":RANDOM_BOOKS,
   "loss_sample_positions":LOSS_PROBE_POS,"only_book":only_book,
   "original_S21_test_sealed":true,
   "original_checkpoint_unchanged":true,"no_optimizer_or_model_training":true})
    );
    let mut streams = 0usize;
    let mut steps = 0usize;
    for doc in &manifest.documents {
        assert!(BOOKS.contains(&doc.book));
        if only_book.is_some_and(|only| only != doc.book) {
            continue;
        }
        assert_eq!(doc.variants.len(), 10);
        for v in &doc.variants {
            assert_eq!(v.tokens.len(), STEPS);
            assert_eq!(sha(&bytes(&v.tokens)), v.sha256);
            capture(
                &frozen,
                &frozen_fast,
                "frozen",
                doc.book,
                &v.condition,
                &v.tokens,
                v.evaluable,
            );
            streams += 1;
            steps += STEPS;
            if RANDOM_BOOKS.contains(&doc.book)
                && ["ordered", "token_shuffled", "block16_shuffled"].contains(&v.condition.as_str())
            {
                capture(
                    &untrained,
                    &random_fast,
                    "untrained",
                    doc.book,
                    &v.condition,
                    &v.tokens,
                    v.evaluable,
                );
                streams += 1;
                steps += STEPS;
            }
        }
    }
    let expected_streams = if let Some(book) = only_book {
        10 + if RANDOM_BOOKS.contains(&book) { 3 } else { 0 }
    } else {
        BOOKS.len() * 10 + RANDOM_BOOKS.len() * 3
    };
    assert_eq!(streams, expected_streams);
    assert_eq!(steps, expected_streams * STEPS);
    assert_eq!(sha(&frozen.to_bytes()), MODEL_SHA);
    assert_eq!(sha(&untrained.to_bytes()), random_sha);
    println!(
        "{}",
        json!({"stage":"summary","completed_streams":streams,
   "actual_native_original_steps":steps,"loss_probe_count":streams*LOSS_PROBE_POS.len(),
   "no_training":true,"original_frozen_model_unchanged":true,
   "untrained_model_not_saved":true,"S21_test_unopened":true})
    );
}
