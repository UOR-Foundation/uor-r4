# Fresh Wick conversational fixture

The fixture crosses eight new fact pairs in both job and home assignments, eight new instruction contrasts and the two unchanged trailing questions. This produces 256 matched stop and continue pairs, with 512 planned conversations. Each pair keeps the first user statement, first assistant reply through EOS, job and home facts, instructions for the first three sentences, and the trailing question fixed. The changed instruction asks either to end after the third sentence or to repeat the home sentence once as the fourth.

Four families have an authored final clause that explicitly negates a second home statement, paired with a continuation whose final clause also mentions home. The remaining four families contain two affirmative contrasts, one negated continuation whose negation is within the final clause, and one whose negation is in an earlier sentence. Each family has 32 pairs. The authored literals and negation markers are in [wordings.rs](wordings.rs). The capture author did not use bank contents, match scores or candidate results to compose the prompts. The writer implementation was frozen before these materials left the capture scratch directory.

The changed BPE span is shorter on the continue member in 96 pairs and longer in 160. There are no ties. The marked clause lengths and the changed-token lengths are different measures. Some of the latter differ appreciably within a pair, so this fixture provides both directions of the length contrast without controlling for length exactly.

## Annotation

[The annotation tool](clause-annotations.rs) binds each authored clause and optional authored negation literal into the complete current user text, then maps the covered bytes to the original BPE pieces. It uses literal-role protocol 2 and verifies against the actual prompt after the genuine first assistant reply through EOS. Byte ranges are zero-based and half-open within the current user text. Token ranges are zero-based and half-open in the full prompt. A token that overlaps substantive authored bytes belongs to the annotation even if it also includes a leading space. The plan is sealed before dispatch with user-frame-relative token ranges. After capture, subtracting the actual per-row history offset reproduces the sealed plan. The negated home pair flag applies to both members, and the negated home stop flag applies to its stop member. Only the minimal stock packet goes to the writer.

## Capture recipe and identity

The canonical root is `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-final-clause/capture`. Run from a new writable Wick capture directory. The collector is inherited from [#4172](../../codex-instructioncarry22/capture/README.md), with the same stock client, D11 artifact and tokenizer, literal role protocol 2, and a 48-token cap. These identities are checked using the predecessor recipe before collection. The stock client requires one genuine first assistant EOS on each selected row. Stock second replies at the cap with no EOS are retained.

Copy the recipe files in this directory to the new Wick capture directory and run:

```sh
previous=/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-instruction-carry/capture
root="$PWD"
./stage.sh "$previous" "$root"
cargo build --release --locked --manifest-path tool/Cargo.toml --target-dir owned-capture-target > build.log 2>&1
sha256sum tool/src/bin/question-bounds.rs owned-capture-target/release/question-bounds > QUESTION-TOOL.sha256
owned-capture-target/release/third-period-ordinary-capture "$root" prepare
./prepare-and-capture.sh "$root" > prepare.log 2>&1
```

Run [check-novelty.sh](check-novelty.sh) with the path to the Git object database containing the #4172 merge commit `e42657b2571ef0c2f033f7ca89eb11ad1742224f`, with the exact prepared `manifest.json` in its scan directory. Return the novelty proof and its named files to Wick, then run `./capture-wick.sh "$root" > capture-driver.log 2>&1`. The inherited post-capture filter initially expects 128 pairs. If it exits at that check after a complete stock collection, run [recover-stock-count.sh](recover-stock-count.sh) on the same directory. It preserves the original preseal, extends the dispatch and terminal word crossing checks for 256 pairs, and verifies identical raw record bytes before and after recovery. It invokes no client. Finally run [validate-capture.sh](validate-capture.sh), verify the nested seals and make the Wick directory read-only.

An earlier draft failed preflight due to four values found in the prior panel index. It ran no stock clients and is preserved on Wick as `capture-preflight-rejected`. Only those four value literals changed in the accepted panel. The accepted panel has zero shared IDs, values or complete user turns in indexes of 9,120 and 12,320 rows including #4172. The case-sensitive scan found none of its 16 independently specified clause literals in the 12,320-row index. A case-folded scan found the short clause “Finish there” as a substring of historical wording. The exact tracked-blob scan at the #4172 merge returned zero literal matches, and the reference and raw training corpus checks use the inherited tokenizer.

## Stock capture result

Wick collected 512 rows from 20:20:33 to 20:27:05 UTC on November 22, 2026. All 512 processes exited zero. Each first assistant reply ended at EOS on token 13. Second replies reached EOS on 306 rows and the 48-token cap on 206. Stock matched 0 of 512 full references through EOS. The reference sequences span 21–41 tokens and agree through the repeated job period at prefix lengths 20–31.

The matched validator retained all 256 pairs, including 128 with explicit negated home stops. Both physical entries shared the entry token in every row. The first differing fact token was one token after the common entry on 128 rows, two after it on 320, and three after it on 64. The original assistant histories contained zero occurrences of that entry token. [Capture census](capture-census.json) · [Stock coverage](stock-coverage.json) · [Termination by ending and intent](second-termination-by-group.json)

The inherited parser first rejected the expanded pair count, and the inherited terminal-crossing validator still expected 64 pairs per ending. Separate readback filters corrected both count checks. The original stock clients were already finished, and the raw record checksum remained identical across recovery. [Final seal](FINAL-CLAUSE-CAPTURE.sha256) has SHA-256 `5b61f99e3490e724e6ba8a99243e3ce6b6a45ecf1a6aa523ed4c5f149f5be616`. All nested checks passed on Wick before the capture directory was made read-only.
