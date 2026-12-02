# Independent third-job action grader

The detached FIT digest is **1090b62f17d2fe790ea1f31263d3fa308f58e8fac812256636b0d9a72283d83c**. It binds the registered decision, scorer, portable inputs and Wick dispatch inputs, including both writer binaries and the integer artifact. [Review](FIT.md) · [Wick dispatch manifest](dispatch-inputs.sha256)

On Wick or from the intact portable bundle, run:

```sh
fit=1090b62f17d2fe790ea1f31263d3fa308f58e8fac812256636b0d9a72283d83c
bash "$root/grade/verify-fit.sh" "$root" "$fit"
bash "$root/grade/grade-offline.sh" "$root" "$raw" "$new_score_directory" "$fit"
```

The input directory contains the indexed predecessor, native, stop and home streams and their raw checksum manifest. Offline grading runs jq and does not invoke a model executable. The scorer validates the raw token and address tape, original periods, new action receipt, scoped next lookup and inherited retry before writing row scores. Each reached row contains the first and returned grade, reply token spellings, actual and required source positions, ordinary and supplied boundary records, full EOS observations and the first fourth-home failure. Unreached and abstained requests still count in the issued denominators. Correct and swapped are score-time views of the constant state streams. [Registered measures](registration.md)

The four cap samples used archived inputs and budgets 36–39. The archived fixture witness records one deliberately constructed four-sentence positive and a same-ID fourth-home failure at a different original address. It also preserves genuine early and late EOS and malformed terminal and release checks. The separate all-abstained fixture verifies issued denominators without executing the held writer. [Archived witness](archive-audit3/witness.json) · [Fresh reference audit](capture-audit/reconstructed.json)

The repository records the scorer and selected receipts. The portable bundle carries the complete relative FIT manifest and inherited jq modules. For a separate Wick setup, use `stage-inherited.sh` with the sealed #4245 grade directory to recover those modules byte-for-byte.

The sealed summary's stock cap counter recognized the writer spelling `cap` and missed the stock client's `max_tokens` label. [The stock terminal supplement](supplement/stock-terminal.json) counts both labels using the unmodified graded rows. It reports 64 capped stock replies, with zero exact replies. The original FIT, raw streams and held writer grades are preserved.
