# Read the repeated job value from a bounded source

The isolated Wick writer applies [writer.patch](writer.patch) to the sealed [#4244 writer](https://github.com/UOR-Foundation/uor-r4/pull/4244). All three value arms consume the same six input packets.

```sh
statement-release D11 value-native BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 value-job BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
statement-release D11 value-home BLIND SPANS FIRST_HOME PENDING RIVAL SUCCESSOR_RIVAL
```

The first two copies, authenticated repeated opener and successor, native connector, verified two-sentence EOS, fallback and 48-token limit use the predecessor path. The new decision requires the selected assistant ` job` and the actual native Ladder ` is` with a null source and outgoing cursor. Both existing bounds must lie in current user content, be disjoint, start with the same token ID, diverge at the following ID, and have individually authenticated periods.

The two addressed arms use the same typed `Entry::Next` with a temporary cursor one position before the selected start. That single entry initializes the established `CursorTrace::select` latch in a job reply frame. The selected bound supplies the inclusive period. Each later decision uses the existing active cursor, advances one physical address and clears the active cursor when it emits the period. An ordinary native EOS or exhaustion can still end an attempt. The period arms the existing Fact release flag. The next ordinary lookup sees the baseline form state with the period as its incoming cursor. The earlier HOME and post-home duties have already been recorded, so they do not select another destination. All final EOS and retry decisions remain on the predecessor path.

## Raw receipt

`passes[].job_value_entry_receipt` records the zero-based connector and entry indices, both original spans and the typed entry and selected bound if used. Authenticity failure leaves the receipt null. A span-pair or entry-read failure records `ineligible` with a reason. A cap at the connector leaves the receipt null because there is no value decision. Removing this receipt key recovers the complete archived `next-authenticated` stream in the native arm.

The selected step is `job_value_entry`, with raw kind 13, job form 1223, the serialized Next entry at words 16–20 and the physical source and token at words 21–22. The raw step cursor and the receipt's temporary entry cursor are recorded independently. Subsequent copy steps retain the original action `continue` and the existing raw layout. They record the copy operator as `CursorTrace::select`. The carried `named_entry` reports the D11 `Named.by` entry, which the persistent copy operator preserves when replacing the token and source.

The receipt's `lookups` includes the ordinary held or Ladder proposals, actual raw emission, incoming, lookup and outgoing cursors, and the pre/post active copy cursor. It covers entry, each active continuation and the first ordinary attempt after release. Native and ineligible arms observe the entry-position lookup. An exhausted attempted lookup records its real decision and null emission. A cap creates no lookup. Full native step rows and the pass terminal carry the rest of the trace.

## Archived calibration and reconstruction on Wick

The finite recipe uses the sealed 64-row #4244 primary packet and compares the native arm byte for byte against the archived authenticated output after removing the new key. It also runs both addressed arms through their own source periods, checks the first unequal token after the equal entry, compares the true STOP member, tests caps at the connector, entry and period, and corrupts the authenticated trigger on one archived case. The raw control case and all other archived calibration outputs remain on Wick.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
run="$runs/20261124-codex-jobvalueentry"
writer="$run/writer"
prior="$runs/20261124-codex-jobsuccessor"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256 source-tree.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
mkdir "$writer/independent-replay"
bash "$writer/recipe/build-wick.sh" "$writer/independent-replay" "$prior/writer"
bash "$writer/recipe/reconstruct-check-wick.sh" "$writer" "$writer/independent-replay"
```

Both builds pass the 141-test reader runtime suite and native-space contract check. The independent build verifies all source-tree hashes and compares complete raw traces across all 64 archived rows per arm. Both binary identities and the reconstruction are recorded in [CANDIDATE.sha256](CANDIDATE.sha256) and [RECONSTRUCTION.sha256](RECONSTRUCTION.sha256).
