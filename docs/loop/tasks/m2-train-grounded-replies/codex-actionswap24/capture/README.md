# Ordinary Wick capture for a terminal-action swap

Stock returned zero of 128 second replies exactly through EOS. It emitted EOS on 104, reached its 48-token limit on 24, and emitted content on every row. Each second prompt contains the first assistant response produced in that conversation. Across the four first user prompts the same assistant opener began at address 22, 24 or 25. The longest prompt had 157 tokens. [Stock recount](stock-recount.json) · [Physical addresses](capture-census.json)

Each of 64 pairs contains two independently executed ordinary conversations. Their user prompts differ only in the terminal instruction. The two responses requested by that pair share the initial job sentence and home sentence. For the 32 pairs that owe a job repeat, both requested responses also contain the repeated work sentence before their first divergence. At that divergence the stop response ends with EOS (1), and the continuation starts “ You” (617), copies the complete original home sentence and emits EOS. [Counterpart verifier](counterpart.jq) · [Per-row partner IDs, prefixes and suffixes](counterpart-map.json)

| Repeat condition | Pairs | First differing output index, zero-based | Stop suffix | Home suffix |
|---|---:|---|---|---|
| Unowed | 32 | 16, 17, 18 | EOS | 8 or 9 tokens including EOS |
| Owed | 32 | 24, 27, 28, 29 | EOS | 8 or 9 tokens including EOS |

The grading map was sealed in both directions before capture. The independent stock verifier checked that each actual pair's prompts were identical before and after the terminal instruction, that both sessions had the same observed first assistant response, and that the job, home and foil sources matched. The post-capture check then matched observed pair membership to every preregistered counterpart and reproduced the complete map from the captured references. The blind generation packet supplies the inherited job role and job entry 11, ID, physical prompt and ordinary reply. Partner IDs, action labels and reply suffixes belong to the grading data. [Observed membership check](observed-pairs.check) · [Writer input digest](INPUT.sha256)

Four new fact triples cross four retained job questions, two trailing rival types, repeat owed or unowed, and a terminal stop or home continuation. All 12 values and 132 distinct full turns had zero bare or leading-space occurrences in the pinned training token stream. The archive census covered 185 earlier manifests, 78,480 rows and 156,960 turns, including design and replay copies. It found zero matching IDs or full turns, and zero earlier turns containing any new value. [Crossing](design.json) · [Training check](training-novelty.check) · [Archive overlap](prior-overlap.json)

## Reproduction

The sealed Wick capture is `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-actionswap/capture`. In a new directory, stage `collect.sh`, `panel.rs`, `design.jq`, `original-openers.jq`, `post-home-boundary.jq` and `counterpart.jq`. Run `bash collect.sh prepare`, `seal`, `collect` and `readback` in order. The archive check binds the collection-time list of manifests found through four levels below Wick's runs root, excluding this unit's directory.

Run `bash replay-stock.sh SEALED_CAPTURE NEW_DIRECTORY` on Wick to repeat all 128 ordinary sessions at the same 48-token limit. The sibling `stock-replay` directory holds the digest comparison for transcripts, stderr files, the blind packet and seven grading inputs. [Replay receipt](stock-replay.check) · [Collection recipe](collect.sh) · [Replay recipe](replay-stock.sh) · [Capture seals](SEAL-ROOTS.sha256)
