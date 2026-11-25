# ORDER: m2-train-grounded-replies, claude-447

Lab: claude. Item: [m2-train-grounded-replies](../../../../roadmap/items/m2-train-grounded-replies.md) (M2, #2030).
Base: the head of PR #4136 that holds claude-446's REPORT, not `origin/main`: the reader's
source is on that branch only. Owner, in chat, 24 Nov 2026, to "Close claude-446 and take M2's
unified-model item (the trunk-keyed reader) next?": "Yes, do that".

## Why

M2's saved model is a question reader carried in a D11 artifact in front of the M1 trunk, and
"the trunk takes no part in the read" (`milestones.json`). The decision card's first open item
is the reader keyed by the trunk's state, so the artifact holds one model (D85). Today only the
question form can be keyed by the trunk. The reply-so-far, tails, pointer words, pair rows and
token slots are token ids. A single transported frame as the form key lost corpus replies; the
address key lost none, and it is close to a renaming of the token (4,008 addresses for 4,096
tokens).

## What it does

1. **Inventory (host, read-only, no training).** Every key and value of the reader that is a
   token id, with its source place. For each, which trunk code could carry it (frame, path,
   address), and what that code merges: the tokens that share an address, and how often they
   stand in M2's TRAIN stream and on `m2-reply512`. Which key each saved reader uses now.
   One notebook row. The look comes before the plan this time.
2. **The five native-space items** for a reader with no token-id key, in `NATIVE-SPACE.md` of
   this folder, before any model code. Until then this is an inventory unit.
3. **Source.** Each key moves to a trunk code through the one `TrunkKey` the forms use. TRAIN,
   the served read, the D11 carrier and the CUDA kernels read the same code. A reply token is
   still emitted as a token id.
4. **Development read (GPU, no bar).** `m2-reply512` and the development panels, beside the
   token-keyed reader, reply for reply.
5. **The gate read**, under a prep sheet with FIT and my pre-run review.

## Gates

- **G1 (milestone).** A reader with no token-id key, written by the CUDA TRAIN kernels and read
  by the CUDA kernel on wick's 4090 from a D11 artifact behind its own trunk, gives at least
  256 of 512 on `m2-reply512`, and on a new draw of the registered fresh construction 52 of 128
  pairs and 104 of 256 rows, each control under 13. PASS lets a decision card name it as M2's
  `base_artifact`; Not PASS is a result.
- **G2.** The replay compares raw words: served equals trained, kernel equals host.
- **G3.** `uor-harness check --only harness.native_space_contract` passes.
- **G4.** The discrete suite passes on wick; the token-keyed readers' files and counts are
  unchanged.

## Stop rules

- No count is taken as the trunk taking part unless a changed trunk table changes the reply:
  the control is a read behind a trunk whose tables differ, which must be refused or differ.
- `m2-fresh256`, `m2-fresh256b` and `m2-fresh256c` are spent and are not read.
- No softmax or squashing, no matmul, no float in the discrete crate.
- No milestone number changes without a decision card and a fresh review.

## Cancel if

Step 1 finds that an address-coded reader would be a renaming and nothing more (no key can be
read from the transported frame or path without losing replies on `m2-reply512`). Then the
unit reports that as its result and stops before step 3: a renamed reader is not one model.

## Scope

`crates/uor-r4-discrete/**`, `docs/loop/tasks/m2-train-grounded-replies/claude-447/**`,
`docs/harness/prep/m2-train-grounded-replies*`, `docs/research/notebook/m2-grounded-reply.md`.

## Not claimed

Reading statements in other wording (rows 85 to 98) is no part of this unit.
