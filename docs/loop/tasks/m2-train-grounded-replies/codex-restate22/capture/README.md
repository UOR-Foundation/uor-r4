# Matched ordinary conversations on Wick

The capture root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-restate-pending/capture`. The #4184 stock `uor-chat` runs both turns in one process under protocol 2 with the frozen D11 artifact and tokenizer and a 48-token per-turn budget. Every second prompt contains the actual first assistant token tape through its emitted EOS. The original user turn provides the job declaration and the current user turn provides the residence declaration. Each pair of declaration values shares its first token ID, while the rest of the declaration identifies a unique contiguous physical span ending in the actual source period.

Four value pairs switch assignments, yielding eight ordered job and home value combinations. Each combination varies the job/home order, the present/now question, repeat/omit wording and intent, and the independent finish/append-home instruction. The two opening families, `historical_give` and `role_then_assignment`, are balanced across the eight combinations. The #4184 bound writer got all 64 first tokens and both physical sentences correct in each of the four selected family/order cells. The capture holds mention order aligned with requested order.

- `wording_group` binds 128 four-way comparisons. The repeat instruction is the only user-text difference, with the same intended action, gold IDs through EOS, and addressed original facts.
- `repeat_pair` binds 256 two-way comparisons. Only the repeat instruction changes and the meaning flips between an additional sourced job sentence and omission. The request to finish or append home stays fixed.
- `order_pair` and `terminal_pair` bind 256 pairs each. They exchange requested sentence order or the terminal instruction respectively, with every other user byte fixed.

The `repeat_wording` families are the original `repeat_contrast` anchor, the original `restate_omit` gap, and two held families `held_a` and `held_b`. Each provides 64 repeat and 64 omit rows. The `stratum` values are `recognized_anchor`, `predecessor_gap`, and `held_transfer`. The answer is the two requested sentences, the additional job sentence if owed, the final home sentence if requested, and EOS.

## Inputs and receipts

- `home-writer-input.json` has the existing fixed job and home form IDs and case rows with only `id`, `prompt`, `ordinary_reply`, the fixed legacy `role` field, and original `job_entry_start` and `home_entry_start`. `writer-input.json` is the separately verified prompt-only sidecar, with exactly `id` and `prompt` in each row. The opaque case ID hashes the user script bytes. The capture does not supply a repeat bit, gold answer, wording stratum, or expected continuation to the writer.
- `reference-final.json` contains the literal role-sentence specification encoded under the pinned tokenizer and terminated with EOS ID 1. A second Rust parser reads the raw user text, binds sentence and role spans, and reconstructs the intended role sequence independently of the panel generator. `reference-with-history.json` joins the authentic first prompt, generated reply, and stop reason. `records.jsonl` joins the raw scripts and transcripts.
- `source-spans.json` identifies the physically addressed values and periods, and `order-annotations.json` binds each ordinal and role to the current-user fence and associated original fact entry. `action-annotations.json` holds the repeat and terminal request ranges. The inherited `repeat_negator` annotation is the omission cue, which can be a quantity restriction. `relation-spans.json` identifies the authenticated job connector and its current-user same-token decoy. All token ranges are half-open coordinates on the full prompt tape.
- `ordinary-replies.json` records the unmodified client's second turn IDs and stop reason for each row. Reaching the budget remains a measured outcome.

Before stock dispatch, the checked design had zero exact overlaps in values, complete user turns, case IDs, or held repeat instructions against 113 prior manifests and 33,408 prior cases. A rejected draft had one overlapping value and first turn and never ran the model. The census, immutable novelty checks, and root manifest bind the final design. The initial cardinality and jq preflight failures also remain under `rejected-design/`.

## Replay

On Wick, create a new owned capture root and copy `collect.sh`, `design.jq`, `readback.jq`, `predecessor-openers.json` and `tool/` into it. Use the same Rust release toolchain and pinned dependency locations retained in `tool/Cargo.toml`. Preserve rejected root records if replaying the exact seal recipe and start with the following commands from the new capture directory.

```bash
CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
owned-capture-target/release/third-period-ordinary-capture "$PWD" prepare > prepare.log 2>&1
owned-capture-target/release/third-period-ordinary-capture "$PWD" check-relation > relation-preflight.log 2>&1
./collect.sh preflight
./collect.sh seal
./collect.sh collect
./collect.sh readback
```

`BLIND.sha256` seals the references, stock scripts and recipe before model dispatch. `STOCK.sha256` binds the raw transcripts, stderr and capture timestamps. `INPUT.sha256`, `ADDRESSES.sha256`, `REFERENCES.sha256` and `ORDINARY.sha256` independently bind the derived packets. `CAPTURE.sha256` binds their identities and the readback. The named files are retained on Wick and the local receipt records their hashes.

The design and dispatch checks passed before stock capture began at 01:33:22 UTC on 23 November 2026. Capture completed at 01:34:28 UTC. All 512 first replies reached EOS and entered the second prompt. The second replies produced 168 EOS stops, 344 budget stops, and zero full exact matches. Readback verified 512 current-user fences, 1,024 physically bound declarations and one same-ID job decoy per row. Gold tapes range from 18 to 39 tokens. Prompt tapes range from 129 to 148 tokens. The training-stream check found no bare or leading-space token sequence for the full turns, values, or held repeat instructions. The pinned live `main` substring check also found zero hits in 532 queries.

The source recipe archive is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-restate-pending/capture-recipe/recipe.tar.gz`. Every archive member was read back and matched to its pre-dispatch digest. See `RECIPE.sha256` and `recipe-readback.txt` for the receipt.
