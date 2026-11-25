# Ordinary reader pointer agreement

Codex, 24 November 2026. All 64 archived second replies reached the cap under both read policies. None was exact through EOS. Pair agreement moved each returned first error from offset 2 to offset 4 by recovering the original statement connector. The following held read then repeated the original first value token. This is frozen-state integer serving on Wick. [Calibration counts](receipts/calibration.json)

## Exact stock decision

For the archived white rope spinner / white birch point HOME prompt `05109d41a7bc1f95b1c34a40bc72c16989f081053d277ab1d8c58a3016f7f3c2`, the first attempt emits ` is` (435) from the question at address 143. It reads own form 33 at address `history=[0x0576b000,0x1],tail=33,empty=false`. Slot 0, pointer fields `[2,0,2,0,1085]`, names nothing and marks the ordinary empty-read retry. The next physical pointer slot `[2,13,0,0,0]` has 380 right and zero wrong. A literal 435 has equal support. The held cursor before this step is the question's ` job` at 149.

Stock returns the retry. The same form, history and tail use `empty=true`. The own cell's four slots each have 178 right and zero wrong.

| Slot | Entry | Token | Physical address |
|---:|---|---|---:|
| 0 | Pointer `[2,0,2,0,1085]` | Empty | |
| 1 | Narrow pointer `[2,7,1,0,1541]` | ` again` (602) | 120 |
| 2 | Wide pointer `[2,7,1,1,1541]` | ` is` (435) | 36 |
| 3 | Literal `[1,0,0,0,435]` | ` is` (435) | |

Slot 1 wins the equally ranked physical-pointer tie. It reads the token after the most recent earlier ` job` in the instruction `original job again`. Form 9 has identical own-cell slots. Its shared cell proposes literal 435 with support 1,215 and zero wrong. The own cell answers before the shared cell. The Ladder's ordered pair `[2997,1541]` independently has key 1524587549, one slot `[0,435,9958]`, and trust `[0,0]`. Its physical copy alternative reads ` title` (259) from address 83 after the user label's `Your job`. The Ladder resolves to the row's 435, while the held own cell takes precedence in stock. [Raw words and competing slots](receipts/worked-read.json)

The retained offset-2 read is the same narrow pointer of own form 33 on all 64 archived prompts. Its physical addresses range from 116 through 139. Its emissions are period (16) on 24, ` the` (262) on eight, ` in` (315) on 16 and ` again` (602) on 16. The expected connector is ` is` (435) on all 64.

## Experimental policy

The reader consults the saved prime-addressed ordered reply pair when a live one-step pointer disagrees with its singleton successor. Eligibility requires the active cursor to carry the same physical query anchor the pointer uses, the latest reply token to equal that anchor, and the pointer's trained predecessor constraint to hold. The successor requires at least the existing held-row admission support. Exactly one earlier physical occurrence must satisfy the pointer's anchor, any left-token condition from a wide pointer, and that successor. The reader gives the existing copy cursor this earlier physical address and its token. If eligibility fails, the saved read wins. The rest of the writer uses the same held keys, history transport, EOS, and empty-read retry.

The archived example's returned step now emits 435 from address 36, the connector in the original job statement one token before the first value. Form 33 then reads ` white` (1605) from the original value start at 37 at offset 3. At offset 4 its cursor already holds 37, but the same pointer reads 37 again where the reference needs ` rope` (1972) from 38. The search reads the visible prompt tape, including earlier assistant IDs. The agreement rule has no learned semantic role or pending-action distinction of its own.

The first attempts under both policies emitted the expected connector on all 64 and first differed from their references at offsets 4 (eight), 5 (32), or 6 (24). The retry invoked in all 64 requests returned the expected connector from the original statement on 64/64 with pair agreement and 0/64 with stock. Both policies used the same earlier assistant turn and identical second prompt on every row. Default byte output matched the archived stock stream and the candidate reproduced its own traced stream on another process load for all 64.

The loaded D11 and its embedded reader remain byte-identical across both invocations. The policy is a typed explicit serving choice on the ordinary client. The default is the saved policy. The candidate consumes the trained Ladder, held cells, and integer prompt tape under the same loaded D11. There are no extra learned values in this serving ablation.

## Reproduction on Wick

Use the branch containing the reader and the archive paths below. With the regular repository dependencies already fetched, the build is offline.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
unit="$runs/20261124-codex-hometransfer/ordinary/reader"
prior="$runs/20261124-codex-thirdjobaction"
recipe=docs/loop/tasks/m2-train-grounded-replies/codex-home-transfer24/ordinary/reader
export CARGO_TARGET_DIR="$unit/rebuild-target"
cargo build --locked --release --offline -p uor-r4-integer \
  --features reader-serving,p1-count-serving --bin uor-chat
cargo test --locked --release --offline -p uor-r4-reader-runtime
cargo test --locked --release --offline -p uor-r4-integer \
  --features reader-serving,p1-count-serving --bin uor-chat
cargo test --locked --release --offline -p uor-r4-integer \
  --features reader-serving,p1-count-serving --lib question_reader
cargo check --locked --offline -p uor-r4-integer --no-default-features \
  --features serving-wasm --bin uor-chat
uor-harness check --only harness.native_space_contract
mkdir "$unit/calibration-replay"
bash "$recipe/replay-wick.sh" "$prior" "$CARGO_TARGET_DIR/release/uor-chat" "$unit/calibration-replay"
```

Both arms invoke `uor-chat --discrete D11 --tokenizer TOKENIZER --protocol 2 --max-tokens 48 --script SCRIPT`. Add `--question-reader-pair-agreement` for the candidate. Add `--question-reader-trace` to either arm to emit raw first and optional retry steps. Each turn's `question_reader_trace` includes the selected forms, held cell competitors, Ladder inventory and the unadjusted held winner. The 23-word record keeps the input cursor at word 14, physical output source at 21 and emitted token at 22, with zero-based indexes and 4294967295 for an absent word. The trace names an applied arbitration separately from the original held entry.

The executable identity for the experiment is SHA-256 `1235a17c5a9f89a36491204bc2569f9b4bf00594aadff3498ee9a26566589ff7`. The sealed archive pins the D11 SHA-256 `2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302` and embedded reader SHA-256 `9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b`. Wick preserves the exact source under `source/`, binary and logs under `build/`, and the predecessor replay and independent process replay under `calibration/`. The 35 reader runtime tests, 13 ordinary-client tests, D11 carrier test, build without reader support, and native-space contract check passed. The native tests exercise saved-byte round trip, exact physical source, trace replay, missing carry, missing source, ambiguous occurrence and a pair with competing successors. [Source checksums](receipts/source.sha256) · [Raw replay checksums](receipts/wick.sha256)
