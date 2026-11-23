# Reproducing the Wick writer

The isolated release build starts from the sealed `codex-cmpowner23` source, verifies every copied file and applies [writer.patch](writer.patch) to the five [declared paths](changed-paths.txt). The candidate seal independently applies the patch to predecessor copies of those paths, compares every modified file byte for byte, and checks the complete source tree for changes outside that list. [CLI and trace schema](CONTRACT.md)

On Wick, supply the recipe files, the sealed predecessor and a new output directory.

```bash
recipe=/absolute/path/to/codex-uniqueoperands23/writer
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-cmpowner/writer
out="/mnt/plexpool/uor-r4-corpus/runs/uniqueoperands-rebuild-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$recipe/build-wick.sh" "$out" "$prior"
bash "$recipe/finite-wick.sh" "$out" "$prior" > "$out/finite.log" 2>&1
bash "$recipe/seal-wick.sh" "$out" "$prior"
```

The finite fixtures reuse a sealed ordinary first turn from #4200. The stock client tokenizes each edited second user message. The independent fixture oracle starts from the resulting token pieces and recorded qualifier literals to recover exact token and byte intervals. It compares both candidate lists and both selected fields, the signed action, the native target and comparison, the original copied periods, the trace before release and the result at the gate. The writer sees the original dispatch input and no fixture oracle. Separate legacy replay compares the old and new binaries on #4200's 38-case calibration, including both addresses for each addressed policy.

The Wick release build passed 130 tests. The 16 new fixtures exercised three bound pairs, seven multiple-candidate cases, two missing operands, two rejections before selection, one compound qualifier and one unsupported native count. Both the affirmative and negated signed actions survived a true comparison. Repeated identical referent and relation literals remained separate, and an overlapping short and long referent pair also declined. All 15 legacy policy or sidecar runs matched byte for byte, as did the old and new baseline on all 16 new fixtures. [Finite exact-coordinate checks](finite-calibration.json) · [Candidate manifest](CANDIDATE.sha256)
