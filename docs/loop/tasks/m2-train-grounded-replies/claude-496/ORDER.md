# claude-496 order: slot addressing Step 1, trained keys on a real trunk's frames (M2 bet 4) [claude]

DRAFT for red team; nothing runs before it is reviewed. M2, #2030. Headline targeted: M2 blind complete correct replies, bar **52/128**, best read **21/128**. This unit does not move it; it decides whether a trained slot key and write gate, from the trunk's own state, select the right fact where the parameter-free averaged-frame read and the native `kv_score` do not. Follows claude-495 (Step 0 PASS in both seeds on a sealed panel, a precondition only: [REPORT](../claude-495/REPORT.md)). Owner ruling 5 Dec 15:23Z "allow it" covers a read built inside the one model. Base: current main after PR #4511.

## Plain statement first
Step 0 replaced nothing real: type came from a codebook layout, clauses from DOT, payloads were exact codes. Step 1 removes all three. **Keys, the write decision and the query come only from the frozen Stage 2 trunk's integer frames u_t (`KvStepCache.n[..64]`) over real tokenised text**, with no DOT rule, no type layout and no position given. The trained parts are small integer objects: a ternary write mask m_g and threshold θ_w, a ternary writer-key mask M_k, a ternary query mask M_q. Payload and decode are the existing KV memory values and head (the output head is bet 1's, below). It can fail honestly: the frames are real and the parameter-free read already shows what the frames hold (24/24 strict at stage3 with a 6-frame average, but 0/56 exchanged wins and 6/32 on rephrased for segment keys in claude-493 design, claude-492 REPORT).

## Diff against what exists
- **claude-495 Step 0:** hand-typed tokens, DOT, exact payload codes; here every one of those is replaced by trunk frames.
- **claude-492 averaged-frame read / claude-493 segment keys:** fixed functions of frames (6-frame mean key, 12-frame mean query, scale s, gate g), nothing about keys trained, no write decision. Here keys, query and the write gate are trained, and the write decision is made per position from the frame.
- **native `kv_score` read (11 to 12/24 on strict):** the model's own score, trained only by next-token loss. Here the selection loss is the gold-slot hinge on trunk frames, and the trunk stays frozen.
- **address-cells / route-read:** as in the claude-495 ORDER (static vocabulary placement; content-blind tree walk).
- A KILL closes this configuration only; closing slot addressing as a mechanism is the owner's call (CHARTER 4.1).

## Mechanism (integer only; D94 bounded integer dot/distance; no softmax, matmul/MMA, dense MLP)
1. **Frames.** One pass of the frozen model over each prompt records u_t ∈ Z^64 for every position t (the extraction is the only step that needs the model; it runs on Wick, detached, and writes i16 frame files plus a manifest with the model and tokenizer SHA-256 into the unit folder). Everything below runs on the frame files, on any machine.
2. **Write.** Position t writes iff `Σ_d m_g[d]·u_t[d] ≥ θ_w` (m_g ∈ {-1,0,1}^64, a bounded integer dot). Entry key k_t = clamp(M_k ⊙ P_t, ±c) where P_t is the integer floor mean of u over the W_w frames ending at t (W_w fixed at 6, inherited from claude-492 and reported as inherited). Slots: 32, FIFO ring, ties to the lowest index, value = the token step t.
3. **Read.** At the question's last step L, q = clamp(M_q ⊙ Q_L, ±c) with Q_L the integer mean of the 12 frames ending at L minus the running mean (as claude-492). Selected slot = argmin L1(q, k_t), ties lowest index; reject iff min L1 > τ (τ from TRAIN only, frozen before any panel is read). The slot supplies the value step to the existing KV value path.
4. **Training (integer optimizer, as claude-495):** gold-slot hinge against the best rival, reject loss for no-source, counterfactual moves over the ternary masks, θ_w, τ_train; fixed seeds; two seeds.
5. **Output head: not specified here.** The slot read's margin (second-best minus best L1, integer) goes to bet 1's single-gate copy head as confidence. This ORDER measures selection (a) and the copy-reach diagnostics (b) to (d) of claude-492 only through the existing production path; it makes no claim on greedy answers until bet 1's gate result exists. If bet 1's gate is a KILL, a greedy-answer step needs its own gate or bet 4 stops.

## Data and panels
- **TRAIN:** a generator A1 (this unit's, committed with its hash before any panel B1 is requested) of Codex-S25-style passages ("passage, then What did X carry?") with new identities from the model's tokenizer vocabulary, thousands of passages, both fact orders, 2 to 5 actors, filler, no-source variants. S25 articles used by earlier probes are not in TRAIN.
- **Panels (all selection by exact (a) rank-1 and slot-correct):** (1) **B1**, written by the measurement owner (antigravity, cover deepseek; fallback: a fresh-context subagent from the contract alone) with a **different template family** from A1: its own sentence frames, question wording, number of facts, distractors, in plain English strings with gold char spans, sealed before any read; four blocks of 300 real and 100 no-source each. (2) The S25 strict 24 and lexical 32 DEV panels, reported only (spent). (3) No S21 TEST, no blind M2 panel, no DEV-test panel.
- Tokenisation uses the pinned tokenizer; B1 gives text and spans, not ids.

## Gates (one outcome table; thresholds are Wilson 95% bounds unless "point")
Reference rows reported first: parameter-free averaged read (claude-492 A2-0 read, run as is on B1), native `kv_score`, untrained masks at init, name-hash-free role-blind control (the same read with the query replaced by a random same-norm frame).
| Outcome | Condition (both seeds, B1 block 1, n = 300 real) |
|---|---|
| **PASS** | slot-correct lower bound ≥ 80%; each fact order's point ≥ 80%; lower bound exceeds the upper bound of the parameter-free averaged read **and** of the native read; no-source select-nothing lower bound ≥ 80%; shuffled-key upper bound < 2 x chance; exchanged-value check ≥ 95% (construction check, reported as such); S25 strict ≥ 20/24 and lexical ≥ 22/32 (DEV, not selection evidence) |
| **KILL** | in either seed: slot-correct upper bound < 80%, or no gain over the averaged read (lower bound ≤ its upper bound), or a control fails |
| **Band** | anything else; open blocks 2 to 4 once (n = 1,200) and apply the same table; no retune, no second variant |
After PASS: only the selection claim holds. Greedy answers wait for bet 1's gate; the blind read on the registered bar needs a FIT sheet (CHARTER 4.5) and the owner's panel schedule. After KILL: write the pivot.

## Compute and ops
- **Extraction on Wick CPU** (4 pinned cores, nice 10, Stage 2 tok/s read before and after; Casey's Shannon GPU jobs keep priority and this uses no GPU). About 150 to 250k tokens through the frozen model at roughly 1,500 tok/s decode (claude-484 M1 figure): minutes. Run detached (`tmux`/`nohup`) with a watcher that writes status, exit code and timestamp to `evidence/extract.status`, per the PM's ops rule; the session does not depend on staying alive.
- **Training and scoring:** on frame files, CPU, minutes, any machine. No GPU, no pod. Efficiency note: keys are 3-bit clamped integers, so L1 over 32 slots is XOR/popcount-friendly later; not part of this gate.
- **Access:** Wick is reached through Casey's approved device session (Remote Control); if that is not available, the extraction is the one step that stops and is reported, nothing else substitutes.

## Cancel probe (run first)
On main: is there already a trained write gate plus trained slot keys on trunk frames with a panel result? `git grep -n "write mask\|slot key\|m_g" -- docs/loop crates | head` and read claude-492/493 REPORTs. Result in REPORT.md.

## Files in scope
`docs/loop/tasks/m2-train-grounded-replies/claude-496/**` (ORDER, CONTRACT-B1, REPORT, `extract/` and `slot1/` standalone crates, evidence), `docs/program/panels.md`. Nothing under `crates/`; standalone crates depend on `uor-r4-native-vector` and `uor-r4-tokenizer` by path only for extraction. No committed binaries, frames or model files; sha-pinned manifests only. No floats; forbidden-term grep empty.

## Done when
Red team reviewed with findings answered; generator A1 and slot1 committed with hashes before B1 is requested; B1 sealed; extraction run detached with a status file; both seeds frozen before B1 is read; REPORT negatives first with the table above; own exact-head review; merge queue; verify on main.

## Stop and ask if
Extraction cannot reach Wick; B1 cannot be sealed by a party that has not seen A1; any control needs a change to the direction lock or the registered bar; Stage 2's final snapshot changes the frame width.
