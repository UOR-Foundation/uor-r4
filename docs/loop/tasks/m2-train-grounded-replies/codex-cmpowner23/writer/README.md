# Reproducing the Wick writer

The candidate is a patch over the sealed `codex-predtuple23` writer source tree. The build verifies the predecessor seal and every copied source file before applying the [patch](writer.patch). The changed paths are [pinned](changed-paths.txt). The seal independently applies the patch to predecessor copies of those files, compares the result byte for byte and inspects the complete source-tree manifest for other changes. [Serving and address contract](CONTRACT.md)

On Wick, use a new directory with the prior sealed run and its pinned dependencies available.

```bash
recipe=/absolute/path/to/codex-cmpowner23/writer
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-predtuple/writer
out="/mnt/plexpool/uor-r4-corpus/runs/cmpowner-rebuild-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$recipe/build-wick.sh" "$out" "$prior"
bash "$recipe/finite-wick.sh" "$out" "$prior" > "$out/finite.log" 2>&1
bash "$recipe/seal-wick.sh" "$out" "$prior"
```

The finite fixture uses one frozen ordinary first turn and varies only the second user message. It independently locates both occurrences of each marked phrase in the original prompt token tape. The neutral occurrence is the wrong-address control. The verifier checks the original two copied periods, pre-gate raw steps, scope structure, signed action, native count, applied result and the bits consumed at release. It verifies agreement of the predecessor and candidate baseline and replays the eight predecessor scope and tuple modes on their original finite packet. The six malformed CLI inputs are retained with their error receipts. Two setup attempts identified an extra occurrence of `exactly` in the inherited terminal instruction and a context overflow from the longer neutral text. The final fixture narrows the address search to the inserted text and uses a shorter neutral clause.

Rust toolchain identity, build and test logs, the finite fixtures and receipts, and source file digests are bound by the candidate manifest. An alternate absolute build path can change the executable digest, so reruns compare the finite raw receipts as well as verifying the new seal.

The Wick build passed 130 runtime tests. The finite fixture covered 38 two-turn conversations and 228 checks across six candidate arms. The predecessor and candidate baseline matched byte for byte on all 38. The replay of the predecessor's 12-case fixture also matched through all eight legacy scope and tuple policies. The two independent qualifier negation cases kept their scope and action unavailable under all six arms. [Finite check rows](finite-calibration.json) · [Candidate manifest](CANDIDATE.sha256) · [Manifest delta](source-delta.txt)
