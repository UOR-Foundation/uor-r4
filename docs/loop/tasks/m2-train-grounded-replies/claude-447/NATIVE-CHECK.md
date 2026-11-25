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
