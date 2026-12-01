# Grade frozen original source ranks

This host-only grader joins frozen 4383 TRAIN labels after inference. The executable reads the pinned 4383 custody manifest and its six named members. It also verifies the SHA-256 supplied for the rank tape. No model, head bytes, or reserve are opened. The grade requires all 287 original questions, 371 accepted pairs, 123 matched schedule pairs and 861 exact prior top picks. It also measures 37,624 original user occurrences and their 112,872 ranks across three frozen heads. [Prior result and custody](../../codex-4383/RESTORE.md)

Build and test without a device.

```sh
unit=docs/loop/tasks/end-to-end-integration/codex-4384
export CARGO_TARGET_DIR="$PWD/local/codex/4384-score-target"
cargo test --locked --offline --manifest-path "$unit/score/Cargo.toml"
cargo build --release --locked --offline --manifest-path "$unit/score/Cargo.toml"
```

After the physical producer seals its frozen ranks, run the grade with the verified, extracted 4383 packet, concatenated JSONL for all three arms, its sealed rank hash and a new private output directory.

```sh
umask 077
"$CARGO_TARGET_DIR/release/native-source-rank-grade" \
  "$verified_4383_packet" "$rank_jsonl" "$rank_sha256" "$fresh_output"
```

Each input rank record carries the same case, arm, model and head identity, ordinary prefix digest, query index, candidate count and stock top choice as the historical 4383 record. The candidate list gives one integer distance per original user token in chronological order. Every candidate must match its one-based ordinal, zero-based original prefix index, role and token ID. The grader verifies the independently stored ordinary prefix and both complete referenced source ranges on both prompts. It recomputes the operational top from every distance and demands the same coordinate and ID as the prior published pick. Third occurrences retain their original role and position even when an ID is repeated.

The aggregate output is `summary.json`. Keep `pair-ranks.jsonl` private. Each row contains the pair and component identities, the strict and operational pair categories, both query-side own and partner ranks, the global winner, and the strongest other occurrence's address, region and distance. Equal distance produces a strict tie. The operational order breaks it in favor of the latest original occurrence. The strict global rank is one plus the number of strictly closer sites. The operational rank counts later equal-distance sites before the target. Median fields store twice the median, so a half-integer median remains exact.

Two-site swap counts include the correct and exchanged assignments. Static classes mean both questions prefer the same referenced location. Pair-side rank summaries count each side of each eligible pair, while the question summary counts each question once. Among strict both-own pairs, escape counts record how many operational full-domain picks went to another occurrence. They distinguish a strictly closer rival from one that won at equal distance by appearing later. The strongest rival is the first occurrence outside the two reference positions in operational order. Region uses the frozen byte bounds and distinguishes passage, question and spacing.

The outputs report the matched schedule, other pairs with scheduled questions, pairs containing unscheduled questions, and same-opening-ID strata. These scopes overlap. The aligned-versus-control comparisons use exact pair identity and count recovered, retained and lost pairs. Multiple pairs can share a question and article component, so the pair counts are descriptive. These measurements concern answers to single-turn TRAIN questions on previously studied paragraphs.

The finite fixtures plant same-ID occurrences, a correct strict reversal whose global elections both go elsewhere, a one-sided third-site loss, two strict ties resolved at the later site, and a reversed assignment. Corruption cases move a same-ID coordinate, alter a prefix or top score, drop a raw row, duplicate a published prediction, substitute a head digest, move a schedule target and alter the pair's same-ID flag.
