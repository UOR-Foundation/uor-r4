# Independent audit of the frozen home handoff

**Codex · #2030 · Wick integer serving diagnostic**

Every authenticated handoff completed the first current-user home span through its source period. Every one then failed at the second token of the next job span. The frozen handoff moved the first error later on 64 of 128 fresh rows per supplied state and gained zero exact replies.

## Fresh results

The two supplied states each cover the same 64 stop and 64 continue rows. First-pass and retained-pass exact counts agree. Baseline, predecessor, and wrong-address have full structured output parity after removing the added handoff trace. Both handoff exact counts also match those controls.

| Supplied third state | Stop exact | Continue exact | Authenticated first-pass latches | Authenticated retained latches |
|---|---:|---:|---:|---:|
| Nothing | 32/64 | 0/64 | 64/128 | 64/128 |
| Home | 0/64 | 32/64 | 64/128 | 64/128 |

Each latching subset contains 32 stop and 32 continue rows per state. Each authentic winner source equals the verified current user's home start, carries the expected first token, and wins as `copy_over_row`. The baseline and handoff agree through the first emitted token and share its raw proposal. The distinct same-ID control rejects all 64 challenges per state on the first pass and all 64 retained challenges. The remaining 64 rows have no handoff event. There are zero missing rivals, zero accepted wrong addresses and zero changes to the reply from applying the wrong-address comparison. Prompt token readback independently verifies the current source and its distinct control address.

Per state, the selective retry retains 64 initial passes and runs 64 empty-read retries. Each latching row latches in both its discarded initial pass and its retained retry. Each of the 192 passes per state preserves the predecessor’s complete one-assistant-Next trace, with statuses `applied` then `following`.

## First error and terminal outcome

For all 128 latching first/retry passes per state, the carried source is contiguous from the first winning copy to the prompt period. The next decision receives that exact period address as both cursors and emits job opener ID 2997 via a neutral form lookup. The fixed post-home probe installs a `synthesized_native_token` row in all 128 latching passes. Its recorded `same_native_opener` flag is true in 64 and false in 64, so the supplied opener row does not demonstrate independent natural selection.

The first wrong token is one decision after that release and always has gold ID 1541. All failures there come from native form 1223, entry `[2,7,0,0,0]`, with identical raw proposal and realized raw trace, `fallback=false`, and the stock token equal to the emitted ID. The observed stock address resolves to that token in the current user prompt suffix after the home period. The emitted IDs split 32/32 between 960 and 2911 among retained latches per state. The same offsets occur at the first and retained passes, with the following census pooled across intents within each state.

| Zero-based first error offset | Baseline and wrong-address latching counterparts | Handed-off rows |
|---|---:|---:|
| 13 | 8 | 0 |
| 14 | 4 | 0 |
| 15 | 12 | 0 |
| 16 | 12 | 0 |
| 17 | 24 | 8 |
| 18 | 4 | 8 |
| 20 | 0 | 16 |
| 21 | 0 | 8 |
| 22 | 0 | 16 |
| 24 | 0 | 8 |

All 64 retained latches per state exhaust before EOS. The baseline and wrong-address counterparts terminate in EOS on 8 and at the cap on 56. All 64 nonlatching rows end in EOS. Of those, the 32 rows requesting the other third-period behavior first err at offsets 24 (4), 25 (2), 26 (2), 28 (4), 29 (6), 31 (6), 32 (4), 34 (2), and 35 (2). On these rows the original lookup is neutral with a ladder proposal of 617. The fixed third-period probe installs both rows and uses the supplied form, producing EOS 1 for nothing and home opener 617 for home. This accounts for the intent-aligned exact replies under the supplied states.

## Readback

Wick run root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-home-handoff`. The separately implemented [readback](independent/readback.jq) compares sealed reference IDs, prompt addresses, all raw arms and every pass. It records first error and terminal status separately. The [summary](independent/summarize.jq) can be run on either JSON output. No inference was rerun for this audit.

```sh
bash "$recipe_dir/readback-wick.sh" "$run" "$recipe_dir/readback.jq"
jq -f "$recipe_dir/summarize.jq" "$run/independent/nothing.json"
jq -f "$recipe_dir/summarize.jq" "$run/independent/home.json"
```

All eight raw SHA-256 checks, five dispatch inputs, and the capture manifest passed. SHA-256 of `results/raw.sha256` is `87128e9d36dd627365d927da7ca046ec61fc4f53395ddd6d52c2a578ec0e816f`. SHA-256 of `results/inputs.sha256` is `9d0671c87f187cfd3696f00d614e191d5a68494564d166dca74e0f3e152c7b1d`.
