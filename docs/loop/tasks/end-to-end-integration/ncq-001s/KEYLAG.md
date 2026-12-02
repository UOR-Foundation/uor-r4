# NCQ-001S.8 | One-step-lagged native key provenance and shared framing attraction

**Status:** Native CPU diagnostic completed on the owner Mac. No training, parameter modification, production changes, GPU authority, promotion, or GitHub PR. Frozen original NCQ V4 checkpoint SHA-256: `672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e`. The original Codex-4403 projection was previously verified against `e9e31fb4c76bb49d75cbf4eed1702053b147ca08ecd3afeb9dfedcb3e9a10d7e`; original 128 complete-prefix receipts verified in S.2. These are **historically exposed** SQuAD questions. Do not interpret them as prospective qualification. The frozen checkpoint is NOT Codex-4403's fitted reader.

## Mechanistic discovery: source key lag, not necessarily a defect

The actual native `kv_forward` first computes query `q_t` and key `c_t` from the current recurrent trunk. It then stores `(prev_key, current_token_value, current_token_id, current_step)` as the next memory entry and sets `prev_key = c_t`. Thus the entry associated with token step `t` uses `c_(t-1)`, a causal *preceding-context key*, not `c_t` computed after that token. This pairing is intentional in the existing implementation; calling it an accidental off-by-one bug would be unjustified. The one-step lag matters because **all 128 original projections begin with `[0,55,2728,28]`**. For every prompt, the first content token at step 4 is indexed under the **same** key, derived from the preceding framing step 3, although its current token/value can differ. This is an exact native state property, not a statistical inference.

## Native controls

`crates/uor-r4-native-vector/examples/ncq001s_keylag.rs` replays each of the 64 complete grounded SQuAD prefixes with the frozen CPU operator, then replays a one-token replacement at step 4, chosen deterministically from later ordinary tokens in that very prefix and distinct from the original first content token. No insertion or displacement occurs; all later token IDs and original addresses remain unchanged. Native memory entry 4 is asserted byte-for-byte equal to the `c_out` of the original 4-token framing state, for **both** runs and all 64 examples. Original native all-key top-K scores and sparsemax are recomputed and asserted to match the cache; the same check applies after replacement. Correct-answer target addresses are used only for retrospective diagnostics.

`crates/uor-r4-native-vector/examples/ncq001s_frame.rs` separately probes 16 fit-side passages with the first four framing tokens fixed versus a deliberately invalid framing in which token step 3 is replaced by an ordinary content token, leaving token step 4 unchanged. It proves the step-4 key is framing-conditioned: original framing yields the same key in all 16 passages, while the altered framing changes that key in all 16. **This second intervention is out of distribution and is not a natural-dialogue generalization test.**

## Results

| Measurement | Fit (32) | Historically held (32) | Combined (64) |
|---|---:|---:|---:|
| Step-4 key identical before/after replacement | 32 | 32 | **64** |
| Step-5 key changes | 32 | 32 | **64** |
| Recurrent carry differs after first content | 32 | 32 | **64** |
| First and final question queries differ | 32 each | 32 each | **64 each** |
| Native step-4 key wins on original prompt | 30 | 32 | **62** |
| Native step-4 key wins after replacement | 32 | 32 | **64** |

Median final query cosine with framing-derived step-4 key: original **0.507**, replaced **0.510**. Median final query cosine with immediately following, content-dependent step-5 key: original **0.103**, replaced **0.115**. Median step-5 key L1 difference after replacing the first content: **2,148,558** integer-coordinate units. After excluding the **one** answer beginning at modified step 4 (ID 74), the correctly preserved original source occurrence entered native top eight **3/63** before and after replacement. 64/64 native parity assertions succeeded. Across 64 SQuAD sides, verified prompt lengths ranged 78–193 tokens (median 149), but **all use the same initial four-token dialogue framing**. These statements describe this frozen model and previously exposed population only.

The separate framing probe produced **16/16** exact shared original framing keys and **16/16** nonzero changes after invalid framing replacement, with median key-coordinate L1 change **2,023,850.5**. Source value at step 4 remained the same in each framing probe. `keylag.jsonl`, `frame.jsonl`, and deterministic `keylag-summary.jsonl` retain per-case evidence.

## Interpretation, caveats, and next falsification

This directly demonstrates **a shared causal framing-derived key** attached to each first content value. It explains how altering token identity at step 4 can leave its attention key unaffected while changing the recurrent carry and the next key. The measured high alignment of later native queries with that shared key identifies a plausible source-election bottleneck. It does NOT prove why the learned query projection aligns in this direction, nor establish a positional defect across valid alternative dialogue formats. The mechanism may be legitimate for next-token association but inadequate for source-aware answer retrieval. Key4 could also be an accidental proxy for passage opening; do not hardcode its suppression based on this exposed benchmark.

**Next:** S.9 offline frozen-query ablation: with every original native key and final query fixed, remove only the step-4 key from candidate ranking and quantify correct-source rank/top-eight and whether the next early key dominates. Separately compare source-key/query projection and recurrent-state evolution across multiple genuinely valid dialogue framings or new prospective corpora. Do not train on, tune to, or claim language improvement from these old panels. Partner/EOS, self-fed continuation, natural prose and retained fact gates remain unqualified.

## Reproduction

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_keylag
cargo test -q -p uor-r4-native-vector --example ncq001s_frame
cargo run -q -p uor-r4-native-vector --example ncq001s_keylag -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-keylag.jsonl
cargo run -q -p uor-r4-native-vector --example ncq001s_frame -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-frame.jsonl
python3 docs/loop/tasks/end-to-end-integration/ncq-001s/keylag-summary.py /tmp/ncq001s-keylag.jsonl
```
