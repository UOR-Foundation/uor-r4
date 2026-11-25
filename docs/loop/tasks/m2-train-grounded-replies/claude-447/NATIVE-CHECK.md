# Native-space check of the trunk-keyed reader, claude-447 (D85)

After the owner's "Native-space check" [claude]. The check the skill
`.agents/skills/native-space-cycle/SKILL.md` asks for, against the five items
of [NATIVE-SPACE.md](NATIVE-SPACE.md). Written before any build or run on
wick; the result is added below it.

## What is not true, known before any run

- **The replay oracle never ran on a trunk-keyed reader.** `reader-replay`
  took no trunk and read the served file alone, which a trunk-keyed file
  refuses. Rows 100 to 107 compared the GPU to the host and files to files;
  none ran item 3's oracle. The source here lets it run.
- **The installed `uor-harness` runs 0 rules for
  `harness.native_space_contract`.** The rule is in this branch's source; the
  check below uses a build of that source.
- **Item 2 names a portable runtime (`uor-r4-reader-runtime`, host and
  `wasm32-wasip1`) and `discrete_d11`.** This branch has no such crate. The
  trunk-keyed reader has two implementations, the host Rust and the CUDA
  kernels; no WASM or browser build reads it.
- **Item 5 names a new kind `UORRDR06`.** What was built is `UORRDR05` with a
  digest that names the trunk tables, what the other keys are read from and
  the key marks. The design page was not followed to the letter; the refusals
  it asks for are tested (`saved.rs`).
- **Still token ids:** a reply's ids and a slot's token (the output, as item
  1 says), and a pointer's value compare in training.
- **No gradient and no whole-state save,** as NATIVE-SPACE.md says: learning
  is counting.

## Source

`conjunction-probe reader-replay` takes the trunk argument of `reader-save`
as a last, optional argument. TRAIN keys the reader in memory as that
argument says; the served reader is read from the file beside the bare trunk
tables, as `reader-replies` reads it, so how it is keyed comes from the file
alone. The report adds the trunk's SHA-256, the key marks and whether the
file alone, with no trunk, is refused. No reader code changes.

## Checks and what I expect

1. `uor-harness check --only harness.native_space_contract`, built from this
   branch: run on the laptop before this page, 1 rule, 0 failed.
2. `reader-replay` on wick's host over the M2 stream and `m2-reply512` (512
   prompts, raw `u32` words, 36 a step), for the token reader (a check of the
   changed command against claude-443's oracle) and the trunk-keyed `hwar`,
   `hwarq` and `hwarp` (rows 104 and 106 files). Expected for each: the
   reader TRAIN leaves in memory is the file byte for byte; 0 prompts whose
   served words differ from the trained; 0 prompts whose forced TRAIN read
   differs from the served; the three trunk-keyed files refused without the
   trunk. I rate all four readers passing on the first run at about four in
   five; the forced read has never run on a trunk-keyed reader.
3. The second implementation: the CUDA read and TRAIN kernels against the
   host, already measured (rows 103 to 106: 0 prompts whose step words
   differ, GPU-written bytes the host file). Not run again here.
4. The 94 conjunction tests, among them the refusal beside another trunk and
   `a_replay_compares_raw_step_words`.

## Result (row 108)

Wick, host only, binary `conjunction-probe-v85` (`6ee1c41d49b4`), run
`runs/c447/native1`; 94 conjunction tests pass. 512 prompts, 6,664 reply ids,
36 raw `u32` words a step.

| reader | key marks | TRAIN in memory is the file | prompts served ≠ trained | prompts forced ≠ served | refused without the trunk | served words |
|---|---|---|---|---|---|---|
| token `3de50f21a01c` | none | yes | 0 | 0 | not a trunk file | `440d7cd0df34` |
| `hwar` `eb0b7ac9abc8` | 45 | yes | 0 | 0 | yes | `96db1d40a0f8` |
| `hwarq` `d00b5e4a1965` | 173 | yes | 0 | 0 | yes | `96db1d40a0f8` |
| `hwarp` `8c815fdecec0` | 109 | yes | 0 | 0 | yes | `96db1d40a0f8` |

The forced TRAIN read left 0 steps unread on every reader. The served words
are the words the CUDA read kernel wrote in rows 104 and 106 (the same two
hashes), so the host oracle and the kernel agree through one hash.

What the oracle did not reach: the panel reads no ladder step (2,790 steps a
place's own row, 3,874 a shared row, 0 the ladder), so the coded pair rows of
`hwarq` and `hwarp` are in the bytes compared but in no replayed step; their
only read is row 106's ladder alone, GPU against host. One development panel.

Against the five items: 1 holds with the three token-id fields named above;
2 holds for the host and the CUDA kernels and is not met for a portable or
WASM build, which this branch does not have; 3 holds on this panel, less the
ladder; 4 holds (rows 105 and 106: GPU-written bytes are the host file);
5 holds as `UORRDR05` with the keyed digest, not as the `UORRDR06` named.
