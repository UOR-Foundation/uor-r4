# claude-511 report — STOPPED before training [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No model was trained, no sealed panel was read, no money was spent.

## Negatives first
1. **The unit as ordered cannot pass, and its own stop clause fires.** ORDER G4: "PROTOCOL counts the TRAIN no-source items with a non-empty pick set; zero is a stop." The base data is `gate0f-data --mix v2` then `--mix v2-noack` (`trainer/src/gate0f_data.rs`, kind lists `KINDS_V2`, `KINDS_V2_NOACK`: recall, contrast, update, two, third, ack, plus passage pairs). Every dialog ends in an assistant turn that is a stated value. There is no dialog whose asked fact is absent and no no-source reply anywhere in the generator. The count is zero by construction. A model trained on this data has never produced the registered no-source reply, so pre-read gate (a) (293/300 silent **with** that reply) is unreachable for both arms.
2. **The gate has no input that tells a match from a repeated word.** The copy gate is `g = clamp(2b + rs(w·n, 24), 0, 32768)` with n the normalized trunk state. Under this unit the read is out of the residual, so n carries nothing about what the read found. When a question repeats a context token but the asked fact is absent, the read has picks, sparsemax weights sum to one whatever the scores are, and only the gate can keep the vote out. The gate cannot see that case. The census (claude-510, A3 val) had 9 of 150 no-source items with an anchor at the read time. If the gate opens on all nine, silence is about 141/150 = 94%. That is an estimate from the census, not a measurement of a model; the bar is 97.7%.
3. Pre-read gate (b) asks for A3 wording, which the base data never trained on. The order did not say so.
4. The GPU kernel edits are type-checked against a stub compiler only. They have not been built with nvcc or run on a GPU. G0, G1 and G2 have not been run on Wick.

Running the unit as ordered would spend its three runs ("three runs leave no retry") on a result that can be stated now. It is stopped under G4. The successor is claude-512.

## What exists (kept, reused by claude-512)
Branch `claude/session-rows-model`, base e44ab551, ten commits to b006416e:
- Crate `uor-r4-native-vector`: `butterfly_session_rows.rs` (streaming candidate rule); `kv_forward_rows` and `KvRowFilter` in `butterfly_kvread.rs`; model wiring, vote-once rule (fine gate is all or nothing at half), gate label `hinge = (g − y·32768) >> 3`, model-file section under block flag 64, `session_row_steps`. 197 crate tests pass. Three planted defects (label zeroed, half threshold strict, reader flag flipped) each fail a test.
- `trainer/`: a byte copy of claude-485/butterfly-v4 with kernel edits (candidate admission in the top-k loop, gate shut with no picks, no residual add, level gate, label at the mix backward), backend buffer of candidate steps, arm `kv-ptr-rows`, three parity cases, `rows-parity` (gate G0). 44 trainer tests pass on CPU; `--features cuda` type-checks.

## Verdict
STOPPED, not CLOSED. The line "told fact by exact repeats" is not closed by this unit because no model was trained. The decision rule of this ORDER is not carried over: claude-512 writes its own before any run.
