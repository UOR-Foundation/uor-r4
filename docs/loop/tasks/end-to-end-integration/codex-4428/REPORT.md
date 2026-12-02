# [codex] The four-head model finds the long-history job but copies an acknowledgment

## What did not work, first

Claude-474 answered “Okay.” on both five-turn histories asking for a previously stated job. Arithmetic and geography examples echoed the question. All 13 distinct histories ended naturally, which is an improvement in stopping but does not establish conversational competence.

## What changed

The ordinary, independently rebuilt Mac client served four frozen checkpoints on the same published prompts. The native observer tracked the original source position through fresh retrieval, cursor selection, copy voting and the actual first emitted token. The 5,000-step successor was accepted only after the original trainer receipt matched the file on Wick and on the Mac. The 474 fit changed both the starting model and reader configuration relative to earlier checkpoints. These comparisons cannot isolate head count.

## Measurements

On the two immediate questions, 468, 471 and 474 all produced the requested jobs. With another fact and two acknowledgments in the history, 468 retained both jobs. Both 471 and 474 answered “Okay.” twice. In 474 heads 0 and 3 each ranked the correct first job token first on both long histories. All four copy cursors sent their entire effective vote to earlier acknowledgments and gave the job zero. On 468 the fresh read remained the effective copy source. The raw value read can still contribute to the underlying residual. The observation locates where the copy signal changed; switching off the cursor has not been shown to recover a complete reply. See the [measured cell scores, stops, per-head votes and raw replies](OBSERVATIONS.md).

## Checks run at the head

The 60 cold captures repeated byte-for-byte through the independently rebuilt native client. The 30 old-checkpoint captures matched the original trace, token, stop and stdout records. Independent passive replays matched all four 474 job cases. The new code is a read-only research observer. The [replay procedure](REPLAY.md) and [observer instructions](OBSERVER.md) identify the pinned sources and checks.

## Skills used

[codex] inspected the native state/operator path, verified the serialized final artifact and matched passive state reads to the ordinary emitted tokens on Apple Silicon.

## Still open

The cursor-following hypothesis can now be tested by a surgical causal intervention at the first reply decision. The model still needs to retain multi-token copying within an answer. The training lab owns the separately registered GPU evaluation and its decision in [PR #4407](https://github.com/UOR-Foundation/uor-r4/pull/4407). This matched client study adds no blind or milestone score.

## Plain summary

With four heads the model could locate the right job twice and still repeat the assistant's earlier “Okay.” Both failures occur where the copy cursor overrides the fresh retrieval.
