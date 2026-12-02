# Counted fact reader on Wick

The Wick directory `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind/reader` contains the executable, input seals, reproducible Rust patch, and finite stock-client transcripts. `BINDING.sha256` seals the exact runtime. `recipe/provenance.sha256` identifies the original Wick files. No model state was trained or changed.

## Observed limitations

- `Why did the clock stop?` was routed to job in a conversation with both facts. The question route reported kin token 1146 and an integer distance of 10 to retained question 7.
- `I do not live in gold reed bridge.` was treated as a positive home declaration. The reader exported `[46,50]` when asked where the user lives. Near frame 49 shared seven tokens at distance three. The reader lacks a polarity check.
- `My home is red cedar depot.` was read as a near job frame on the writer agent's prior control. An exact job declaration beside it caused a job-source abstention. The home source remained unread. In a separate prior multi-turn transcript, unsupported nearby statements produced conflicting frames and the reader withheld both roles' sources.
- The adapter observes standalone period-terminated declaration candidates. The result does not cover clause-level declarations without independent terminal periods or arbitrary conversation boundaries. Source coordinates prove which user tokens were read. Semantic authenticity still requires independent scoring.

## Runtime and witnesses

Run `bin/native-fact-reader` with one JSON line `{"prompt":[0,1]}` on standard input. The argument is the unmodified protocol-2 token tape. Each output line includes `role`, `job`, and `home`, each nullable, with evidence for the native question route and candidate declaration frames. Non-null intervals use zero-based inclusive token indices in the original prompt. The last index is the original period token. The executable finds the four files in `../state` relative to its own location and verifies their SHA-256 on startup.

The adapter reads the final user question through `Routes::asks`, with kin and kept-turn associations from the trained reader. The only fixed semantic names are the two existing m2fmt frame names, ` job is` and ` live in`, mapped to `job` and `home`; all placements come from the reader's bindings. Question inference uses these learned associations independently of the declarations. Source inspection runs each earlier user declaration through the retained frame and counted told readers independently, then checks that the chosen run maps to an identical suffix of the original token interval. Distinct physical intervals for one role remain competing candidates, including repeated values. Assistant turns are recognized by their actual protocol framing and EOS and are kept as evidence but are excluded from declaration reads. The read never supplies a generated token, replacement address, or EOS to the writer.

| Witness | Finite result |
|---|---|
| Same two facts and original assistant history, two questions | `What is my job?` selected job. `Where do I live?` selected home. Both reads reported job `[11,17]` and home `[49,53]`. The original assistant range was `[24,36)` in both tapes. |
| One question asking for both roles | Role was null with native `level` evidence. Both source intervals remained present. |
| Two exact home declarations sharing their first value token | Home interval was null with two physical candidates `[49,53]` and `[62,66]`. The job interval remained `[11,17]`. |
| Home requested with no home statement | Role was home and source was null. |
| Independent rebuild | Rebuilding in a new Wick directory from the archived base and the sealed patch produced a byte-identical executable. The finite responses replayed byte-identically. |

## Identity and replay

- Source commit `d4430f76074760ade107e082434cc4e2a55bbfef`, tree `9c2e6e2bf75b73d6d2d7dc7f8dd875ca221b7c49`, from PR #4136. Row 86 uses the row-85 `runs/kin/b9/conjunction-probe` with `runs/conj/trunkkey12/m2ws-free.uorrdr`, `runs/kin/t15/asked-all.uorkin`, and `runs/kin/b7/told.uortold` under `/home/callard/work/claude/c443`. The original invocation and binary-build source manifest are retained under `recipe/`.
- Executable SHA-256 `4f935d529d57c3c8e888d1326d19c987fc88e0f90fec30cad752d6f6d67a9e1c`. Runtime seal SHA-256 `8349e8b2dac247bc0d8950f9c5c1b5075a9ea1e205374541d28737dd9ca376ae`.
- Reader tokenizer file SHA-256 `d36d3e8700a123e620012df77de195f244fbdb4d05d9e1aa7e77fa9407590f89`. The unchanged writer uses its D11-bound wrapper, SHA-256 `a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377`. Canonical `model`, `added_tokens`, and `pre_tokenizer` fields agree byte for byte. Their combined canonical SHA-256 is `5c3f40d3813718c5f54b2f306e20ce84f78c6fa10fcd9433d4a77a3e008169e1`.
- Verify `sha256sum -c BINDING.sha256` from the Wick reader root. `recipe/build-wick.sh recipe/d4430f760-source.tar <fresh-directory>` rebuilds with Rust 1.97.1 and the locked offline dependency graph. `recipe/finite-wick.sh . <fresh-directory>` replays the first seven cases against the retained stock artifact and the genuine prior transcript. The sealed requests, transcripts, output, and readback are in `probes/prior-v1`, `probes/prior-negated`, and `probes/readback-v1`.

This was an integer serving check. The finite cases make no claim about GPU parity, held-out transfer, or M2.
