# Independent readback of fresh Wick replies

The combined evidence arm eliminated all 256 selective retries in the intent-matched comparison and all 512 across the two fixed-state runs. Each arm gave 256/256 exact first replies and 256/256 exact replies through EOS on matching state, including all 128 paired cases. Each crossed arm gave 0/256 exact replies, despite first and returned sequences all reaching their first EOS. The fixed completion state still determines whether the writer stops or continues.

| Evidence | Matched retries | Matched first exact | Matched returned exact | Crossed retries | Crossed first / returned exact |
| --- | ---: | ---: | ---: | ---: | ---: |
| #4167 baseline | 256 | 256 | 256 | 256 | 0 / 0 |
| Offset-1 form | 256 | 256 | 256 | 256 | 0 / 0 |
| Direct advance | 256 | 256 | 256 | 256 | 0 / 0 |
| Both | 0 | 256 | 256 | 0 | 0 / 0 |

Independent readback verified that each candidate baseline result file was byte-identical to the frozen predecessor's result in that state. Every candidate first pass and every executed corresponding retry kept the same physical reply, emitted raw steps, native proposals, original failed dependencies and inherited evidence. No actual retry in the three retrying arms changed the reply tokens. There were zero first or returned exactness recoveries or regressions at either ending, either intent or any wording. The combined arm changed which physical pass was returned while preserving every returned token sequence.

For matching-state rows, the baseline had one offset-1 form miss and 2, 4 or 5 direct-successor misses per first pass, distributed over 224, 16 and 16 rows. Form evidence alone resolved 256 offset-1 misses and still retried on the direct misses. Direct evidence alone resolved 592 first-pass successor misses, and still retried on the 256 offset-1 misses. Those empty-read retries contained no offset-1 miss and received 592 direct-successor resolutions. Both resolved the 256 form misses and 592 direct-successor misses on the first pass, leaving no active retry decision. The crossed assignment had the same evidence counts and retry outcomes.

The intact form-123 slot-0 pair pointer `[2,0,2,0,1085]` still had no bound stand. The form-9 winner's token `1541` had no source address. The alternative is a typed `Next` from 8 to 9 inside the authenticated first-user job declaration, with value entry at 11. Direct-successor accounting was checked against the actual contiguous integer cursor and physical source from entry 11 through its period at 13, 15 or 16 and the next physical lookup. The frozen stock `Copy` winner and emitted direct `Next` remain distinct. The long historical rolling-floor control accepted the genuine successors at floors 1, 2 and 3 in both states, and the first sealed calibration with the static floor remains available on Wick.

Every crossed first wrong token, on both first and returned replies, fell at zero-based offsets 18–24. The `nothing` state on 128 continue requests emitted EOS `1` via `native_eos` (form 1223) where continuation expected `617`. The `home` state on 128 stop requests emitted `617` via `released` (form 1553) where the reference expected EOS `1`. Both evidence arms together preserved those same errors while suppressing retry.

The scripts, [compact paired counts](compact.json), [first wrong and retry counts](first-wrong-and-retry.json), [row-level readback seal](FRESH.sha256) and [compact seal](COMPACT.sha256) cover this fixed-artifact serving diagnostic. Native train/serve qualification, unsupplied intent selection and broader conversation performance remain open.
