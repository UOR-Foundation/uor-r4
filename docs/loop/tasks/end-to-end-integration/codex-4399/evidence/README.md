# [codex] Recorded opening cells

[codex] This audit uses the 4398 cold ordinary emissions. It requires no new forward pass. The first branch of the native writer elects one of 64 cells. The quotient of an original token's permuted slot by 64 identifies its cell. The emitted ID therefore identifies the elected cell, even when the other candidate scores were never captured. This observation cannot rank two losing cells.

[codex] On Wick the three checkpoint files matched their SHA-256 values in the authenticated 4398 eval release. Each UORBFY04 header is 60 bytes, followed by the 4,096 original-to-slot little-endian u16 words (see ButterflyV4::to_bytes). The three extracted permutations were byte-identical, each with 4,096 unique slots spanning 0 through 4,095. The checked ordinary capture and answer-key identities are recorded in the 4398 evidence.

```sh
od --endian=little -An -v -tu2 -j60 -N8192 "$model" | jq -s . > perm.json
jq --slurpfile perm perm.json --slurpfile truth "$panel/truth.jsonl" \
  -f opening-cells.jq "$cold/ordinary/$arm/capture.json"
```

[codex] A single human pair has both reference openings in the same cell. Rows in that pair count as having reached the requested cell if that cell won, independent of which fine slot won. All denominators in opening-cells.json are individual histories. The subsequent raw-score comparison uses pairs.
