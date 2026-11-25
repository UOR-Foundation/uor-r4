# Restore the learned role and action study

The Wick ZFS archive seals 19,130 files under `payload/`. That includes the signed parent D11 and tokenizer, actual executables, dispatched learner inputs and executable identities, CUDA source, measured runtime source, and preflight records. It also includes the frozen panels, all ordinary captures, grades, independent readback, finite cases and GPU parity receipts. The two students are stored as exact carrier prefixes and reader tables. Each shared suffix comes from the signed parent. [Archive identity](evidence/restore-archive.sha256) · [Readback receipt](evidence/restore-readback.sha256)

Use a new destination on Wick. The verifier requires Bash, GNU coreutils, GNU findutils, jq, ripgrep, and a Linux environment compatible with the measured executables.

The later reader-parent validation has its own Wick replay. Its receipt records both client hashes, the three original artifact identities, a check of every ordinary capture and commands to repeat the comparison in a fresh location. [Post-review loader replay](evidence/loader-compatibility.json)

```bash
runs=/mnt/plexpool/uor-r4-corpus/runs
archive="$runs/20261125-codex-learned-role-action-archive"
recipe="$PWD/docs/loop/tasks/m2-train-grounded-replies/codex-4265"
destination="$runs/learned-role-action-restore-$(date -u +%Y%m%dT%H%M%SZ)"
(cd "$archive" && sha256sum --strict --quiet -c "$recipe/evidence/restore-archive.sha256")
bash "$recipe/archive-wick.sh" --verify "$archive" "$destination"
(cd "$destination/readback" && sha256sum --strict --quiet -c readback.sha256)
cmp "$recipe/evidence/restore-readback.sha256" "$destination/readback/readback.sha256"
```

The verifier makes a clean copy, checks the full archive and frozen panel, and reconstructs both student artifacts. It compares model and reader SHA-256 against the fitted outputs and the original training receipt. The signed stock capture uses its original signed executable. Both fitted arms use the final ordinary client.

In each arm and cohort the verifier checks the original raw and grading seals. It proves that the inputs at the new paths have the original dispatch SHA-256 values in the same roles, then rebinds the paths in a separate scratch tree and runs the unchanged frozen grader. Row grades, summary grades, original process costs, and original capture duration must match byte for byte across all 15 arm/cohort captures. The independent auditor reruns on the original raw bytes and must produce its original manifest. Fresh positive and negative audit controls also run on the frozen fixtures.

The first frozen primary held pair includes one stop request and its opposite home request. The verifier runs both ordinary conversations for each of the three arms, both plain and traced, and checks two-turn completion plus byte-identical stdout, stderr, and exit codes against the corresponding capture. `readback/pair.tsv` identifies the chosen pair and `readback/cohorts.tsv` records all regrade denominators. The readback receipt excludes path-bearing regrade references and jq error diagnostics. Their complete clean outputs remain in the restore.

The full archive uses verified ZFS hardlinks from the completed run. The clean restore copies those files to its own destination. Absolute paths in the original receipts document the measured execution. The ordinary replay and grading read inputs from the restore, so they can run with the earlier experiment directories offline. GPU parity receipts preserve the measured device runs. The Wick path and SHA-256 of the separately retained rental evacuation tarball are under `payload/preflight/vast/evacuation/`. A new GPU fit or parity execution is outside this restore procedure.

## Verified private result

The pinned private dataset result contains three files totaling 1,153,629 bytes. The 1,111,623-byte `measured.tar.zst` holds 407 members. Wick downloaded all three files from the pinned revision, checked the extracted member manifest, and verified that the downloaded prefixes reconstruct both measured D11s and reader tables from the signed parent. The packet SHA-256 is `92e42e4a8f4b95bb95d65472834c304689b69a569895431feb30cafdae9a6693`. [Pinned result](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/2fb2912bd051c0f6c4e5732b677b00255809456e/results/codex/learned-role-action-20261125-92e42e4a8f4b) · [Pinned checksums](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/2fb2912bd051c0f6c4e5732b677b00255809456e/results/codex/learned-role-action-20261125-92e42e4a8f4b/SHA256SUMS) · [Download receipt](evidence/restore-hf.json)

The compact packet carries the fit outputs needed to reconstruct the students, archive and source identities, the study summaries, and the verified pair. To restore just the student model bytes from its extracted `prefixes/`, provide the signed parent whose exact SHA-256 is in `prefixes/parent-sha256.txt`.

```bash
bash delivery/restore-models.sh restore /path/to/signed-parent.d11 prefixes restored-models
(cd restored-models && sha256sum --strict --quiet -c ../prefixes/models.sha256)
```
