# ORDER: end-to-end-integration, claude-480 (key-norm counterfactual on the spent job/home panels; no training, no blind panel)

Lab: claude. Item: [End-to-end integration](../../../../roadmap/items/end-to-end-integration.md). References #2028. Follows [claude-479](../claude-479/REPORT.md).

## Owner approval

Casey (owner) sent this in the [claude] top session's chat at `2026-12-03T17:07:06Z` (transcript timestamp), as one pasted block. Quoted verbatim:

> That probe nailed it—great work. `q_last` already classifies `"Tell me my occupation."` and `"State my line of work."` as job 24/24, yet raw `q · c` loses by −82k to −96k while `‖c_home‖` is 1.35× `‖c_job‖`.
> Before we implement integer QK-Norm (`rmsnorm_forward_fast_q15` on `q` and `c` before `kv_score`) and run a new training unit, please run one 5-minute, $0 counterfactual check (`claude-480`, no training, no blind panel) on the already-saved `claude-477 s5000` (and `claude-468 s5000`) across the same 4 spent panels (1,024 rows):
>
> 1. Cosine / unit-RMS key check (offline on `probe479` vectors): Compare `cos(q, c_job)` vs. `cos(q, c_home)` (integer scaled by `‖c‖` or `rmsnorm_forward_fast_q15` applied to `c`) on all 1,024 rows—specifically how many of `claude-477`'s 365 failing job rows flip to `job > home`, and how many of its 512 home rows stay `home > job`.
> 2. Inference-only replay check (optional if easy in `probe479`'s CPU path): If we apply `rmsnorm_forward_fast_q15` to every stored key `c` before `kv_score` at inference time (no retraining), what happens to `claude-477 s5000`'s pairs / `role_swapped` on the 4 spent panels?
>
> Report those numbers and stop—if key-norm normalization flips the failing job rows cleanly, our next training unit will be integer QK-Norm in `KvRead` (Rust + CUDA, 0-diff).

[claude]'s reading:
- **The pause stays.** No training run and no blind panel. The four panels are spent; their literals stay on Wick.
- **Part 1 is computed, not read from the saved vectors.** claude-479 saved `q` but only the score and norm of each fact key, so the unit steps the prompts again and reads the keys themselves. The prompt's trunk and queries do not depend on the stored keys (a key enters only the scores), so this is the same `q` as claude-479's. Three comparisons per row, job fact against home fact, on the first entry of each fact and on the best entry of its span: the raw score `kv_score`; the exact cosine (`q·c_job · ‖c_home‖` against `q·c_home · ‖c_job‖`, integer, with integer norms); and `kv_score` against `rmsnorm_forward_fast_q15(c)` with unit gain (Q12 4096). Also which slot's fact holds the top-1 entry among all visible entries, raw and unit-RMS: the read ranks every entry, not only these two.
- **"Failing job rows"** are job rows whose own reply is not `asked`, claude-479's rule: 365 of 512 for claude-477's `s5000`.
- **Part 2 replays three arms** through the client's prepared CPU operator: `raw` (the file as trained); `rms` (every stored key through `rmsnorm_forward_fast_q15` with unit gain before it enters the memory, as the owner asked); and `rms_scaled` (the same, with the gain that puts each key's RMS at the file's mean fact-key RMS from claude-479). The read keeps the top 8 by score and weights them with an exact sparsemax, so the score's scale sets how sharp the read is. `rms` changes the direction and the scale at once; `rms_scaled` keeps the scale near the trained one, so a difference between the two is a scale effect, not a direction one. Scored with claude-461's rule: pairs (both complete, distinct), complete, and `role_swapped` (complete replies to the pair mate's question).
- **Both files**, as the owner asked: claude-477's `s5000` first, claude-468's `s5000` beside it.

## Pre-registered readings (written before any run)

On claude-477's `s5000`, first entry of each fact, unit-RMS keys (`rms`):
- **K-1 (clean flip):** at least 329 of the 365 failing job rows (90%) have job above home, and at least 461 of the 512 home rows (90%) keep home above job.
- **K-2 (partial):** between 183 and 328 failing job rows flip (50–90%), or the home rows that keep home fall under 461.
- **K-3 (no flip):** under 183 (50%) flip. Then the key's length is not the main cause: the query's direction itself prefers the home key.

The exact cosine is reported beside `rms`; the two can differ only by rounding. The replay (Part 2) is reported as counts against the `raw` arm, with no bar: the file's values, gains and copy path were trained against raw-scale keys, so a replay that does not rise does not by itself contradict K-1.

Abandon condition, per "Diagnose before compute": the unit stops at the report in every case. Choosing the next training unit is the owner's.

## Work

1. [probe/probe480.rs](probe/probe480.rs): one module and one subcommand for claude-469's kit tree (`80864529`, the tree of the `3b9f59a3` binary that scored claude-469 and claude-478). The key hook replaces the read's `prev_key` after every step; nothing in the crate changes.
2. [probe/run.sh](probe/run.sh) on Wick: pins every input, builds CPU-only, runs both files. Fails closed unless the `raw` arm's replies equal claude-479's on all 1,024 rows and, on each file's own blind panel, equal the scored GPU-checked replay (active and role-swapped replies, and the counts: 51/159/28 for claude-468's `s5000` on claude-469's panel, 7/126/94 for claude-477's on claude-478's).
3. REPORT with negatives first, evidence (summaries and hashes, no literals), one notebook row.
