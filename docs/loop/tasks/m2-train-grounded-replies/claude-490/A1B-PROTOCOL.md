# claude-490 A1b protocol — frozen before the scorer is built or run [claude]

This copies the A1b design from `WRITE-PATH.md` (commit `3e181e00c`, option 3: a frame ring read by geometric alignment). Details the design leaves open are marked **(fixed here)**. They were fixed knowing the A1 result (24/24) but no A1b number. Inputs, panel, stream order, frame definition, Φ, the running mean, the election rule and the instrument gate are the same as `A1-PROTOCOL.md`, except where this page says otherwise.

## What the scorer may see
- For each prompt: the frozen model's frame u_t = Φ(n_t[..64]) at every position t. This is the 512-entry ring beside the stored keys.
- The two value entries' writer steps w_i = (value step) − 1, where the stored key is actually written. This is the information the served model already has: a KV entry knows the step that wrote it.
- The end of the user message: the unique `?` token (id 33) after the passage, as in Codex S26. This is the structural end of the turn, not a name position.
- **Nothing else.** No name position, no source end, no actor list, no gold index. Name positions are used only after scoring, to grade which alignment won.

## Read (fixed here)
- Entry i's identity key set: {u_{w_i − j} : j = 0..J−1}, J = 6. Keys are not centred, as in A1.
- Question window: the W = 12 frames ending at the `?` token, t ∈ [qm − 11, qm]. Each query frame is Φ(n_t − m). Here m is the running mean of all window frames of all earlier questions in the stream (per-coordinate floor division of the integer sum), stream order as in A1. The first question warms the mean and is not scored.
- Self-pair exclusion: the pair (t, j) is skipped when t = w_i − j. A frame matched against its own stored copy says nothing about binding. This is a test of position equality, not a supplied position.
- Score(i) = max over the remaining (t, j) of the exact i64 inner product ⟨q_t, u_{w_i−j}⟩. On ties, the lowest t and then the lowest j win. This is an integer argmax: no softmax, no matmul, no parameter.
- Election, as in A1: gold if Score(gold) > Score(exchanged), and a tie is not gold. Only the two value entries compete.

## Gates (copied; n = 24)
- **PASS:** ≥ 20/24 gold elections, **and** ≥ 10/12 order pairs (article, swap, side) are gold in both fact orders, **and** the alignment clause below holds.
- **KILL:** ≤ 16/24, **or** the winning alignment is not the name end in most elections. **(fixed here)** An election's winning alignment is the (t, j) that gives the larger of the two entry scores. It counts as the name end only when t is the last BPE of the queried name in the question **and** w_i − j is the last BPE of that entry's actor in the passage. "Most" means ≥ 13 of 24. Fewer than 13 is a KILL.
- 17–19 with no KILL condition: unresolved.
- The winning (t, j) of every election is printed (t as an offset from `?`; j; and, for grading only, whether each matches the name end).

## Controls
- **C1, fixed lag (option 2):** key = u at (value step − 3), the last name token in this template; query = Φ(n − m) at the question's last name token; m is A1's mean. This is expected to reproduce A1. The scorer asserts that (value step − 3) is the actor end, and reports it if not.
- **C2, shuffled name (fixed here):** election (a, side, rev, swap) uses the question window of article σ(a), σ: 1→4, 4→5, 5→1, with the same side, rev and swap. The ring comes from article a's passage, and "gold" is the same-side entry. The asked name appears in neither fact, so this should sit near chance (12/24). C2 uses the gate read unchanged. It is reported, not gated.
- **D-q, diagnostic only:** the gate read restricted to window frames after the passage. This supplies a position, so it is not a gate.

## Compute and conduct
Wick CPU only: 4 pinned cores, nice 10, `-j 4`, TMPDIR in the work dir, no CUDA. Stage 2 (claude-488) tok/s is read from its log before and after the run. One run; the binary is not edited after it prints counts. TEST, lexical and extra panels stay sealed.
