# claude-531 AMENDMENTS

## Amendment 1 (6 Dec 2026, 22:20Z): the recall run read against its bar; the main arm becomes prompt rows

### The recall run (22:03Z, 16 s, Wick CPU; recall.txt sha256 95e07b84…)

By the reading fixed in the ORDER, arm turn+D:

| Prompt | Reading | Why |
|---|---|---|
| 01 hello | COPY FAILED | nearest stored turn `Hello!` is followed by `Hello! How can I assist you today?`; the reply still opens with the LaTeX box |
| 02 arith | DATA | no card answers 2 + 2 (nearest: 0.1+0.2, 4+4) |
| 03 qa | COPY FAILED | nearest stored record ends `The capital of France is **Paris**.`; the reply is `**Answer: **:` and a loop |
| 06 rust | DATA | no card holds a Rust function that adds two numbers |
| 07 story | COPY FAILED | nearest stored record is a dog story; the reply copies it (`Lily was six years old…`) but inside the LaTeX box opening |

ANSWERED 0 of 5. The bar (3 of 5) is missed. The turn read itself put a record that answers the prompt first in 3 of 5.

Arm turn+ED answered one: `\nAssistant: The capital of France is **Paris**.` and stopped with the end token, the first reply in this line of work that answers its prompt and stops. It counts for nothing here: ED uses exact matching, and the answer is a replay of a stored record.

Told-fact prompts: `azure orchard` appears in no turn+D or turn+ED reply (it did in claude-530 arm D on prompt 05). Predictions: ED 2 of 5 (was 1), D 1 of 5 (was 0), at least 2 DATA (2), no end token (one), told facts worse (yes).

### Ruling

Coordinator, 22:07Z: fetching stored exchanges and replaying them is retrieval, not a language model, and may be the dropped D92/D93 reader line; it cannot answer what is not stored; keep it as a diagnostic only and fix gap 1 in the model itself. I agree. The recall arms stay in the tool as a diagnostic and are not counted toward any bar. The planned recount of constants with fetched records is dropped.

What the diagnostic showed and the main arm uses: the stored text does hold everyday exchanges (516,861 records open with a user turn and end with the end token), and what breaks the reply is the model's own opening, which the prompt cannot reach.

### Main arm: prompt rows (subcommand `prompt-rows`, 15 tests)

The prediction gets a path from the prompt inside the model. One counted row per (prompt token, reply position bin): how often each token followed, at that position bin, in replies to prompts holding that token. Eight bins (0, 1, 2-3, 4-7, 8-15, 16-31, 32-63, 64+). At each reply step the rows of the prompt's distinct tokens are averaged with the counted integer weights of the ORDER (floor log2 of turns over turns holding the token) and mixed into the model's distribution at the mass level: mass' = ((512 − g)·model + g·rows)/512, one g per bin, picked from the 67-value grid by bits on half of the held-out records. The decoder emits the largest mixed mass. Arm P+D adds the copy read with the claude-530 constants.

Rows are addressed by token identity, as the model's own rows are; counts, no gradient, no softmax, no matmul. Every 250th stored record is held out of the counts. It is a count over the training text, minutes on CPU; the model's weights are frozen.

Bars, fixed now:

1. **The prompt reaches the prediction** if, on the scoring half of the held-out records, reply-token bits with prompt rows are at least 2% below the model's (my threshold).
2. **Replies:** ANSWERED = the P+D reply answers the prompt, by my reading. Gap 1 is closed at 3 of 5 on prompts 01, 02, 03, 06, 07.

Predictions: bits 4% to 10% lower overall, most of it in bins 0 and 1; at least 6 of 8 replies no longer open with the LaTeX box; ANSWERED 1 of 5; replies drift off the subject after about ten tokens; at most 2 of 8 stop with the end token.

Limits: a bag of prompt tokens has no order, so `dog bites man` and `man bites dog` give the same rows. The copy-read constants were counted without prompt rows. One read of eight prompts.

## Amendment 2 (6 Dec 2026, 22:35Z): prompt rows mixed linearly missed both bars; the same rows as a gate

### The linear run (22:11Z, 20 s; prompt-rows.txt sha256 129ac6be…)

Failures first.

- **Bar 1 missed.** Held-out reply bits: model 839,877,882, with prompt rows 839,154,124, which is 0.09% lower against a bar of 2%. Only the first reply token gains (bin 0: 4,246,691 to 3,589,226, 15.5% lower, weight 496 of 512). From the fourth token on the counted weight is 0 or 8: the rows carry nothing a linear mix can use. Top choice right on 1,530 sampled targets: 623 to 629.
- **Bar 2 missed: 0 of 5 ANSWERED.** Arm P gives the same reply for seven of eight prompts (the LaTeX box again). Prompt 01 opens `Here is a comprehensive, authorities.` and then loops. No reply stops. Predictions: bits 4 to 10% lower (0.09%, wrong by fifty times), at least 6 of 8 without the LaTeX opening (1 of 8), ANSWERED 1 of 5 (0).
- Tool limit found in the output: with the turn cut at 64 tokens only 477 of about 2,067 held-out records had a reply, so the counts covered about a quarter of the store. The default is now 256.
- The header's "counted in 0 s" was a whole-second timer; it now prints milliseconds and the number of records counted.

### Why, and what changes

A linear mix adds a wide distribution (the mean of what follows prompts holding each token) to a narrow one (the model's choice among continuations of the last four tokens). The wide one can never pick among the narrow one's candidates; it can only take mass away. That is arithmetic, not a finding about the rows. Evidence of this kind combines by multiplying: the rows should say, of each candidate, how much more often it follows this kind of prompt than any prompt.

**The gate.** lift(u, b, y) = (count(u,b,y) + 16·p0(b,y)) / ((count(u,b) + 16)·p0(b,y)), p0 the bin's share of y over all prompts, capped at 64, one where y was never seen in the bin. The bag's lift is the weighted mean of its tokens' lifts (same counted weights). Gated mass = model mass × ((512 − a) + a·lift)/512, divided by the sum of gated masses; a per bin from nine values (0, 64, … 512), picked by bits on half of the held-out records. No exponential and no logarithm: non-negative scores divided by their sum, as the model's own head does (`scores_64_to_q24_probs`). Arms: model, G, G+D (copy read on the gated masses, claude-530 constants).

Bars unchanged: (1) held-out reply bits at least 2% below the model's on the scoring half; (2) ANSWERED by G+D on at least 3 of prompts 01, 02, 03, 06, 07.

Predictions: bits 3% to 8% lower; top choice right up by 2 points or more; at least 5 of 8 replies without the LaTeX opening; ANSWERED 1 of 5; replies are on the subject but wander.

If bar 1 is missed again, a bag of prompt tokens does not carry the reply in any combination I can count, and I will say that the prompt must reach the prediction through a state that keeps order, which the layers as built do not provide (claude-522).

## Amendment 3 (6 Dec 2026, 22:45Z): the gate run read against the bars

Run 22:16Z, 47 s, Wick CPU; gate.txt sha256 a3345348…; rows counted on 320,693 records (3,092,189,690 pairs) in 4.5 s; 1,270 held-out records with a reply.

Failures first.

- **Bar 2 missed: 0 of 5 ANSWERED, 0 of 8 with the told prompts.** No reply contains `Paris` or `azure orchard`. All 24 replies run to the cap. Replies with the gate: `[` and 45 spaces (01); `**Short answer:** **` followed by Arabic letters (03, 04); `## 1. **Compare **project/` and box-drawing characters (05, c1); `**“I’m not a whole. **SCENE 4 — Reality (Voiceover` (07); LaTeX again (02, 06). The told fact that arm D copied in claude-530 (prompt 05) is lost with the gate.
- Top choice right moved 44.69% to 45.17% (55,822 to 56,412 of 124,896), 0.47 points against a prediction of 2 or more.
- The highest-lift tokens are often names and story words (`Lily`, `Sarah`, `Jake` for `What is 2 + 2?`): the bag is made of word pieces (`Fr`, `ance`, `cap`, `ital`), and pieces are shared by unrelated words.

**Bar 1 met.** Held-out reply bits: model 1,944,970,924, gated 1,893,439,669, 2.65% lower (bar 2%; predicted 3 to 8%). Every bin gains: bin 0 11.6%, bin 1 19.8%, bins 2-3 10.4%, 4-7 8.1%, 8-15 5.5%, 16-31 3.9%, 32-63 2.8%, 64+ 2.0%. Every bin picked full strength (a = 512). 6 of 8 gated replies no longer open with the LaTeX box (predicted at least 5).

### What the three runs rule out

| Fix | Where it acts | Score effect | Everyday prompts answered |
|---|---|---|---|
| copy read (claude-530) | output masses | 18.4% fewer bits on text | 0 of 8 |
| prompt rows, linear | output masses | 0.09% | 0 of 8 |
| prompt rows, gate | output masses | 2.65% | 0 of 8 |
| stored exchange replayed (diagnostic, exact match) | output masses | not scored | 1 of 8, a replay |

Each fix changes the masses after the model has computed them. None changes what the model computes them from, which is the last four tokens. The scores improve and the replies do not, so the scores are not measuring what is missing. What is missing is a state that carries, in order, what was asked and what has been said so far, and that the prediction is computed from. The model has no such state with zero layers, and six layers as built do not supply one (claude-522). Gap 1 is therefore not closed by any counted side signal tried here, and I do not expect another of that kind to close it.

## Amendment 4 (6 Dec 2026, 23:00Z): the read feeding the state, tested first on the model that already has it

Coordinator ruling 22:21Z: try the read feeding the state; if replies still answer 0 of 8, write up plainly that this trunk cannot chat; no more output-side variants.

Two facts found before building anything.

- In the zero-layer model the head is the only thing after the state, so a read value added to the state just before the head shifts output scores. That is the gate of amendment 2 by another name. A read can change what is computed only if layers sit after it.
- A model with a read feeding the state through layers already exists and is trained: claude-488 `s300` (ten layers, causal integer sparsemax attention at layers 2, 4, 6 and 8, 512-token context, 300M tokens of the same corpus, sha256 `644652e6…`). Its report: the attention picks stayed where an untrained model's are (900 to 909 per mille at least 8 back), and the last position separates job from home at 624 per mille against a bar of 800. Its eight everyday replies were never decoded.

Test, no training, Wick CPU, minutes: decode the eight prompts of codex-4427 with `s300` through the client built from its pinned tree, greedy, 48 new tokens, verbatim. Beside it, for each prompt, where the attention picks of the last position land (share inside the user turn).

Reading, fixed now.

- **3 of 5 or more ANSWERED (01, 02, 03, 06, 07):** a read feeding the state closes gap 1; the working model is that trunk and the next step is its training, asked of Casey.
- **1 or 2 ANSWERED, or replies on the prompt's topic that fail:** the state carries the prompt partly. One follow-up is earned: the claude-529 hinge-trained read (61.4% copy rate, selective) as the pick rule in place of the sparsemax picks that never became selective. It needs trunk training, so it goes to Casey as a choice, not a run.
- **0 of 5, replies not about the prompt:** the kill. The read feeding the state, as built and trained on 300M tokens, does not chat either. I write that this trunk cannot chat as built, and name the one path not tried (the selective read as pick rule, trained) with its cost, for Casey to take or drop.

Prediction: 0 of 5; replies differ by prompt and are fluent for a clause or two (held-out top choice 313 per mille); no reply ends itself.

## Amendment 5 (6 Dec 2026, 23:20Z): the `s300` decode read against amendment 4. The kill applies.

Run 22:27Z, 13 s on Wick CPU, no training. Replies verbatim with token ids: [evidence/s300-replies.md](evidence/s300-replies.md).

- **0 of 5 ANSWERED, 0 of 8 with the told prompts.** No reply contains `Paris`, `4` as the answer, or `azure orchard`. No reply is about its prompt.
- **7 of 8 replies loop inside 48 tokens** (`**Definition**` four times for the France question; `— 1` nine times for the sum). All eight stop at the cap; none ends itself.
- The replies differ by prompt (my prediction held) and are not fluent even for a clause (my prediction of a fluent clause or two was wrong).
- Not measured: where the last position's picks land per prompt. No existing subcommand reports it and I wrote none.

By the reading fixed in amendment 4 this is the third branch. A read that feeds the state through layers, as built in claude-485 and trained on 300M tokens in claude-488, does not chat either.

### What this does and does not show

It shows that no model this project has built answers an everyday prompt, on either line: rows with zero layers (Z22), rows with six layers (X22), rows with any output-side read or gate (claude-530, this unit), and the ten-layer attention trunk (`s300`).

It does not separate three causes for `s300`, and I name them so the kill is not read as more than it is:

1. The attention never became selective (claude-488: picks as far back as an untrained model's). The read in the state was present but not working.
2. Size and budget: `s300` is a 20.6 MB model trained on 300M tokens. Its held-out top choice is right 313 per mille of the time.
3. Decoding: greedy with no repetition control loops on any weak model.

The one path not tried is cause 1: the hinge-trained read of claude-529 (selective, 61.4% copy rate, trained in minutes on CPU) as the pick rule inside the trunk, with the layers trained to use what it fetches. It cannot be tested without training a trunk, which the standing rule forbids until a mechanism is shown working in the model. That is a circle only Casey can break, so it goes to Casey as a choice.

## Amendment 6 (6 Dec 2026): corrections from the fresh-context review

1. **The times in the headings of amendments 1 to 5 are wrong.** They are my own notes and run 10 to 35 minutes ahead of the real clock. The commit times (UTC) are the record: amendment 1 `cccad8723` 22:10:31, linear run 22:11; amendment 2 `8cb1e0a76` 22:16:07, gate run sent after the push and started in the same minute (47 s); amendment 4 `e85cfac50` 22:25:02, `s300` run 22:27:27; amendment 3 22:21:10; amendment 5 22:30:37. Each bar was committed before its run. For the gate the margin is under a minute and rests on the order push, then send.
2. **Loops.** "7 of 8 replies loop" in amendment 5 was not defined. All eight replies repeat a span of token ids inside 48 tokens (01 repeats `**Confirmed**` under 1. and 2.; 05 repeats `**Current + 1`).
3. **Which branch of amendment 4.** The reply to `What is 2 + 2?` begins ` The 2` and then repeats `— 1`. I read that as one token of the prompt echoed, not a reply on the prompt's topic, and applied the third branch. A stricter reader could place that one prompt in the middle branch. The middle branch and the third branch name the same follow-up (the claude-529 read as the pick rule, a choice for Casey), so the next step does not depend on the reading.
4. **Cost of the path not tried**, which amendment 4 required and amendment 5 left out: about two days to wire the read into the trainer, then one run of the size of claude-488's (18 h 18 min on Wick's GPU, $0).
5. **"No model this project has built"** in amendment 5 covers only the models named there and in the units cited.
6. **"Held-out"** in amendments 1 to 3 means held out of the row counts. The records are from the stream Z22 was trained on.
