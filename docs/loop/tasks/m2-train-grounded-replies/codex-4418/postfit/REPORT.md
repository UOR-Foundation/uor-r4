# 4418 post-fit fixed-rival constraint census

This is a host-only diagnostic over the four already-opened 670-row teacher
receipts. It performs no model call, forward evaluation, fit, or prediction. It
uses deterministic integer arithmetic over the recorded four native writer-word
addresses and frozen Q48 priors.

For a recorded gold ID `g`, recorded strongest rival `r`, address-count
difference `d`, native writer words `w`, and `U = 2^32`, the registered strict
teacher condition is

`prior(g) + U d_g*w > prior(r) + U d_r*w`, equivalently
`(d_g-d_r)*w >= floor((prior(r)-prior(g))/U)+1`.

An exact opposite pair `d` and `-d` is therefore refused by every assignment of
shared words exactly when its two integer lower bounds sum to more than zero.
The program checks this condition only within an arm because the four arms have
independent fitted words.

## Result

- 2,680/2,680 rows parsed and passed strict schema, 4-bank global-address,
  distinct eligible rival, source identity, recorded score/winner, gold-rank,
  and lower-original-ID tie-policy checks.
- Each arm contains 670 rows, 36 opening rows, and 36 EOS rows.
- Distinct signed address vectors were 652, 643, 653, and 644 for
  `441600-exposed`, `441600-masked`, `441601-exposed`, and `441601-masked`.
- No zero vector occurred. No row was intrinsically refused by a zero vector
  with a positive strict lower bound.
- Exactly one exact opposite-vector pair occurred, in `441600-exposed`; it is
  compatible, with lower bounds -12,363 and 3,709 (sum -8,654). It is neither
  an opening nor EOS pair. The other arms contain no exact opposite pair.
- Consequently this bounded search found 0 incompatible opposite pairs and 0
  implicated rows, including 0 opening and 0 EOS pairs.

Across all four arms, 1,384 rows had a prior-correct frozen token: 1,128 were
preserved and 256 were lost after fit. Of 1,296 prior-wrong rows, 28 became
correct and 1,268 remained wrong. Among openings, 3/144 prior-wrong rows became
correct and 141 remained wrong; no opening was prior-correct. Among EOS rows,
1/144 prior-wrong rows became correct and 143 remained wrong; no EOS row was
prior-correct.

## Interpretation boundary

The census does **not** establish feasibility. It examines only the recorded
post-fit strongest rival for each teacher row and only the special exact
opposite-vector certificate. It does not solve the complete integer inequality
system, enumerate all 4,095 rival IDs, prove i16 capacity, or show that another
competitor would not win. Conversely, an incompatible pair here would be a
valid representational obstruction for those two recorded inequalities,
independent of optimizer behavior. No such certificate was found.

The executable has synthetic positive and refusal controls for the exact
opposite-margin law, a zero-vector control, and separate strict-training versus
lower-ID prediction-tie threshold controls. The JSON result retains the exact
compatible opposite pair, its prior masses, bounds, IDs, turns, rows, and
nonzero signed word coordinates.

## Short multirow cancellation extension

A separate replay exhaustively enumerated positive unit-coefficient exact
zero-sum cancellations among three and four **distinct** rows within each arm.
For three rows it tests `d1 + d2 + d3 = 0`; for four rows it tests
`d1 + d2 + d3 + d4 = 0`, canonicalizing the three possible pair partitions.
Such a cancellation is an incompatibility certificate exactly when the
corresponding strict integer lower bounds have positive sum.

No three-row or four-row exact cancellation exists in any of the four arms, so
there is no incompatible certificate in this bounded family. The exhaustive
host replay took 1.07 seconds and used 141,328 KiB peak resident memory on
Wick. Synthetic tests include incompatible three- and four-row cancellations
and matched nonpositive refusal controls.

This extension is not a general Farkas-certificate or integer-feasibility
search. It excludes repeated use of a row, coefficients other than positive
unit coefficients, arity above four, cross-arm combinations, unrecorded
rivals, and bounded-word capacity. Its absence therefore cannot establish
feasibility.

## Exact i16-box extension

A final bounded search asks whether a nonnegative unit-coefficient combination
is impossible because the writer words are restricted to signed i16. For a
summed contrast `D`, its exact maximum over `w in [-32768,32767]^256` is the
sum of `D[j]*32767` for nonnegative coordinates and `D[j]*-32768` for negative
coordinates. A combination is therefore certified impossible when its summed
strict lower bound exceeds that exact box maximum.

Within every arm, the replay exhaustively checked all 670 singles and all
224,115 distinct pairs. It also selected the 64 rows with the largest positive
strict bounds and exhaustively checked their 41,664 triples and 635,376 quads.
No checked combination exceeded its exact i16-box maximum.

The strongest checked combination in `441600-exposed` is the already recorded
opposite pair at rows 354 and 582: its contrast cancels to zero, its box maximum
is zero, and its lower sum/excess is -8,654. The closest cases in the remaining
arms have excesses -41,767 (`441600-masked`) and -61,826 for both `441601`
arms. The full replay took 2.56 seconds and 141,536 KiB peak resident memory.

Synthetic controls prove a nonzero summed contrast whose lower bound exceeds
the exact i16 maximum and a matched nonpositive refusal; they also verify the
asymmetric negative endpoint. The triple/quad selection is deliberately
limited: combinations involving a row outside the top 64 positive bounds,
negative coefficients, coefficient multiplicities, or more than four rows are
not covered. No general feasibility conclusion follows.

