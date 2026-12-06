# claude-527 report — KILL: word codes counted from the training stream do not carry M2's paraphrases [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No model was trained, no sealed panel was read, $0 (Wick CPU, 30 s and 40 s for the two recorded runs).

Verdict by the rule recorded before the run: **KILL of counted codes as the feature source.** On reworded questions among 8 stored facts, both counted codes are under 50% on cell C3 (31.1% and 33.0%; chance 12.5%; bar to admit 95% among 36).

## Negatives first
1. **Recorded result (36 attributes never used in development, 3 seeds, 6,000 elections per cell, core-word score, clean cells).**

| code | k = 8: C2 | k = 8: C3 | k = 36: C2 | k = 36: C3 | T1: J over overdispersion (need 4.3) |
|---|---|---|---|---|---|
| K0 random per word (only repeated words match) | 11.5% | 10.0% | 3.8% | 2.3% | 0.14 |
| K3 character trigrams | 14.7% | 13.4% | 5.9% | 3.6% | 0.03 |
| K2 counted, centred | **50.8%** | **31.1%** | 30.3% | 17.5% | 0.78 |
| K2w counted, positive excess | **53.6%** | **33.0%** | 34.9% | 18.8% | 0.82 (not used, see 4) |
| K2 on the shuffled stream | 11.0% | 10.5% | 1.7% | 3.0% | -0.17 |
| chance | 12.5% | 12.5% | 2.8% | 2.8% | 0 |

C2: question and fact use different nouns for the same thing ("Which breakfast spot do I have?" against "my coffee stop is"). C3: at least one side says it without the noun ("Who looks after my health?" against "my physician is"). C1 (a shared word) is 98 to 99% for every code.
   Bootstrap over the 36 attributes (2,000 resamples), k = 8: K2 C2 43.1 to 58.8%, C3 25.2 to 36.9%; K2w C2 45.6 to 61.8%, C3 26.2 to 39.7%. Per attribute on C3 at k = 8, K2: none of 36 at 80% or more, 10 at 20% or less.
2. **The signal is real and far too small.** The shuffled stream returns K2 to chance, and readers that never see the question sit at chance, so the 31 to 54% is paraphrase information from word neighbourhoods. It is 4 to 5 times chance at k = 8 and about a third of what a read needs. T1 says the same: 0.78 against 4.3.
3. **Development run 1 was uninformative and its design was wrong.** I ordered token units without checking the tokenizer: it has 4,096 sub-word tokens, so "yacht" is several pieces. Exact repeats scored 50% and every code scored the same. The unit was changed to words (amendment 1). In a model a word code would still have to be composed from pieces; that step is untested.
4. **K2w's T1 number is contaminated** (found on the development set, recorded in amendment 2): on a shuffled stream it kept 240/528 positive margins against K0's 147/528. Its election rates are reported; its T1 number is not used.
5. **My predictions.** K2 and K2w at k = 8: C2 50 to 70% (hit), C3 40 to 60% (missed low); at k = 36: C2 25 to 50% (hit), C3 20 to 40% (missed low). The development attributes (first 12, mostly the older, commoner ones) scored higher than the recorded ones: 61 to 63% and 49 to 50% at k = 8.
6. **Not done.** No margin-trained code (the ORDER allows one follow-up). No reference with count vectors from a much larger corpus, so "counting cannot" and "74M words is too little" are not separated. No fresh-context review of this REPORT yet. The recorded outputs are on Wick, not in the repository (hashes below).
7. **Limits.** 48 templated attributes, not open language. Values and sentence ends are given. One development sweep chose the window (8 words). Elections where a stored distractor shares a word with the question are reported apart (K2 at k = 8: 48.4% and 25.3%).

## What this establishes
- Lexical overlap is solved by any code (98 to 99%). Spelling alone (K3) only helps inflections (settle, settled: 99%).
- Neighbour counts over the 250M-token training stream (73.7M words, 956,270 distinct) give word codes that place a reworded question nearest its fact about half the time for noun synonyms and a third of the time for verb paraphrases, among 8 candidates. Wider windows help (1 word: 31%; 8 words: 61 to 63% on the development set), which says the signal is topical.
- By READ-MATH Prop 2.2 the three sources of paraphrase evidence are pairing, distribution and sub-word form. Distribution at this corpus size and sub-word form are now measured and both fail the bar. What is left is pairing: codes trained by a margin on text that pairs a question with its answer sentence.

## Evidence
Wick `~/work/claude/c527/`: `rec1.jsonl` sha256 4e13867d…cf3342f, `rec1.stderr` eed0c0bd…, `rec1-shuf.jsonl` 335376d8…, `rec1-shuf.stderr` 2116497c…; development `dev1*`, `dev2*`, `dev3-*`. Tool head bb31c46b, binary sha256 6f28e415…. Tokenizer a9fb13f7…, stream `S250.tokens.u16` afaf9181…. Recorded run started 19:22:42Z, after amendment 2 was committed (19:22:21Z, local; pushed later at a steward's request to spare CI).

## Decision for the program
- Counted codes are closed as the feature source for the read. No variant (other windows, weights, sizes) is ordered.
- The ORDER's stated consequence: the remaining softmax-free source is a margin-trained code on paired text at corpus scale (Wieting 2016, Norouzi 2012 form). That is corpus training of a small component and meets the standing rule "no corpus training until a read passes". Put to the owner as a decision.
- If that also fails this same census, the report will say that a softmax-free read cannot answer reworded questions with any feature source we know how to build, and M2 as defined is out of reach for this design.

## Lessons
- Check the unit (tokenizer vocabulary) before ordering a census on it.
- Apply the cell definition to every distractor, and bootstrap over attributes, not elections.
