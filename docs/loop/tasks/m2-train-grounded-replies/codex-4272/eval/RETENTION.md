# Full-model retention on Wick

The joint reader passed the registered literal retention gate on all 16 original protocol-2 scripts. This gate is based on the signed token IDs and EOS. The original reference contains no grounded source-address target. The signed baseline and the joint reader returned identical visible payloads on both turns for every script. [All 16 exact outcomes and first errors](retention-compact.jsonl)

| Full D11 reader | First turns to EOS | Second turns reached | Second first-attempt exact through EOS | Second returned exact through EOS | Second-turn retries |
| --- | ---: | ---: | ---: | ---: | ---: |
| Signed baseline | 16 | 16 | 16 | 16 | 12 |
| Historical ordered | 14 | 14 | 3 | 3 | 1 |
| Same-pool independent | 16 | 16 | 15 | 15 | 11 |
| Joint | 16 | 16 | 16 | 16 | 12 |

On `current-fbcae083…`, the same-pool independent reader opened with “ You” (617) where the exact reply begins “ Your” (2997), at one-based token 1. It took over and selected home. The joint reader explicitly deferred and returned the exact signed fallback through EOS. The historical ordered reader selected the job but continued at token 11, where the reference ended with EOS (1). The other 15 cases stayed exact under both newly fitted readers. The joint reader recorded 11 no-matches and one explicit deferral on the 16 retained second turns.

Wick preserved the complete readback in `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-joint-paired-margins/eval/retention-v1`. SHA-256 of its readback manifest is `b4bba204f298d1eb8ffd1496eec52262c82983839e572cf12c325cc17482c91c`. SHA-256 of the 16-case snapshot is `6ac979a0f17631a3db0acbc72c7c7a0c94220874d0b7f52930238d40164ebd9e`.
