# [codex] Deployed writer capacity after the v6 fit

The four trained attachments use every one of the writer's **104 reachable signed words**. The final states have zero words at either i16 endpoint. Across all 2,680 saved teacher-forced steps, each gold token can beat its recorded strongest rival under some allowed assignment of the affected words. The comparison includes all first tokens, last text tokens, and terminal EOS. The saved evaluator found zero steps blocked by a stronger, fully aliased candidate.

The bundle allocates 256 writer words in four banks of 64 words. The sealed 16 × 16 native BFS table uses 26 distinct values per bank across all carry roots and 16 distinct values at each fixed carry root. Every possible carry root maps to the bank's own zero-action slot on its diagonal. All 26 slots in every bank appeared among the observed gold or rival addresses in each arm. The 152 unreachable words were zero in all four attachments. The 512-byte writer allocation therefore contains 208 reachable word bytes. Every candidate reads one slot from each bank, so a uniform shift within a bank leaves candidate order unchanged. This gives an upper limit of 100 independently ranking-relevant slot contrasts across the four banks. This count uses the address geometry. It does not estimate how many independent comparisons the particular fit tape can impose.

The complete deployed attachment is 66,160 bytes, including the frozen 65,536-byte reader. It uses the shared 3,987,940,843-byte P4 artifact and 265,393-byte tokenizer, for 3,988,272,396 bytes of files per deployed arm. Training changed only the writer words.

| Seed | Carry exposed | Final word range | Final saturated words | Clip events across eight epochs | Failed current-pair margins after update | First rank 1 / 36 | Last text rank 1 / 36 | EOS rank 1 / 36 | All rank 1 / 670 |
| --- | --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 441600 | No | −30,998 to 12,264 | 0 | 23 | 23 | 1 | 1 | 1 | 309 |
| 441600 | Yes | −24,886 to 16,858 | 0 | 20 | 20 | 0 | 4 | 0 | 262 |
| 441601 | No | −32,007 to 13,644 | 0 | 26 | 26 | 2 | 2 | 0 | 305 |
| 441601 | Yes | −26,708 to 14,283 | 0 | 21 | 21 | 0 | 2 | 0 | 280 |

The frozen prior elected 346/670 gold IDs for every arm, including 0/36 first tokens, 4/36 last text tokens and 0/36 terminal EOS. In table order, the fitted writer lost 46, 89, 48 and 73 prior wins while recovering 9, 5, 7 and 7 prior misses. The transient clip counts come from the physical training ledger. They count clipped update events, while the final saturation counts inspect sealed writer words. [Aggregate excerpt and exact counts](summary.json)

## Exact bound

Let `p_g` and `p_r` be the saved integer Q48 priors and `d` the number of banks where the gold and recorded rival addresses differ. A shared address cancels. Within each of the `d` other banks, the opposite i16 endpoints give a maximum difference of 65,535. The largest attainable single-pair gold-minus-rival score is

```text
 (p_g - p_r) + d × 65,535 × 2^32
```

An equal score elects the smaller original ID. The measured minimum of the maximum pair margin is 179,391,281,221,652 in raw Q48 integer units. For missed rows, the distance from the current margin to that row's pair maximum ranges from 62,226 to 337,062 writer-word increments across the four arms. All missed pairs have positive margin headroom. A different candidate may beat gold at the pair maximum, and different rows may need incompatible values of a shared word. The bound establishes individual feasibility against the recorded rival at the saved prefixes. A complete vocabulary feasibility test and a common fit-state existence test would answer different questions.

## Reproduce on Wick

The diagnostic reconstructs gold and recorded rival scores from the saved bundle bytes for every row and verifies the saved election and rank-1 predicate. Its fixture exhaustively enumerates all 4,096 assignments to two shared and four distinct slots in a reduced signed domain. A second fixture checks the full i16 range, Q48 scale, and original-ID tie rule. These are static reads and finite arithmetic tests. [Rust diagnostic](diagnose.rs)

The fit manifest is `e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07`. The BFS object digest is `a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51`. The private Wick stage `/mnt/plexpool/uor-r4-corpus/runs/private-4418-writer-capacity-final.qgKr0EUU` retains `diagnose.rs`, `capacity.json`, and the finite test log, manifest SHA-256 `a4fcab5fbef21d761bdad2ddcb8d3cb28b161bf2318dd24311b319c76ab6ab39`. From a Wick shell in a writable copy of the diagnostic directory, using the pinned client's Rust 1.93.1 release dependencies:

```bash
set -euo pipefail
runs=/mnt/plexpool/uor-r4-corpus/runs
fit=$runs/codex-4418-writer-run-pod63229579-v6
bfs=$runs/private-4418-source-writer-device-v6.b5dEyES9/objects/lexical-bfs.bin
deps=$runs/private-4418-source-writer-client.Bn3bYQhg/release-target/release/deps
serde=$deps/libserde_json-42ded997fb89c1e6.rlib
printf '%s  %s\n' \
  e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07 "$fit/members.sha256" \
  a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51 "$bfs" |
  sha256sum --check --strict
(cd "$fit"; sha256sum --check --quiet --strict members.sha256)
rustc --edition=2024 --extern "serde_json=$serde" -L "dependency=$deps" -D warnings --test diagnose.rs -o capacity-tests
./capacity-tests
rustc --edition=2024 --extern "serde_json=$serde" -L "dependency=$deps" -D warnings diagnose.rs -o diagnose
./diagnose "$fit" "$bfs" | cmp - summary.json
```
