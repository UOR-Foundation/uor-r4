# Wick instrument

Use `stage.sh NEW_STAGING_DIR` to check the 4376 source pins and assemble this instrument. Copy the staged files to `COORD/run` in a fresh private Wick coordinator. Run `bash COORD/run/build-grader.sh COORD/grade-build` and `bash COORD/run/build-wick.sh COORD/tail-build`. The two patches adapt the existing independent Rust graders to the three registered arms on all 32 cases.

After the registered pre-run review, run these phases in order on Wick. Use the independently recorded case manifest SHA-256.

```sh
bash COORD/run/run-wick.sh COORD CASES CASES_MANIFEST_SHA capture
bash COORD/run/run-wick.sh COORD CASES CASES_MANIFEST_SHA serve
bash COORD/run/run-wick.sh COORD CASES CASES_MANIFEST_SHA tail
```

- `device` contains finite and historical controls and one physical native capture per actual case. `features` extracts the 512 final carry words from each capture and checks case identity, position and target tape. `scores` records the frozen heads' two distances and action with CUDA/Rust parity. The only input to the heads at scoring is the captured carry and its row identifier.
- `served/contrast` contains three independent cold ordinary-client runs per row. The invocation receives its own prompt, source claim and signed successor index. The grader gets the expected response separately, checks the native step and head-decision fields, reconstructs the entire emitted sequence and decoded bytes, then records exactness and the first disagreement in `grades/rows.json`. An emitted release ID may be correct through native fallback. The `elected` field identifies the learned head's actual choice. `grades/pairs.json` records state-word differences and continue-minus-stop advance margins.
- `tail` checks the same responses on the physical CUDA path, starting from the captured post-feedback state and the first ID actually committed by the client. It verifies emitted IDs and stop cause through EOS, invalid BOS or cap. Cardinality and ordinary trace paths are checked before launching CUDA. Intermediate stage seals use `members.sha256` and `COMPLETE`.

The capture, score and tail stages acquire the shared Wick lease before querying the GPU process list. A failed query or an occupied device aborts the stage before CUDA execution. Run `bash test-idle.sh` from the source or staged directory to exercise successful-empty, occupied, failed-empty and unavailable queries.
