# Inventory: where the reader is keyed by token ids (claude-447, step 1)

Lab: claude. Read of the source at the ORDER's base; no model trained or read. [claude]

## Keys and values that are token ids

Places are in `crates/uor-r4-discrete/src/`.

| # | What | Where | Width | Saved | Trunk-keyed today |
|---|---|---|---|---|---|
| 1 | Question form: the kept tokens of the asked turn | `conjunction.rs` `Form::of`, `Form::open` | 12 bits a token, 30 tokens | yes | yes: frame, path or address (`trunk_key::Keyed`) |
| 2 | Reply so far: the last 16 symbols, a run of copied tokens as one symbol | `conjunction.rs` `History::address` | 13 bits a symbol | yes, in every row key | no |
| 3 | Tail: the token a copy would read next | `conjunction.rs` `History::tails`, `HeldKey.tail` | one token id | yes, in every row key | no |
| 4 | A slot's token | `conjunction.rs` `Entry::Token` | one token id | yes | no; it is the output and stays a token id |
| 5 | The word a pointer's value follows | `conjunction.rs` `Entry::Pointer.before` | 16 bits | yes | no |
| 6 | A pointer's stand: the question token compared with the tokens before it | `conjunction.rs` `Place`, `StandBy` | compared, not stored | no | no; `StandBy::Octonion` compares a bind address of four block vectors |
| 7 | Pair rows and suffix rows of the ladder | `conjunction.rs` `Conjunction::address`, `Ladder` | a prime a token; 12 bits a token | yes | no |
| 8 | Class codes of the forms over classes | `conjunction.rs` `Asked.codes` | one writer cell a token | yes | no |
| 9 | Frames of told turns, the told key, placements | `conjunction/route.rs` `Frame`, `Asked::told_key` | token lists | no, read out of 1 to 5 | no |
| 10 | Kin grams and the told table | `conjunction/kin.rs`, `conjunction/told.rs` | token grams | beside the reader, not in it | no |

M2's `base_artifact` reader is keyed by tokens in all ten. Readers with a trunk-keyed form (1)
exist as development files only.

## What is already recorded (claude-443, `NATIVE-SPACE.md`)

`seed1.d11`: 4,096 tokens, 4,008 distinct trunk addresses, 6 distinct step frames a block, so
287 step classes. A form keyed by one frame: on the M2 stream 1,994 forms become 1,959 and 0 of
512 `m2-reply512` replies differ; on the corpus panels replies are lost. Path key: corpus
replies lost. Address key: none lost.

## The count, and what I expect (written before it is run)

Host, wick's CPU, read-only, `jq`, `od` and `awk` over `data/seed1-trunk-key.json`,
`data/m2fmt-work/tokens.u16` with its `response_mask.u8`, and `data/m2fmt/panel.json`.

- Distinct tokens that stand in M2's TRAIN stream, in its replies, and in the panel's prompts
  and references.
- Of each set: how many share a trunk address with another token of the set, and how many
  share a path code (the four step frames) with another. The share of stream places they hold.

Expected: 300 to 900 distinct tokens in TRAIN and fewer in the panel, nearly all of them TRAIN's.
Sharing an address with another: 0 to 6. Sharing a path code: over half, there being 287 classes
for 4,096 tokens. Among reply tokens: sharing a path code, over a third.

What each outcome means. No address shared among the tokens M2 uses: an address code is a
renaming of them, one for one, and moving keys 2, 3 and 5 to it changes no read and adds
nothing of the trunk. Path codes shared by most: a key read from the transported frame merges
tokens the reader now tells apart, and whether a reply is lost is the question of step 4, which
only a read answers.

## First run: two faults of the instrument (written before the second run)

Script `inv4.sh` `9c3c7a10…`, wick `runs/c447/inv4`. Its numbers are not results.

- `tokens.u16` begins with a 64-byte `UORT` header (`corpus.rs` `UORT_HEADER_BYTES`), which I read as 32 tokens. Four of them are no
  token of the vocabulary, and every reply mark was 32 places off, so the reply set is wrong.
- I read `data/m2fmt-work`, the stream of the work grammar. M2's own stream is `data/m2fmt`.

What stands from it: the tables give 4,008 distinct addresses and 287 path codes, as recorded.
The second run (`inv5.sh`) skips the header, checks that tokens and marks are equal in number,
and reads `data/m2fmt`, with `data/m2fmt-work` beside it. My expectations are not changed by
having seen the first run, except this one, which I now know: the tokens of a turn's head
(`\nUser:`) each share an address with one rare token.

A second fault, caught by the check and not by me: I first wrote that the header is 32 bytes.
`inv5.sh` skipped 32 and refused, the tokens and marks differing in number. No count was made.
The header is 64 bytes; `inv6.sh` skips 64 and is otherwise the same.

## Result (third run, `inv6.sh` `56707f01…`, wick `runs/c447/inv6`, report `c34d3ab8…`)

| Set | Distinct tokens | Share an address | Places they hold | Share a path code | Places they hold |
|---|---|---|---|---|---|
| M2's TRAIN stream, 1,637,594 tokens | 2,583 | 42 | 360,411 | 2,545 | 1,360,181 |
| Its replies, 229,507 tokens | 2,542 | 28 | 1,478 | 2,510 | 178,065 |
| `m2-reply512` prompts and references, 44,724 tokens | 123 | 0 | 0 | 45 | 17,280 |

The work grammar's stream gives the same within a few tokens (2,585; 42; 2,547).

What I wrote and what came out. Distinct tokens in TRAIN: 300 to 900 written, 2,583 counted, a
miss. Sharing an address: 0 to 6 written, 42 counted (21 pairs), a miss. Sharing a path code,
over half and over a third: held, at 98 in 100. The panel's tokens nearly all TRAIN's: a miss,
74 of 123 never stand in TRAIN, and they are 74 of the 85 tokens of its references.

What it says.

- On the panel an address code is a renaming, one for one: no two of its 123 tokens share one.
- In TRAIN an address merges 21 pairs. Seven are a frequent token of the wording with a rare
  one: the four tokens of a turn's head (201, 55, 2728, 28), and 268, 970 and 1788. The other
  fourteen are pairs of rare tokens, and those are the only pairs among reply tokens (1,478
  places of 229,507).
- A path code merges nearly every token with another. A key of one token read from the
  transported frame (the tail, the word a pointer's value follows) cannot tell most tokens
  apart. Whether that loses a reply is not known from a count.
- The values the panel asks for are tokens TRAIN never held. They are copied, so no key that
  must name a value could have been learned, whatever it is coded by.

## The cancel rule

The ORDER cancels if an address-coded reader is a renaming and no key can be read from the
transported frame or path without losing replies on `m2-reply512`. The first half holds on the
panel. The second does not: the question form keyed by one transported frame loses none of the
512 (recorded, claude-443). The unit is not cancelled. It goes on with the form read from the
frame, and with the open question of which of keys 2, 3 and 5 can follow it, which step 4
answers by a read.
