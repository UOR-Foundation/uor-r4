# [codex] What the two frozen checkpoints say on a Mac

December 2, 2026. [Order](ORDER.md) · [Roadmap issue #4064](https://github.com/UOR-Foundation/uor-r4/issues/4064) · [All conversations with exact outputs](conversations.jsonl) · [Reproduce the comparison](REPLAY.md).

## What did not work, first

Both models can repeat either of two invented job names when the question directly follows the fact. After an intervening home fact and two assistant acknowledgments, 468 still answers with the appropriate job for both histories. Under those same conditions 471 says “Okay.” for both. Both models miss the arithmetic and capital questions below. Claude-471 ends more often on its own, including after “France?” and “a dog.” A natural stop alone does not tell us whether it answered the question.

## What changed

[codex] served the two frozen `UORBFY04` files through the same native Apple M1 conversation client. Each received the fifteen published histories from [Claude-454](../claude-454/evidence/run2/talk/side-by-side.txt), including assistant turns, at the original greedy 48-token limit. There are thirteen distinct token prefixes. Cases 04/b1 and 05/a1 repeat, respectively. The 468 and 471 files come from different training recipes. Their output differences cannot be attributed to a single training change.

## Measurements

| Example from the ordinary client | Claude-468 s5000 | Claude-471 s5000 |
|---|---|---|
| “Hello!” | “The!” | “Hello!” |
| Job and question in the same turn, job set to azure orchard / crimson harbor | “azure orchard.” / “crimson harbor.” | “azure orchard.” / “crimson harbor.” |
| Same job question after a home fact and acknowledgments, job set to azure orchard / crimson harbor | “azure orchard.” / “crimson harbor.” | “Okay.” / “Okay.” |
| “What is the capital of France?” | Colon repeated to the cap | “France?” |
| “What is 2 + 2?” | Repeats a question mark and assistant-role text to the cap | Repeats “roof” to the cap |
| “Tell me a short story about a dog.” | “Thanks for telling me.” | “a dog.” |

The table trims leading spaces for readability. The [JSONL](conversations.jsonl) retains exact output whitespace, message histories, prompt and generated token IDs, stop reasons and SHA-256 digests of stdout and the full native trace. On the thirteen distinct histories, 468 ended naturally on 9 and reached the cap on 4. For 471 the counts were 12 and 1. These are demonstrations on known, public examples. They have no general accuracy score.

| Previously measured on the exact file | Claude-468 s5000 | Claude-471 s5000 |
|---|---:|---:|
| Development job/home, both replies complete, out of 128 | 105 | 60 |
| Development prose P / Q, exact replies, each out of 64 | 6 / 5 | 4 / 6 |
| Separate blind draws, both replies complete, out of 128 | 51 | 15 |
| Separate blind draws, role-swapped complete / ordinary complete, out of 256 each | 28 / 159 | 98 / 116 |
| Apple M1 decode, tokens/s on the respective blind replay | 1,500.7 | 1,536.1 |

The development rows share their respective inputs. The two blind panels were drawn independently. Their scores and speeds cannot be interpreted as a matched effect. Both missed the 52-pair bar; 471 also missed the role-swap control. Both blind reports recorded zero complete replies with no memory, the disabled read, and the no-KV model. These numbers come from the registered studies. [468 development](../claude-468/REPORT.md) · [468 blind](../claude-469/REPORT.md) · [471 development](../claude-471/REPORT.md) · [471 blind](https://github.com/UOR-Foundation/uor-r4/pull/4404).

## Checks run at the head

The fifteen original prompt token sequences matched the Claude-454 c0 native traces whose hashes were [published](../claude-454/evidence/run2/talk/receipts.sha256). For each new capture the checkpoint, tokenizer, manifest, max length and stop were checked. A separate locked, offline Apple Silicon build from [public source](https://github.com/UOR-Foundation/uor-r4/commit/da3f280667e8738ecc0abfe64614529c683edbb0) reproduced the 1,014,720-byte client byte for byte. A second execution from the saved transcript inputs reproduced all 30 stdout byte sequences, every full trace hash, token prefix, emitted sequence and stop. The native-space contract check passed.

## Skills used

The native-space replay procedure bound both frozen weights to the client and checked the complete trace and emitted bytes through the ordinary serving path.


## Still open

For the architecture comparison, keep 468 as the comparison reference and the failed 471 as a comparison case. On the published matched histories, compare the chosen memory entry and the first generated token at the point where moving from the single turn to the five-turn history changes the reply. A wrong source supports changing the key or what gets written with the value. A correct source followed by “Okay.” supports changing how the model uses the read to start and finish its answer. S23 already documented an example of the latter on 468. The product traces here establish the output change; they do not record the winning memory entry for these examples. After the blind result, the owner selected [Claude-474](https://github.com/UOR-Foundation/uor-r4/pull/4407), four 64-coordinate read heads on the banded `fa` parent using unchanged v3 data. That trial changes both the read and the parent relative to 471, so a comparison against these references alone cannot isolate the effect of adding heads. [S23](../codex-4424/REPORT.md) · [M2 acceptance](../../../../roadmap/items/m2-train-grounded-replies.md).

## Plain summary

The newer file greets the user and stops more reliably. The earlier file still answers a question about a job after the conversation changes subject. Keep both examples visible when selecting the next model.
