# Matched ordinary evaluation

The evaluator reads the two immutable step-3422 endpoints with the same original #4360 AOT sm_89 serving cubin used by #4364. It verifies checkpoint hashes before creating a CUDA context. The optional TRAIN-only parent check uses the original step-3333 artifact. Run the pinned prior calibration on the same physical RTX 4090 before use and seal its receipts with the evaluation.

```sh
matched-human-eval check-train TRAIN_TAPE TRAIN_ROLES
CUDA_DISABLE_PTX_JIT=1 matched-human-eval gpu TRAIN_TAPE TRAIN_ROLES SERVING_CUBIN FINAL_MODEL MODEL_SHA ARM NEW_GPU_DIR
matched-human-eval cold TRAIN_TAPE TRAIN_ROLES ORIGINAL_CLI TOKENIZER FINAL_MODEL MODEL_SHA GPU_DIR GPU_ROWS_SHA NEW_COLD_DIR
matched-human-eval compare ZERO_GPU_DIR ZERO_REPORT_SHA PAIRED_GPU_DIR PAIRED_REPORT_SHA > comparison.json
```

`ARM` is `zero`, `paired`, or `parent`. Use fresh directories and `umask 077` on invocation. GPU output is `rows.jsonl` and `report.json`. The registered generation cap is 128. GPU generation uses the causal prefix and fixed EOS diagnostic sentinels, self-feeds masked-free greedy outputs to EOS or the cap, and repeats the generation as a sham. The native Rust reference checks all emitted IDs and the physical opening's prefill carry and shifts, hidden words, coarse scores, route, read-slot IDs, elected token, and first transition. Later physical internal states are outside the CUDA batch trace ABI. A separate one-step launch after generation obtains original-target and elected-group fine scores, and must preserve the blind opening transition.

Use the original frozen CLI on Wick. It receives only the original causal role arrays. The cold verifier compares full prefix IDs and their digest, all emitted IDs, EOS or cap, and exact decoded byte output against the physical rows. It independently rechecks the raw ID grade with original targets and checks the original answer byte representation. The fixtures test first-wrong ID, early/late EOS, and censored incomplete generations. Both arms retain per-row output plus original, partner and strongest rival scores. The comparison reports both-first and both-exact pair counts, discordance, micro and family-macro rates, largest-family versus other-family counts and same-group versus cross-group scores. A lower stable eligible slot wins a tie. Margin wins require strict positivity. Same-group partner margins use fine scores; cross-group margins use coarse scores.

## Exploratory held reservation

The 26 reserved pairs (52 sides, 21 normalized target-wording families) are drawn from the archived QuAC TRAIN split. The reservation and independent chronology audit show zero source component, target family and opposing historical-to-target overlap. The official QuAC validation file stays unopened. Report the largest held family and the remaining held families independently from the largest TRAIN family. The held set has 24 cross-group pairs and two same-group pairs.

Before either held command, the top lab session must issue a separate digest-pinned held release when the verified TRAIN comparison reports at least one pair with both correct first IDs in either trained arm. Supply a release JSON with `schema:"uor-r4-held-release/1"`, `decision:"release"`, `lab:"codex"`, `held_roster_sha256`, `comparison_sha256`, and `train_first_both_correct_max`. The exact previously produced TRAIN `comparison.json` must be beside the release file. The verifier checks it before opening the held path and accepts only the two artifact hashes named in that comparison. The original TRAIN roster in the following commands is the 101-pair graph-first roster, which is required to recheck chronology and split overlap. It is distinct from the 89-pair treatment tape.

```sh
CUDA_DISABLE_PTX_JIT=1 matched-human-eval held-gpu HELD_ROSTER ORIGINAL_TRAIN_ROSTER TOKENIZER RELEASE RELEASE_SHA SERVING_CUBIN FINAL_MODEL MODEL_SHA ARM NEW_GPU_DIR
matched-human-eval held-cold HELD_ROSTER ORIGINAL_TRAIN_ROSTER TOKENIZER RELEASE RELEASE_SHA ORIGINAL_CLI FINAL_MODEL MODEL_SHA GPU_DIR GPU_ROWS_SHA NEW_COLD_DIR
matched-human-eval compare ZERO_HELD_GPU_DIR ZERO_REPORT_SHA PAIRED_HELD_GPU_DIR PAIRED_REPORT_SHA
```

Release does not tune gains or change denominators. Held input verification preserves the original role sequence and checks a unique positive passage span, both original stored token arrays and all original assistant closures. Keep tapes, role arrays, targets, traces and raw outputs private.

The optional `weight_delta` binary inventories the on-disk signed parameters in two matched snapshots. It opens the registered step-3333 parent, checks the supplied SHA-256 and native step of each arm, and requires the same configuration and token permutation and coverage of all 15,130,880 parameter words. Run `weight_delta PARENT ZERO ZERO_SHA PAIRED PAIRED_SHA STEP`. Supply hashes from independently verified snapshot receipts. A parameter difference locates a change in stored weights. Its effect on replies is measured separately through the ordinary client.

The completed TRAIN comparison has SHA-256 `4cacb5f3e52ff3a69e8cff2d77efe4cde25f44ee87121e245267c544d4a708a9` and zero qualifying pairs. The top session issued no held release. The archival source pins that comparison before any held input may be read. A caller-provided replacement comparison cannot authorize these reserved rows. The published launch ELF and its original source at commit `174f54877517d8cc44f63986c8fe9b123f3cd127` remain in the research record.
