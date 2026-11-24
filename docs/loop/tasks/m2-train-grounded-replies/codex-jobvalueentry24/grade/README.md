# Physical scorer

Run the offline scorer from an extracted evidence root with a new output directory. It verifies the detached FIT and the four raw stream hashes before it reads any writer rows.

```sh
bash restored/grade/grade-offline.sh restored restored/results new-grades "$fit"
```

`rows.json` has one record for each issued prompt, in capture order, including prompts that failed to reach the second turn. A reached row has an `arms` map for `predecessor`, `native`, `job` and `home`. Each arm gives its `first` and `returned` scores, individual `passes`, and totals for attempts, retries and emitted steps. `summary.json` aggregates those counters by direction and reports how many matched pairs pass both directions. `SCORES.sha256` binds both outputs.

- Each pass reports `literal_exact`, `original_address_exact`, the first wrong token and source, and whether EOS actually emitted at the proper position.
- For repeats, `value.entry` and `value.second` record the emitted ID and source, both expected IDs and both source addresses. `value.job` and `value.home` evaluate each original interval through its own period.
- In the addressed arms, `value.path` lists each expected selected-source position and what the writer emitted. `value.period` records the physical period and the release. `value.post_period` records the next actual native lookup, exhaustion, or a cap at release, including the raw proposal when a token emitted.

The scorer imports six unchanged scoring modules from the sealed #4244 grader. The Wick staging script verifies the predecessor module hashes and includes copies in the portable archive. The compact [calibration receipts](receipts/CALIBRATION-RECEIPTS.sha256) record the archived all-row check, independent capture and writer audits, twelve real boundary caps and the labeled synthetic exact and malformed fixtures.
