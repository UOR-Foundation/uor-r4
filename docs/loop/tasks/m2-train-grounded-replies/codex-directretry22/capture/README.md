# Fresh present and now stock capture

Eight new value pairs appear in both job and home roles, in four request wordings, with the present and now endings. Each stop/continue pair shares its first user turn and changes only the completion instruction in the second turn. This yields 256 conversations in 128 matched pairs. The frozen ordinary integer client generates both replies under literal-role protocol 2 and a 48-token limit per reply. The first reply becomes actual assistant history. A separate tokenizer program encodes the gold references through EOS before dispatch.

The Wick capture root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-direct-retry/capture`. Copy the shell and jq recipe, `tool/` and `immediate-predecessor.sha256` into a fresh run-owned Wick directory. A run-owned bare clone of the pinned main tree is required for tracked-blob novelty.

```sh
set -e
capture="$PWD"
main_repo="/path/to/run-owned/main.git"
rev="a33cd2850383be7ed63a4f5f614a2e77581f3b9a"
cargo build --release --locked --manifest-path tool/Cargo.toml --target-dir owned-capture-target > build.log 2>&1
sha256sum tool/src/bin/question-bounds.rs owned-capture-target/release/question-bounds > QUESTION-TOOL.sha256
owned-capture-target/release/third-period-ordinary-capture "$capture" prepare
./prepare-and-capture.sh "$capture" > prepare.log 2>&1
./check-novelty.sh "$capture" "$main_repo" "$rev"
./dispatch-stock.sh "$capture"
./finalize-capture.sh "$capture" > finalize.log 2>&1
./seal-question.sh "$capture" > question.log 2>&1
./seal-stock.sh "$capture"
```

Before stock dispatch the recipe checked 8,352 preceding rows through #4167 for reused IDs, values and complete turns. The supplementary index included 11,552 entries, including earlier archival and rejected manifest copies. The training scan checked both bare and leading-space token encodings of complete turns and individual values. The tracked-repository scan checked every unique blob in pinned main. All overlap checks passed on the first selection. No modified-writer outputs informed selection.

On Wick, `home-writer-input.json` contains actual prompt and stock-reply token IDs, job and home entry addresses, row IDs and role. Gold, intent, ending and cohort reside separately in `reference-final.json` and `manifest.json`. `terminal-role-spans.json`, `question-bounds.json` and `user-intent-diff.json` locate declarations, role boundaries, question and the paired instruction difference. The raw transcripts, stderr and generated dispatch scripts remain on Wick. `STOCK.sha256` covers the capture and its verification. `CAPTURE-IDENTITIES.sha256` identifies the seal, writer input, references, labels and physical span files relative to the Wick capture root.

All 256 stock conversations reached EOS in both turns. Every first reply had 13 tokens and the second replies had 6–8 tokens. Gold references had 19–31 tokens, including EOS. All 128 pairs reused the same generated first-turn assistant history. On all 256 rows the current-user home entry shared the original-user job entry token and had a different successor. No first assistant history contained that same entry token. The stock second replies matched 0/256 complete references.
