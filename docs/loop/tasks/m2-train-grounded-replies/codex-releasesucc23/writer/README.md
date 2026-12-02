# Reproducing the Wick writer

The candidate starts from the sealed #4202 writer source. The build verifies the predecessor and every copied file before applying the [source patch](writer.patch). The seal checks the complete source-tree delta against [the declared paths](changed-paths.txt), independently applies the patch to those predecessor files, and compares the result byte for byte. [Writer and receipt contract](CONTRACT.md)

Supply the recipe directory, sealed predecessor and a new Wick output directory.

```bash
recipe=/absolute/path/to/codex-releasesucc23/writer
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-uniqueoperands/writer
out="/mnt/plexpool/uor-r4-corpus/runs/releasesucc-rebuild-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$recipe/build-wick.sh" "$out" "$prior"
bash "$recipe/finite-wick.sh" "$out" "$prior" > "$out/finite.log" 2>&1
bash "$recipe/seal-wick.sh" "$out" "$prior"
```

The finite run draws 12 sealed prior rows and an existing held-paraphrase calibration. A stock-client rerun adds a literal job sentence just after the second fact period in one historical prompt. The ordinary artifact uses its source-less job literal there and all policies keep that trajectory. A separate runtime test uses the real retained tape and a native `Entry::Next` to exercise addressed-fact protection, then changes the opener token and confirms that the same physical address becomes eligible for the two interventions.

The equal-token opener check uses a genuine prior-assistant home opener at address 26. The test takes the source named by a native `Entry::Next` and attaches it to the otherwise identical 617 form literal. The destination verifier admits the source-less opener and refuses the attached prior-assistant source. The main wrong-address policy independently tests the original value address used to authorize a repeated job.

Wick passed 132 runtime tests. All 16 legacy policy and sidecar executions matched the predecessor byte for byte. The 13 unresolved releases in the existing calibration retained their token and source trajectories. Every new policy refused an operand sidecar. [Candidate manifest](CANDIDATE.sha256) · [Unresolved check](unresolved-check.json)

At the historical repeat release, stock form 123 read token 971 from address 80 through `Entry::Next`. The Next-only veto selected `Entry::Copy` at the same form, token and address. The address-only veto selected the native ladder, which emitted token 971 with no carried source. The authorized handoff selected the form-1223 job opener through EOS. The wrong arm proposed address 72 for token 261 and the authenticator required address 11 for that same token. The held paraphrase reported a false applied comparison with an empty older comparison result. [Finite calibration](finite-calibration.json) · [Protected tape](protected-runtime-origin.json) · [Opener tape](opener-origin.json)
