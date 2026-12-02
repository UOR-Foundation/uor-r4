# Binding a negator to an action on the final-clause reader

The writer compares `bound-negator`, `global-negator` and `action-buffer` against the unchanged `clause` policy. Each serves the same fixed D11 artifact, final-clause locator, original prototype bank, two installed rows, equal support, stop-first abstention, physical reader, copy path, two checks of miss evidence and selective retry. The existing `carry-stop` and `carry-home` policies impose the two states. The production artifact and its format are unchanged. This is a CPU-serving experiment with a finite lexical scaffold.

```sh
direct-retry-writer ARTIFACT clause|action-buffer|global-negator|bound-negator|carry-stop|carry-home both INPUT
```

## Recognition and scope

The scaffold comes from [the prior final-clause writer](../final-clause/README.md) and that run’s sealed `capture/wordings.rs`. Its verbs are `stop`, `end`, `finish`, `repeat`, `echo`, `add` and `copy`. Its marker types are `not`, `never`, `no` and `don't`. The typographic spelling `don’t` has the same marker interpretation. The writer source uses those words and a finite set of nominal bridge words, with no tuning on this run's prompts or references. This experiment admits action forms outside the predecessor’s exact adjacent-pair bank. Comparison against the unsigned arm measures that extra recognition separately from polarity.

The operator scans only the existing locator's selected byte range on the fenced current-user tape. ASCII letters are case-folded. Words are maximal runs of ASCII alphanumeric bytes, ASCII apostrophe or non-ASCII bytes. Only exact keys within those runs are eligible. A stop anchor is `stop`, `end` or `finish` unless its immediate predecessor is a determiner separated by ASCII whitespace. A repeat-home anchor is `repeat`, `echo`, `add` or `copy` followed by `home`, with up to six intermediate words from `a an the my your another second sentence about of naming`. Those gaps must each contain only ASCII whitespace. The action and negator each have exact half-open byte and token ranges, including byte offsets inside the first and last token, so independent readback can reconstruct the bytes from the original BPE IDs. A word whose visible bytes use a token excluded by the frozen locator cannot supply an address. No prompt boundary, action designation or label enters the executable through the caller.

All three candidate arms share the same recognition and record the same possible bindings. Exactly one action occurrence must be eligible. Zero or more than one preserve the baseline vote result. A unique negator must end before the start of the action verb, with a nonempty interval containing only ASCII whitespace, to bind in `bound-negator`. An intervening verb, other word or punctuation blocks the relation. `global-negator` uses exactly one clause negator regardless of its position. `action-buffer` always uses the unsigned action. When the selected arm does not flip the polarity of a unique action, it writes the unsigned state. Multiple negators never flip. The combinations are:

| Action | Unsigned state | State when negated |
|---|---|---|
| Stop | Stop | Home |
| Repeat home | Home | Stop |

This dispatch tests two alternatives. It will miss synonyms, inflections, referential arguments such as “sentence two,” and negation separated by adverbs. It can over-interpret mentions, quoted requests, or stop verbs with unrelated objects. Punctuation treated as structural by the inherited locator can exclude otherwise relevant wording entirely. Coverage, ambiguity and baseline fallback are reported casewise.

## State and replay

`instruction_carry.feature.action_interpretation` records the mode, frozen vote result, action and negator candidates, unique selected action and negator, relation, polarity, proposed state and disposition. The action has a typed kind and exact physical spans for its verb, entire recognized phrase and home argument, if applicable. The frozen vote-bank keys, scores, selected clause and original token IDs are retained in the parent feature. The state is written to the existing integer carry at prompt intake, consumed once at the real repeated-job restore and reset between passes. `third_period.instruction_read` records the physical row order, actual winning key and token, and the fourth-home disposition. Existing indexed steps record the observed emitted tokens, including EOS.

Use [writer.patch](writer.patch) and [negator_action.rs](negator_action.rs) in a fresh copy of the source sealed by the final-clause writer. Install the latter as `crates/uor-r4-discrete/src/instruction_negator_action.rs`. Build the direct-retry manifest using Rust 1.97.1 with `--release --offline --locked`, using an owned target directory. Run the full `uor-r4-reader-runtime` Rust tests and then [calibrate-wick.sh](calibrate-wick.sh) against the predecessor's historical calibration. The calibration checks raw legacy equality with `cmp`, native token spans, unchanged predecessor votes and prefix, unchanged installed rows and equal support, consumed state, winning row and actual emitted symbol via [verify-calibration.jq](verify-calibration.jq). [seal-wick.sh](seal-wick.sh) binds the source tree, symlink list, source delta, both inherited token tables, original candidate identity, calibration and executable.

The sealed writer is at `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-negator-action/writer` on Wick.

| Item | SHA-256 |
|---|---|
| Candidate manifest | `0ec03defb746a9241bdafe7da9321585a26ad30a3c6b6be750c675482a5b7c87` |
| Binary | `db770bdb718a20e5c874991e348dab8ef5ec5fc4e04c5ebe5ac4fc26b9a168bd` |
| Source-tree manifest | `55df607ecf78b7daa3a5e56a4a2975fe4444c4c47a8a4e9844e0baec6b875280` |
| Historical calibration manifest | `c77978c064dd32476c6e7079f30df027a158a467e7b2582ef919d5324b470173` |

The first finite fixture assumed that ` repeat` was a single piece in the codec and failed before reaching its assertions. The seal retains that fixture and the failure log. The corrected fixture uses the available ` add` piece. All 101 runtime tests passed, including both directions of the polarity flip and the unrelated-negator control.

All ten inherited modes reproduced the raw output of the predecessor on its 256 historical calibration prompts. All three candidate modes preserved the prefix, vote receipts and two physical rows, and resolved the expected emitted symbol at the pivot. The historical prompts had 64 rows without an eligible action and 192 with a unique action and no recognized negator. All three candidate arms therefore agreed, with 128 state changes from `clause` attributable to unsigned recognition. Polarity and binding were exercised by the finite controls. Fresh prompts, reference annotations and results were withheld from the writer.
