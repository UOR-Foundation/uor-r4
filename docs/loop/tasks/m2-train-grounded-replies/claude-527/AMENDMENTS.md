# claude-527 amendments [claude]

The ORDER is at its size cap, so amendments are recorded here. Each replaces the ORDER's text where they differ. No recorded attribute (12 to 47) had been run when any of these was committed.

## Amendment 1 (6 Dec, about 20:50Z): the unit is the word; red-team fixes

**Development run 1 (attributes 0 to 11, tool head 11a49d05, Wick, 3 s).** Recorded as a negative. The project tokenizer has 4,096 sub-word tokens, so a noun such as "yacht" is several pieces shared with unrelated words. With token units the instrument could not tell the codes apart: at k = 8, K0 / K2 / K2w / K3 scored C1 50.2 / 55.2 / 55.4 / 58.3%, C2 5.2 / 5.1 / 4.9 / 8.1%, C3 11.2 / 10.6 / 12.5 / 5.5%; the shuffled stream gave K2 52.1 / 6.8 / 10.8%. C1 at 50% for exact repeats and C2 under 1/k show the score was decided by shared pieces and frame words, not by the codes. T1 gave J/overdispersion near 1 for every code including K0. Outputs: Wick `~/work/claude/c527/dev1*.jsonl` (sha256 84b1cafa…, 4ca298de…).

**Fresh-context red team of the ORDER and tool: "run after fixes", 8 findings.** All applied:
1. **Unit.** A word is a run of letters, digits and apostrophes in the decoded stream, lowercased. Wordings are sets of words. Neighbour counts are over the 4 words on each side; the 256 most frequent words are not counted as neighbours. In a model a word code would have to be composed from token pieces; that step is not tested here and is a stated limit.
2. **Word sets.** "all": words used by the wordings of fewer than half of the 48 attributes. "core": words used by fewer than four attributes (drops frame words such as remember, record, tell, please). The gated score uses core words; the score on "all" is reported beside it. A draw whose ask or gold statement has no core word is left out and counted.
3. **Cells.** C1: gold pair shares a word of "all". S: shares none but two words agree in their first four letters (settle, settled); reported, not gated. C2: neither, both noun-frame wordings. C3: neither, at least one other wording. An election in which any stored distractor shares a word or stem with the ask goes to C1d, C2d, C3d or Sd: reported, not gated.
4. **Codes.** K2: counts minus the count expected from word frequencies (exactly, including neighbours never seen). K2w: the positive part of that excess over the square root of the expected count. Both: scaled to unit length, the mean over counted target words subtracted, then the sign. A word with fewer than 16 counted neighbours keeps its K0 code; the number is reported.
5. **Controls.** For each code a reader that never sees the ask (statement score summed over all asks of the pool) and a reader that picks the statement with the most core words, per cell. Planted defect now covers both counted codes: on the shuffled stream K2 and K2w must be within 10 points of K0 on C2 and C3.
6. **Statistical unit.** Rates are also written per attribute. ADMIT needs, beside the ORDER's 95% pooled at k = 36 on C2 and C3: a lower 2.5% bound of at least 90% from 2,000 bootstrap resamples of the 36 attributes (seed 527), and J/overdispersion at least 4.3 and above both K0's and the shuffled stream's.
7. **T1.** Weights are fit on even-position wordings of the 27 fit attributes and tested on odd-position wordings of the 9 test attributes, so test frames and attributes are both unseen. Pairs that share a word or stem are dropped on both the same-attribute and the different-attribute side. Bundles are over core words.
8. **Small cells.** A gated cell with fewer than 200 elections for a seed and k is not scored and its count is written; the run does not stop.

KILL is unchanged in form and is read on the core score, clean cells: K2 and K2w both under 50% on C2 or C3 at k = 8.

Predictions [mine, unchanged in kind, restated for word units before any word-unit run]: K0 C1 above 95%, C2 and C3 near 1/k; K3 above K0 by under 15 points; K2 and K2w at k = 36: C2 40 to 70%, C3 30 to 60%.
