# [codex] S23 · Does the question select the fact?

## What did not work

Neither original checkpoint answered both people correctly in any of its 48 matched two-person contexts. Training the NCQ checkpoint to send credit into its recurrent state produced 18/48 and 15/48 complete individual answers across the two training schedules. Both scored 0/24 complete pairs. On schedule 11 the trained model preferred the later physical fact on **48/48 questions**, including when the question named the earlier person. Giving the recurrent trunk exchanged labels produced the only fitted endpoint with even two complete pairs. Every arm scored 0/6 on the registered eight-question DEV source-read test and 0/6 on the corresponding answer test in each schedule. The 16-step fit failed its transfer criterion.

## What changed

We compared two frozen native artifacts on the same generated articles, exchanged states at specific tokens to locate where the question affected source selection, and trained six controlled updates plus a frozen reference on the NCQ artifact. We measured both the address preference when the answer started and the entire self-fed answer through its natural end. The research trainer reuses the integer forward, recurrent backward and optimizer. The interventions are analysis tools with supplied locations. The ordinary client received only the conversation.

## Measurements

- **Checkpoint and task.** On the historical, exposed Wick panel we independently reproduced 233/256 complete and 105/128 complete pairs, including all 256 original reply strings and stops. On fresh S23 job/home questions, Wick selected both requested values in 34/48 contexts and answered both correctly in 7/48. On two-person questions it selected both in 4/48 and answered both in 0/48. NCQ selected both in 0/48 job/home and 1/48 two-person contexts and solved zero pairs on either task. With the question held fixed under an exchange of the two values, Wick gave the correct complete answer on both assignments in 11/48 job/home comparisons and 5/48 two-person comparisons. The checkpoint comparison includes different weights, flags and training histories.
- **Causal trace.** For Wick job/home, exchanging the recurrent state at the corresponding question suffix and replaying the six remaining recipient tokens made the preferred member of the two target addresses follow the opposite question in 68/68 distinguishable cases. The first emitted token followed in 89/90. At the earlier cue, the opposite question's state reproduced its own target preference on 55/68, compared with 3/68 matches to that same opposite-question preference using an unrelated state at the cue position. On the two-person task, combining the query from the name position with the source names' keys at the two value addresses raised reciprocal reads from 4 to 28/48 on Wick and from 1 to 29/48 on NCQ. The same intervention degraded Wick slot reads from 34 to 8/48. It uses supplied offsets and repeated names, so it establishes that usable identity information exists at these positions. It leaves autonomous discovery, transport and use of that information unresolved.
- **Literal questions, wording and load.** Wick selected both job/home values on 11/12 literal two-fact contexts and 10/12 with four facts. Neither condition yielded a complete pair. On paraphrases, 7/12 complete pairs with two facts fell to 0/12 with four, while 6/12 still selected both correct sources. The extra facts also lengthened the prompt and changed the distance to the target. The per-cell audits retain both original and exchanged assignments. Each task used three distinct DEV articles with dependent permutations.
- **From reading to answering.** Wick ranked the requested job/home value first across the whole memory in 47/96 questions. In 35 of those 47 it generated an accepted answer. In one of the remaining cases the requested value ranked first with a vote of 29,820/32,768 and the client emitted “ Got it.” Conversely, all ten complete NCQ actor replies began with zero requested-source mass and gained positive copy support later when emitting the value. On every base and trained endpoint the removed-source control scored zero complete. See the [case analysis, per-form table and raw traces](OBSERVATIONS.md).

For the fit, each schedule included the same 16 TRAIN actor/literal/two-fact prompts in reversed orders. Every endpoint saw all 48 DEV actor/two-fact questions including paraphrases. Each eight-question article/form cell required both queries to succeed under both orders and both assignments. Below, each entry gives schedule 11 / schedule 29. A reciprocal read requires a strict preference for the requested value over the other person's on both questions in the same context.

| Update | Complete answers /48 | Reciprocal reads /24 | Complete pairs /24 |
|---|---:|---:|---:|
| Frozen | 5 / 5 | 1 / 1 | 0 / 0 |
| Zero credit | 5 / 5 | 1 / 1 | 0 / 0 |
| Local query and key, correct | 13 / 11 | 0 / 0 | 0 / 0 |
| Local query and key, exchanged | 13 / 11 | 0 / 2 | 0 / 0 |
| Local correct-minus-exchanged half-difference | 4 / 5 | 4 / 0 | 0 / 0 |
| Recurrent trunk and local, correct | 18 / 15 | 0 / 1 | 0 / 0 |
| Recurrent trunk and local, exchanged | 14 / 13 | 2 / 2 | 2 / 0 |

Correct trunk credit ranked the intended value first among the fact-turn source entries on 12/16 TRAIN rows in both schedules. Local correct achieved 6/16 and 10/16, and exchanged trunk achieved 1/16 and 2/16. No arm mastered either full TRAIN article. The training hinge compared the assigned value with the strongest competing entry among the tokens in the two fact turns. That objective differs from the reported two-value reciprocal preference. An across-study comparison to S22 cannot isolate the effect of changing the trunk.

All four correct/exchanged local and trunk arms brought the requested value into positive opening support on all 48 DEV questions per schedule. Correct trunk credit changed recurrent gate biases on 21,081 / 21,325 word-update occasions and shift-mix weights on 704,401 / 707,072 occasions. Those are counts over 16 steps that may revisit the same word. Zero credit changed no parameter. The zero and frozen outputs, including step-level observations, exactly reproduced the unfitted model on their matched inputs. [Fit receipts](evidence/fit/train-receipt.json) · [Step audit](evidence/fit/train-audit.jsonl) · [Per-endpoint results](evidence/trained)

Across the query and key projection coordinates, the correct and exchanged trunk endpoints moved 16,001/19,928 and 15,893/19,880 jointly changed coordinates in the same direction (80.3% and 79.9%). The half-difference update moved in the opposite direction from local exchanged credit on 56.5% and 57.3% of jointly changed coordinates. These are signed differences from the original weights after fitting, rather than measurements of single-step angle. [Endpoint directions](evidence/fit/endpoint-directions.jsonl)

## Checks run at the head

The complete native-vector library suite passed (128 tests with the S22 repair integrated), as did the standalone S23 release tests (13 passing invocations, including shared fixtures), formatting and the native-space contract. The roster check validated all 320 candidate rows and matched control positions before scoring. The fit audit reconstructed 224 exposure records and verified all 14 serialized parameter endpoints against the original and their step chains. Frozen accounts for 32 of those exposures with no optimizer call. The two native baseline runs supplied 384 active replies, and the trained endpoints supplied 672. Independent ordinary-client checks reproduced all **1,056/1,056** prompt token sequences, generated token IDs, output bytes and stops. These totals count repeated inputs across artifacts. The separate 256-row historical reproduction used its original scoring protocol. Model and tokenizer hashes matched their original pins after the study. The M1 workstation fit took 102.67 seconds, with zero rental charges. [Baseline client receipts](evidence/ordinary-client) · [Trained client receipt](evidence/ordinary-client/trained/summary.json) · [Reproduction](REPRODUCE.md)

## Skills used

[codex] used the project's native-space cycle to check typed integer state, shared training and serving operators, serializable weight identity and stepwise read/cursor agreement. Two independent pre-run reviews accepted the registered fit at commit `dfa9427fa14429c84ac3ea35f5a6e17eefa43602` after repairs made zero credit exercise the active trunk mask, compared each native read cache in full and bound the parameter-chain receipts to their serialized endpoints. S23 used the owner's D84 workstation research program. All new scoring used TRAIN or DEV.

## Still open

The next discriminating mechanism would write the actor identity into memory with its associated value from the incoming tokens themselves and preserve or recover the requested actor at the answer boundary. It would need to retain the existing late job/home read. Test whether exchanging the two names alone reverses both source preferences and both complete answers, including an order reversal. The present experiment cannot distinguish all possible implementations, establish behavior on new language, or qualify a milestone. A new fit calls for its own registration and fresh examples.

## Plain summary

Geometry already lets the question change which fact the model reads. In the two-person passages the model often loses track of whose fact it needs. Training made the facts easier to copy and the individual answers more frequent. Asking both questions about the same passage exposed the persisting failure to bind each person to their own value.
