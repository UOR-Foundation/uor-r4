# P4 recurrence fields and lexical carry

[codex] The optional read-position table has no active serving field in the deployed P4 artifact. The separately serialized 64 native recurrence steps directly enter the deployed snapped lexical carry, and the four native norm frames act on its snapped roots. Two finite transform examples move the snapped carry with single legal step edits. These examples do not measure a model score, a changed trained output, or reachability on the registered fit turns.

## Physical artifact

- Wick path is `/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p4-qual-r2/artifacts/p4.d11` (3,987,940,843 bytes). The outer `UORLUT01` header records 86,536,132 nested trunk bytes at offset 265, followed by 3,901,404,446 state bytes at offset 86,536,397. The state starts with `UORP4A01`.
- The verified complete artifact SHA-256 is `e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776`. Its trunk SHA-256 is `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d`. Its nested header is 2,871 bytes after the 16-byte preamble and aligns the payload to trunk-relative offset 2,944, outer offset 3,209. Its shape declares four blocks, vocabulary 4,096, context 192, Relation read, kept 8, one sweep, and no serialized read-position mode. It has no `discrete.position_frames`.
- `discrete.table` occupies outer offset 3,209 through 527,496. Each original ID has four banks of eight signed little-endian i32 coordinates. The extraction matches all 16,384 bank vectors to the 16 native orbit roots and writes 4,096 LE u32 words, bank 0 in the low nibble. `discrete.cells` gives only the first and last roots.
- `discrete.trunk.step_candidates` occupies offset 544,201 through 544,456, followed immediately by four `norm_candidates` words at offset 544,457. All 68 words are little-endian u32, with candidates in 0–15.

| Bank | Recurrence step words in root order | Norm |
|---|---|---:|
| 0 | 0 4 7 10 13 1 4 7 10 13 1 4 7 10 13 1 | 1 |
| 1 | 0 9 12 15 3 6 9 12 15 3 6 9 12 15 3 6 | 4 |
| 2 | 0 14 2 5 8 11 14 2 5 8 11 14 2 5 8 11 | 7 |
| 3 | 0 4 7 10 13 1 4 7 10 13 1 4 7 10 13 1 | 10 |

## Active operator

- `crates/uor-r4-discrete/src/position_mechanism.rs:37–58` defines research read-transport words 1 (prefix holonomy), 2 (endpoint), 3 (identity) and reserves 0 for legacy BFS. The deployed integer loader accepts Relation only at read-position word 0, and loads `discrete.position_frames` for Pick prefix holonomy (`discrete_d11.rs:2335–2377`). The recurrent table follows a distinct field decoder (`:2579–2604`) and slots 1–64 of the CUDA recurrence ABI, with norms in 65–68 and packed roots starting at word 4,166 (`:4303–4324`).
- The ordinary source-conditioned commit requires `P4LexicalCarry::Snapped` and transports its current carry only when a source is exposed (`discrete_d11/native_occurrence/lexical_commit.rs:207–289`). Rust computes the frame products, inverse-relative frames, four-term geometric snap and normalization in `discrete_d11.rs:1380–1444`. The AOT equivalent is `d11_trunk_recurrence` in `docs/labs/m1-d11-artifact-scorer/instrument/src/kernel_core.h:688–782`; 4418 `device/overlay/lexical.cu:147–169` applies it after the last BOS. The writer selects BFS slots per bank and adds the signed slot weights times 2^32 to the prior Q48 score (`lexical.cu:83–128`). The smaller original ID wins ties (`:131–138`).
- The deployed device compiles P4 probability masses and lexical recurrence separately. 4418 `device/overlay/writer_trial.rs:277–302,437–455` passes written-state probability tables and `inner.codes` to the P4 engine, and recurrence words plus BFS to the lexical engine. `crates/uor-r4-integer/src/discrete_count.rs:307` takes identity Pick codes from the original coordinate blocks alone (`discrete_d11.rs:4329–4350`). The P4 kernel argument list in `antigravity-17/p4-qual/src/p4_kernels.cu:1545–1580` contains those codes and written-state tables. An edit restricted to recurrence steps or norms therefore leaves the committed P4 prior fixed at identical prefixes. Different self-fed prefixes may change it.
- The exact same original token codes and the fixed reader head also elect the source address. Only after election does the inclusive address prefix yield the source carry (`writer_trial.rs:325–394`, 4418 `client/p4-source-writer.patch:588–632`). In masked mode the writer uses current carry. In exposed mode with a genuine address, both source and current carries can change from the same shared recurrence edit, so their joint transport must be recomputed (`lexical.cu:93–108`). A fixed-source transport is a permutation in the current root, because it applies a signed axis permutation chosen from the BFS anchor. This property alone gives no guarantee for jointly changed roots, score differences, or winning IDs.
- Native inverse is required. Frames 1–15 square to frame 16, the central negation on all 16 signed orbit roots. Identity frame 0 squares to 0. Counting an even number of identical nonzero steps as identity would give the wrong signed action. At a one-token causal prefix the recurrence snaps the sum of three copies of its root and one transformed copy to the original root, so the step perturbation is invisible at that prefix even when the full frame changes. An independent finite check of all 16 roots × 16 candidate frames found a minimum L1 lead of 8 for the original root, with no ties. Norms still act afterward.

## Finite witness and custody

With decoded root words for original IDs 0 and 1 equal to `0x8fd1` and `0x2003`, the two-ID prefix has one-step relative frames from ID 1 because midpoint and previous both coincide with ID 0. Finite arithmetic using the pinned Rust axis, composition and root constants gives:

| Change to physical candidate | Snapped | Transported midpoint | Raw midpoint |
|---|---:|---:|---:|
| Original | `206b` | `206b` | `1063` |
| Word 3, offset 544,213, 10 to 0 | `2063` | `2063` | `1063` |
| Word 29, offset 544,317, 15 to 3 | `20ab` | `206b` | `1063` |

The second edit changes the full-path term and snapped state while both midpoint alternatives stay fixed. The two alternatives describe distinct operators and do not qualify as drop-in scores for the deployed Snapped mode. For follow-up training, keep source election and the original coordinate codebook fixed, and compare writer-only with the same writer and bounded legal edits to the shared snapped recurrence step fields. Consider norm frames as a separately attributed family. Require unmodified-coordinate controls and exact physical and ordinary replay from the same serialized candidate fields. Keep the same source masking, and in exposed mode evaluate the updated inclusive source carry and current carry together. A fixed-prior ceiling or this finite reachability witness is insufficient to conclude that any of these updates improves dialogue.

Wick private ZFS stage is `/mnt/plexpool/uor-r4-corpus/runs/private-4420-static.3KkO33d0`. Extraction manifest SHA-256 is `cc64e140561191aeca5d4a2110329dd161239542fd0c74c891b010e7bfb7b08c`; witness manifest SHA-256 is `cec3bea53c21b88483175fee23445b34a0428eb88d7daca9f70c097c20f463db`. Both manifests verified. `packed-roots.u32le` is 16,384 bytes and SHA-256 `f7e8651f8e1d8627dd293896f1bcc4dd0f483e2185add6b1140f57cf882f5ea6`. `recurrence.u32le` is 272 bytes and SHA-256 `a1f97b98a9e9824e42a4f36e5827b34368a1f66b760ccba2233c6aa5a9f8d0ff`. No model/device invocation and no training updates were made.

Use a fresh stage for reproduction. The extracted source `orbit.rs` is from `crates/uor-r4-integer/src/discrete_d11.rs`. Regenerate the larger frame constants from the same pinned source blob `46e5b6483435aeb8d99919ee95a7453282a7de5b`:

```sh
git show 84add2dc8:crates/uor-r4-integer/src/discrete_d11.rs |
  awk '/^const (AXES|COMPOSE): /{on=1} on{print} on && /^];/{on=0}' > frames.rs
rustc --edition 2021 extract.rs -o extract
./extract token-coordinates.i32le packed-roots.u32le
rustc --edition 2021 witness.rs -o witness
./witness packed-roots.u32le recurrence.u32le
```
