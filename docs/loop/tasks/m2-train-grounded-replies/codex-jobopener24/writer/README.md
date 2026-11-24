# Read the repeated JOB opener from its physical address

The isolated Wick writer inherits the sealed [#4240 D11 runtime](https://github.com/UOR-Foundation/uor-r4/pull/4240). The primary executable is `target/release/statement-release` under `/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobopener/writer`. [Candidate seal](CANDIDATE.sha256)

```sh
statement-release D11 job-native BLIND SPANS FIRST SECOND RIVAL
statement-release D11 job-authenticated BLIND SPANS FIRST SECOND RIVAL
statement-release D11 job-wrong-address BLIND SPANS FIRST SECOND RIVAL
```

The runtime accepts the existing `{rows:[...]}` packet for each input. RIVAL rows contain an opaque `id` and a zero-based `decoy_opener_index` in the physical prompt. The matching token must be ` Your` (2997), followed by a non-structural token other than ` job` (1541). The same input is given to every arm. The verified STOP decision uses the inherited D11 EOS Ladder operation in all three arms.

The JOB probe can select once per eligible attempt. Eligibility requires the inherited release guard to authenticate both original user copy intervals through their periods and to match the intervening live HOME release. The probe checks the first emitted JOB opener against the retained D11 form 1223 and the first three physical generated words. The decoy pair must lie within an authenticated user turn, outside both original copy intervals. The authentic source is the start of the current generated reply. It comes from the writer's verified trace and the concatenated integer tape. The wrong address is supplied in the sidecar.

Both diagnostic arms call the existing `job_relation::read_from` path, which passes a cursor at source minus one to `Entry::Next.name`. Its exclusive read ceiling is the end of the verified first JOB sentence. This identical temporary ceiling exposes the first assistant opener to this single read. Form 1223 labels the diagnostic attempt and authenticates the earlier opener. The diagnostic read is a supplied-address integer operator. D11 row selection supplies the original first JOB form and the ordinary proposals. The runtime advances its ordinary cursor to the emitted source and uses its ordinary read ceiling and form routing on the successor and later choices.

The added `job_opener_receipt` reports the operator, provenance, physical source, source successor, observed first JOB form, and temporary read ceiling. For a selected read, `raw[0]` is 11, `raw[2]` is 1223, `raw[16:21]` is the serialized Next entry, `raw[21]` is the physical source, and `raw[22]` is the emitted token. `raw[14]` is the ordinary release lookup cursor. The receipt's `lookup_cursor` is the temporary address passed to Next. `proposal_raw` preserves the ordinary reader's decision at the opener boundary. A missed successor has an exhaustion receipt with its actual incoming and lookup cursor.

## Archived calibration

The finite recipe reloaded the three arms independently for 64 archived requests with a decoy. Removing the additional receipt from native reproduced the #4240 output byte for byte. The 32 STOP requests preserved the predecessor raw output in each arm. On the 32 JOB requests, the native boundary emitted EOS eight times and token 439 twenty-four times. Both addressed arms emitted token 2997 at their respective source on all 32 selected attempts. The physical successor was 1541 at the authentic address and 1589 at the decoy. Each selected attempt exhausted at the successor. The inherited fallback returned a capped reply on all 32 requests in each addressed arm. A cap ending at the original HOME period prevented the intervention. One additional slot permitted exactly one selected opener. Both addressed arms preserved native behavior when supplied a same-row address containing the decoy's successor token. The CLI rejected duplicate rival case IDs.

An independent diagnostic build observed the first ordinary lookup after each selected opener. The authentic address carried into native lookup with its successor beyond the ordinary prompt ceiling. The decoy successor remained visible as token 1589. Both arms had the same visible form order, including JOB and HOME, and neither found a held or Ladder winner. Erasing the extra successor observation from the replay reproduced the calibrated primary raw files byte for byte.

## Reproduction

The recipes build and verify on Wick's ZFS corpus dataset. The output paths must be empty for a new build or comparison. Existing raw captures and seals are inputs to these commands.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261124-codex-jobopener"
writer="$run/writer"
prior="$runs/20261124-codex-posthomerelease/writer"
mkdir "$writer/independent"
bash "$writer/recipe/build-wick.sh" "$writer/independent" "$prior"
bash "$writer/recipe/reconstruct-check-wick.sh" "$writer" "$writer/independent"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
```

`finite-wick.sh WRITER PRIOR ARCHIVED_CALIBRATION` rebuilds the 64-request controls into a new `WRITER/finite`. The observer is built separately with `observe-wick.sh OBSERVER WRITER`. To replay it, give `replay-observer-wick.sh OBSERVER CAPTURE PRIMARY_OUTPUTS EMPTY_OUTPUT` the matching capture and a primary raw output directory with `authenticated.json` and `wrong-address.json`. The replay checks raw byte equality after removing only the new `successor_lookup` field and writes input and observation manifests.
