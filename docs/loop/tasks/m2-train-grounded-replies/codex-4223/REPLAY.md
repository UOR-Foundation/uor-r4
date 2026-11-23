# Reproduce the Wick comparison

The positive arms use the same fresh captured prompts, pinned D11 and existing integer writer. The supplied arm takes an externally verified current-turn coordinate. The other two arms receive the same strict blind packet, which omits the home address. The negative-only controls carry no gold home or target reply. Their primary outcomes are address admission and writer generation.

The [dispatcher](evidence/dispatch-wick.sh) checks the FIT and seven pinned inputs before running. The first stream replays the previous literal executable on the new blind packet. Its bytes must equal the rebuilt literal arm. The [original-source recount](../codex-homelocate23/evidence/recount.jq) searches for the complete gold value and its period inside the captured source turn, derives expected source indices independently, and scores every actual attempt. The [paired comparison](evidence/compare.jq) retains rows on which no writer attempt was made, separately from emitted token errors. Calibration on the previous sealed panel recovers 720/720 full-source successes, 720/720 pre-generation rejections and the late foil's 630 source-exact versus 646 text-exact replies.

On Wick, choose a new empty sibling for the replay outputs.

```sh
r=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homepara
bash "$r/analysis/replay-wick.sh" "$r" "$r-replay-$(date -u +%Y%m%dT%H%M%SZ)"
```

The [pinned evidence archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/464f6f7e257574d35702073adfc399e679cbcc63/results/codex/homepara-20261123) contains the six raw streams, original transcripts, input packets, exact candidate executable, independent grade and writer-source overlay. Its 13,213,229 bytes have SHA-256 `1caff35a5cbe404985b43108bd9c6194fdb9905b13ae0687817a49e23b502e9c`. The Wick copy is in `/mnt/plexpool/uor-r4-corpus/archives/codex-homepara-20261123`. Restore the [base writer source](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst) into `writer/`, then unpack this unit's overlay at its parent. All 1,311 archive members and 103 changed source files were checked against the originals after restore. Separate downloads from the pinned Hub revision and to the workstation verified the archive. [Archive verification](evidence/archive.check) · [Replay receipt](evidence/replay.check) · [Two-grader comparison](evidence/cross-check.json)

The supplemental [handoff census](evidence/handoff.jq) reads `results/relation.json` with conditions, recounted relation rows and the pinned token-pieces table. The [decoded first-error census](evidence/error-locations.jq) uses the same conditions and token table for each recounted arm. Both are reproducible from the archived streams and the inherited token table.
