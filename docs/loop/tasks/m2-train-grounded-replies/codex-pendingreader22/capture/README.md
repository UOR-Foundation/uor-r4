# Matched ordinary Wick capture

The capture is under `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-pending-reader/capture`. Each of 512 independent stock sessions runs two turns in one unmodified protocol 2 `uor-chat` process with the frozen D11 artifact, tokenizer, and a 48-token cap per turn. The second prompt includes the emitted first assistant response through EOS. The original user supplies the job declaration, and the current user supplies the residence declaration. The two values in each pair have the same opening token ID and distinct physical value spans ending in the actual period.

Two fresh value pairs switch job and home assignments. Each assignment crosses both question endings, both initial sentence orders, both intended pending decisions, and both terminal instructions. One of the two pre-existing opening forms is assigned to each mirrored value assignment, balanced across the full design. The four repeat instruction families are `repeat_contrast`, `restate_omit`, `held_a` (include/skip) and `held_b` (twice/once). Each family supplies one historical and one independently authored novel phrase pair. The historical repeat/do-not-repeat cell is the recognized anchor against #4185. The other three historical cells retain prior gaps. The four novel cells are held transfer. All eight family × variant cells contain 64 cases, evenly divided between repeat and omit.

- `wording_group` identifies 64 sets of eight semantically equivalent paraphrases. Each set retains the same user text outside the repeat instruction.
- `variant_pair` identifies 256 historical/novel pairs within the same family and intended decision. Each pair retains the same other user bytes.
- `repeat_pair` identifies 256 opposed repeat/omit decisions within the same family and variant. `order_pair` and `terminal_pair` identify 256 opposed initial-order and terminal-action decisions each.
- `writer-input.json` is the strict ID/prompt packet. `home-writer-input.json` is the compatible six-field legacy packet. Source addresses, references, and factor labels are separately checked sidecars. The capture derives them from the original declarations, role sentences and actual stock transcripts with the pinned tokenizer. The Rust semantic parser independently reconstructs role order and the intended decisions from literal user text.

The preflight checked 116 prior manifests and 34,944 prior rows, including the sealed #4185 capture. It found no shared values, full user turns, case IDs or novel repeat instructions. All eight historical repeat instructions recurred in #4185. The Git scan found zero hits for 528 needles at the pinned live main revision. The frozen training token stream contains none of the full user turns, whole values or novel instructions as bare or leading-space token sequences.

The producer seal and stock start were at 02:54:14 UTC on 23 November 2026, and the stock run ended at 02:55:19 UTC. All 512 first replies ended with EOS and entered the second prompt. The second stock replies had 228 EOS stops and 284 budget stops. Complete replies through EOS matched the specification in 0 of 512 cases. Readback verified 512 current-user fences, 1,024 physical declaration bindings and one same-ID job decoy in each case. Gold replies range from 20 to 41 tokens, and second-turn prompts range from 131 to 151 tokens.

## Replay

The read-only Wick recipe archive is in `capture-recipe/recipe.tar.gz` and the full packet archive is in `capture-archive/capture.tar.gz`, both relative to the parent of the original capture root. The unpacked archive passed 1,605 checksum checks. `ARCHIVE.sha256`, `RECIPE.sha256` and `seals.sha256` record the archive and packet identities.

For an exact stock rerun, unpack the packet archive into a fresh, owned Wick directory and verify the supplied seals. Launch the archived stock commands with the archived scripts into an empty output directory. The historical novelty checks were time-bound to the prior manifests and live main revision named in the original seal.

For a fresh capture design, copy the source recipe into an owned Wick directory. The recipe uses the frozen inputs from #4185 and pins the tokenizer crate in the original Wick source tree. With new held phrases and values, run these commands from the fresh capture root.

```bash
CARGO_TARGET_DIR="$PWD/owned-capture-target" cargo build --locked --release --manifest-path tool/Cargo.toml > build.log 2>&1
owned-capture-target/release/third-period-ordinary-capture "$PWD" prepare > prepare.log 2>&1
owned-capture-target/release/third-period-ordinary-capture "$PWD" check-relation > relation-preflight.log 2>&1
./collect.sh preflight
./collect.sh seal
./collect.sh collect
./collect.sh readback
```

`BLIND.sha256` binds the producer recipe, scripts and reference sidecars before stock dispatch. `STOCK.sha256` binds the transcripts, stderr, and dispatch timestamps. The packet manifests and readback are bound by `CAPTURE.sha256`. Run `archive.sh` with the capture directory as its only argument to create read-only recipe and packet archives in sibling directories. The archive readback verifies the unpacked files against both the producer and capture manifests.
