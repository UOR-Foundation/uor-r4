# Fresh stock conversations for the native post-period comparison

The fixture crosses eight job and home value pairs, each in both role assignments, with four completion-instruction families, two terminal question words and two intents. This gives 256 rows, or 128 stop and continue pairs. Each pair keeps the original user declaration, the current home declaration, the instructions for the first three sentences and the final question identical. The stop and continue instructions each have four distinct phrasings. The literal-role token diff records the exact varying span, and the final-question bounds separately record the shared interrogative. The accepted fixture uses `red abbey`. Its first preflight found `red station` in a tracked blob and did not dispatch. That preflight remains on Wick in `capture-preflight-red-station`.

The Wick capture root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-native-post/capture`. The frozen stock `uor-chat` script passes the original user message through the D11 client and incorporates the actually emitted first assistant reply, including EOS, before running the second turn. The capture uses literal-role protocol 2 with a 48-token limit on each answer. The verification independently reconstructs the role boundaries and checks pairwise equality of the first history.

The existing capture code and checks from [codex-directretry22](../../codex-directretry22/capture/README.md) are staged with `capture.patch`. The overlay supplies the fresh fixture, updated predecessor indexes, and additional checks. The stock seal retains the predecessor's raw two-turn and token-boundary checks. Its second-turn census admits real cap exhaustion when the recorded reply has 48 tokens without EOS. First-turn EOS remains required. Copy the shell, jq, Rust, patch, and immediate-predecessor hash files from this directory into a fresh Wick capture directory, then run from that directory.

```sh
set -e
root="$PWD"
old=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-direct-retry/capture
repo="${root}-main.git"
rev=d530aa071ec981b5560a062d784b62e139a60062
./stage.sh "$old" "$root"
cargo build --release --locked --manifest-path tool/Cargo.toml --target-dir owned-capture-target > build.log 2>&1
sha256sum tool/src/bin/question-bounds.rs owned-capture-target/release/question-bounds > QUESTION-TOOL.sha256
owned-capture-target/release/third-period-ordinary-capture "$root" prepare
./prepare-and-capture.sh "$root" > prepare.log 2>&1
./check-novelty.sh "$root" "$repo" "$rev"
./dispatch-stock.sh "$root"
./finalize-capture.sh "$root" > finalize.log 2>&1
./seal-question.sh "$root" > question.log 2>&1
jq -e -f check-reference-crossing.jq reference-final.json > reference-crossing.json
sha256sum check-reference-crossing.jq reference-crossing.json > REFERENCE-CROSSING.sha256
./seal-stock.sh "$root"
sha256sum STOCK.sha256 home-writer-input.json reference-final.json manifest.json terminal-role-spans.json question-bounds.json user-intent-diff.json > CAPTURE-IDENTITIES.sha256
```

Prepare the run-owned bare Git repository with `refs/heads/main` set to the pinned revision before running the tracked-blob scan. The two historical indexes include the immediate predecessor. The capture also checks both bare and leading-space encodings for training overlap, exact full turns and values in the tracked tree, and the eight distinct intent spans as substrings in the supplementary history. The last check operates before stock dispatch and uses only the tokenizer and manifest.

`home-writer-input.json` contains hashed row IDs, role, the real current prompt, the stock second reply tokens and the two source-entry addresses. The separately encoded EOS references and labels are in `reference-final.json` and `manifest.json`. `terminal-role-spans.json`, `question-bounds.json` and `user-intent-diff.json` retain the bound physical ranges. `STOCK.sha256` seals the data, recipe and checks. No modified writer executable runs during capture.

The sealed capture ran from 18:47:58 to 18:51:27 UTC on 22 November 2026. All 256 first turns emitted EOS at token 13. The current home entry shared the original job entry token and had a different successor on all 256 rows. The first assistant reply contained none of those shared entry tokens. The references used 19–39 tokens through EOS. Within each pair they shared the exact emitted target prefix through job-period token 16, then diverged at EOS token 1 versus home-opener token 617.

| Ending | Requested completion | Stock second-turn EOS | Stock second-turn cap |
| --- | --- | ---: | ---: |
| now | Continue | 40 | 24 |
| now | Stop | 52 | 12 |
| present | Continue | 44 | 20 |
| present | Stop | 54 | 10 |

Stock second replies matched 0 of 256 complete references. All 256 rows remain in the sealed packet. [CAPTURE-IDENTITIES.sha256](CAPTURE-IDENTITIES.sha256) pins the packet, references and bounds. Nested checksum readback succeeded before the Wick capture was made read-only.
