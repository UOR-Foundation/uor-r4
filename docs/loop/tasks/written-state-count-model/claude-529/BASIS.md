# claude-529 BASIS [claude]

## 1. The mixture is a probability distribution
Let P be the base model's distribution over the next token given the context, c the token a read proposes, and l in [0, 1) a number computed from the context alone (never from the true token). Then Q(y) = (1 - l) P(y) + l [y = c] is non-negative and sums to (1 - l) + l = 1. The tool only needs Q at the true token y: (1 - l) P(y) + l [c = y], which is what `mix_mass` computes on the Q48 grid (rounded down, floor 1). The bucket of a target is a function of the match length and the distance of the matched token, the read's best score and its lead, and of which half of the records the target is in; none reads y. The constants are fitted on the other half of the records, so no target's own outcome sets its weight.

## 2. What the choice of l does
In a bucket with n targets, h of them hits, the bits saved are the sum over hits of log2(((1 - l) p + l) / p) plus (n - h) log2(1 - l). The second term is the price of every miss. For p small the optimum is close to l = h / n (the hit rate), which is what the unit test `weights_follow_hit_rate` checks. The grid has 67 values (k/64 for k < 64, then 127/128, 255/256, 511/512). l = 0 is always in the grid, so on the fitting half a bucket never loses; on the other half it can lose by sampling noise only.

## 3. Bound
If the true token is anywhere in the window, a perfect read with a perfect gate gives it mass one; otherwise the base mass stands. The tool prints this as `bound`. It is not reachable (a perfect gate knows the answer) and is used only as the denominator for "share of what a copy read could give".

## 4. What the mix cannot do
It does not see P(c). Where the base already gives the vote high mass, a better mix would spend less. So the gains measured here are a lower estimate of what the same votes would give inside a model that can see both.

## 5. Published basis
- Kuhn and De Mori, "A cache-based natural language model for speech recognition", IEEE PAMI 1990: an n-gram model interpolated with counts of recently seen words lowers perplexity.
- Cleary and Witten, "Data compression using adaptive coding and partial string matching", 1984 (PPM): predict from the longest earlier match of the current context. Arm E is this idea with one vote.
- Grave, Joulin and Usunier, "Improving neural language models with a continuous cache", ICLR 2017: the stored state of earlier positions is scored against the current state and the next tokens of the best matches are mixed in. Their scores go through a softmax; here the election is top-1 by integer dot and the weight is a counted constant.
- READ-MATH Prop 5.1: with a top-1 election the usable training signal is the margin, so D is trained by a hinge.

## 6. Why the read is tested outside a model first
The trainer is CUDA-only and a build costs a day and pod money. If exact or trained copy votes, mixed by counted weights, do not carry the rows model past the three-token table on these tapes, building the read into the trainer has no measured basis. If they do, the build has a number to reproduce.

## 7. Fairness between the arms (from the red team, before any run)
- ED has 320 buckets and can use D's score only to gate E's vote. So "ED beats E" does not show that training helped. The bar therefore also asks ED with the trained read to beat ED with the untrained read (D0).
- E's weights depend on match length and distance (30 buckets), D's on score and lead (65). The asymmetry is small next to the bars but is stated.
- Training uses candidates up to 4,096 back, the window the bars are read at.
- Test `true_token_never_reaches_a_vote`: changing the token at position t leaves every feature of targets up to t unchanged; it fails when candidate j = t is let in.
