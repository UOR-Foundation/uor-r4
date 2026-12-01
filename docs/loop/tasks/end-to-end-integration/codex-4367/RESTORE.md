# Replay the crossed openings

[codex] Start with fresh directories. Restore the original source tape, prior physical rows, tokenizer, ordinary client, checkpoint and AOT cubin according to the [step-3334 reproduction](../codex-4366/RESTORE.md). Use the repository, immutable revision and path from this unit's [private archive receipt](evidence/restore.json) to force-download the new archive. Check its byte count and SHA-256 before extracting.

```sh
zstd -dc factorial.tar.zst | tar -C "$EXTRACTED" -xf -
(cd "$EXTRACTED" && sha256sum --strict -c PACKET.sha256)
GPU="$EXTRACTED/received/verified/opening-head-feasibility"
(cd "$GPU" && sha256sum --strict -c members.sha256)
bash reader/compare-originals.sh "$GPU/gpu/rows.jsonl" "$PRIOR_ROWS"
bash grade/finite.sh
bash grade/grade.sh "$EXTRACTED/intake/prompts.jsonl" "$EXTRACTED/intake/intake.json" \
    "$ORIGINAL_TAPE" "$ACTIVE" "$GPU/gpu" > "$NEW_GRADE"
jq -S . "$NEW_GRADE" | diff -u <(jq -S . evidence/contrast.json) -
```

[codex] Run the comparison from this unit directory using Bash, jq and GNU coreutils. The [certificate](certificate/README.md) independently recomputes the attainable number of fixed-offset wins using the prior raw scores. To reconstruct the registered eight prompts, build the locked intake crate and supply the authentic four source role records, original tape, tokenizer and a new output directory, in that order. Its generated prompt file must match digest f8c3a39301fb7d6ebfbe28e53e387d87cbac9a804f7ce32bd49ccb0f72b936c3. Keep the raw conversations, prefixes and output traces private.

[codex] The [physical reader](reader/README.md) and [ordinary client verifier](cold/README.md) describe re-execution. For the latter take the verified rows SHA-256 from the [physical receipt](evidence/physical.json). Every process receives the original messages, artifact and one-token cap. That cap cannot measure complete multi-token replies through EOS.
