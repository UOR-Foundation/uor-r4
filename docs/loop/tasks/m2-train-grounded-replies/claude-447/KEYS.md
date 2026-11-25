# claude-447: which of the three keys loses arm F's replies

Arm F (row 100) reads the reply so far, the tail and a pointer's word from the
transported frame and gives 400 of 512 exact replies on the development panel
`m2-reply512`, where the token-keyed reader gives 512. This page is written and
committed before any test or read of the per-key source.

## What is read

Host CPU on wick, the same TRAIN stream (`data/m2fmt`), the same panel, the same
trunk tables (`data/seed1-trunk-key.json`), forms keyed by one frame in every
arm. Development panel, no bar; nothing here can be a headline.

| Arm | Probe argument | Read from the frame |
|---|---|---|
| h | `frame+frame/h:KEY` | the reply so far only |
| t | `frame+frame/t:KEY` | the tail only |
| w | `frame+frame/w:KEY` | a pointer's word only |
| ht, hw, tw | `/ht`, `/hw`, `/tw` | two of the three |
| htw | `frame+frame/htw:KEY` | all three: must give arm F's file and 400 |

## Written before any read

- h alone loses 80 to 112 of 512: the frame after the whole reply so far cannot
  tell two replies that differ in order or in a token of the same path code.
- t alone loses 0 to 30.
- w alone loses 0 to 10.
- The three alone need not add up to 112; ht is within 10 of arm F's 112.
- htw gives the same reader digest as arm F (`8395842fad8b`) and 400. If it does
  not, the per-key source is faulty and no arm of this page is a result.

## Result (row 101)

Read on wick after this page was committed (`runs/c447/keys1`). The main expectation
missed: the reply so far alone loses 0 of 512, the tail alone loses all 112, a pointer's
word alone 0. `htw` gives arm F's file byte for byte and 400. Every arm with the tail
gives arm F's replies row for row. All 112 lost replies are the reference ended early.

## What a result does not show

Which key loses replies is not why it does: a lost reply is not traced to its
place by this read. A pointer's stand and the pair rows stay token ids in every
arm. One development panel, host only, same-lab work.

## The tail by the trunk address (owner: "Tail by address")

Written and committed before any test or read. A new mark `a` reads the tail
from the trunk address of its token (4,008 distinct of 4,096) whatever the
other keys are read from; it is refused together with `t`.

| Arm | Probe argument | Reads |
|---|---|---|
| a | `frame+frame/a:KEY` | the tail by address; the rest token ids |
| hwa | `frame+frame/hwa:KEY` | reply so far and pointer's word from the frame, tail by address |
| hw | `frame+frame/hw:KEY` | must give row 101's file (`b0ba10c626e7`) and 512 |

Written before any read: `a` gives 512 of 512 (no two of the panel's 123 tokens
share an address, and arm A gave 512); `hwa` gives 504 to 512, since each part
alone loses none but the parts need not add up. If `hw` does not give row 101's
file the source is faulty and neither arm is a result.

Not shown by this either way: a pointer's stand and the pair rows stay token
ids; 42 tokens of TRAIN share an address with another, so off this panel an
address tail can still merge rows; host only, one development panel.

### Result (row 102)

The first source was faulty in the loader (two older tests failed); corrected in
`7d592337401ee7cb60dddf614fcb0a81b43672b0` and rerun (`runs/c447/tail2`). `a` 512,
`hwa` 512, `hw` the same file as row 101's and 512. Both expectations held.

## The GPU tables for these readers (owner: "GPU tables first")

Written and committed before any build, test or read on wick. Until now the flat
tables the read kernel reads (`conjunction/flat.rs`, `reader_read.cu`) refused a
reader at two places: forms keyed by one trunk frame, and any of the reply so
far, the tail or a pointer's word read from the trunk. Both are now laid out.

| Key | Host | Kernel reads it from |
|---|---|---|
| form, by one frame | `Form::framed` | the step frames of each id and the composition table: the frame is stepped a kept id at a time |
| reply so far, by a frame | `History::address` | the same two tables, over the reply's ids that were not copied |
| reply so far, by a code an id | `Stand::one` | one code an id |
| tail (by the frame of one id, or by the address) | `Stand::one` | one code an id |
| pointer's word | `Stand::one` | one code an id |

Each code table is filled by asking the reader's own stand for every id, so the
kernel is given the host's coding and none is written twice. The pair rows and a
pointer's stand stay token ids. The train kernel is given none of this: it
compiles against the same header and writes no such reader.

The check is the one `reader-gpu` already makes: the kernel's 36 words a step
against the host replay's, every prompt of `m2-reply512`, with the controls it
has (times-wrong counts zeroed, pair trust swapped) and one new one: the trunk
tables turned by one id, so each id is stepped and coded as its neighbour.

Written before any read:

| Reader file (wick) | Marks | Expected exact of 512, GPU and host |
|---|---|---|
| `tail2/hwa.uorrdr` | 13 | 512 |
| `tail2/a.uorrdr` | 8 | 512 |
| `keys1/hw.uorrdr` | 5 | 512 |
| `keys1/h.uorrdr`, `keys1/w.uorrdr` | 1, 4 | 512 |
| `keys1/htw.uorrdr`, `keys1/t.uorrdr` | 7, 2 | 400 |
| forms by one frame alone, arm A, the token reader | none | 512, the token reader's words as before this source |

For every file: `equal` true, 0 prompts whose words differ, the GPU count the
host count. The new control differs on more than 0 prompts wherever a trunk
table is laid out, and the two older controls differ as they did. One new test
and one changed test pass with the 92 (93 in all).

I could not compile the kernel or the tests on the laptop, so a first build that
fails is likely and is not a result. If any prompt's words differ the kernel is
faulty and no count from it is recorded. If a file is refused for its read
choices (the tables are laid out for the pair stand read precise and across
alone) that file is not read on the GPU and I say so.

Not shown by a pass: these readers were written on the host, and the train
kernel cannot write them, so a count here is a GPU read of a host-trained
reader and cannot be a headline; a pointer's stand and the pair rows stay token
ids; why the tail read from the frame ends replies early is still not traced;
one development panel; same-lab work.

### Result (row 103)

Two faults of mine first: the probe did not build (`8b27b904cc9422907450b909e5a00fb3eb9f485b`
corrects it; `runs/c447/gpu1` is no result), and one assertion of the new test was
wrong (the toy trunk gives a token one place by frame and by address); corrected,
93 tests pass. Read on wick's RTX 4090 (`runs/c447/gpu2`, binary v80): `equal` true and 0
prompts differing on every file; `hwa`, `a`, `hw`, `h`, `w`, forms alone, arm A and the
token reader 512, `htw`, arm F and `t` 400; the token reader's words are the same under
the old kernel and the new; the new control differs on 512 of 512 wherever a trunk
table is laid out. Every expectation held. The pair-trust control differs on 0 prompts
for every file and the wrong-counts control on 0 for the token reader, as before.

## A pointer's stand read from the trunk (owner: "Pointer stand first")

Written before any build, test or read on wick.

A pointer finds its value by a stand: the nearest earlier place where the
question token stands again (and, for a wide stand, the token before it too),
with the word before the value matching. Until now the question token and the
token before it were compared as token ids, on the host and in the kernel. Two
new key marks let the stand compare them as the trunk codes them:

| letter | mark | the stand compares |
|---|---|---|
| `s` | 16 | a token's code under the reader's `rest` (for `frame+frame`, the frame of the one token) |
| `r` | 32 | a token's trunk address, whatever `rest` is |

Not both. The same compare is used when a pointer is searched for in training
(the value compare there stays the target id). The octonion stand is refused
with a `rest` as before and is unchanged. On the GPU the codes are a sixth
table in the one buffer; the kernel compares through it. A new control gives
every id one stand code, so a stand is the nearest place the word before the
value stands whatever the question token; the older turned-tables control keeps
which ids are equal wherever the codes are distinct and so does not test a
stand by itself.

Expected on `m2-reply512`, host and GPU alike (exact of 512):

| arm | keys from the trunk | expected |
|---|---|---|
| `r` | the stand, by address | 512: no two of the panel's 123 tokens share an address |
| `hwar` | reply so far, word, tail by address, stand by address | 512 |
| `s` | the stand, by the frame of the one token | fewer than 512; my estimate 262 to 482. 4,096 tokens have 287 such codes, so question tokens merge, though a wrong stand also needs the word before the value to match |
| `hwas` | reply so far, word, tail by address, stand by frame | what `s` gives, within a few |
| `hwa` (check) | as row 102 | 512, the same replies file as before (`595e2e1cf5f1`), GPU words `96db1d40a0f8` |
| token reader (check) | none | 512, words `440d7cd0df34` under the new kernel |

For every file on the GPU: `equal` true, 0 prompts whose step words differ.
The one-stand-code control differs on more than 0 prompts for `r`, `hwar`, `s`
and `hwas`, and is absent for the two checks. Two tests changed and the count
of tests stays 93 with new assertions in both.

If `s` gives 512 my estimate was wrong and I say so; it would mean the panel's
question tokens do not merge by frame inside a prompt, not that 287 codes are
enough off this panel. I could not compile the kernel, the GPU probe command or
the tests on the laptop, so a first build that fails is likely and is no result.

Not shown by a pass: these readers are written on the host and the train kernel
cannot write them, so nothing here can be a headline; the pair rows (INVENTORY
item 7) stay token ids, and so do a pointer's value compare in training and the
ids a reply is written in; off this panel an address stand can merge tokens (42
tokens of TRAIN share an address); why the tail read from the frame ends replies
early is still not traced; one development panel; same-lab work.

### Result (row 104)

Read on wick, host and RTX 4090 (`runs/c447/stand1`, binary v81); the first build
built and 93 tests pass. `r`, `hwar`, `s` and `hwas` are each 512 of 512 on the host
and on the GPU, `equal` true with 0 prompts differing on every file, and each gives
the token reader's replies row for row. The two checks held (`hwa` the same reader
file and replies, GPU words `96db1d40a0f8`; the token reader's words `440d7cd0df34`).
The one-stand-code control differs on 512 of 512 for all four stand arms.

My estimate for `s` and `hwas` was wrong: I expected 262 to 482 and both are 512.
The panel's question tokens do not merge by frame inside a prompt where the word
before the value also matches. That is a fact about this panel; I have not counted
merges in TRAIN, and 287 codes for 4,096 tokens must merge somewhere.

## The GPU train kernels for these readers (owner: "GPU train kernel")

Written before any build, test or run on wick.

Until now `reader_train.cu` could key forms by token ids or by one trunk code a
kept token; every reader keyed by one frame, or with the reply so far, the
tail, a pointer's word or a pointer's stand read from the trunk, was written
on the host. The train kernels now take the same tables the read kernel takes
(`TrunkTables`, one buffer): the count and forms kernels key a form by one
frame; the write, missed-read and order-free walk kernels key the reply so far
by one frame or code its ids, code the tail and a pointer's word, and compare a
pointer's stand through the stand codes, in the search for a pointer as well as
in its read. The pair rows are unchanged (token ids).

`reader-gpu-train` now takes the bare trunk file (forms by one frame) and
`frame+frame[/LETTERS]:` or `address+address[/LETTERS]:` as `reader-save` does.
It trains on the host in memory, trains on the GPU three times (twice in order,
once with the replies written last first), and fails unless the GPU reader's
bytes are the file `reader-save` wrote.

Expected on the M2 stream (`data/m2fmt`), in order unless said:

| arm | host file | expected |
|---|---|---|
| token reader (check) | `arms1/token.uorrdr` | bytes the file, as before this source |
| forms by one frame | `arms1/forms.uorrdr` | bytes the file |
| all keys from the frame (arm F) | `arms1/armF.uorrdr` | bytes the file |
| all by address (arm A) | `arms1/armA.uorrdr` | bytes the file |
| `hwa` | `stand1/hwa.uorrdr` | bytes the file |
| `hwar` | `stand1/hwar.uorrdr` | bytes the file |
| `hwas` | `stand1/hwas.uorrdr` | bytes the file |
| `hwar`, order-free count, one pass | a file `reader-save` writes in this run | bytes the file, and the last-first control the same bytes |

For each: `equal` true, every row and slot the host's, the same bytes on a
second run, and for the in-order arms the last-first control a different file.
Then the read kernel over the GPU-written `hwar` file gives 512 of 512 on
`m2-reply512` with step words `96db1d40a0f8` (it is the same file, so this
checks only that the file the GPU wrote is the one read).

How sure I am: the kernel source passes a C++ syntax check on the laptop and
the device and probe code type-check against a stub compiler, but no kernel has
run. Seven arms matching byte for byte on the first run is less likely than
not. A mismatch is a fault in my kernel, is reported as one, and no count is
recorded from a reader that is not the host's. An arm whose host file cannot be
reproduced by the host in memory is a fault in the command, not the kernel.

Not shown by a pass: a GPU-trained reader read on the GPU is still read on the
development panel `m2-reply512`, which TRAIN was built beside; no milestone
number moves without a decision card and a fresh draw; the pair rows are still
token ids; why the tail read from the frame ends replies early is still not
traced; the native-space check was not run; same-lab work.

### Result (row 105)

Wick's RTX 4090, bare metal, binary `conjunction-probe-v82`, `runs/c447/train2`
(script `a5e80f85d9c6`). 93 conjunction tests pass; the first build built.

Negatives first. Not a headline: the readers the GPU wrote are read on the
development panel `m2-reply512`, and no milestone number moves without a
decision card and a fresh draw. My estimate was wrong again, the other way: I
rated all arms matching on the first run as less likely than not, and all
matched. A first start (`runs/c447/train1`) I stopped during its build, before
any GPU use, because another lab's job held 22.7 of 24.5 GB; it is no result.
The in-order GPU train is far slower than the host (45 to 116 s of kernel time
in about 9,700 launches against 5.4 to 7.0 s), so the GPU is where these
readers can be written, not yet where they are written fast. The pair rows are
still token ids. Why the tail read from the frame ends replies early is still
not traced. The native-space check was not run. Same-lab work.

| arm | GPU reader | bytes the host file | forms kept | held rows | kernel ms | host ms |
|---|---|---|---|---|---|---|
| token reader (check) | `3de50f21a01c` | yes | 4,616 | 487,057 | 93,832 | 6,635 |
| forms by one frame | `465496a2b9ec` | yes | 23,419 | 496,603 | 96,250 | 6,472 |
| arm F | `8395842fad8b` | yes | 23,419 | 58,980 | 45,243 | 5,433 |
| arm A | `5bb81e6cb891` | yes | 4,622 | 485,251 | 96,363 | 6,658 |
| `hwa` | `595e2e1cf5f1` | yes | 23,419 | 494,733 | 99,750 | 6,410 |
| `hwar` | `eb0b7ac9abc8` | yes | 23,419 | 494,733 | 109,283 | 6,481 |
| `hwas` | `edbc3d960657` | yes | 23,419 | 509,374 | 116,219 | 6,980 |
| `hwar`, order-free, one pass | `f87576b383bb` | yes | 23,419 | 565,405 | 873 (34 launches) | 6,317 |

Every arm: 60,000 replies, `equal` true, the host in memory is the file, the
GPU reader is the file, the same bytes on a second GPU run, and no form, held
row or pair row added, missing or in another slot. The last-first control gives
a different file for the seven in-order arms and the same bytes for the
order-free arm, as expected. The read kernel over the GPU-written `hwar` gives
512 of 512 on `m2-reply512`, `equal` true, 0 prompts whose step words differ,
words `96db1d40a0f8`, and the one-stand-code control differs on 512 of 512.

## The pair rows read from the trunk (owner: "Pair rows next")

Written before any build, test or run on wick.

The pair rows of the ladder (INVENTORY item 7) are addressed by the two tokens
before a place, each a token id, and the copy read beside them compares the
same two token ids. Two new key marks move both to the trunk: `p` (64) codes
each of the two tokens as `rest` codes one token (for `frame+frame` its frame,
287 codes for 4,096 tokens), `q` (128) by its trunk address (4,008 codes); not
both. A row's address is the product of the primes of the two codes, the copy
read looks for the latest earlier place where the two codes stood, and what a
row or the copy read names is still a token id (INVENTORY item 4). Codes are
refused on a ladder with a suffix order above the pair, which M2's reader does
not have.

The same table goes to the kernels as a seventh trunk table (`pair_codes`):
the read kernel's ladder step, and in the train kernels the pair groups, the
pair kernel's copy read and the ladder step of the empty-read pass.

The panel cannot show this by itself: on `m2-reply512` no prompt reads the
ladder (0 ladder steps in rows 103 to 105, the pair-trust control differs on 0
prompts). So `reader-gpu` gains a read of the ladder alone: the same kernel
over the tables with every held row gone, so every place is a ladder step,
against the host ladder's reply to the same prompt, with the pair trust
swapped as one control and, where the pair is coded, one pair code for every
id as another.

Arms, `frame+frame`, on the M2 stream and `m2-reply512`: `hwarq`, `hwarp`,
`q` alone, `p` alone; checks `hwar` and the token reader.

Expected:

| what | expected |
|---|---|
| conjunction tests on wick | 94 pass (93 and one new) |
| `hwar` saved again | the file of row 104, `eb0b7ac9abc8` |
| replies, every arm, host and GPU | 512 of 512, `equal` true, 0 prompts whose step words differ. Less sure of `hwarp` and `p`: the ladder answers the empty-read pass of TRAIN, so a ladder that merges most tokens can change which held rows are written; 480 to 512 |
| pair rows saved | `q` and `hwarq` a little fewer than the token pair rows (42 TRAIN tokens share an address); `p` and `hwarp` far fewer, under 82,369 (287 squared) |
| ladder alone, GPU against the host ladder | 0 prompts differ, for every file |
| ladder alone, exact of 512 | low for every file, 0 to 64; `q` within 16 prompts of the token reader's replies; `p` differs from them on most prompts and is right on no more |
| ladder-alone controls | one pair code for every id differs on more than 400 prompts where the pair is coded; the trust swap differs on at least one |
| GPU train of `hwarq` and `hwarp` | the GPU reader's bytes are the host file, the same on a second run, the last-first control another file |

How sure I am: the kernels pass a C++ syntax check on the laptop and the Rust
type-checks against a stub compiler; nothing has run. The change follows the
stand table of row 104, so I rate both GPU trains matching on the first run as
more likely than not, about three in five. The ladder-alone counts are guesses:
I have never read the ladder alone on this panel. A read of the bare tables
that the kernel refuses or that differs from the host ladder is a fault of
mine and is reported as one.

Not shown by a pass: the panel does not read the ladder, so 512 of 512 says
only that the coded pair rows did no harm there; the ladder-alone read is a
development count on the same panel and no milestone number; a headline needs
a decision card and a fresh draw; a reply's ids, a slot's token and a
pointer's value compare in training are still token ids; why the tail read
from the frame ends replies early is still not traced; the native-space check
was not run; same-lab work.

### Result (row 106)

Wick's RTX 4090, bare metal, binary `conjunction-probe-v83` (`b64a508bc626`),
`runs/c447/pair1` (script `3d2c0666c4fe`); the first build built.

Negatives first. One conjunction test failed on the first run, a fault of
mine: `each_of_the_other_keys_is_moved_alone_and_the_file_names_which` loops
over every allowed mark, its helper builds a ladder with a suffix order of 3,
and the new marks `p` and `q` are refused on such a ladder, as written above.
I gave the helper a ladder with no order above the pair for those two marks
(test code only, `runs/c447/pair1-test2`): 94 of 94 pass. Every count below
is from the binary built before that change; no reader source changed. Not a
headline: the panel reads no ladder step, so 512 of 512 says only that the
coded pair rows did no harm on `m2-reply512`. The ladder-alone counts are
development counts on the same panel. Two of my guesses about them were
wrong: I wrote that `p` alone would be right on no more prompts than the
token ladder, and it is right on 62 against 0; and that `q` would stay within
16 prompts of the token ladder's replies, and at least 72 differ (72 of its
replies end, none of the token ladder's do). Why a coded ladder ends replies
that the token ladder runs to the cap is not traced. The GPU train of the
coded arms is slower than the host (about 75 s of kernel time against 7.8 to
11.8 s). A reply's ids, a slot's token and a pointer's value compare in
training are still token ids. Why the tail read from the frame ends replies
early is still not traced; the native-space check was not run; same-lab work.

| file | marks | held rows | pair rows | replies exact, host and GPU | GPU words |
|---|---|---|---|---|---|
| token reader (check) | - | 487,057 | 116,076 | 512 | `440d7cd0df34` |
| `hwar` `eb0b7ac9abc8` (the file of row 104) | 45 | 494,733 | 116,076 | 512 | `96db1d40a0f8` |
| `hwarq` `d00b5e4a1965` | 173 | 494,733 | 116,012 | 512 | `96db1d40a0f8` |
| `hwarp` `8c815fdecec0` | 109 | 494,733 | 30,208 | 512 | `96db1d40a0f8` |
| `q` `b83caac3602e` | 128 | 496,603 | 116,012 | 512 | `a3697b829bb6` |
| `p` `4ebc600872e6` | 64 | 496,603 | 30,208 | 512 | `a3697b829bb6` |

Every file: `equal` true, 0 prompts whose step words differ, 0 ladder steps,
0 reply rows differing from the token reader's.

The ladder alone (the kernel over the tables with every held row gone, 512
prompts, 48 ids at most), GPU against the host ladder: 0 prompts differ for
every file.

| ladder | exact of 512 | replies ended | reply ids | first id right |
|---|---|---|---|---|
| token ids (token reader, `hwar`) | 0 | 0 | 24,576 | 256 |
| `q` (`hwarq`, `q`) | 34 | 72 | 22,052 | 256 |
| `p` (`hwarp`, `p`) | 62 | 508 | 6,952 | 256 |

Controls: the pair trust swapped differs on 512 of 512 for every file; one
pair code for every id differs on 512 of 512 for the four coded files.

GPU train against the host file: `hwarq` GPU reader `d00b5e4a1965`, `hwarp`
`8c815fdecec0`; for both `equal` true, the host in memory is the file, the
GPU bytes are the file, the same bytes on a second GPU run, 0 forms, held
rows or pair rows added, missing or in another slot, the last-first control
another file; kernel 74,603 ms and 74,949 ms, host 11,809 ms and 7,770 ms.

Against the table above: tests missed on the first run (93 and one failed),
94 after the test fix; the `hwar` file, the replies, the pair-row counts, GPU
against host on the ladder alone, the exact range 0 to 64, both controls and
both GPU trains held; the two guesses named above did not.

## The early ends traced (after the owner's "Trace early ends")

Written before any build, test or read on wick. A trace on the host of
readers already saved (rows 100, 101 and 106): it changes no reader, counts
nothing new of the panel, and no number of it is a milestone number. The GPU
is not used: row 106 showed the GPU ladder is the host ladder on every file,
and row 103 the same of the held read.

### Source

- `Ladder::stepped` gives one step as `Ladder::next` takes it with what it
  read (the copy read, the row output, the trust counts, the pair row);
  `next` is now `stepped(..).next`, the same rule in one place.
- `Asked::tail_code`, `Asked::rows_by_tail`, `Asked::bos`, `Asked::context`:
  read-only views for a trace (the tail code of a token; every ordinary row
  under one form and one reply so far, by tail, slot by slot).
- `conjunction-probe ends-trace BASE BASE_TRUNK|- OTHER OTHER_TRUNK|- PANEL
  LIMIT OUT`: two readers answer every prompt. `held`: at the first place the
  whole readers' replies differ, each one's step, the ids sharing OTHER's
  tail code with the token ahead of the copy, and BASE's rows under the same
  form and reply so far whose tail is one of those ids. `ladder`: each
  ladder's steps by what read them; the first place the two ladders differ;
  and at the place OTHER's ladder ends, what OTHER read and what BASE's
  ladder reads on that same window.
- No new test: `next` runs through `stepped`, so the 94 conjunction tests
  cover the one changed rule; the views and the command are read-only.

One fault of mine while writing: a text replace with an unescaped bar hit a
line of the module's opening comment in `conjunction.rs` (the same slip as in
row 106). I restored the line by hand and checked that the only lines removed
from the file are the old body of `next`.

### Reads and what I expect

| read | BASE | OTHER |
|---|---|---|
| tail | `arms1/forms.uorrdr` (forms by one frame, every other key a token id; 512) | `keys1/t.uorrdr` (the same with the tail read from the frame; 400) |
| ladder q | `arms1/token.uorrdr` | `pair1/q.uorrdr` |
| ladder p | `arms1/token.uorrdr` | `pair1/p.uorrdr` |

Known already and must come out again, else the trace is at fault: tail, 112
prompts differ; ladder, BASE ends 0 replies, `q` 72, `p` 508.

Guesses, each rated about three in five:

1. Tail: on at least 90 of the 112 the frame reader's token is the end,
   read from the place's own row, where the token reader reads the shared
   row; the token reader holds no row whose tail is the token ahead; and it
   holds a row whose tail is another id of the same frame code and whose best
   slot is the end. That would say the frame code of the token ahead (a token
   of the value still to copy) is also the code of a token that TRAIN saw
   after a finished value, so the copy is stopped by a row written for that
   other token.
2. Ladder: at least nine in ten of the coded ladders' ends are read from a
   row output, not from the copy read; for `p` the token ladder has no pair
   row on the window of the end in more than half of the ends (the coded row
   is a row of other tokens of the same two codes), for `q` in fewer than
   half.
3. Ladder: of the token ladder's 512 unended replies at least 400 close on a
   run of at most sixteen tokens said twice (the reply loops), and that is
   why none ends.

### Result (row 107)

Wick, host only, binary `conjunction-probe-v84` (`0a1261ecc958`), run
`runs/c447/ends1`; 94 conjunction tests pass; the three known counts came out
again (112 prompts differ; the token ladder ends 0, `q` 72, `p` 508). The end
token is id 1. Token text is not read here: ids only.

**The tail read from the frame.** On all 112 prompts the frame reader's token
at the first differing place is the end, read from the place's own row, where
the token reader reads the shared row and goes on copying. The token ahead of
the copy is 1717 (56 prompts), 291 (32) or 607 (24): a token of the value
still to copy. All three have frame code 270, which 27 ids share. The token
reader holds no row whose tail is any of the three; it holds a row whose tail
is id 201, of the same code, whose best slot is the end (right 1,682 times,
wrong 0). Under the frame code that row is the row of code 270 (right 1,682,
wrong 60), so a value token of code 270 ahead of the copy reads the row TRAIN
wrote for id 201 after a finished value. One row of one other id is the
whole loss.

**The coded ladder.** Every end of `q` (72) and of `p` (508) is read from a
row output (`q`: the row over the copy read, 72; `p`: the row over the copy
158, the row with no copy 350), and every one stands at a pair whose nearer
token is id 16, which shares its pair code with no other id. For `q` all 72
are the pair 914, 16, at the first place the two ladders differ: the token
ladder has no row for it and takes the copy read (id 201), the coded ladder
has the row of the one other id that shares 914's address, which names the
end (trust 0 for the copy, 7 for the row). For `p` the ends stand at 18
pairs; on the window of the end the token ladder has a pair row that holds
the end on 296 (it would end there too, had it come to that window), no row
and a copy read on 148, nothing on 64; the first differing place is earlier
on 364 of the 508 and is `copy with no row` against a row on 504 of 512.

**Why the token ladder never ends.** 18,180 of its 24,576 steps are the copy
read with no row: it copies the prompt on. 288 of its 512 replies close on a
run of at most sixteen tokens said twice; the other 224 are not classed.

Against the guesses: 1 held (112 of 112 on each part). 2 held in part: every
end is a row output, but the token ladder lacks the row on all 72 ends of `q`
(I wrote fewer than half) and on 212 of 508 of `p` (I wrote more than half).
3 missed: 288, not 400.

Not shown: what ids 16, 201 and 1 are as text; why the other 224 token-ladder
replies do not end; whether a tail by more than one frame token would keep
201 apart from the value tokens (the tail by address already does, row 102).
