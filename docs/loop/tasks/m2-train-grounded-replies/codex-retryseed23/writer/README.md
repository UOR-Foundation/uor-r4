# Verified home read on a reached retry

All three commands take the same D11 artifact and blind packet. Run `direct-retry-writer ARTIFACT MODE both BLIND.json`. Each uses the predecessor's verified first-handoff seed, relation reader, and selective retry.

| Mode | Behavior on the retry's first home value after its matched opener |
| --- | --- |
| `pending-home-relation-seed` | Replays the predecessor writer. |
| `pending-home-retry-seed` | Offers the reader-admitted home start when the winning form is non-Next. |
| `pending-home-retry-rival` | Offers the native proposal address if it is a same-token occurrence after the home period within the current turn, otherwise the unique such occurrence if available. |

Only the triggered second pass can offer a read. The original home gate opens after the copied job period and three matched home-opener tokens. Both offers reuse the predecessor's integer address, token, period and native-proposal authentication. An accepted read supplies `Entry::Next` and enters the inherited `HomeSpan` copy and release. A rejected read leaves the native choice in place. `home_entry` records the native gate. `home_handoff.retry_seed` records a reached intervention's original proposal, offered address, token and status. The indexed step records the realized token and source.

## Wick reproduction

Copy the three shell scripts, `check-writer.jq` and `writer.patch` into `$writer/recipe` under a new writer root. The original run used this predecessor and these commands.

```bash
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homeseed/writer
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
```

The candidate manifest SHA-256 is `266a3ddec003e127998af1b1f9ee46b265946e4b0751aa482252cf31b7a92baa` and the executable SHA-256 is `0a4cbf584f7cb103c0d894398ede0231d898629d73bde4fa2a8f9942e0c698bd`. The source tree retained all 23,971 files and the symlink inventory. Reconstruction reproduced all four changed files. All 135 runtime tests and the native-space contract passed.

Eight previously observed rows covered reached and unreached retries crossed with stop and continue. All three arms repeated byte for byte and matched all predecessor first-pass traces. The four previously passing cases stayed identical throughout. On all four reached cases the verified arm copied six original token addresses through the period and released on the following step. The foil had the same token at the independently recorded rival address in all four and preserved each full native trace after removing its audit event. The historical abstention yielded identical zero-pass output in all arms. Comparing full replies to the predecessor's reference including emitted EOS gave 4/8 native and 8/8 verified on these selected calibration cases.
