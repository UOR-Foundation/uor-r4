# claude-531 ORDER: a turn read over stored dialogue, so the prompt reaches the reply

Written 6 Dec 2026 before any run. Owner direction 21:37Z: find the gaps and make the mechanism work end to end.

## Goal

claude-530 showed that the model's own prediction never sees the prompt: it reads four tokens, and at the start of a reply those are the turn marker. All eight everyday replies open with the same LaTeX box. This unit tests one fix in minutes on frozen weights: a second read that reaches the prompt.

## Ladder

- **Rung:** 3 (coherent answers). Rung 2 text score is not measured here.
- **Closes:** gap 1 of the claude-530 REPORT (the prompt does not reach the prediction), for prompts whose like is in the stored text.
- **Basis:** D94 admits bounded integer dots for routing and in-context reads. The store is exact memory. No softmax, no matmul, no dense layer, no gradient.
- **Gate:** the eight everyday prompts decoded verbatim, with a far-record control.

## What runs

Tool: `claude-530/tool`, subcommand `recall` (two new tests, 13 in all). Model Z22, read dev2.read, constants `weights.json` of claude-530, all unchanged.

1. The store is every record of the 737M-token training stream that opens with a user turn.
2. Each stored first user turn becomes one 128-wide 8-bit vector: the unit of the sum, over the turn's distinct tokens, of the read's own-token rows, each times a counted integer weight floor(log2(turns / turns holding the token)). Order-free.
3. The prompt's last user turn becomes a vector the same way. One integer dot per stored record. The three nearest records (600 tokens each at most) are placed before the prompt, nearest last.
4. The claude-530 decoder writes the reply. Arms: turn+D, turn+ED, far+D (three records from fixed far positions, the control), none+D (claude-530 as recorded).
5. The output prints the five nearest stored turns with what follows them, and an instrument: the three stored turns with the highest weighted token overlap. The instrument is token matching and is not a mechanism; it only tells "the store lacks it" from "the read missed it".

## Reading, fixed now

For each prompt, by my reading of the printed text:

- **ANSWERED:** the turn+D reply answers the prompt and far+D does not.
- **DATA:** no card (near or instrument) shows a stored record that answers the prompt. The store lacks it.
- **READ MISSED:** an instrument card answers the prompt and no near card among the first three does.
- **COPY FAILED:** a near card among the first three answers the prompt and the reply does not follow it.

Bar: gap 1 is closed for stored questions if at least 3 of the 5 prompts that need outside words (01, 02, 03, 06, 07) are ANSWERED. Fewer than 3: the count of each failure kind decides the next step (DATA: the text is the gap; READ MISSED: the turn vector; COPY FAILED: the decoder's choice rule). The three told-fact prompts (04, 05, c1) are reported; stored records about other jobs may make them worse.

## Predictions

2 of 5 ANSWERED with turn+ED, 1 of 5 with turn+D. At least 2 of 5 are DATA. No reply stops with the end token. Told-fact prompts get worse.

## Limits

A reply copied from a stored record answers a stored question. It is not shown to answer a new one. ED uses exact matching, which may be the dropped reader line; D is the arm that counts. One read of eight prompts is a look, not a rate.

## Cost

$0, Wick CPU, minutes. No training.

## Stop and ask if

Any cost; any sealed panel; the run takes more than 30 minutes.
