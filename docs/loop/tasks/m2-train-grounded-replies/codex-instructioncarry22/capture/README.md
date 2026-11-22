# Fresh Wick conversational fixture

The stock run uses 128 matched pairs. It crosses eight pairs of fresh values in both role assignments, four completion instruction families, and two unchanged questions per assignment and family. Only the completion instruction changes within a pair. Both rows use the first user statement and actual first assistant output from the frozen stock client through EOS. The current home declaration and instructions for the first three sentences are shared. Both questions ask for the current job and end in `now` or `present`.

The continue instruction is shorter in 64 pairs and longer in 64. The wording includes commands that refer to stopping while asking to continue, and commands that refer to the home sentence while asking to stop. The independent tokenizer encodes each full reference through EOS. Stop and continue references share the full target through the repeated-job period, then diverge at EOS or the home-sentence opener.

## Capture and verification

The canonical Wick root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-instruction-carry/capture`. The recipe stages the stock tooling and checks from the sealed [#4170 capture](../../codex-nativepost22/capture/README.md). The capture uses literal-role protocol 2 with a 48-token reply cap. The first assistant must emit EOS on every row. A second answer recorded at the cap with zero EOS remains in the packet.

Copy the five recipe files from this directory (`stage.sh`, `capture-wick.sh`, `check-novelty.sh`, `instruction-lengths.jq`, and `wordings.rs`) to a new Wick capture directory. From that directory, run preparation:

```sh
old=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-native-post/capture
root="$PWD"
./stage.sh "$old" "$root"
cargo build --release --locked --manifest-path tool/Cargo.toml --target-dir owned-capture-target > build.log 2>&1
sha256sum tool/src/bin/question-bounds.rs owned-capture-target/release/question-bounds > QUESTION-TOOL.sha256
owned-capture-target/release/third-period-ordinary-capture "$root" prepare
./prepare-and-capture.sh "$root" > prepare.log 2>&1
```

Run `check-novelty.sh` against the Git object database containing merge commit `916d35f46ba6f541c76bfc441d0fa9454a373e2a` with the exact prepared `manifest.json` in the scan directory. Copy the checked script, `git-novelty.sha256`, `git-novelty-check.txt`, and its five named data files to the same Wick directory. Recheck the manifest identity against `PRESEAL.sha256` and run `./capture-wick.sh "$root"` there. The first attempt to stage the Git objects on Wick stopped before capture on a missing prerequisite. The completed scan ran against the exact same tree in the local Git object database and records complete blob output and zero matches.

`home-writer-input.json` preserves the stock schema and only contains the inputs a serving writer needs. The references and analysis-only physical spans live in separate sealed files. The writer received the path and schema without the fresh text or references. `capture-readback.txt` verifies the nested seals, including the raw stock scripts, transcripts and stderr.

## Captured census

Wick ran stock from 19:06:17 to 19:10:49 UTC on November 22, 2026. All 256 first answers ended at EOS on token 13. The two physical entries shared the entry token with a different successor on every row. The first answers contained zero occurrences of that entry token. The exact references run 21–37 tokens through EOS, with a 20–27 token shared prefix through token ID 16 at the repeated-job period. The next reference token is EOS (1) for stop and the home opener (617) for continue.

The stock second answers ended in EOS on 166 rows and hit the 48-token cap on 90. Stock matched 0 of 256 full references. All 256 rows are retained. The [termination census](second-termination-by-group.json), [stock coverage](stock-coverage.json), and [instruction lengths](instruction-lengths.json) record the per-group counts. The historical indexes contain 8,864 and 12,064 rows including #4170, with zero shared IDs, values or complete turns. The intent scan found no exact instruction-span overlap against the supplementary index.

The [capture identity manifest](CAPTURE-IDENTITIES.sha256) has SHA-256 `b9940e8ca9d5bd50a9d820ed10c5c22b3297798d15e68678631fe6a1b4e3c114`. Nested readback passed before the Wick directory was made read-only.
