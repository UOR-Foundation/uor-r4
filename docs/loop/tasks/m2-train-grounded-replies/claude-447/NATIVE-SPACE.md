# Native-space items: a reader with no token-id key, claude-447 (D85)

The five items `.agents/skills/native-space-cycle/SKILL.md` asks for, written before any model
code [claude]. This page is a design. Nothing in it is built or measured yet, except where a
row of the notebook is named.

## What is not yet true

- **Nothing here is built.** The reader of today keys nine of its ten kinds of key by token
  ids ([INVENTORY.md](INVENTORY.md)).
- **The GPU kernels refuse a form keyed by one frame.** They build a form from one code a
  token. A frame-keyed form in the kernels is new work.
- **The reply-so-far changes meaning.** Today it is the last sixteen symbols. Below it is the
  frame after the whole reply so far. Two replies that differ only before their last sixteen
  symbols share a key today and will not; two that the frame folds together will share one.
- **One token read from the frame is a path code**, and a path code merges nearly every token
  with another (row 99). The tail and a pointer's word may lose replies under it. Arm A below
  is there to say whether a loss is the code's or the build's.
- **The address is close to a renaming** (row 99): arm A adds nothing of the trunk's
  transport, and a pointer's stand is compared by address in both arms.
- **Outside this reader:** suffix orders above the pair, class codes, the routed read, the kin
  and told tables. A reader of this kind is refused with any of them.
- **No whole-state save, no gradient.** As in claude-443: learning is counting and written
  verdicts.

## 1. State schema

Every field is an integer word. The trunk's tables are the three of `conjunction/trunk_key.rs`
(`roots`, `steps`, `compose`), read from the parent D11 artifact. A frame is 24 bits, six a
block.

| Key or value (INVENTORY #) | Today | Arm F: the transported frame | Arm A: the address (control) |
|---|---|---|---|
| Question form (1) | kept tokens | frame after the kept tokens, with their count, the gap's place and length | address of each kept token |
| Reply so far (2) | last 16 symbols | frame after the tokens of the reply that were not copied, with the count of symbols and a 16-bit mark of which of the last sixteen were copied runs | address of each symbol, a copied run as its own symbol |
| Tail (3) | token ahead of the copy | frame of that one token (its path code); the two marks `AT_START`, `AFTER_COPY` as now | its address |
| A slot's token (4) | token id | token id: it is the output | token id |
| A pointer's word (5) | token before the value | frame of that one token | its address |
| A pointer's stand (6) | tokens compared | addresses compared | addresses compared |
| Pair rows (7) | a prime a token | address pair | address pair |

Session carry: the cursor, and the reply frame with its count and copied mark. Rebuilt for
each reply.

## 2. Shared operator paths

One source definition each; TRAIN and serving call the same functions.

| Operator | Meaning | Callers |
|---|---|---|
| `TrunkKey::frame` (exists) | the frame after a run of tokens | `Form::framed` in TRAIN and serving |
| `TrunkKey::stepped` (new) | the frame after one more token, from a held frame | the reply-so-far, in `write_forms` and `generate` |
| `History::push`, `address`, `tails` (changed) | the reply-so-far key and the tail, coded as the arm says | `write_forms`, `generate` |
| `Asked::place`, `Asked::answer`, `Asked::read_under` | unchanged in meaning | as in claude-443 |

Builds: the trainer crate, the portable `uor-r4-reader-runtime` (host and `wasm32-wasip1`),
`discrete_d11` through it. The CUDA read and TRAIN kernels are a second implementation, held
to the host word for word and byte for byte, with the trunk tables as three device tables in
`reader_common.cuh`.

## 3. Replay oracle

`conjunction-probe reader-replay`, as in claude-443: the reader is trained in memory, its bytes
must equal the file, the served reader is loaded from the file beside its trunk, and a panel is
replayed on both and on the forced TRAIN read. Raw `u32` words a step, never decimals. The row
key's words now hold the reply frame, count, copied mark and coded tail in place of the eight
history words; the count of words a step is fixed when the source is written.

Two controls the oracle must fail on:

- **The trunk takes part.** The same file read beside a trunk whose tables differ is refused by
  its digest. With the digest check off in a test, replies differ.
- **The comparison can fail.** Removing the served reader's rows changes the stream, as the
  test `a_replay_compares_raw_step_words` shows today.

## 4. Update rule

Unchanged: pass 1 counts forms, pass 2 writes each TRAIN reply token under the held forms'
rows after reading what the reader would answer there, pass 3 writes under empty-read keys.
Every write lands in the integer rows the server reads. No float master, no export step. The
reply frame depends on what the reader answered at the place before, as the history does today,
so replies that share a form are still written in order.

## 5. Lossless format

A new kind, `UORRDR06`: the `UORRDR05` layout with the arm (F or A) in the header, the row key
as written in item 1, and the SHA-256 of the trunk tables and the arm. `from_bytes` refuses it
without a trunk; `from_bytes_beside` refuses another trunk or another arm; `reader-save`
refuses a file that does not read back to its own bytes. Carried in D11 as claude-443 carries
`UORRDR05`, read only behind the parent's own tables.

## What step 4 will read

Arms F and A beside the token-keyed reader on `m2-reply512` and the development panels, reply
for reply, host first and then the kernels. Expected, written now: arm A equals the token
reader on `m2-reply512` (512 of 512); arm F loses some replies there, most where a copy must
stop, since the tail is then one of 287 classes. If arm F loses none, the reader's keys are
the trunk's state. If it loses many, the loss is reported by key, one key moved at a time.
