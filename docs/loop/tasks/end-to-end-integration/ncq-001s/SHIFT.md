# NCQ-001S.6 | Controlled first-content prefix displacement

**Experimental status:** Mac CPU, exact frozen NCQ model; 32/32 original paired-question cases, 64 sides. Historical evaluation population, not unseen validation; no fitting, training, production runtime change, checkpoint rewrite or PR. The *intervened* prompts are deliberately altered and not natural questions for benchmark scoring.

Diagnostic uses actual `ButterflyV4Prepared::step_greedy` for both the original verified dialogue prefixes and two-token intervened prefixes. The intervention duplicates two original tokens from positions 4 and 5 immediately after the four-token dialogue framing prefix. All original tokens from position 4 forward are retained in exact order, shifted by +2. This deliberately changes both original source address and recent context, so it does **not** isolate pure positional coordinates. The original correct-source occurrence is mapped to its shifted address for diagnostic rank. For each side, native recomputed integer scores, top-8 addresses, and sparsemax weights are asserted to match actual native `kv_last`; see `crates/uor-r4-native-vector/examples/ncq001s_shift.rs` and `shift.jsonl`.

Run:

```sh
cargo test -q -p uor-r4-native-vector --example ncq001s_shift
cargo run -q -p uor-r4-native-vector --example ncq001s_shift -- ~/uor-r4-ncq-inputs/001s ~/uor-r4-ncq-inputs/kv-ptr.uorbfy04 > /tmp/ncq001s-shift.jsonl
```

Results, 64/64 sides: native original winner was first-content step 4 in 62/64 and step 5 in 2/64. After inserting two content tokens at step 4, intervened winner remained step 4 in **63/64** and step 5 in **1/64**, rather than moving to step 6 where the original first content is now displaced. The old and intervention **first-content token ID at step 4 is intentionally the same**, which means this experiment cannot distinguish an absolute step-4 preference from a specific token-identity preference. Gold original-address top-eight count was 4/64; shifted original-address top-eight count remained 4/64. The shifted original occurrence had positive sparse support on 1/64 sides. Median gold rank changed from 57.5 to 64; opening proposal was unchanged in 60/64 sides. Fit (32 sides) shifted step-4 winner 31/32; historically held (32 sides) 32/32. No result should be interpreted as maintained natural-language competence after inserting tokens.

**Inference:** first-content-prefix attraction survives this limited duplicate-token insertion. This does NOT establish that absolute position is the causal factor; the inserted step-4 token is identical to the old one, and the intervention alters recurrent context and duplicates a token. Next intervention must separate first-content identity from position with independently chosen non-matching inserted content, or test address selection on a fixed frozen key set with controlled query variants, without tuning this historical cohort. No permission to promote a 'fix' is implied.
