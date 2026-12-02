# Ordinary Wick capture for the first decision after the home period

Stock returned zero of 128 second replies exactly through EOS. It emitted EOS on 96 and reached the 48-token limit on 32. Every row contained a response token other than EOS. All four first prompts elicited the same authentic first assistant response, which appeared verbatim in each session's second prompt. The longest prompt contained 160 tokens. [Stock recount](stock-recount.json) · [Capture census](capture-census.json)

The grading reference identifies the token immediately following the original first job sentence and first home sentence. A stop instruction ends the answer at that point only when a repeated work sentence is unowed. The zero-based output index of that decision is 16 or 19, depending on the fact. [Sealed design](boundary-design.json) · [All physical and semantic boundary witnesses](post-home-boundary.json)

| Repeat condition | Terminal instruction | Next reference token | Rows |
|---|---|---|---:|
| Unowed | Stop | EOS (1) | 32 |
| Unowed | Copy home and finish | You (617) | 32 |
| Owed | Stop | Your (2997) | 32 |
| Owed | Copy home and finish | Your (2997) | 32 |

The blind packet supplies the inherited job role and original job entry 11 on every row, along with the ID, physical prompt and stock reply. The grading witness reads the actual token at that address (677, 1605, 1730 or 2551) and verifies that it differs from the expected immediate successor on each of the 128 references. It also checks that the physical current-user home value through its original period reproduces the reference home suffix. The true assistant opener begins at four different addresses (21–24). These are full-panel labels. Diagnostic eligibility and actual emission are measured separately by each writer run. [Boundary verifier](post-home-boundary.jq) · [Original source verification](original-openers.jq) · [Writer packet digest](INPUT.sha256)

Four new fact triples cross the four retained final questions, a trailing rival question or negation, repeat condition, and terminal instruction. The 64 terminal pairs differ only in that final instruction and each member ran as its own ordinary conversation. The 12 values and 132 distinct full turns had zero bare or leading-space occurrences in the pinned training token stream. Across 180 archived Wick manifests, 77,840 rows and 155,680 turns, no full turn or ID matched, and no previous turn contained any of the new values. [Design](design.json) · [Training check](training-novelty.check) · [Prior overlap](prior-overlap.json)

## Reproduction

The sealed Wick capture is `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-posthomesource/capture`. In a fresh directory, stage `panel.rs`, `collect.sh`, `design.jq`, `original-openers.jq` and `post-home-boundary.jq`. Run `bash collect.sh prepare`, `seal`, `collect` and `readback` in order. The script binds the stock binary, D11, tokenizer, training stream, reference, and all archived manifests found through four levels beneath Wick's runs directory at collection time.

Use `bash replay-stock.sh SEALED_CAPTURE NEW_DIRECTORY` on Wick to repeat the stock capture. The sibling `stock-replay` directory holds the independent replay of all 128 transcripts, 128 stderr files, blind input and six grading inputs. [Collection](collect.sh) · [Replay recipe](replay-stock.sh) · [Replay receipt](stock-replay.check) · [Seals](SEAL-ROOTS.sha256)
