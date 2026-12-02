# Choose an action after the original third job period

Apply [writer.patch](writer.patch) to the sealed [#4245 writer](https://github.com/UOR-Foundation/uor-r4/pull/4245). The three arms take the same six packets. The first pending action remains HOME and the fresh second pending action remains JOB on every prompt. The arm name supplies the constant third state. Pair labels and the correct/swapped assignment go to the grader.

```sh
statement-release D11 third-action-native BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 third-action-stop BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 third-action-home BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
```

The authenticated assistant opener and successor, ordinary connector, original job value entry, and active cursor through that span use the original `value-job` path. The release gate verifies every emitted token and address from `job_value_entry` through the original job period, and requires that period's release flag, the incoming cursor at the original period, and a cleared active cursor. The next attempted lookup alone is eligible. A cap at the period leaves the gate unattempted. The same verification and existing exhaustion retry run independently in each pass.

## Decision and receipt

The ordinary `Asked::answer_with_lookup` and fallback Ladder run at the real release with the predecessor forms, integer history, cursor and retry instrumentation. The native arm emits its ordinary decision. The controlled arms then allow one ordinary held-row read focused by the constant supplied state. Nothing uses form 1223 and existing EOS token 1, while Home uses form 1553 and the existing home opener token 617, ` You`. Both actions have the same opportunity and support. If both exact own keys contain compatible single-token rows of equal right and wrong counts, the read uses those stored rows. Otherwise the existing `ThirdPeriodRows` diagnostic row overlay provides two exact own entries of equal support, two right and zero wrong. Placements distinguish empty keys from any occupied key shadowed for this read. Both entries are literal `Entry::Token` and carry no physical source.

The focused read calls the ordinary resolver with an independent miss flag. The original read still supplies the existing retry trace. The selected `Named` is emitted through the normal cursor step using native raw kind 0 for an own held row. Stop records `native_eos` and Home records `released`. The experiment supplies only that one winner. Its literal home opener carries no source address. The next decision uses the normal forms, rows, Ladder and retry state from the emitted token. Native copying, terminal handling and the 48-token cap still apply.

`passes[].third_job_action_receipt` is null when a pass never attempts the verified release. `index`, `entry_index`, `period_index`, `period_source`, `job_span` and `decision` locate the attempt. `ordinary` records the original held or Ladder proposal, including any Ladder history copy address, plus the original physical cursor candidate and typed Next read. Its emission fields are null because the actual emission appears separately. `ordinary_lookup` records the attempted ordinary rows and `ordinary_inventory` lists the stored slots and token candidates for the queried keys. `ordinary_source_witness` records the physical held-source evidence if available.

`placements` and `selected_lookup` give the two offered action rows and the eligible decision, respectively. Both are empty or null in native. `selected` gives the actual held or Ladder winner, including entry words, `token` and `source`. `selected_row_origin` is `stored` or `diagnostic-overlay` for a held winner and null for a Ladder read. `raw`, `emitted`, `source`, `action`, `terminal` and `pass_terminal` describe what happened. `next_lookup` records the actual next untouched lookup if attempted and `next_step` records that lookup's emitted step if present. The old `job_value_entry_receipt` retains the actual lookup and emitted decision fields. Removing the new receipt from the native arm yields the complete predecessor stream byte for byte.

## Archived replay and independent build on Wick

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261124-codex-thirdjobaction/writer"
prior="$runs/20261124-codex-jobvalueentry"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mkdir "$writer/independent-replay"
bash "$writer/recipe/build-wick.sh" "$writer/independent-replay" "$prior/writer"
bash "$writer/recipe/reconstruct-check-wick.sh" "$writer" "$writer/independent-replay"
```

The finite check uses the sealed 64-row #4245 packet. It checks the two-sentence STOP controls, prefix and original-address equality through the third period, both selections, their ordinary proposals, retry miss origins, the following lookup, and physical continuation when native emits the same home opener. Separate cutoffs stop before the third period, at its release, and immediately after the supplied home opener. A corrupted authenticated successor guard must leave the third release unattempted. The three raw streams, guard controls and their manifests remain in `writer/finite` on Wick. [Finite summary](finite-summary.json) · [Candidate](CANDIDATE.sha256) · [Independent reconstruction](RECONSTRUCTION.sha256)
