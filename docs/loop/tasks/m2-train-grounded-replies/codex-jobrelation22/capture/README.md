# Wick stock capture

The canonical capture is on Wick at `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-job-relation/capture`. Each case runs the frozen #4179 stock client with the same integer D11 artifact and ByteBPE tokenizer in its own two-turn protocol-2 conversation. Each turn has a 48-token cap. The second prompt preserves the actual first assistant tape, including EOS.

| Opening stratum | Rows | Opposite-order pairs | Role mention aligned | Role mention reversed |
| --- | ---: | ---: | ---: | ---: |
| Fresh wording | 256 | 128 | 128 | 128 |
| Historical recognized control | 32 | 16 | 32 | 0 |
| Historical ambiguous control | 32 | 16 | 0 | 32 |
| Total | 320 | 160 | 160 | 160 |

Each pair exchanges only the two role words in the opening instruction. The first declaration, stock first assistant tape, current home declaration, third-job instruction, terminal intent, and final question are identical within a pair. The design crosses present and now questions, both assignments of every fact pair, and the requests to stop after sentence three or copy home in sentence four and then stop. All 320 rows include a fixed context sentence in the second user turn containing an exact ` job` token at a different address from the original declaration's ` job`. The latter leads through ` is` to the original job entry. The added sentence precedes the third-job instruction, leaving the inherited action wording and final question intact.

- `home-writer-input.json` is the legacy packet. Each row carries `id`, `prompt`, `ordinary_reply`, `role`, `job_entry_start`, and `home_entry_start`.
- `reference-final.json`, `source-spans.json`, `order-annotations.json`, and `action-annotations.json` retain the #4179 schemas. The reference records ordered sentence token IDs through EOS. Source and action annotations use zero-based, half-open offsets and bind both value entries and their physical period IDs.
- `relation-preflight.json` checks the two singleton ` job` spans, the adjacent original ` is`, and the final question-word token before running stock. Current-turn offsets in this file are relative to a prompt assembled before inserting the first assistant reply.
- `relation-spans.json` binds the same spans to actual full-prompt positions. It also enumerates every other occurrence of the original ` job` ID in the full prompt, including its neighbor tokens, original-user, first-assistant or current-user fence, and whether the next token matches the original connector ID. The fixed current-user decoy has a distinct successor token.
- `records.jsonl` locates original scripts and stock transcripts and retains first-prompt and reply tapes. `ordinary-replies.json` retains stock second replies and stop reasons.

Preflight found zero exact value, turn, or ID overlaps with 29,376 rows indexed by 104 previous manifests, including #4179. The fresh openings matched no indexed opening. Four literal openings from the recognized and ambiguous historical families were intentionally reused. The full user turns, declaration values, and fresh openings had zero exact bare or leading-space occurrences in the frozen training stream. `nonhistorical-origin-main.check` pins three tracked Git revisions scanned for the same strings. The retained rejected designs document a cap violation and a fact value already present in tracked source, both resolved before stock dispatch.

The blind design was sealed at 23:55:52 UTC on 22 November 2026. Stock ran from 23:55:57 to 23:56:41 UTC. All 320 stock processes reached EOS on both turns, and zero matched the complete reference. Gold spans 25–39 tokens through EOS. The actual prompts contain exactly one same-token rival per row, all in the current user frame and all followed by a different token from the original connector. All 160 pairs preserve byte-identical first-turn tapes and source coordinates. These counts measure exposure in the captured prompts. Candidate activation and control acceptance depend on the execution trace.

The initial post-stock verifier computed the relation annotations and omitted their serialization. The retained `finalize.sh` replays only verification against the sealed transcripts, with a one-write source delta. All eight inherited verification outputs matched byte for byte. The replay wrote the sidecar and completed the readback under `POSTVERIFY.sha256`, preserving both original seals.

On Wick, read back the finished capture from its canonical directory.

```sh
sha256sum -c CAPTURE.sha256 BLIND.sha256 STOCK.sha256 POSTVERIFY.sha256 frozen-inputs.sha256 predecessor.sha256 prior-manifests.sha256
```

The retained Rust tool and Cargo lockfile, `collect.sh`, `design.jq`, `readback.jq`, and `finalize.sh` record the capture recipe. Build on Wick with `cargo build --manifest-path tool/Cargo.toml --release --locked --offline --target-dir owned-capture-target`. In a new owned directory run `owned-capture-target/release/third-period-ordinary-capture "$PWD" prepare`, `bash collect.sh preflight`, the tracked revision scan, `bash collect.sh seal`, `bash collect.sh collect` through the stock seal, then `bash finalize.sh` to recover the missing sidecar. `BLIND.sha256` pins the scripts, independent references, preflight annotations and executable before stock dispatch. `STOCK.sha256` pins stock transcripts, stderr and exits. [Readback](readback.json) · [Seals](seals.sha256)
