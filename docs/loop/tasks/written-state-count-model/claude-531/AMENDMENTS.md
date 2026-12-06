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
