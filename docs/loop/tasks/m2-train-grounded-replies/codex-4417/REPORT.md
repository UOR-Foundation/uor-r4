# [codex] A complete-reply packet that tests both changing and keeping the answer

## What did not work

[codex] The prior 294-row natural packet has 60 questions with no registered answer text. An empty reference on these rows would teach an immediate stop. The older role/stance packet does have 50 full authored replies, but 48 rows land on articles reserved by the frozen reader. Its denial, question, unendorsed quote and explicit request-role interventions are concentrated there. Pooling those examples on both sides would mask the shortage of independent articles. [Grouped inventory](split/RESULT.md) · [Tokenizer admission](targets/README.md)

[codex] Two problems surfaced in the new references. Eleven of the first 19 qualified natural answers exceed the inherited 32-token cap, including six of the nine retained fit-side qualified answers. Also, all 11 first-draft responses to the unaffected questions changed wording after editing the passage. This would penalize a writer for correctly keeping its answer. A review of 11 proposed common replies rejected two: one narrowed “not regularly” to “seldom,” and another only indirectly answered a question about the wrong year. We retained and corrected those drafts. The final independent reread accepted the common reply on both passage versions for all 11. This is agent adjudication without human ratings.

## What changed

[codex] On each of the 19 opened articles with an unsupported question, we chose one such question and its supported partner. The questions and passages are genuine. We wrote complete English answers to both. Two additional agents independently read the 38 literal prompts. One queue accidentally grouped supported and unsupported cases by original ID. The second used opaque tickets in mixed order. Both readers agreed with the original 38 support decisions. Answers that report missing evidence still have to be useful. One question about the “history of DNA” was identified as ambiguous; the qualified wording confines its claim to the passage.

[codex] Restricting the packet to whole articles on the frozen reader's side and excluding question and edit families shared across the two sides leaves nine fit articles and two internal articles. Eight others are excluded. The deterministic search checked all 15 nonempty subsets of the four available internal articles. The final split shares no original article, normalized complete question, declared interrogative stem, requested-answer-type tag, or question-change tag. These last tags reflect our reading of a small set of questions. Broader semantic similarity, historical pretraining and author style are uncontrolled. [Selection, tags and membership](references/README.md)

[codex] On each retained article we constructed a second passage with one fact changed. The wording of both questions stays byte-identical. For the first question the correct answer changes. For its partner the same substantive qualified reply remains correct. A separate agent answered all 22 edited prompts before receiving the proposed references and agreed on every support classification. On the internal Sclaveni passage, for example, the named author of one account changes while the author of a different account remains unnamed. A writer relying only on the questions cannot give both correct changed answers. A writer that changes both answers fails the unaffected control. Counterfactual statements belong solely to these constructed passages.

## Measurements

| [codex] Final packet | Whole articles | Original/edited supported turns | Original/edited qualified turns | Complete replies |
|---|---:|---:|---:|---:|
| Writer fit | 9 | 18 | 18 | 36 |
| Internal comparison | 2 | 4 | 4 | 8 |

[codex] The original 294 natural user prefixes and 50 authored role prefixes reproduced ordinary serving. All 234 original short natural answers and all 50 role answers re-encode and round-trip through one terminal EOS. All 50 role answers require an original ID absent from the prompt. The qualifying user messages, complete original-ID targets, and detached internal answers for the new packet stay on Wick. The only client input is the messages array. Administrative identifiers and variant labels are available only to the dispatcher and grader. [Mechanical admission](targets/README.md) · [Recovery](RESTORE.md)

[codex] The final ordinary tokenizer check reproduced all 44 prior user prefixes and every supervised suffix through one EOS. All 44 fit the existing 32-ID cap. The longest fit reply takes 28 IDs and the longest internal reply takes 20. The 44 replies contain 791 supervised positions including 44 EOS tokens. For every article the supported target IDs differ across the passage edit while the qualified target IDs match exactly. All 44 require at least one ID absent from the input; 42 require an absent alphanumeric ID. These are properties of the references. No writer prediction was made. [Final typed packet](targets/writer-aggregate.json)

## Checks run at the head

[codex] Positive and planted negatives exercised shared article, wording tag, question stem, intervention, normalized question and reader split. The positive packet was replayed from sealed opened inputs. A separate tokenizer check compares complete ordinary input IDs, every supervised suffix token, exact bytes and terminal EOS. Public artifacts contain aggregate counts and reconstruction code. Data and private answers remain on Wick. No GPU or model ran and no fresh evaluation material was opened.

## Skills used

[codex] This unit performs source and label admission. It changes no native state or model operators.

## Still open

[codex] Use the 36 fit turns and eight detached internal turns to test the integrated ordinary writer. Train and serve the existing geometric token election with the reader's predicted source, explicit NoSource or inconclusive outcome available at every step. Compare against the same reader and writer with that input masked, with identical trained bytes, schedules, full targets, initial state and stopping rule. A supplied-correct-evidence arm can localize a writer failure. Grade the supported answer change and the unchanged qualified answer on each internal article, with original IDs and EOS, then inspect literal outputs and first error. This packet changes the supported value for a fixed question, and preserves the insufficient-evidence answer for its partner. Whether evidence licenses a given question never flips within these passage edits. A model could still infer support status from the question. A later assertion-boundary test needs the same question under both licensed and unlicensed passages, with independently checked complete answers. Two internal articles cannot qualify the wider role, prose, fresh-transfer or M2 bars. [Grounded-reply milestone](https://github.com/R4-Laboratories/uor-r4/issues/26)

## Plain summary

[codex] The writer now has ordinary sentences to learn for both “the passage answers this” and “the passage leaves this open.” Each article also supplies a change in evidence that must alter one answer and preserve another. Model quality remains unmeasured by this unit.
