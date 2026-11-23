# Independent Wick stock capture

The capture on Wick is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-pending-action/capture`. Each case runs the frozen #4181 stock client with the same integer D11 artifact, tokenizer, protocol-2 conversation and 48-token cap. Each second prompt includes the actual first-assistant tape through EOS.

| Opening stratum | Rows | Opposite-order pairs | Owed/omitted pairs | Terminal pairs |
| --- | ---: | ---: | ---: | ---: |
| Fresh wording | 256 | 128 | 128 | 128 |
| Historical recognized control | 128 | 64 | 64 | 64 |
| Historical ambiguous control | 128 | 64 | 64 | 64 |
| Total | 512 | 256 | 256 | 256 |

The 64 matched groups each contain all eight combinations of order, whether one further job sentence is owed, and whether to finish or append home and then finish. Both present and now question endings occur in every wording stratum. Two repeat-wording families each supply a positive repeat and an omission, one via explicit negation and one via an omission verb. A pair that changes whether another job sentence is owed keeps the literal terminal clause, ending, opening, facts and prior turn. A terminal pair keeps the literal repeat clause. An opposite-order pair exchanges the two role labels only. Terminal wording refers to the home role independent of its prior slot. Home is sentence three when another job sentence is omitted, and sentence four when it is owed.

- `home-writer-input.json` is the unchanged six-field interface. Each row carries `id`, `prompt`, `ordinary_reply`, `role`, `job_entry_start` and `home_entry_start`. The legacy role is always job.
- `reference-final.json` is the pre-stock external gold. It includes `order_pair`, `repeat_pair`, `terminal_pair`, the Boolean `owed`, independent `terminal_action` of stop or home, ordered `roles` and `sentences`, and `gold` through EOS. `fourth_role` describes only an actual fourth sentence. `reference-with-history.json` adds the real prior turn.
- `source-spans.json` binds the job and home entry addresses, value IDs and physical periods. `action-annotations.json` separately binds the repeat and terminal clauses and their source roles. `order-annotations.json` binds the requested positions to their actual prompt spans.
- `relation-preflight.json` binds the original relation and its copula, the fixed same-ID `job` decoy, the two entries and their periods, and the final question word before the actual first reply is inserted. `relation-spans.json` binds them in the full stock prompt and retains all other occurrences of that ID and their neighbors. Byte ranges refer to the unframed user turn. Token ranges are zero-based and half-open.
- `records.jsonl` retains the transcripts, scripts, actual first prompt and complete first reply provenance. `ordinary-replies.json` retains the stock second replies and stop reasons.

Preflight found zero exact value, complete turn, ID, held opening, or held repeat-clause matches in 30,336 rows from 107 archived manifests including #4181. Four historical opening instructions were intentionally reused. The pinned training stream had zero bare or leading-space token occurrences of the complete turns, source values, held openings and repeat clauses. A tracked substring scan at three Git revisions, including the live `main` before sealing, also found zero matches for these strings. The failed initial tool build and its source are under `rejected-design/initial-tool-build/`. The large JSON fixture exceeded the default Rust macro recursion limit and the subsequent build raised that limit.

The blind design sealed at 00:45:27 UTC on 23 November 2026. The stock dispatch verified the seal before starting that same second and ended at 00:46:34 UTC. All 512 stock first replies reached EOS and were carried into the next prompt. On the second turn 232 reached EOS and 280 exhausted the 48-token cap. Zero matched the complete gold. Every row was retained. Each full prompt contains one distinct same-ID rival to the original `job` relation token. It is in the current user turn and has a different successor token from the original `is`. Each matched pair has identical first-turn tapes and job and home declaration addresses. Gold lengths range from 19 to 39 tokens through EOS, and prompt lengths range from 135 to 151 tokens. [Readback](readback.json) · [Seals](seals.sha256)

The archived Rust source and lockfile, `collect.sh`, `design.jq` and `readback.jq` record the recipe. Build the capture tool on Wick with `cargo build --manifest-path tool/Cargo.toml --release --locked --offline --target-dir owned-capture-target`. In a new owned capture directory run the tool with `"$PWD" prepare` and `"$PWD" check-relation`, save `jq -ef design.jq manifest.json` as `design.check`, run `bash collect.sh preflight`, reproduce the tracked scan, then run `bash collect.sh seal` before `bash collect.sh collect`. The stock executable, D11, tokenizer, frozen training token stream and overlap tool are pinned in `frozen-inputs.sha256`.

```sh
sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
```
