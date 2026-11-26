# DECISION (draft): one fresh draw for the trunk-keyed reader, and what it may write (`CHARTER.md` §5.1)

- **Lab:** `claude`, 25 Nov 2026 (UTC). Casey asked for this card in chat: "Write decision card".
- **Milestone:** M2, issue #2030. **Unit:** claude-447, [ORDER.md](ORDER.md) gate G1.
- **Status: DRAFT, not approved.** It was written by a side session of this lab. A change to a bar, status or scope is approved by the lab's top session after its own decision review (§5.1, D68), and Casey can reverse it on #2030. Until then nothing below is in force. [claude]
- **This card changes no field of `docs/harness/milestones.json`.** It fixes, before any panel is drawn, which reader is read, on what, against which bar, and which fields a PASS may write. The fields are written by a later commit, after the read and a review of the result. [claude]
- **Decision review:** one fresh-context read of the draft, ACCEPT WITH FIXES, recorded at the end of this card. The fixes have had no second read.

## What this card does not claim

- **Nothing here is measured on a fresh panel.** Every count this unit has (notebook rows 99 to 110) is on `m2-reply512` or on development panels read many times. [claude]
- **G1 as written is not met and this card does not say it is.** G1 asks for "a reader with no token-id key … from a D11 artifact behind its own trunk". Two parts are open: three kinds of token id remain in the reader (below), and no D11 artifact holding a reader of this unit has been built or read. [claude]
- **The headline cannot rise.** M2's headline is 512 of 512 and its fresh number is 96, both for reader A (`44574adb…972c3c`). What a PASS would change is the sentence "the trunk takes no part in the read", and the fresh number would become this reader's, which may be lower than 96. [claude]
- **Wording transfer is not shown and this read will not show it.** The draw is the registered construction in the wording TRAIN is drawn from, with new values. On twelve panels in other people's wording the unrouted reader reads no held row for the reworded questions (row 109). [claude]
- **The address code is close to a renaming.** 4,008 addresses stand for 4,096 tokens (row 99). The tail, the pointer's stand and the pair rows of the candidate are keyed by it. What the trunk's transport adds is the form and the reply so far, each keyed by one transported frame. [claude]
- **The drawer would be a fresh-context agent of this lab**, as for `m2-fresh256b` and `m2-fresh256c`, not another lab. [claude]
- **Same-lab work throughout.** No other lab has read rows 99 to 110, the kernels or this card. [claude]
- **The turned-tables control on the candidate is a count of prompts that differ, not of replies.** Row 111: with five tables turned by one id the kernel's words differ on 512 of 512 prompts of `m2-reply512` for `hwarq`. Row 112 counts the replies: 0 exact rows of 512 on every panel, each reply the end mark alone. The reader then says nothing, which is a weaker control than a reader that answers wrongly. [claude]
- **A turned table does not show the trunk takes part.** The address code is close to a renaming, and turning a renaming changes the replies too. Only the two keys read from the transported frame can carry that claim, and they need a control of their own (decision 4). [claude]
- **On `m2-reply512` no ladder step is read**, so the coded pair rows, which are what sets `hwarq` apart from `hwar`, decide nothing on that panel. [claude]
- **One lab end to end.** The drawer, the read, the grade and the review of the result would all be this lab's. [claude]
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
- The trunk tables turned by one id (five tables, all at once): the kernel's words differ on 512 of 512 prompts of `m2-reply512` and of each of the twelve development panels (row 111, read from row 110's reports). Counted as replies (row 112): 0 exact rows of 512 on `m2-reply512` and on each of the twelve panels. With only the step table turned: 34 exact rows of 512 on `m2-reply512`, the count of the pair rows and copy read alone; 76 of 512 on the blind same panel.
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
2. **The artifact's sha256 and the candidate's are committed**, with a prep sheet (§4.5) that has a non-author FIT. The sheet holds every control below with its threshold, and each has been run on `m2-reply512` first. If the no-memory control cannot be made to train, or the frame control cannot be built, the panel is not drawn and that is reported.
3. **Then the panel is drawn**: `m2-fresh256d`, the registered construction of `m2-fresh256` with new literals, by a fresh-context agent told nothing of the reader, under a brief committed first (the form of [`fresh-c/DRAW-BRIEF.md`](../claude-443/fresh-c/DRAW-BRIEF.md), statements and questions in the grammar's wording). Its sealed parts stay on wick.
4. **One read**, on wick's RTX 4090: every reply id written by the read kernel from the artifact's reader; graded by the registered instrument.

- **Turned down: draw now and read the bare file.** It would answer sooner whether the reader holds on new values. But G1 asks for the read from the artifact, so the panel would be spent before the read that counts, and a second draw would be needed for the same question.
- **Cost of this order.** The draw waits on step 1, whose size I have not measured.

### 4. The bar, the controls and what each outcome writes

Bar, unchanged from the owner's registration for `m2-fresh256` (#2030, comment 6350135678) and from G1: read from the D11 artifact, at least 256 of 512 on `m2-reply512`, and on the new draw at least 52 of 128 pairs both complete and distinct and 104 of 256 rows. [claude]

A control holds when it gives under 13 of 128 pairs. G1 says "each control under 13" and registers no number for rows; a control's rows are reported and decide nothing. [claude]

Controls, each named in the sheet before the draw [claude]:

- The panel instrument's four heuristic replies, each under 13 of 128 pairs.
- **The table control:** the same kernel over trunk tables turned by one id, under 13 of 128 pairs. It shows the tables are read and no more.
- **The frame control:** the same kernel with only the transport's step table turned and every address code left as it is, under 13 of 128 pairs. This is the one control that tests the form and the reply so far as read from the transported frame. `reader-gpu` now turns the step table alone (row 112: 34 exact rows of 512 on `m2-reply512`, at most 17 pairs of 256 if a pair needs both rows). Before that I had written: I have not checked that `reader-gpu` can turn the step table alone; if it cannot, that is source work before the sheet.
- **A no-memory control that does train** (L-010), under 13 of 128 pairs. Reader N of claude-443 could not train ("no form was seen eight times"). The sheet must name one that does and show it training on `m2-reply512` first. I have not designed it.
- The swapped-pair check of the grading path: 0 of 128.
- `reader-gpu`: `equal` true, 256 of 256 prompts read on the GPU, 0 left unread.

| Outcome | `milestones.json`, M2 |
|---|---|
| PASS with every control held | A later commit, after a fresh-context review of the result, may write: `base_artifact` (the new artifact, the reader, the key table above in words, that the trunk's tables are read, and, only if the frame control held, that the form and the reply so far are read from the transported frame); `headline.current` (the artifact's count on `m2-reply512`, as measured; the headline then stands for this reader and no longer for reader A, and the note says so); `secondary[0].current` and its note (this reader's pair percent, as measured, lower than 96 or not; the note names the panel `m2-fresh256d` and the reader). `status` stays `in-progress`; `fresh_panel` stays `m2-fresh256`, which names the registered construction, as it does now while the number is from `m2-fresh256b`. The words "the trunk takes part" are not written on the table control alone. |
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

- **Reviewer:** a fresh-context reader of this lab, read-only, given the card at commit `02b91d1c360da8142923b6060757ba5bfbb9beda` and the record at that commit, not the reasoning behind the card. [claude]
- **Verdict: ACCEPT WITH FIXES.** It is a review of the draft; the approval is still the top session's. [claude]
- **Fixes made after it, all in this card:**
  1. The card gave the turned-tables control to "row 110's run". Row 110 has no such control; it is in rows 103 and 104, for earlier arms, and is not recorded for `hwarq`. Corrected, and the read on `hwarq` is now owed before the sheet.
  2. A turned table cannot show the trunk takes part, because a renaming passes it. A frame control was added, and `base_artifact` may speak of the transported frame only if it held.
  3. The bar left out G1's 256 of 512 on `m2-reply512` from the artifact. Added.
  4. The no-memory control had no threshold and no rule for failing to build one. Both added: under 13 of 128, and no draw without it.
  5. The headline would change reader without saying so, and the fresh number would come from a panel `fresh_panel` does not name. The notes must now say both.
  6. Controls had a pairs threshold only. The card now says no rows number is registered for a control.
  7. Three lines added to "What this card does not claim".
- **Found supported by the reviewer:** 4,008 for 4,096 (row 99); `hwarp` ending 508 (row 106); `hwarq` differing from `hwar` on four of eight panels (row 109); 164,264 and 103,193 steps (rows 109, 110); refused without the trunk (row 108); G1 called unmet; decision 2 labelled a scope change.
- **Not checked by the reviewer:** the claude-443 card (the source of "437 of 512 to 0 of 128", which I checked there at lines 12 and 121, and its "What M2 still needs"); the registration comment; the `secondary` and `status` text of `milestones.json`; row 109's wording claim; `NATIVE-SPACE.md`, `NATIVE-CHECK.md`, CHARTER §4.5 and §5.1, L-007, L-010; the key table's rows 100 to 102. It stopped at its context budget. [claude]
- **The fixes themselves have had no second read.** [claude]

### Changed after the review (not re-read)

After the owner's "Read hwarq control" (row 111), two lines of this card
were changed: the line under "What this card does not claim" and the line
under the candidate, both about the turned-tables control. The control's
count for `hwarq` is now recorded (512 of 512 prompts differ, five tables).
Fix 1 above says row 110 "has no such control": the row records none, but
its run made the control for every reader. The bar and the order of work
are unchanged. No reviewer has read these changes. [claude]

After the owner's "Build both controls" (row 112), three more lines were
changed, each about a control now counted as replies. Two things the card's
approver should weigh, neither reviewed: (1) on the development panels
with reworded questions the frame control leaves `hwarq`'s exact count
unchanged, so no exact row there comes from a frame-keyed form; (2) with
the frame control on, `hwarq` still gives 76 of 512 exact rows on the blind
same panel, above one in ten, so on a fresh panel this control may not stay
under 13 of 128 pairs, and by this card's own rule that is a miss. The bar
and the order of work are unchanged. [claude]

After the owner's "Trace frame forms" (row 113), no line above was changed.
One more thing for the approver, not reviewed: on the four development
panels with reworded questions no reply id of `hwarq` is named by a held
row. A fresh panel of the registered construction rewords questions, so
there the candidate may be read from the pair rows and the copy read alone,
and the form and reply-so-far keys this card narrows G1 for may take no
part in any counted reply. [claude]

After the owner's "Trace the key" (row 114), no line above was changed. For
the approver, not reviewed: on the reworded panels the `job` question meets
six forms of `hwarq` that hold no row, and the `home` question meets none.
The candidate as built cannot answer a reworded question from a held row,
so a fresh draw would measure its pair rows and copy read. A reader that
writes under the wide-gap forms it keeps would be another candidate, not
this one, and it would have been shaped on development panels. [claude]

After the owner's "Count empty forms" (row 115), no line above was changed.
For the approver, not reviewed: 13,695 of the 23,419 forms `hwarq` keeps
hold no row (12,052 of 16,636 token forms), and 12,882 of those are never
among the first six kept forms of any TRAIN turn, which is all TRAIN writes
under. So the empty forms of row 114 are the rule and not six odd ones. This
is a count on TRAIN and the reader alone; how often a fresh prompt is read
under an empty form is not measured. 813 empty forms are among some turn's
first six and the reason is not traced. [claude]

After the owner's "Trace the 813" (row 116), no line above was changed. For
the approver, not reviewed: the 813 empty forms of row 115 that are among a
turn's first six are forms written under by exactly one TRAIN turn; the
file keeps a row only where a slot has been right twice. `hwarq` trained
again on the host is the file byte for byte. Every kept form without a row
is now accounted for (12,882 never written under, 813 written under once).
Nothing here changes what the candidate answers. [claude]

After the owner's "Count on panels" (row 117), no line above was changed.
For the approver, not reviewed: at the reply's first place, a form without
a row is read on the four q and qs panels only (256 of 512 each, all the
reworded `job` questions; the other 256 meet no form). On `m2-reply512` and
the same, s, swapped and untold panels every prompt is read under forms
with rows. So the empty forms cost the candidate only where the question is
reworded, and what the s, swapped and untold panels lose is lost after the
form is met. Development panels; first place only. [claude]

After the owner's "Trace later places" (row 118), no line above was changed.
For the approver, not reviewed: on the s, swapped and untold panels the
candidate's replies leave the reference at the fourth id of the reply on
2,786 of 3,000, and a held row of the question names the wrong id there: a
token TRAIN wrote on s and untold, an id read by a next or copy slot on
swapped. What the right slot would have been is not traced. Development
panels; the exact counts repeat rows 111 and 112. [claude]

After the owner's "Trace the right slot" (row 119), no line above was
changed, and the note above it is corrected here. For the approver, not
reviewed: the note after row 118 says a held row of the question names the
wrong id at the fourth id; on s and untold that is wrong, the ladder names
it on 278 of 450, 247 of 400 and 300 of 472 and a token slot on the rest
(row 118's tally read its trace one step early on replies read again for
an empty read). At that place nothing the candidate reads holds a slot
naming the right id (32 replies on third s excepted). On swapped the rows
hold the next and copy reads that are right on the same panels and they
land on the other told value; a pointer TRAIN's builder makes would name
the right id on 326 and 310 of 512. On s the value is in the prompt and a
pointer would name it on 116 of 450 and 162 of 400. On untold the value is
not in the prompt on 444 and 440 of 472. Development panels; the exact
counts repeat rows 111 and 112. [claude]

After the owner's "Trace pointer reach" (row 120), no line above was
changed. For the approver, not reviewed: on the swapped and s replies
where the right id is in the prompt and no pointer names it, the reason is
the reader's two pointer limits: the nearest of the last 16 question
tokens stands more than 4 places before the id (253 of 334 and 182 of 238
on s, 102 of 186 and 94 of 178 on swapped), or a token within 4 of the id
has its anchor 16 or more back (the rest but 14 and 6). On the same
panels, where the candidate is right, the value is within reach on 508 of
512. No reader with wider limits was trained; whether that helps and what
it costs is not known. Development panels. [claude]

After the owner's "Train wider limits" (row 121), no line above was
changed. For the approver, not reviewed: readers trained on the host with
pointers reaching 10 places ahead, 64 question tokens back, or both, are
exact on 0 of 1,024 swapped replies, as the candidate is, and on at most 82
of 1,024 s replies against its 60; none loses a reply on m2-reply512 or a
same panel. The reach of row 120 is a necessary condition only: TRAIN
writes a pointer into a row only at a target none of its slots named, and
where a next or copy read already answers none is written. No wide arm is
a candidate (no GPU train or read of one). Development panels. [claude]

After the owner's "Train that arm" (row 122), no line above was changed.
For the approver, not reviewed: host readers whose rows also gain their
pointers where a next or copy read already answers are exact on 0 of 1,024
swapped replies, as the candidate is. Added behind the read they change
nothing; put ahead of it they lose 22 to 134 of 512 replies on
m2-reply512 and the same panels and still read no swapped reply right:
the pointers a row takes on the told turn do not name the right id once
the order is swapped (a slot naming it is held on at most 7 of 512). No
arm is a candidate (no GPU train or read of one; the arm put ahead starts
a pointer with a count the row did not earn). Development panels. [claude]

After the owner's "Trace gained pointers" (row 123), no line above was
changed; this corrects the two notes above. For the approver, not
reviewed: the candidate's rows already hold pointers where a next or copy
read answers (the answering row on 494 of 512 blind swapped replies).
Those pointers follow the told order: on swapped one names the id the
reply named on 420 and none names the right id; on the same panel they
name the right id on 420. The pointer that would name the right id on
swapped has another reach (8 back, 3 or 4 ahead on 198 of 326) or the
same reach and another word before the value. Development panels.
[claude]

After the owner's "Trace the anchors" (row 124), no line above was
changed. For the approver, not reviewed: on blind swapped the candidate's
pointers that name the reply's wrong id anchor mostly on two question
tokens that stand once before the reply (ids 1541 and 2097, 586 of 950
slots) and read a fixed number of places after that stand. The pointer
that would read the right id anchors on another question token (id 349 on
270 of 326), which stands at several places. What these tokens are in the
turn was not read. Development panels. [claude]

After the owner's "Place the tokens" (row 125), no line above was
changed; this corrects every note above that counts 0 on swapped or
untold against the candidate. For the approver, not reviewed: the swapped
panels are a control. `m2-reword` gives the two statements each other's
value and keeps the references, so a reader that follows the statements
is exact on 0 there by construction. The candidate's saved replies give
the value the asked statement carries on 480 of 512 on each swapped
panel (the other 32 not resolved). Its 0 of 1,024 on swapped is the
control passing. The untold panels are the same kind of control. The
gaps that stand are the reworded panels: 60 of 1,024 on s and 104 of
2,048 on q and qs. Development panels. [claude]

After the owner's "Score stated values" (row 126), no line above was
changed. For the approver, not reviewed: with references written by the
grammar's own parser (`m2-stated`, checked on the same panels, 512 of
512 unchanged), the candidate gives the stated value on 512 of 512 on
each swapped panel; the 480 above was a limit of my jq rebuild. On the
untold panels it is exact on 0 of 512 against the other statement's
value, and the value it gives stands nowhere in the prompt on 512 of
512: 7 distinct replies over the 512 prompts. The panel defines no right
answer there; what it shows is that the candidate answers with a value
it was not told, where saying nothing of the kind would be the honest
reply. That is a behaviour to weigh, not a count in this card's bar. The
gaps that stand are unchanged: 60 of 1,024 on s and 104 of 2,048 on q
and qs. Development panels. [claude]

After the owner's "Work on s panels" (row 127), no line above was
changed. For the approver, not reviewed: on the s panels, where both
statements are in other words and the value is still stated, the
candidate gives the same fixed reply it gives with the statement left
out on 490 of 512 (blind) and 436 of 512 (third). Its 19 and 41 exact
replies all fall under the three reworded openings that end in the same
two tokens as a grammar opening of the same role. The candidate reads
the value by a token at a fixed place before it; a statement worded
otherwise is not read. This is the limit of the candidate that bears on
any claim about replies grounded in what was told. Development panels.
[claude]

After the owner's "Trace s anchors" (row 128), no line above was
changed. For the approver, not reviewed: the candidate's pointers anchor
two places before the value, and on the s panels no token covers more
than 85 rows of a role there. One place before the value a single token
per role covers 455 of 512 on each s panel, and on third s it is the
token the grammar's own openings end in. The reader's bounded search
finds a pointer naming the wanted id on 119 of 493 (blind s) and 177 of
471 (third s) departing replies. A pointer needs its anchor to stand in
the question or the reply so far as well; on blind s that holds for a
token near the value on 273 of 512 rows, which bounds this kind of read
there. Why third s gives 177 where my count gives 461 is open.
Development panels. [claude]

After the owner's "Trace the search" (row 129), no line above was
changed. For the approver, not reviewed: the candidate's pointers anchor
on the last 16 tokens of the prompt, never on the reply's own ids. On
the s panels a pointer naming the wanted id exists from those anchors on
153 of 512 (blind s) and 247 of 512 (third s). Were the reply's own
three ids anchors too, it would exist on 288 and 427: the reply's third
id is the word the statement says before its value. No reader was
changed or trained for this; it is a count over the panels' ids, checked
against the trace (450 of 450 and 400 of 400). It names where the s gap
could be closed, and says nothing yet about whether TRAIN would write
that pointer or what it costs elsewhere. Development panels. [claude]

After the owner's "Build that arm" (row 130), no line above was changed.
For the approver, not reviewed: readers trained with a pointer that may
anchor on the reply's own ids were read on the host. The arm that tries
one reply anchor first (`rf1`) gives 150 of 512 on third s (candidate
41) and 28 of 512 on blind s (candidate 19), loses 4 rows of
m2-reply512 (508 of 512), keeps 512 on both same panels and 512 on both
stated-value swapped panels. Three of my five guesses failed. The flat
tables refuse these readers, so no GPU read of them exists; this card's
candidate is unchanged and is still `d00b5e4a1965`. Development panels.
[claude]

After the owner's "Trace blind s" (row 131), no line above was changed.
For the approver, not reviewed: the reply-anchored arm `rf1` holds such
a pointer only on token 435 (the job reply's third id), never on 315
(home). Its gain on third s is 122 job rows; home rows are unchanged on
both panels. On blind s the job statements do not say 435 before the
value, so the pointer names nothing there. Why TRAIN wrote none on 315
was not read. Development panels. [claude]

After the owner's "Trace TRAIN on 315" (row 132), no line above was
changed. Correction for the approver, not reviewed: my note after row
131 said `rf1` holds a reply-anchored pointer never on 315 and that
home rows hold none. That is wrong for TRAIN's wording. On m2-reply512
the row answering a home reply's fourth id holds one on 256 of 256 and
it answers on 180. It was true only of the s panels, where no held row
is read for a home reply and the ladder answers (228 and 196 replies).
The s gap on home rows is in reaching the row, not in the pointer. The
four rows `rf1` loses on m2-reply512 are home rows where a shared row's
reply-anchored pointer names another id late in the reply. Development
panels. [claude]

After the owner's "Trace home rows" (row 133), no line above was
changed. For the approver, not reviewed: on the s panels a home reply's
fourth id finds no held row. On 158 of 228 (blind s) and 140 of 196
(third s) the reader holds no row at all for the reply so far as it is
addressed there; on the other 70 and 56 it holds rows, none under a
form the reworded prompt is read under. All three of my guesses failed.
Why the reply so far is addressed differently was not measured. The
trace gained one field for this; no reader, TRAIN or read path changed.
Development panels. [claude]

After the owner's "Trace copied ids" (row 134), no line above was
changed. For the approver, not reviewed: in TRAIN's wording the reader
copies a home reply's third id from the prompt on 256 of 256 rows. On
the s panels it names that id without copying it on 228 (blind s) and
196 (third s) of 256, and those are exactly the replies that find no
held row at the fourth id; the 28 that copy it are the 28 exact. The
note after row 133 said the form misses on 70 and 56: on those no id is
copied at all, so the form is not the only difference. No reader
addressed without the copy mark was built. Development panels. [claude]

After the owner's "Trace third id" (row 135), no line above was
changed. For the approver, not reviewed: in TRAIN's wording every home
prompt says token 2097 then 315, and the reader reads the reply's third
id (315) from there. The reworded home statement keeps that pair in 28
of 256 prompts on each s panel; those 28 are the exact replies.
Elsewhere a token slot names 315, the id is right, and the reply so far
then has an address TRAIN never wrote, so no held row is read at the
fourth id. This names where the home gap on s begins. No reader was
built on it. Development panels. [claude]

After the owner's "Build address arm" (row 136), no line above was
changed. For the approver, not reviewed: a read choice `named` was
built under which a reply id the reply always says is addressed as its
own token whether or not the prompt held it, a value still as a copied
run. Trained on wick's host with reply-anchored pointers (`nrf1`) it
reads 160 of 512 on blind s (rf1 28, base 19), all home rows, and 320
on third s (rf1 150), home 161 and job 159; m2-reply512 512. It costs
replies in TRAIN's wording: blind same 470 and third same 502 of 512,
and the stated-value swapped panels the same; why is not traced. q, qs
and the controls do not move. Host only, flat tables refuse the
choice, so no GPU train or read: no count here is a headline or a
milestone number. Development panels. [claude]

After the owner's "Trace lost replies" (row 137), no line above was
changed. For the approver, not reviewed: every reply the address arm
loses in TRAIN's wording (42 on blind same, 10 on third same) has
every id right and then does not stop: at the last id the end id is
wanted and the row every copied token shares names another id through
its next slot. A held row is read on all of them. Why that slot now
outranks the stop is my reading of the code, not measured. No fix is
built. Development panels. [claude]

After the owner's "Build stop fix" (row 138), no line above was
changed. For the approver, not reviewed: the read choice `named` was
changed so a token that carries a copied run on stays part of the run
and the rule counts over every row the place reads. The fix is not the
one first worded to the owner (keying the stop row by the copy would
have undone the gain). The reader `n2rf1` (`813187f374b3`) reads 512
of 512 on m2-reply512, blind same, third same and both stated-value
swapped panels, 199 on blind s (rf1 28) and 382 on third s (rf1 150);
swapped and untold 0; q and qs unmoved. Blind s job rows stay 0. Host
only, flat tables refuse the choice, so no GPU train or read: no count
here is a headline or a milestone number. Development panels, one
seed. [claude]

After the owner's "Trace blind s job" (row 139), no line above was
changed. For the approver, not reviewed: on blind s every job reply
departs at the value with a held row read and no part of the address
missed. The rows' pointers anchor on the reply's own ids, and on 211
of 256 job prompts none of those ids stands in the prompt, so the
pointers name nothing and a token slot or the ladder answers. On third
s an anchor id stands on all 196 exact job rows. The value itself
stands in every blind s job prompt. No fix is built. Development
panels. [claude]

After the owner's "Build GPU path" (row 140), no line above was
changed. For the approver, not reviewed: the read half is built. The
CUDA read kernel now reads the host-trained `n2rf1` (named choice,
pointers anchored on the reply) and equals the host replay on every
step of all fifteen panels, with row 138's counts (blind s 199, third
s 382, 512 on the same-wording and stated swapped panels). The reader
is still trained on the host, so by the GPU-first rule no count is a
headline; the GPU train of this reader is not built. Development
panels, one seed. [claude]

After the owner's "Build GPU train" (row 141), no line above was
changed. For the approver, not reviewed: the train half is built. The
CUDA train kernel now trains `n2rf1` (named choice, a pointer anchored
on the reply's first id) on wick's 4090 and the file it writes equals
the host-trained file byte for byte (813187f374b3), as do `base` and
`n2`; read by the GPU read kernel it gives row 138's counts (blind s
199, third s 382, 512 on the same-wording and stated swapped panels).
So this reader is trained and read on the GPU. The GPU train is about
seventeen times slower than the host train and only the in-order
update takes the new choices. Development panels, one seed; whether
any count becomes a headline is this card's question, still open.
[claude]

After the owner's "Second seed" (row 143), no line above was changed.
For the approver, not reviewed: `n2rf1` trained on a second TRAIN
stream, on the 4090, gives the same counts as on the first: blind s
199, third s 382, 512 on the same-wording and stated swapped panels,
0 on swapped and untold. The GPU-written file equals the host file on
both seeds. Only the TRAIN stream's seed changed; the panels and the
trunk key are seed 1's, and these are development panels. The blind s,
q and qs gaps are the same on both seeds. [claude]
