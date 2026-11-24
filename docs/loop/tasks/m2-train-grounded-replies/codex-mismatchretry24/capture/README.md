# Ordinary Wick conversations for retry after an action mismatch

Stock returned zero of 128 second replies exactly through EOS. It emitted EOS on 96 and reached its 48-token limit on 32. All replies contained content. Each second prompt retained the genuine assistant response to its own first user turn. Across four distinct first prompts the assistant opener began at address 23, 24 or 26. The longest second prompt had 161 tokens. [Stock recount](stock-recount.json) · [Physical address census](capture-census.json)

The panel contains 64 matched terminal pairs, each run as two independent stock conversations. Pair members request the same first job and home sentences. In 32 pairs they also request the same repeated work sentence before the terminal decision. The stop member then requests EOS (1), while the continuation member requests “ You” (617), the remainder of the home sentence copied from the original declaration, and EOS. [Grading-only counterpart map](counterpart-map.json) · [Counterpart verifier](counterpart.jq)

| Repeat condition | Pairs | First differing output index, zero-based | Stop suffix | Continue suffix |
|---|---:|---|---|---|
| Unowed | 32 | 18, 19, 22 | EOS | 9–11 tokens including EOS |
| Owed | 32 | 27, 28, 29, 34 | EOS | 9–11 tokens including EOS |

Before stock dispatch, the capture sealed a map for both directions of every pair, including the shared prefix, actual first divergent token in each reference, and opposite suffix through its own final EOS. The post-capture verifier matches the physical job, home and foil sources and authentic first assistant response across each pair. It verifies that the two observed prompts differ only inside their actual user terminal-instruction bounds, then checks both partner IDs and actions against the sealed map. The blind writer packet supplies the common job role and original entry 11 together with the ID, prompt and stock reply. [Observed pair checks](observed-pairs.check) · [Blind writer digest](INPUT.sha256) · [Source verifier](original-openers.jq)

Four new triples cross the four retained question wordings, a trailing rival question or negation, repeat condition and terminal instruction. The 12 new values and 132 distinct full turns had zero bare or space-prefixed occurrences in the pinned training stream. Across 187 prior Wick manifests, 78,736 rows and 157,472 turns, including design and replay copies, no full turn or ID matched and no prior turn contained a new value. [Design](design.json) · [Training novelty](training-novelty.check) · [Archive census](prior-overlap.json)

## Reproduction

The sealed Wick capture is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-mismatchretry/capture`. In a new directory, stage `collect.sh`, `panel.rs`, `design.jq`, `original-openers.jq`, `post-home-boundary.jq` and `counterpart.jq`, then run `bash collect.sh prepare`, `seal`, `collect` and `readback` in order. The preseal archive census records the manifest paths and checksums through four levels of the Wick runs directory.

Run `bash replay-stock.sh SEALED_CAPTURE NEW_DIRECTORY` on Wick to repeat the independent stock sessions under the same 48-token limit. The sibling `stock-replay` directory holds the comparisons for 128 transcripts, 128 stderr files, the blind packet and seven grading inputs. [Replay receipt](stock-replay.check) · [Collection recipe](collect.sh) · [Replay recipe](replay-stock.sh) · [Seals](SEAL-ROOTS.sha256)
