# Private V3 native release grader

The grader uses the #4360 positional `device-v2` output schema. It checks the frozen TRAIN pair, provenance and original tape hashes. It streams GPU JSONL records through jq one row at a time, retaining the seen roster, the compact verdicts and one transition per distinct genuine continuation prefix. A validation error produces no JSON grade. Preserve stderr and the process status with the output.

```sh
./grade.sh PACKET_ROOT GPU_ROWS_JSONL TRUSTED_GPU_ROWS_SHA256 > grade.json
./grade.sh PACKET_ROOT GPU_ROWS_JSONL TRUSTED_GPU_ROWS_SHA256 \
  STOCK_ROWS_JSONL TRUSTED_STOCK_ROWS_SHA256 > grade-with-stock.json
```

Supply the GPU rows digest from the sealed attempt. Verify independently that the attempt binds the registered cubin, executable, checkpoint, pair tape, EOS 1 and cap 1. If stock is supplied, use the digest from the verified archive report. For a same-checkpoint comparison, match both artifact digests. An authenticated join ties each eligible conditional election to the stock row ID, pair, side, original causal length, causal prefix digest and original gold mismatch. Both first-error traces remain in the private verdicts. The excluded source row has no device output.

A true stop requires EOS 1 as the single election, reason `eos`, and exact content followed by EOS against the original reference. A genuine continuation receives one-step credit for its authentic next ID. Its cap stop is expected when its one observed token is ordinary. The grade reports the paired joint count and also deduplicates exact raw continuation histories. The 13 sham Bs stay in a diagnostic counter. Their repeated native election and target-independent trace must agree with their corresponding A. An invalid BOS is counted as a failure; inconsistent election, EOS, stop, input or state-count evidence aborts grading. Source-route qualification remains the responsibility of the input and ordinary-writer checks.

`control-results.jsonl` replays the 177 frozen A rows, 164 genuine B placements, 78 unique genuine histories and 13 B shams using planted values in the recorded runner schema. It contains no conditional model measurements. The stock-join row uses actual preserved #4371 baseline measurements and a planted conditional trace. The tests run without model execution.

```sh
./test.sh PACKET_ROOT FRESH_TEST_DIR [VERIFIED_STOCK_ROWS VERIFIED_STOCK_ROWS_SHA256]
```
