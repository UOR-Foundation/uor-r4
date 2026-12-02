# Ordinary Wick capture for the clause placement comparison

The panel has 1,024 independent two-turn conversations, arranged in 512 early/late twins. The current user declares their home, gives the pending instruction and a neutral profile sentence in either order, gives the terminal instruction, and asks about their job. The other turn, gold tokens, original source addresses, stock first reply including EOS, prompt width and tokens outside the adjacent clauses match within each twin. The stock client uses its protocol 2 script entry point and a 48-token allowance per turn.

The panel crosses repeat/do not repeat, restate/omit, include/skip, and twice/once. It preserves all 32 pending instructions, four opening instructions and two terminal instructions from the immediate predecessor. The two declared values, two final questions, neutral sentence, complete first and second turns and case IDs are fresh relative to the indexed prior captures. The full turns and both value phrases undergo an exact token-subsequence scan of the pinned training stream. The unit tests clause placement on new fact and prompt combinations with established pending wording.

The address plan independently encodes each clause including the inter-sentence space, then matches it inside the independently encoded literal current-user frame between two standalone periods. It verifies the token offsets against the literal byte offsets. The plan is sealed before stock execution. After stock capture, the producer verifies the actual stock history and prompt bytes, repeats the exact check and adds the history length to both endpoints. A standalone separator space before the clause lies outside the address. If the tokenizer fuses that space with the first visible token, the address begins at that token. The terminating period is always one token at the exclusive end.

- `writer-input.json` and `home-writer-input.json` retain the predecessor's strict packet schemas. The latter includes the original source addresses and ordinary reply.
- `pending-addresses.jsonl` and `neutral-addresses.jsonl` contain one `{id,start,end}` record per case in main packet order. The offsets are zero-based absolute prompt token addresses. Each packet is supplied in a separate arm.
- `clause-address-plan.json` and `clause-address-proof.json` are evaluator sidecars. They carry literal clause text, byte spans, token IDs and surrounding period locations. The plan uses current-user frame offsets and the proof uses absolute offsets in the captured prompt.
- `address-readback.json` checks both strict files against the address proof, literal user messages and sealed relative plans. It checks that the preceding locator selected the later of the two clauses and independently matches the entire token tape outside their swap.

For replay, copy this directory's recipe files into a fresh owned Wick directory and restore the predecessor capture and frozen inputs at the paths in `collect.sh`. The script reuses the sealed producer and checks with the source delta in `tool.patch` and the address verifier in `addresses.rs`.

```bash
bash collect.sh prepare
bash collect.sh seal
bash collect.sh collect
bash collect.sh readback
```

The original run lives at `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-clause-span/capture`. Verify `BLIND.sha256` for the pre-stock scripts, literal annotations, and relative address plan. Verify `STOCK.sha256` for the native protocol transcripts and `CAPTURE.sha256` with its referenced manifests for the strict packets, proof and evaluator inputs.
