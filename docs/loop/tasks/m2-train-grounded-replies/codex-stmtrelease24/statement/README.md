# Wick declaration reader

The primary Wick root is
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-stmtrelease/statement`.
The experiment changes the declaration intervals offered to the fixed fact writer.
The predecessor reader receives the same prompt JSON line and supplies the
requested role, question evidence, and protocol-2 user and assistant ranges.
The adapter returns the predecessor's role and question evidence verbatim.

## Candidate

The reader examines period-terminated user sentences before the selected
question. It proposes original token boundaries before words and compares the
prefix at those boundaries with the synthetic witness heads in
[`support.json`](support.json). That file was written before held panel access
and contains 33 job heads, 37 home heads, and separate denial and
interrogative cues. It contains no value spans or replies.

The whole-prefix BPE distance reuses the saved reader's `Routes::apart`
prime-divisor distance. The ordered distance groups the same BPE IDs into
ASCII-case-normalized word lanes. Insertion and deletion each cost one
lane. Replacement costs two. A witness needs an exact terminal head word,
at least three ordered shared lanes, at least one matching role-exclusive
word from the witness groups, at most two lane edits, and at most 16 prime
factors outside the common divisor. Distinct role/cut pairs tied on ordered
distance and shared lanes abstain. The suffix candidate contains up to
16 value IDs and the original period. Every output address belongs to the
original tape. The reader forwards no generated IDs or replacement text.

The terminal question token, predecessor question range, and finite
denial or interrogative witnesses withhold nonaffirmative sources. The
denial scan covers the whole sentence. A matching cue inside a literal
name can therefore suppress that name. This bounded reader supports a
value ending at a physical period, and can miss sources stated with other
structures or with no near witness. Multiple affirmative intervals for
one role abstain for that role, even when their first value tokens agree.
Each traced sentence records its polarity, nearest interval, competing
interval when present, witness, and both integer distances.

## Earlier failures and finite verification

The first calibration ranked raw BPE prefix distance alone. It tied
before and after a preposition on a new home declaration, and projected
part of the job head into the value on another. Those traces and original
binary remain in Wick `pilot-v1`, sealed by `PILOT-V1.sha256`. The later
finite graders also caught two test-predicate defects. The shared value
word had two BPE IDs, and jq on Wick treated offset slices of one source
array of the same length as equal in that predicate. The final test
checks the individual token IDs at the three known offsets.

- On all 11 finite tapes, requested role, question evidence, and both
  user/assistant range arrays equaled the predecessor. Reader outputs
  replayed byte-identically.
- Both synthetic paraphrases placed complete source intervals. The home
  value occupied `[13,18]` at ordered/BPE distances `[1,3]`. The job
  occupied `[33,38]` at distances `[1,5]`. The frozen writer read each
  interval through its period and reached EOS.
- Both denied statements, both matched questions, the absent source,
  the neutral sentence, and two same-role rival tapes withheld the
  requested interval. The writer abstained on all eight controls.
- With the native home role held fixed and the job interval supplied,
  the writer read a different physical source. Both reads started with
  BPE IDs `451,566`. The third ID changed from `695` to `2537`.
  The wrong-source reply reached the cap.
- A retained multi-turn history kept its two original declaration
  intervals. The writer read the requested home value through period
  and reached the cap afterward.

## Replay

From the primary Wick root, verify `sha256sum -c CANDIDATE.sha256`.
The seal binds the Rust code, lockfile, support, predecessor binaries,
the dependency source, and the finite proof. Its detached digest is
`61eecfa154e569829114544ac2cdbdb4b95b29c21d9f5e779eedc157c1ceac99`.
The executable is
`d0098c264e4eb244d30bb47922e03de76991c12ac6abd482ae79166f3843c153`.
A clean target rebuild with Rust 1.97.1 and
`cargo build --release --offline --locked` reproduced those binary bytes.
The lockfile's two path dependencies refer to the pinned Wick source in
`20261124-codex-factbind/reader/src`.

```sh
bash finite-wick.sh . ./new-finite-replay
export UOR_FACT_READER="$(pwd)/bin/native-statement-reader"
../../20261124-codex-factbind/writer/target/release/factbind-batch "$d11" ii "$blind"
```

`finite-v4` contains the fixed-reader, fixed-writer and wrong-source raw
receipts and checks. Its blind inputs are stock CLI prompt tapes from the
finite fixture and two retained prior captures. The surrounding research
run handles the independently captured fresh panel.

## Exact-witness sensitivity

The separate Wick executable in `sensitivity/bin/native-statement-reader`
omits every prospective affirmative support witness with either zero ordered
word distance or zero raw BPE prime-divisor distance. The policy applies
to every potential cut in every sentence. All remaining comparisons,
polarity gates, original projection, role process, and writer use the same
code. The trace lists omitted witnesses in `masked_exact`. Another
nonexact witness can still recover the same physical interval. Replay
the arm with `UOR_FACT_READER` pointing to this separate executable.
[`sensitivity-wick.sh`](sensitivity-wick.sh) builds the arm and verifies
the eleven pre-panel tapes and fixed writer.

The detached sensitivity seal is
`2320efc69b9ea69144e1400d70c12f6bd13a3d726ac5fbf5e0a167c603167c9b`.
Its executable is
`33e7597ea913ea34860ea83f60f9fb953a888db3e568fee79c56e08c3745d0a8`.
On the finite tapes, all selected witnesses had positive distance in both
metrics. Three exact witness placements on older fixtures were omitted
and traced. Both synthetic paraphrases kept the same physical read,
entire writer trace, reply, and EOS. The denial and question cases again
withheld their requested values.

These are bounded integer serving receipts. Training, GPU parity and M2
qualification remain outside this diagnostic.
