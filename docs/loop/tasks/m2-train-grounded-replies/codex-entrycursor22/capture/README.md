# Fresh present and now stock capture

Eight new value pairs, two job/home assignments, four existing wordings, two question endings and two completion instructions produce 256 conversations in 128 matched stop/continue pairs. The first user declares the job. The second user supplies the home and the request. The capture uses the frozen ordinary integer client and the literal-role protocol 2. Each generated reply has a 48-token cap. An independent tokenizer program encodes the references through EOS before stock execution.

The Wick capture root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-entry-cursor/capture`. To reproduce, create a fresh run-owned directory on Wick and copy the recipe and `immediate-predecessor.sha256` into it. A run-owned shallow bare clone containing the pinned main revision is required for tracked-blob novelty. Use the pinned main recorded in `origin-main-novelty-revision.txt`.

```sh
set -e
capture="$PWD"
main_repo="/path/to/run-owned/main.git"
rev="a33cd2850383be7ed63a4f5f614a2e77581f3b9a"
cargo build --release --locked --manifest-path tool/Cargo.toml --target-dir owned-capture-target > build.log 2>&1
sha256sum tool/src/bin/question-bounds.rs owned-capture-target/release/question-bounds > QUESTION-TOOL.sha256
owned-capture-target/release/third-period-ordinary-capture "$capture" prepare
./prepare-and-capture.sh "$capture"
./check-novelty.sh "$capture" "$main_repo" "$rev"
./dispatch-stock.sh "$capture"
./finalize-capture.sh "$capture" > finalize.log 2>&1
./seal-question.sh "$capture" > question.log 2>&1
./seal-stock.sh "$capture"
```

The overlap, role-span, EOS and pairing check summaries accompany this recipe. The overlap scan checks the 8,096 earlier rows through #4166, and both bare and leading-space token encodings of complete turns and individual values in the frozen training stream. Tracked-repository novelty checks every unique blob in the pinned main tree. The supplementary overlap receipt includes earlier archival and rejected manifest copies. Its 11,296 entries include duplicates.

`home-writer-input.json` contains physical prompts and ordinary reply tokens, the job and home entry addresses, the row ID and the role. Gold, intent, ending and cohort stay in the separate `reference-final.json` and `manifest.json`. `terminal-role-spans.json`, `question-bounds.json` and `user-intent-diff.json` independently locate the declarations, role boundaries, question and paired instruction difference. Raw transcripts, stderr and scripts remain on Wick. `STOCK.sha256` binds the capture and physical verification manifests.

All 256 stock conversations reached EOS in both turns. The first replies had 13 tokens and the second replies had 7–24 tokens. Independently encoded references had 19–33 tokens, including EOS. All 128 pairs reused the same generated first-turn history across their two requests. Each original-user job entry had a same-token rival elsewhere in the prompt. On 160 rows the current-user home entry shared the original-user job entry token and had a different successor. The stock second replies matched 0/256 complete references. These counts characterize the capture separately from the writer comparison.

`CAPTURE-IDENTITIES.sha256` records the seal, writer input, gold, labels and physical span file identities relative to the Wick capture root.
