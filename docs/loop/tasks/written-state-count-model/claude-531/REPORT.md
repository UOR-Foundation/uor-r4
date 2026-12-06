# claude-531 REPORT: making the prompt reach the reply

Recorded 6 Dec 2026, 22:03Z to 22:27Z, Wick CPU, $0. Frozen weights throughout. No model was trained. Five runs, each seconds long; the detail of each is in [AMENDMENTS.md](AMENDMENTS.md).

## What failed

- **The bar was 3 of 5 everyday prompts answered (hello, 2 + 2, capital of France, a Rust function, a dog story). The result is 0 of 5 in every arm that counts, and 0 of 8 with the three told-fact prompts.**
- **No model this project has built answers an everyday prompt:** rows with zero layers (Z22), rows with six layers (X22, claude-522), Z22 with a copy read (claude-530), Z22 with prompt rows mixed or gated at the output (this unit), and the ten-layer attention trunk `s300` (claude-488, decoded here).
- No reply in a counted arm ends itself; every one runs to the 48-token cap.
- The kill fixed in amendment 4 applies: a read feeding the state through layers, as built and trained on 300M tokens, does not chat either.
- The one correct, self-ending reply (`The capital of France is **Paris**.`) came from replaying a stored training exchange by exact match. It is a replay, it may be the dropped reader line (D92/D93), and it is not counted.

## The five runs

| Run | What it adds | Score effect | Answered |
|---|---|---|---|
| recall, turn+D | 3 nearest stored exchanges placed before the prompt, trained copy read | not scored | 0 of 5 (right exchange fetched first for 3 of 5, copy failed) |
| recall, turn+ED (diagnostic) | the same with exact suffix match | not scored | 1 of 5, a replay, not counted |
| prompt rows, linear mix | counts of reply token by prompt token and position bin, mixed into the masses | held-out reply bits 0.09% lower (bar 2%) | 0 of 5 |
| prompt rows, gate | the same counts as a multiplying lift | 2.65% lower (bar met), top choice 44.69% to 45.17% | 0 of 5 |
| `s300` decode | ten layers with integer sparsemax attention at layers 2, 4, 6, 8, trained in claude-488 | not scored here (claude-488: 1,838,632 on its held-out set) | 0 of 5; 7 of 8 replies loop |

Replies verbatim: recall, prompt rows and gate in AMENDMENTS.md amendments 1 to 3 (files on Wick under `/mnt/plexpool/uor-r4-archive/c531/`, sha256 `95e07b84…`, `129ac6be…`, `a3345348…`); `s300` in [evidence/s300-replies.md](evidence/s300-replies.md) (sha256 `d52d7fd2…`).

## What the runs show

1. Every fix on the zero-layer model acts on the masses after they are computed. The model computes them from the last four tokens. Scores improve by up to 18.4% (copy read) and the replies do not improve. On these models the score does not measure what is missing.
2. In a zero-layer model a read value added to the state just before the head is a shift of output scores, the gate again. A read changes what is computed only when layers follow it.
3. The model that has layers after a read, `s300`, produces `**Definition**` four times for the capital of France. Its attention picks never moved from where an untrained model's are (claude-488).

## What the runs do not show

Three causes for `s300` are not separated: the attention never became selective; the model is small (20.6 MB, 300M tokens, held-out top choice right 313 per mille); greedy decoding with no repetition control loops on a weak model. Where the last position's picks land per prompt was not measured: no existing subcommand reports it and none was written.

The path not tried: the hinge-trained read of claude-529 (selective, 61.4% copy rate, trained in minutes on CPU) as the pick rule inside the trunk, with the layers trained to use what it fetches. It needs a trunk training run. The standing rule allows training only after a mechanism works in the model, and this mechanism cannot be shown working without it. The choice is with Casey (decision card, 6 Dec 22:35Z).

## Predictions against results

| Run | Predicted | Result |
|---|---|---|
| recall | 2 of 5 (ED), 1 of 5 (D), at least 2 DATA, no EOS | 1 of 5 (ED), 0 of 5 (D), 2 DATA, one EOS |
| linear | bits 4 to 10% lower, 1 of 5 | 0.09%, 0 of 5 |
| gate | bits 3 to 8% lower, top choice +2 points, 1 of 5 | 2.65%, +0.47 points, 0 of 5 |
| `s300` | 0 of 5, a fluent clause or two, no self-ending reply | 0 of 5, not fluent, none ends itself |

I predicted an answered prompt three times and was wrong three times.

## Deviations

- The unit was ordered as a turn read over stored dialogue. After the coordinator's ruling of 22:07Z that retrieval is a diagnostic only, the main arm became prompt rows (amendment 1), then the gate (2), then the existing attention trunk (4). Each change was written down before its run.
- The tool lives in `claude-530/tool` (subcommands `recall`, `prompt-rows`); 15 tests. The planted defect (lift replaced by one) fails the gate test.
- The first linear run used a turn cap of 64 that left 477 held-out records; the default is now 256 and the gate run used 1,270.
- The `s300` client was built CPU-only from claude-488's pinned tree `9cc91e069`; nothing in that tree was changed. The eight ids decoded are the eight of claude-530, out of fifteen in the file.
