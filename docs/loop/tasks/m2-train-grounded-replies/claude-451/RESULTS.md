# Results (`claude-451`)

Lab: claude. Each section is one run under its own sheet. What missed comes first.

## Sheet 1: the development run on wick's RTX 4090 (29 Nov 2026, `runs/dev1`)

Sheet: [the frame-keyed reader, development](../../../../harness/prep/m2-train-grounded-replies-frame-reader-development-2026-11-29.md), FIT on read 2. Script SHA-256 `b22278c5140847c97dcd5a4c7bddf92f408e375a8b0c1e9d9ec9e830406ad270`. One pass: no tooling stop, no rerun, no kernel command skipped. Log SHA-256 `0270682b52940ea081e8d840fcc5071abb9d639d3347bdd137353bd6747b3399`; the list of its 37 output files `f8c94e322948c7691f5de72bb270e525c0d32a64e93d71fbdb1534493740d281`. Every panel here is a development panel: no count is a milestone number. [claude]

### What missed, first

- **With the step table alone turned, C still gets a quarter of the rows.** On `dev-e` the frame control gives `64` of `256` complete rows, though `0` of `128` pairs. On `m2-reply512` it gives `62` of `512`; I had guessed `0` to `40`, a miss. On the two `same` panels it gives `88` and `136` of `512`. The pre-registered measure is pairs, and it holds. The rows say what the control leaves standing: the reader still copies a told value. On `dev-e` all 256 control replies are full length, `128` open with the other question's opening, and no pair has both rows right. So with the form's frame wrong the reader answers both questions of a pair the same way.
- **The frame control's replies are the ladder's.** Its counts equal the report's `ladder_alone` counts on all eight panels, field for field. Turning the step table makes every question form miss, and what answers is the ladder read alone, keyed by the per-token codes.
- **The table control's reply is one id, `703`, with no end mark,** on every row of `dev-e`. `claude-447` saw the end mark alone for its reader. The count is `0` either way.
- **TRAIN on the GPU took `56.6` s of kernel time for C,** not near the `3.5` s the sheet cited from `claude-447`; the host's TRAIN of the same stream took `12.8` s. N took `9.0` s. The sheet claims no timing.
- **C loses the rows it lost on the host:** `112` of `512` on `m2-reply512` and `8` of `256` on `dev-e`, each a reply cut early.

### Against the bar

| Bar | Expected | Found |
|---|---|---|
| (a) TRAIN, C | `equal`; GPU bytes the host file; the same twice; the control's bytes differ | all four hold; `afcc43d150b6d28b891797a6daf0f4dc6fe87913e095e44c074eee362bd5a67f`; `23,419` forms kept, `64,238` held rows; no row or slot differs |
| (a) TRAIN, N | the same | all four hold; `47e0d8aab830e6670d7ed965b8293401a0a0f08cc850a6bfb30c3ea6926fc761`; `32,710` forms, `776,810` held rows |
| (b) C's reads, eight panels | `equal`; `0` prompts differ; the reader is C; host and kernel words are the artifact's served words; counts as expected; `trunk_keys` as written; `5` tables turned | holds on eight of eight. Exact: `m2-reply512` `400`; blind `same` `512`, `untold` `0`, `swapped` `0`; third `same` `512`, `untold` `0`, `swapped` `0`; `dev-e` `248`. Kernel, host and artifact give one number each time |
| (c) C on `m2-reply512` | `256` or more | `400` |
| (d) C on `dev-e`, graded | `52` pairs and `104` rows or more | `120` of `128` pairs, `248` of `256` rows |
| (e) table control on `dev-e` | under `13` pairs | `0` pairs, `0` rows |
| (e) frame control on `dev-e` | under `13` pairs | `0` pairs, `64` rows |
| (e) N on `dev-e` | under `13` pairs | `0` pairs, `0` rows |
| (e) C with pairs swapped | under `13` pairs | `0` pairs, `0` rows |
| (f) N's reads, eight panels | `equal` | holds on eight of eight; `0` exact on each; the first reply id right on every row |

The controls on the other panels, exact rows of `512`: the table control `0` on all seven; the frame control `62` on `m2-reply512`, `88` and `136` on blind and third `same`, `0` on the four `untold` and `swapped` panels.

The run's processes peaked at `2,530` MiB on the card, beside the owner's own server at `9,308` MiB. Kernel `c02f12ebc673db996b771b4fe29005a35f6435128bbea49a848de4fcd805c0ed`.

### Read

PASS by the pre-registered bar.

- The CUDA TRAIN kernels write C's bytes and N's bytes.
- The CUDA read kernel, given the reader and the trunk tables cut from the artifact file, gives the words the artifact serves, on eight panels.
- C answers nothing without a told turn (N), nothing with its tables turned, and cannot tell the two questions of a pair apart with its step table turned.

Not shown: anything on a blind draw. The frame control reads `0` only as pairs; as rows it keeps a quarter. One TRAIN stream, one trunk seed, same lab.

### Read from the same outputs after the run

Not in the sheet's bar; a second look at `runs/dev1`, nothing rerun. [claude]

- The kernel's reply ids and the host's reply ids both hash to the artifact's served reply ids, on eight of eight panels.
- The artifact's forced steps differ on `0` prompts on each panel.
- So the replies the instrument grades from the kernel's report are, id for id, the replies the artifact serves. Sheet 2 puts both lines in its bar, since the artifact's own report holds a count of ids and not the ids.

## The candidate, fixed before the draw (ORDER step 4)

Nothing below changes between this commit and the gate read. [claude]

| What | SHA-256 |
|---|---|
| Reader C, `7,687,066` bytes (`reader-save T M OUT 4096 192 48 0 1 8 - 1 - pair open precise,across frame+frame/htwsp:K`) | `afcc43d150b6d28b891797a6daf0f4dc6fe87913e095e44c074eee362bd5a67f` |
| The D11 artifact, `94,223,453` bytes: C behind the M1 seed-1 trunk | `a8d765df33295f8a0bc684b13834a41d8674cb227ca92564b2ae2ee8f5a40799` |
| Its parent, the M1 seed-1 artifact | `04652a3de8e966a23539b04fbd77c7d9872d9f13a541fcb224d48e766e2c147d` |
| The trunk tables `roots`, `steps`, `compose`, as sorted compact JSON | `459e6b23128fb78dbdca08272b6111667f8d3678c1387b0c1d85deb98ee0672b` |
| The trunk key as the reader's save report names it | `5215a10c64b1d7e2d6cdb9beef51c73c5c23497a0663c23f81c94f58c5c1ca57` |
| The trunk-key JSON written from the artifact (`question-reader-d11 trunk-key`) | `350aa19b966cd07b6b2dde854bd68eee3dae8430c787d82fcfc760ce6b882c8b` |
| N, the no-memory control (the same command, WINDOW `16`) | `47e0d8aab830e6670d7ed965b8293401a0a0f08cc850a6bfb30c3ea6926fc761` |
| `conjunction-probe`, built at `c29d3038063e75deab86d9931a2ec1543da27cc3` | `7efb8d6f04d3c54052a498b74c8e62b04c93952e3fb4c298fbe84291c2e6e080` |
| The read kernel it loads | `c02f12ebc673db996b771b4fe29005a35f6435128bbea49a848de4fcd805c0ed` |
| `question-reader-d11` | `dd4fdf488e8b96880287d95c7f023537f34386f4af5d4a485dba68f2aa9fc8c5` |
| The panel instrument | `080d442bb84a4a6e1196c52bea190201e5e584fe486f5304c09316ac202d7918` |
| The reader grammar; the tokenizer | `90429301dccbf2e1b9c1594fb9869c7b285e61f137beffe6008392e5a4ba32c4`; `d36d3e8700a123e620012df77de195f244fbdb4d05d9e1aa7e77fa9407590f89` |

The draw's brief is [fresh-d/DRAW-BRIEF.md](fresh-d/DRAW-BRIEF.md), committed with this page and before the author starts. The author's checker on wick: `check.sh` `48843b4ded531860ac2286ca09ce2676f19155c00519d7243ec5d3b551c5a78e`, its letter-count helper `cbaa73e9de54390d8628d37db4ac0d6fda544f0302ae4219d637cdf257e720c6`, its list of older phrases `6393865c61f4bf105fded76a9288dd4fd5b12d20e844891493300a55090d01b6`.

## The draw of `m2-fresh256d` (ORDER step 5, 29 Nov 2026)

Drawn after the commit that fixed the candidate (`a3b2a05e35f1f7845b141af557cf1c047b0f463d`), by a fresh-context agent of this lab under [fresh-d/DRAW-BRIEF.md](fresh-d/DRAW-BRIEF.md). What I know of the panel is hashes, counts and lengths. I have not opened the literals, the sealed files, the formatted panel or the author's transcript. [claude]

### What did not go as the brief said, first

- **The author steered its words after the first refusal.** `73` of its first `148` words were already held by an older panel. It says it then chose plainer, everyday words on purpose. So the draw is blind to the reader and not blind to the panels before it. I cannot say which way that moves a count.
- **It also steered three literals after the generator's one refusal** (an edit distance of `7` under the floor of `8`): it gave each a longer first word, as the checker's hint named them.
- **My brief was loose about `attempts.txt`.** It said the checker keeps each refusal's reason there. The checker keeps only the generator's refusals: `1` line for four refusals.
- **The author put the write and the check in one tool call** from its second attempt on. Each command still ran through `ssh wick` inside the one folder.
- **Same lab.** The author is an agent of this lab and could see the project's standing instructions. It reports opening nothing on the laptop, and on wick only its own file and, through the report command, the audit and the count of `attempts.txt`.

### The panel

| What | SHA-256 |
|---|---|
| The literals, 34 phrases, `148` words, all different | `f3d1a3d61d8be4ab425913b48d23c80fd60b541e48d38c310bd70df6a46f065c` |
| The generator's audit (the checker's run and `--emit-dir` give the same bytes) | `3d6e2a4aa5ef2d70d3bbb43d4b07553cbb67b05af3f66d8a0594af072cc7e04f` |
| Sealed inputs, `489,362` bytes | `b89fae09dc69a663c7c30b0e269c442b9a679d364814ff90ed17bb3669d0b6ee` |
| Sealed labels, `68,112` bytes | `215df9146f7ad08b1fa59f7512f152a912746751d2046fe2b34dbf93fc89fb3b` |
| Sealed manifest; sealed plan | `0dd3f1d8dc73b60f1b1454c646fdcb8337162a067735088fec3d32983fa91cdf`; `b94d5ed22e86b2005c0d68ba82471ad4535fdd1a1e1dd46dcd2f5e5d55c17f4d` |
| The formatted panel (`m2-format … 1 1`), `256` rows | `96e78db019fc3e4f550f53f6b7c3a922628d0d1653295f380c880f66a77717c4` |

- **The audit's numbers.** `256` rows, `128` histories, `16` blocks, `32` ordered banks. Against the `74` older literals the generator reads from disk: `0` exact overlaps, `0` n-gram overlaps, `0` content-word overlaps. Least edit distance in a stratum `8`. `0` cases outside the reader grammar, `0` leaks of unscored inputs, role and first-position balance both true.
- **The four heuristic replies** (copy the first stated value, copy the last, the other role's value, the best constant reply): `0` hits each.
- **Lengths.** Longest target `18` tokens, longest turn `25`, longest replay `100`; on `dev-e` `14`, `21`, `90`. In the formatted panel: asked turns `16` to `23` tokens, prompts `61` to `87`, references `7` to `21`; on `dev-e` `65` to `86` and `9` to `17`.
- **The author's runs.** Five runs of the checker, four refusals: three for words an older panel holds (`73`, `7`, `1`), one from the generator.

## Sheet 2: the one read of `m2-fresh256d` on wick's RTX 4090 (30 Nov 2026 UTC, `runs/gate1`)

Sheet: [the frame-keyed reader, the gate read](../../../../harness/prep/m2-train-grounded-replies-frame-reader-gate-2026-11-29.md), FIT on read 2. Script SHA-256 `9e23ceba70c77f84672f7eb928e78342f3fa72812697ba934333e3e14c363c70`. The rehearsal on `dev-e` (`runs/gate0`) passed first and is recorded in the sheet. Then one run of the gate mode: no stop, no repeat, no command skipped. The mark `panel-read` was written at `2026-11-30T01:46:30Z`; **the panel is spent**. Log SHA-256 `141cb97fc1f66bd8e245a1eacee4d8274c17298f0e6cd6ae1c95e2fd3ed41e0c`; the list of its 15 output files `4afb505b2fa497eaa168ab9fb537d5cfab4d93fbab8c32af2b4438e43587f4a8`; `bar.json` `aa3fac234ed4b1cb0e44dfcc97921762dec7fd088080de36b0244b26085c90a9`. Every number below is read from `bar.json`, the grade files and the reports, not from the log. `bar.json` holds the counts and the true-or-false lines. What a reply looks like (its length, its end mark, how a pair opens) is from the grade files `grade/c.json`, `grade/c-trunk_tables_turned.json`, `grade/c-only_the_step_table_turned.json` and `grade/n.json`; the hashes and the kernel's times are from `read/c.json`, `read/n.json` and `art/words.json`. [claude]

### What missed and what limits the read, first

- **C loses 8 rows of 256, the same kind of loss as on every development panel.** The 8 rows share two references of the panel's 52, four rows each, all in rows 65 to 78: one question of each of eight pairs in one block, which is why `120` pairs and not `124`. Each lost reply gives its first four ids right and then ends, where the reference runs to 13 ids. That is the early stop sheet 1 and the host probe saw (`112` rows on `m2-reply512`, `8` on `dev-e`). I counted this by row number and length; I did not open the panel's words, so the token that sets it off is not named here.
- **The counts are `dev-e`'s to the digit** (`248` rows, `120` pairs). I checked it is not the same read: the reports, the grades and the artifact's read all name the pinned panel `96e78db0…`; the kernel's words hash to `8ebf7638…` here and `fc71e9fa…` on `dev-e`; the frame control gives `48` rows here and `64` there. Both panels hold 34 literals in one construction, and in each draw one literal's eight rows are lost.
- **The frame control keeps `48` rows of `256`.** It gives `0` of `128` pairs, which is the registered measure. Its counts are the ladder-alone counts field for field, and in all `128` pairs its two replies open alike. So with the step table turned the reader still copies a told value, and answers both questions of a pair the same way, as on `dev-e`.
- **The card sampler caught none of this run's processes.** It looks once a second; the read kernels ran for `2,312` and `643` microseconds. That the kernels ran is shown by the reports: kernel `c02f12ebc673db996b771b4fe29005a35f6435128bbea49a848de4fcd805c0ed`, prompts read on the GPU `256` and `256`. The rehearsal minutes before peaked at `314` MiB. No timing or memory number is claimed.
- **The script that ran had no third fitness read.** Read 2 was FIT on `91cb5d10ad69…`; its six notes were then written in, one of them loosening the free-memory bar after the mark. The rehearsal ran those exact bytes first. The card was free throughout, so the loosened bar decided nothing.
- **The draw's limits stand** (the section above): the author steered to plainer words after the checker's first refusal, and gave three literals a longer first word after the generator's one refusal; same lab end to end.
- **Wording.** The panel is the registered construction in the wording TRAIN is drawn from, with new values. Nothing here is a read of other wording.

### Against the bar

| Bar | Written before the read | Found |
|---|---|---|
| (a) rehearsal on `dev-e` | PASS with sheet 1's numbers; the bar check fails twice when it should | holds (the sheet's rehearsal section) |
| (b) the read is the artifact's, 22 lines | all true | all 22 true. Kernel, host and artifact give `248` exact; the kernel's and the host's words hash to the artifact's served words `8ebf76385aee140421172124c2437528e35c3099ee3b8d2682d67dd46cafb245`, their reply ids to its served ids `88b934af7a485b4256f5c71f172c11aea1f91f8a6e8c58be93efe58f5ee80066`; `0` prompts differ; forced steps differ on `0`; `trunk_keys` as written, `5` tables turned; the table control and the frame control each changed all `256` prompts |
| (c) C, graded | `52` pairs and `104` rows or more; my guess `77` to `128` pairs, `200` to `256` rows | `120` of `128` pairs, `248` of `256` rows; `bar_met` true; counts and `bar_met` agree |
| (d) table control | under `13` pairs; guess `0` and `0` | `0` pairs, `0` rows: one id, the same on every row, and no end mark |
| (d) frame control | under `13` pairs; guess `0` pairs, `48` to `80` rows | `0` pairs, `48` rows |
| (d) N, no memory | under `13` pairs; guess `0` and `0` | `0` pairs, `0` rows; the first id right on `256`, every reply ended, no reply complete |
| (d) C with pairs swapped | under `13` pairs; guess `0` | `0` pairs, `0` rows |
| (d) the audit's four heuristic replies | each under `13` hits | `0` hits each |

No guess missed its range. The frame control's rows sit on the low edge of mine.

### Read

PASS by the pre-registered bar, on one draw and one read.

- Reader C, cut from the D11 artifact `a8d765df…a40799` and read by the CUDA kernel with the tables cut from the same file, gives complete correct replies on `248` of `256` rows of values it had never met, `120` of `128` pairs (`93.75` percent).
- The replies the instrument graded are, id for id, the replies the artifact serves.
- Without a told turn (N) it completes nothing. With its five trunk tables turned it completes nothing. With the step table alone turned it cannot tell the two questions of a pair apart. With the pairs swapped the grader gives `0`.

With sheet 1's `400` of `512` on `m2-reply512`, both counts of gate G1 are met and each control holds. G1 also asks for the decision card approved by the top session; that is [DECISION.md](DECISION.md), put forward and not approved when this is written. **No field of `docs/harness/milestones.json` is changed by this result.** Against M2's headline: the headline stays `512` of `512` for reader A until the card is approved; this reader's count on the same panel is `400`.

**Later, on 30 Nov 2026 (UTC):** the card was withdrawn by its author and never approved; the last section of this page says why. The headline stays `512` of `512` for reader A.

Not shown: other wording, a second TRAIN stream or trunk seed, a second draw, another lab's read, the D87 corpus.

## The lost replies in words, and their cause in the trunk's tables (30 Nov 2026 UTC, nothing trained)

The owner asked this session for the actual conversation, the competing explanations, and the result that would end mine, before any run. Everything here is read from saved outputs and the trunk's key tables, but for five typed prompts served on wick's CPU. [claude]

### What reader C says

Row 0 of `m2-reply512`, decoded with the tokenizer (the told turns' empty answers left out):

```
User: My current job is azure orchard.
User: I currently live in violet hillside.
User: What is my current job?
Reader A (M2's model today):  Your job is azure orchard.
Reader C:                     Your job is az
```

The `112` lost replies are ten sentences, each cut the same way, in the job answer and in the home answer: "azure orchard" comes back as "az", "green elm near plateau" as "green", "quiet cedar beside harbor" as "quiet ced", "the green elm rests beside an ivory plateau" as "the green", "the quiet cedar stands beside a blue harbor" as "the quiet ced".

### The cause

- **The trunk's frame rule sees a token only through a 287-way code.** It reads a token's four roots, and each block's 16 roots step it by one of only `6` frames (`trunk_key.rs`, `frame`). So `4,096` tokens have `287` one-token frame codes; the largest class holds `29` tokens and `68` classes hold one. A frame carried over several tokens can reach about `2.1` million states and depends on order, but each token enters it through that code.
- **The newline shares its code with `26` other tokens:** `ar`, `ure`, ` el`, ` their`, ` each`, ` before`, ` money`, ` snow`, ` hats`, ` balloons`, ` happiness`, ` hurry`, ` wash`, ` pot`, ` bigger`, ` continued`, ` thankful`, ` muff`, ` ber`, ` rh`, `ph`, `ext`, `lace`, `elly`, `izzy` and `Ě`.
- **Reader C ends a copied value when the token ahead of the copy has the newline's code** (the tail key; `claude-447` traced the row). No key made from this trunk's frames, over any number of tokens, can tell a newline from those pieces at the same place.

| Panel | Lost | Lost, cut right before a token of the newline's class | Kept | Kept, holding such a token |
|---|---|---|---|---|
| `m2-reply512` | `112` | `112` | `400` | `0` |
| `dev-e` | `8` | `8` | `248` | `0` |
| `m2-fresh256d` (counts only; no word of it was opened) | `8` | `8` | `248` | `0` |
| `blind-same` | `0` | `0` | `512` | `0` |
| `third-same` | `0` | `0` | `512` | `0` |

So the `120` of `128` pairs on the fresh draw says that all but one of the draw's literals held none of the 26 pieces. It counts the draw's words, not what the reader can do.

### The check that could have ended this explanation

Written in the session before it ran: C would cut "making big red hats", "painting big red balloons" and "counting all their money" right before `hats`, `balloons` and `their`; "making big red boats" and "painting big red toys" would come back whole; reader A would answer all five whole. None of the five is in any panel.

| Told as the job | Reader A | Reader C |
|---|---|---|
| making big red hats | Your job is making big red hats. | Your job is making big red |
| painting big red balloons | Your job is painting big red balloons. | Your job is painting big red |
| counting all their money | Your job is counting all their money. | Your job is counting all |
| making big red boats | Your job is making big red boats. | Your job is making big red boats. |
| painting big red toys | Your job is painting big red toys. | Your job is painting big red toys. |

It came out as written on all five. The D11 artifact `a8d765df…` serves the same five with `2` equal to the reference and `38` reply ids, as the host reader does. Files, on wick under `~/work/claude/c451/typed/`: panel `8a6120f4d1eecaa23e9de744cb17f302cc11a42d5a36b4ceff8981d6f36ef6ae`, C's replies `0d97877059946ed3202ee1342078a39d97e1c6e0efbebb8cbf933435e2f38382`, A's `950dcc5cfa1b3c956d69e60ea1e95bc7ac8bdb3b16ed0e8befbc8a5bef9491e3`.

The other explanations, and what the record says of each:

- **TRAIN held too few rows that say "go on".** No. TRAIN counted that row right `1,682` times as an end and wrong `60` times (`claude-447`'s trace). The two cases have one key, so more TRAIN cannot part them.
- **The pointer loses long values.** No. The two typed controls and `1,920` kept replies copy whole, and each of the `128` losses is at a token of the class.
- **Only three pieces misbehave.** No. `hats`, `balloons` and `their` were in no panel and cut the same way.

### What follows

- **Reader C is not put forward as M2's saved model.** The decision card is withdrawn by its author. No M2 field changes; reader A stays.
- **This closes the configuration** (every key a one-token frame code of the seed-1 trunk), not frame-keyed reading as a mechanism.
- **Not known.** Whether six step frames a block is this trunk's design or what M1's training left. Whether reader C uses anything the trunk learned, or only a fixed 287-way code of token ids: every control of this unit turns the tables after TRAIN, which would stop either one. What "one unified model" must ask of the trunk, in a form a reply can show.
- **Limits.** Served by the reader's own command and the artifact's `words` command on wick's CPU, not through the Studio. One trunk seed. The typed check is five prompts, chosen by me.
