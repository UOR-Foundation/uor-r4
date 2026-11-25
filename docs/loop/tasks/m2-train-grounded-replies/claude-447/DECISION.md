# DECISION (draft): one fresh draw for the trunk-keyed reader, and what it may write (`CHARTER.md` §5.1)

- **Lab:** `claude`, 25 Nov 2026 (UTC). Casey asked for this card in chat: "Write decision card".
- **Milestone:** M2, issue #2030. **Unit:** claude-447, [ORDER.md](ORDER.md) gate G1.
- **Status: DRAFT, not approved.** It was written by a side session of this lab. A change to a bar, status or scope is approved by the lab's top session after its own decision review (§5.1, D68), and Casey can reverse it on #2030. Until then nothing below is in force. [claude]
- **This card changes no field of `docs/harness/milestones.json`.** It fixes, before any panel is drawn, which reader is read, on what, against which bar, and which fields a PASS may write. The fields are written by a later commit, after the read and a review of the result. [claude]
- **Decision review:** recorded at the end of this card.

## What this card does not claim

- **Nothing here is measured on a fresh panel.** Every count this unit has (notebook rows 99 to 110) is on `m2-reply512` or on development panels read many times. [claude]
- **G1 as written is not met and this card does not say it is.** G1 asks for "a reader with no token-id key … from a D11 artifact behind its own trunk". Two parts are open: three kinds of token id remain in the reader (below), and no D11 artifact holding a reader of this unit has been built or read. [claude]
- **The headline cannot rise.** M2's headline is 512 of 512 and its fresh number is 96, both for reader A (`44574adb…972c3c`). What a PASS would change is the sentence "the trunk takes no part in the read", and the fresh number would become this reader's, which may be lower than 96. [claude]
- **Wording transfer is not shown and this read will not show it.** The draw is the registered construction in the wording TRAIN is drawn from, with new values. On twelve panels in other people's wording the unrouted reader reads no held row for the reworded questions (row 109). [claude]
- **The address code is close to a renaming.** 4,008 addresses stand for 4,096 tokens (row 99). The tail, the pointer's stand and the pair rows of the candidate are keyed by it. What the trunk's transport adds is the form and the reply so far, each keyed by one transported frame. [claude]
- **The drawer would be a fresh-context agent of this lab**, as for `m2-fresh256b` and `m2-fresh256c`, not another lab. [claude]
- **Same-lab work throughout.** No other lab has read rows 99 to 110, the kernels or this card. [claude]
- **Not trained on the D87 corpus.** Nothing here is evidence about the 1B-equivalent model. [claude]

## What is asked (four decisions)

### 1. The candidate

`hwarq`, file sha256 `d00b5e4a196540f0e767d9f8e06de44933f48cc7f9096b825938b49898ec5fa3` (37,440,114 bytes, wick `runs/c447/pair1/hwarq.uorrdr`), read beside the seed-1 trunk tables `05df76adf8827f0861af6fb47df6f59dce12c77aac4b0166888f776c755af6c4` (`data/seed1-trunk-key.json`). [claude]

| Key of the reader | In `hwarq` | Row |
|---|---|---|
| Question form | one transported frame | 100, 103 |
| Reply so far | one transported frame | 101, 103 |
| Tail (the token ahead of a copy) | trunk address | 102 |
| A pointer's word | trunk code | 101, 103 |
| A pointer's stand | trunk address | 104 |
| Pair rows of the ladder | trunk address | 106 |
| A slot's token (the value a row names) | token id | open |
| A pointer's value compare in TRAIN | token id | open |
| The ids of a reply | token id (the ORDER keeps this) | by design |

What it has, all on development panels [claude]:

- CUDA TRAIN writes the file byte for byte, and the same bytes on a second run (row 106).
- `m2-reply512`: 512 of 512, the kernel's words equal to the host's (rows 106, 110).
- Replay: TRAIN in memory is the file, served equals trained, the file is refused without its trunk (row 108).
- With the trunk tables turned by one id the kernel's words differ on 512 of 512 prompts (row 110's run).
- Ladder steps and prompts no form meets: the kernel equals the host on 164,264 and 103,193 steps (rows 109, 110).

`hwar` (`eb0b7ac9…12f279`, pair rows by token id) and `hwarp` (`8c815fde…822919`, pair rows by one of 287 rest codes) are read beside it as comparisons and are not the number. [claude]

- **Turned down: `hwarp`.** Its ladder ends 508 of 512 replies early when read alone (row 106) and its replies differ from `hwar`'s on all eight development panels with ladder steps (row 109). `hwarq` differs on four. It is the reader with the most keys moved and the least change in what is read.
- **Turned down: reporting the best of three.** One candidate is fixed now so the number cannot be chosen after the read.

### 2. G1's first clause, narrowed

G1 says "a reader with no token-id key". Proposed reading for this draw: the six keys in the table above are trunk codes; a slot's token, a pointer's value compare in TRAIN and the ids of a reply are token ids, and `base_artifact` says so in those words. [claude]

- **Reason.** A slot's token is the value a reply states. Coding it by a trunk code would merge distinct values, and the reply must still give the exact one. Whether that is a key at all is arguable; the card names it, and does not hide it.
- **Turned down.** Waiting until the two are coded: no design for it exists, and the claim "the trunk takes part" does not rest on them. Dropping the clause silently.
- **This is a scope change to a gate and is the top session's to approve.** If it is refused, the draw waits.

### 3. The order of work, and the draw

1. **A D11 artifact that holds `hwarq`** behind the seed-1 trunk, built and checked on `m2-reply512` only: its served words equal the file's (`96db1d40a0f8…`), and it is refused behind a parent whose trunk tables differ. The carrier of claude-443 already reads a trunk-keyed file with the parent's own tables; whether it reads this file's key marks is not checked, and row 108 found no portable build on this branch that does. This is source work with no fresh panel in it.
2. **The artifact's sha256 and the candidate's are committed**, with a prep sheet (§4.5) that has a non-author FIT.
3. **Then the panel is drawn**: `m2-fresh256d`, the registered construction of `m2-fresh256` with new literals, by a fresh-context agent told nothing of the reader, under a brief committed first (the form of [`fresh-c/DRAW-BRIEF.md`](../claude-443/fresh-c/DRAW-BRIEF.md), statements and questions in the grammar's wording). Its sealed parts stay on wick.
4. **One read**, on wick's RTX 4090: every reply id written by the read kernel from the artifact's reader; graded by the registered instrument.

- **Turned down: draw now and read the bare file.** It would answer sooner whether the reader holds on new values. But G1 asks for the read from the artifact, so the panel would be spent before the read that counts, and a second draw would be needed for the same question.
- **Cost of this order.** The draw waits on step 1, whose size I have not measured.

### 4. The bar, the controls and what each outcome writes

Bar, unchanged from the owner's registration for `m2-fresh256` (#2030, comment 6350135678) and from G1: at least 52 of 128 pairs both complete and distinct, and 104 of 256 rows. [claude]

Controls, each named in the sheet before the draw [claude]:

- The panel instrument's four heuristic replies, each under 13 of 128 pairs.
- **The trunk control:** the same kernel over trunk tables turned by one id, under 13 of 128 pairs. If it passes the bar, the count is not evidence that the trunk takes part, whatever the candidate scores.
- **A no-memory control that does train** (L-010). Reader N of claude-443 could not train ("no form was seen eight times"). The sheet must name one that does and show it training on `m2-reply512` first. I have not designed it.
- The swapped-pair check of the grading path: 0 of 128.
- `reader-gpu`: `equal` true, 256 of 256 prompts read on the GPU, 0 left unread.

| Outcome | `milestones.json`, M2 |
|---|---|
| PASS with every control held | A later commit, after a fresh-context review of the result, may write: `base_artifact` (the new artifact, the reader, the key table above in words, and that the trunk control changed the replies); `headline.current` (the artifact's count on `m2-reply512`, as measured); `secondary[0].current` and its note (this reader's pair percent on `m2-fresh256d`, as measured, lower than 96 or not). `status` stays `in-progress`; `fresh_panel` stays `m2-fresh256`. |
| Bar met, a control not held | Nothing is written. A notebook row. |
| Not PASS | Nothing is written. A notebook row; reader A stays M2's saved model. |
| Any outcome | The panel is spent and is not read again. |

The grade runs on the laptop CPU as a comparison of the kernel's ids with the sealed labels. Counting that inside §3.6 is this lab's reading from the claude-443 card, which the owner can reverse. [claude]

## Reason, alternatives, cost to undo

- **Reason.** M2's record says the trunk takes no part in the read, and M2's text asks for one unified model. This unit has a reader whose form and reply-so-far are read from the trunk's transported frame, written and read by the CUDA kernels, with replay and kernel parity on every step kind. What it lacks is a read on values it has not seen, from the artifact. The last candidate that skipped that read fell from 437 of 512 to 0 of 128. Fixing the candidate, bar and controls before the draw is what keeps the read blind. [claude]
- **Turned down.** Naming `hwarq` as `base_artifact` on the development counts: `m2-reply512` is in TRAIN's wording and says little alone. Closing M2 on a PASS: wording transfer, a whole-state save and another lab's read stay open (claude-443 card, "What M2 still needs"). Spending the draw on a reworded panel: rows 85 to 98 and 109 already say the reader does not read reworded questions, and the ORDER leaves wording out of this unit. [claude]
- **Cost to undo.** None now: this card writes nothing and draws nothing. After step 3 a panel exists and after step 4 it is spent; a new draw costs one fresh-context agent and words no older panel has used. [claude]

## What is not known

- Whether the D11 carrier reads this file's key marks, and how much source step 1 needs. [claude]
- What a no-memory control that trains looks like. [claude]
- Whether a fresh draw of the registered construction reads any ladder step. On `m2-reply512` it reads none; if the new panel reads some, the coded pair rows decide them (row 107 found coded ladders end replies the token ladder does not). [claude]
- Whether the top session accepts decision 2. [claude]

## Decision review

Not yet run when this draft was committed. [claude]
