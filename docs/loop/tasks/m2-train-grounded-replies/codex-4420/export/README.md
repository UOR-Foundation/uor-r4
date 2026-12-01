# 4420 full-vocabulary frozen-prior export

The sealed 4418 fit retains subsets of original-ID scores in its four teacher tapes. The native runner produced all Q48 weights in memory during that fit, but its output projected each row to the chosen token, target and selected rivals. The 4419 cold replay and transport calculation likewise retain partial scores. The complete root map comes from the original-ID portion of `IntegerDiscreteModel::p4_lexical_trunk_words` used to initialize the physical lexical kernel. The complete prior comes from the unchanged P4 CUDA kernel using `Engines::batch`, which captures the same lexical carry in that batch. The exporter embeds the unchanged 4419 AOT objects and changes the Rust entry point.

The export is restricted to the intersection of the 4419 registered dialogue IDs and the opened 4418 fit tape. This produces 141 original teacher prefixes from eight turns, including their eight terminal EOS targets. The packet validator checks the original input and truth digests and reconstructs each input with the original tokenizer and literal-role protocol. The exporter supplies the exact causal teacher prefixes to the unchanged native CUDA forward path. It binds the four original bundles and their teacher records through the 4418 physical seal. For every captured batch, the unmodified CUDA lexical evaluator replays the four archived banks using the previously recorded route and source carry. Every field of each of the 564 resulting evaluation records must equal its original, including the carried state, applied carry, winner, candidate scores, ranks and slot addresses. One differing field prevents creation of an output root. This is a fixed-state measurement. Source decisions are supplied by the archived receipts, and the exporter makes zero optimizer updates.

## Build and authorization

On Wick, copy `main.rs`, `prior_export.rs`, and `build-stage.sh` into a newly created private `/mnt/plexpool/uor-r4-corpus/runs/private-4420-full-prior.XXXXXXXX` directory. Run `bash build-stage.sh STAGE` from within that directory. It verifies the exact 4419 stage seal, builds with the retained AOT cubins, runs inherited host tests, checks dynamic ELF imports and seals the resulting binary and source. No CUDA context is opened during this step.

Run `bash prepare-go.sh STAGE ORDER SHEET NEW_OUTPUT > GO.json` outside the sealed stage. `NEW_OUTPUT` must be a fresh, direct child of the Wick runs directory with name prefix `codex-4420-full-prior-`. Run `STAGE/uor-full-prior-export preflight GO.json GO_SHA256` for host-only packet and receipt checks. The non-author FIT is JSON with `schema` set to `uor-r4.4420-full-prior-fit/1`, `verdict` set to `FIT`, the independent reviewer in `reviewer`, and the exact GO's SHA-256 in `go_sha256`. After FIT and under the Wick 4090 lease, run `STAGE/uor-full-prior-export released-export GO.json GO_SHA256 FIT.json FIT_SHA256`. Check `members.sha256` from the output root before reading the results. The executable verifies the live 4090 UUID and compute capability before loading the model or any device module.

## Output contract

| File | Contents |
|---|---|
| `prior-q48-le.bin` | 141 rows in `rows.jsonl` order, exactly 4,095 unsigned little-endian 64-bit Q48 words per row, original IDs 1–4,095 inclusive. |
| `roots.bin` | Exactly 4,096 sets of four unsigned root bytes in original-ID order starting at zero. Within each set, bank zero is first and corresponds to the lowest four bits of the packed root word. |
| `rows.jsonl` | One record per teacher prefix with the dialogue `id`, zero-based answer `offset`, global `fit_step`, `target` original ID, `prefix_len`, SHA-256 of the prefix's little-endian u16 IDs, lexical base `carry`, and the frozen `prior_winner`, `prior_winner_mass_q48` and `prior_ties`. |
| `receipt.json` | Verified exporter scope, GPU identity, elapsed time, source stage and original model and fit identities. |

## Sealed Wick candidate

The stage is `/mnt/plexpool/uor-r4-corpus/runs/private-4420-full-prior.O9OLfuGj`. The stage manifest SHA-256 is `8fd51027000f453aa66207f6f1f3632a9493a86d5d7c884205dea7a5d9048dd1`. The executable `uor-full-prior-export` SHA-256 is `5c09e3a341fff76865cfd624656936711a53c6d5ccf1ece32bbdf69af67ba90e`. A host preflight opened no CUDA context and admitted 141 rows and four archived banks. Seven inherited host tests passed. The first unsealed build reported a Rust width mismatch in the route and carry inputs. The fresh stage uses the native u8 and u16 types.

The exact candidate GO is `/mnt/plexpool/uor-r4-corpus/runs/private-4420-full-prior-scope.k2wgJZhW/GO.json`, SHA-256 `084ef18f92f8b16e6ab7f37f5d14c9f6f01cc344c09c43355d4bdf96e1efe082`. It names the new results root `/mnt/plexpool/uor-r4-corpus/runs/codex-4420-full-prior-O9OLfuGj`.

## Physical output and independent readback

The owned Wick RTX 4090 produced all 141 prior rows in 21.145 seconds elapsed inside the exporter. All 564 archived teacher evaluation records matched every field. The six output files verified under manifest SHA-256 `769913cadf7460194a7e1859d3f289605571ccfed2ec7eb8a8c10ac978afb4c3`. The wrong-GO-hash control was refused before CUDA initialization.

An independent readback unpacked the static artifact's 4,096 packed root words into low-bank-first bytes and compared them byte for byte with `roots.bin`. It also independently encoded every Projection B input prefix as little-endian u16 IDs and recomputed SHA-256. All 141 joined rows agreed on dialogue ID, offset, target original ID, base carry and prefix hash. The readback files are sealed at `/mnt/plexpool/uor-r4-corpus/runs/private-4420-full-prior-readback.xuLqePbB`, manifest SHA-256 `588c4ea9909de1c9f8d148fe0a6abef683a49556cbeb5d75d2d47f13da3d440e`.
