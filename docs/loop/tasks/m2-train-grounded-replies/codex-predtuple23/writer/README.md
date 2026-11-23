# Opening tuple writer

The Wick candidate extends the sealed scope gate with two integer comparisons at the verified second period. The opening, locator, action, job reference, retry, reply writer and fallback follow their existing paths. [Contract](CONTRACT.md) · [Source patch](writer.patch) · [Source manifest delta](source-delta.txt)

| Policy | Operand input | Result at a verified count of two |
| --- | --- | --- |
| `pending-scope-gate` | Installed scope reader | Installed behavior |
| `pending-opening-tuple` | Referent, relation and target extracted from the isolated qualifier | Source-derived Boolean or null |
| `pending-opening-eq-1` | Opening, exactly 1 | False |
| `pending-opening-eq-2` | Opening, exactly 2 | True |
| `pending-opening-eq-3` | Opening, exactly 3 | False |
| `pending-opening-ge-1` | Opening, at least 1 | True |
| `pending-opening-ge-2` | Opening, at least 2 | True |
| `pending-opening-ge-3` | Opening, at least 3 | False |

The inference receipt is at `reader_inference.locator.candidates[].scope_gate.opening_tuple`. It records the native fields and spans, tuple status, native and applied Booleans, and any run-wide supplied tuple. Candidate selection, signed action and conflict remain visible in the existing receipt. `reader_inference.consumption.scope_gate` records the number of verified physical periods and the eligible bit.

The 128 runtime tests passed. On four predecessor fixtures, the installed gate, permit and withhold replayed byte for byte. The installed gate also replayed byte for byte on 32 previously exposed conditional rows. Across the seven tuple modes, those 32 rows preserved both pre-gate periods and the complete source trajectories through the gate, unchanged action binding, and the same results with replacement row IDs. The 12 finite fixtures used one preserved two-turn script, with all six native tuples crossed with repeat and omit. All seven tuple modes preserved the pre-gate source trajectory and reported the expected signed consumption or null on all 12 fixtures. The finite check decoded the three spans from the pinned token piece table. [Historical calibration](historical-calibration.json) · [Finite calibration](finite-calibration.json)

The first historical calibration launched with the token-only packet and stopped at the required role field. The first finite run completed raw dispatch before its readback validator was staged. Wick retains those attempts, their raw outputs and errors. The sealed runs use the role-bearing packet and staged readback validator.

## Rebuild and replay on Wick

The sealed root is `/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-predtuple/writer`. Copy this recipe into a writable directory and set `recipe` to its absolute path. Choose a new owned output path with no existing directory at `output`.

```bash
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-scope-gate/writer
"$recipe/build-wick.sh" "$output" "$prior" "$recipe/writer.patch"
cp "$recipe"/{CONTRACT.md,build-wick.sh,calibrate-wick.sh,verify-calibration.jq,finite-wick.sh,verify-finite.jq,seal-wick.sh} "$output/"
"$output/calibrate-wick.sh" "$output" "$prior" > "$output/calibration.log" 2>&1
"$output/finite-wick.sh" "$output" "$prior" > "$output/finite.log" 2>&1
"$output/seal-wick.sh" "$output" "$prior"
```

| Seal component | SHA-256 |
| --- | --- |
| `CANDIDATE.sha256` | `711f7ee1c31678dca0ac32320a8ddf6108a438fc1bf40b8ff69525852bde910a` |
| `source-tree.sha256` | `be849b8a7c5a75fa7846c75cc65826b9bea9ee2b6fe72b2b58ff70ba84ee3ff7` |
| `calibration/calibration.sha256` | `b510ba05bfc45b837ac99b45405d9d54af515ce9158d9e34e783724be25b6bcc` |
| `finite/finite.sha256` | `63ad727b3cc06b97d8be802691b1087d0f060625e169d0baead231640974a8d3` |
| `target/release/direct-retry-writer` | `d02bc74b24a611471154f497cf4b7479388f240598c64d75d33f6021fc6ac7f4` |

The Wick seal verifies the unchanged predecessor, six-file source scope, clean forward and reverse patch checks, binary, runtime tests, raw calibration streams and retained attempts. The local manifest lists paths relative to the Wick root. [Seal manifest](CANDIDATE.sha256) · [Seal time](CANDIDATE.utc)

A clean build in the sibling `writer-rebuild` directory reapplied the patch and passed all 128 tests. Its executable had SHA-256 `5b320fad20ba398683c3c78aa85ed89cace3dc232a3fd1b4376a38706113f9ff` and contained the alternate absolute source paths. Every historical and finite raw output stream compared byte for byte with the sealed build. Dispatch uses the executable pinned by the original seal.
