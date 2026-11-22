# Wick stock capture and references

The canonical capture is on Wick at `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-role-handoff/capture`. The stock client, integer D11 and ByteBPE tokenizer retain their #4177 identities. Each invocation starts a separate ordinary protocol-2 conversation with a 48-token cap per reply.

| Opening stratum | Rows | Opposite-order pairs | Role mention aligned | Role mention reversed |
| --- | ---: | ---: | ---: | ---: |
| Fresh wording | 256 | 128 | 128 | 128 |
| Historical recognized control | 32 | 16 | 32 | 0 |
| Historical ambiguous control | 32 | 16 | 0 | 32 |
| Total | 320 | 160 | 160 | 160 |

Four fresh opening families cross both requested orders, present and now work questions, both assignments of four fact pairs, and both terminal actions. The recognized and ambiguous controls reuse two #4177 wording families with two additional fact pairs and the same crossings. Each opposite-order pair exchanges the two role words in the opening instruction and shares the first user turn, actual first assistant reply, second-turn home declaration, third-sentence instruction, terminal instruction, and final question. The terminal action independently crosses finish after sentence three and copy home as sentence four before finishing. Sentence three always requests the job sentence. The stop instruction's ordinal refers to position two and therefore can denote either role.

The capture records the actual first assistant tokens, including EOS, in the second prompt. The verifier binds the original job and current home declarations to separate user-frame entry coordinates and period IDs. Both source values have the same first token and distinct full token spans on every row. Byte ranges use zero-based, half-open offsets in the unframed user turn. Token ranges use offsets in the full framed prompt. The third-sentence wording and terminal clauses have separate physical prompt spans.

- `home-writer-input.json` uses the inherited six-field row format with the genuine prompt and second stock reply, constant prior-assertion role, and both physical source entry addresses.
- `reference-final.json` preserves the #4177 key set. It contains the individual role sentence tapes, ordered prefix through sentence three, and complete gold through EOS. The ByteBPE encoding of the concatenated reference agrees with the individual sentence encodings. Every sentence terminates with period ID `16`, and every reference terminates with EOS ID `1`.
- `source-spans.json` holds both value tapes and their source coordinates. `order-annotations.json` binds literal role and position annotations to the two-turn prompt. `action-annotations.json` binds the third job instruction and the terminal copy and finish objects, including the original job source span and the terminal referent.
- `records.jsonl` retains the first prompt and actual first reply with their script/transcript provenance. `ordinary-replies.json` retains the second stock reply and its stop reason.

The blind manifest was sealed at 23:25:22 UTC on 22 November 2026. Stock capture ended at 23:26:04 UTC. All 320 stock processes succeeded, reached the second turn, and emitted EOS in both turns. Stock matched 0 of 320 complete gold replies. Gold ranges from 23 to 41 tokens through EOS. The supplementary readback checked the inherited key sets, identical first-turn tapes and source coordinates within all 160 opposite-order pairs, and reconstruction of both sources and all terminal references from the strict packet. [Readback](readback.json) · [Seals](seals.sha256)

Preflight found zero exact value, full-turn, or ID overlaps with 28,416 records across the 101 manifests indexed in `prior-manifests.sha256`. The fresh opening instructions did not overlap any indexed opening field. The two historical families intentionally contributed four repeated literal instructions. The pinned training stream comparisons found zero exact bare or leading-space occurrences of the full user turns, declaration values, and fresh opening instructions. `nonhistorical-origin-main.check` records the tracked revisions scanned for the same exact strings.

On Wick, run the readback from the canonical capture directory.

```sh
sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
```

The retained `tool/` Rust sources and Cargo lockfile, `collect.sh`, `design.jq`, and frozen-input manifest are the capture recipe. Build on Wick with `cargo build --manifest-path tool/Cargo.toml --release --locked --offline --target-dir owned-capture-target`. In a new owned directory run `owned-capture-target/release/third-period-ordinary-capture "$PWD" prepare`, `bash collect.sh preflight`, the tracked revision check, and `bash collect.sh collect`. `BLIND.sha256` pins scripts, references, annotations of intended order and preflight receipts before stock execution. `STOCK.sha256` pins the raw client outputs and exit statuses. Keep held wording and full capture artifacts with independent audit through candidate sealing.

To repeat the tracked revision check from the repository, pipe the exact strings directly into Git and expect exit status 1 when there are no matches. The first two lines of `nonhistorical-origin-main.check` are the checked revisions.

```sh
wick_capture=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-role-handoff/capture
ssh wick "cd $wick_capture && jq -r '[(.[] | .job_value, .home_value, .turns[]), (.[] | select(.stratum == \"blind_transfer\") | .opening_instruction)] | unique[]' manifest.json" |
  git grep -F -l -f /dev/stdin 3e282b71e5387ce2e1a0a81b38d0af7bbb4c41aa c0ce2b3a781eb1ad97a0442ffee6a48ed0138b0b
```
