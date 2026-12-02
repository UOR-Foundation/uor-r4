# Ordinary Wick capture for the pending sentence locator

The panel has 1,024 determinate two-turn conversations in 512 early/late twins and 128 conflict conversations in 64 order-swapped twins. Both declarations, their physical value addresses, the actual first assistant reply including EOS, the opening and terminal instructions, the final question, and the token tape outside the adjacent clause swap match within a twin. The stock client uses its protocol 2 script entry point and a 48-token allowance per turn.

The determinate cohort reuses all 32 prior pending commands from repeat/do-not-repeat, restate/omit, include/skip and twice/once. The other sentence contains a job noun with the same token id as the relation in the original user assertion. The conflict cohort puts opposed commands from the same family, plain scope and familiar job referent in the two positions, with no priority marker. The conditions balance command order across all four families. The repeat clause is tracked as the primary address in both orders for the conflict control. Both commands have equal authority. A conflict has a known two-sentence opening and null decision, answer and through-EOS gold.

The two values, two questions, neutral sentence, both complete turns, and case IDs are fresh relative to the indexed predecessor captures. The frozen training stream is checked for the full turns and both declared values as exact token subsequences, with and without a leading space.

`home-writer-input.json` preserves the prior six-field writer packet, and `writer-input.json` preserves the prompt-only packet. Each position stream in `first-addresses.jsonl` and `second-addresses.jsonl` has one strict `{id,start,end}` record per case in main packet order. The same two physical ranges are available in `primary-addresses.jsonl` and `other-addresses.jsonl` for the role-tracked controls. These four streams and the evaluator's `conditions.json`, references and proofs are separate files. The native arm receives only the six-field packet.

The producer independently encodes each clause between the surrounding period tokens and verifies it against the literal byte offsets. The plan is sealed before stock execution. It checks the full stock conversation and binds both ranges to the captured prompt by adding the authentic history length. The addresses are zero-based, half-open, and exclude the final period and any standalone separator space.

Restore the pinned predecessor at the path in `collect.sh`, copy this recipe and the prior-manifest index into a new owned Wick root, and run the four phases there.

```bash
bash collect.sh prepare
bash collect.sh seal
bash collect.sh collect
bash collect.sh readback
```

The sealed packet lives in `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-native-locator/capture`. `BLIND.sha256` binds the pre-stock scripts, annotations and relative address plan. `STOCK.sha256` binds the authentic protocol transcripts. Verify `CAPTURE.sha256` and the manifests it names to check the dispatch inputs, addressed proof, stock replies and evaluator references.
