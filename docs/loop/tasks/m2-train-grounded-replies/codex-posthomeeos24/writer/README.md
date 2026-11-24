# Native lookup after the original home period

This Wick diagnostic starts from the sealed [#4239 release candidate](https://github.com/UOR-Foundation/uor-r4/pull/4239), merge `db53468fe1a9a92af9e79b938b69715ed9aea59c`. Its first live HOME selection uses the original job and home intervals, role reader, cursor, D11 artifact, single selective fallback and 48-token cap in all post-home arms.

```sh
export UOR_FACT_READER=/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-factbind/reader/bin/native-fact-reader
statement-release D11 native BLIND.json SPANS.json FIRST.json
statement-release D11 controlled BLIND.json SPANS.json FIRST.json SECOND.json
```

Each input is a JSON object with a `rows` array. The blind rows contain `id` and `prompt`, the original token tape. Source rows contain `id`, `job`, and `home`, with each source an inclusive original-user interval or null. Every first action is `{id,pending:"home"}`. The separate second sidecar contains `{id,pending:"stop"}` or `{id,pending:"job"}`. Give the same controlled command the swapped second sidecar for the direction control. The executable receives original physical source bounds and action grants. The references and expected reply IDs stay in the grader.

The original job and selected live home must each match the fixed native role opener and every contiguous physical value address through its original period. The original first release receipt must also match the actual emitted home opener. At the lookup immediately after the verified home period, the integer cursor carries that period's address. The diagnostic can act once per attempt. Native and controlled pending job record the opportunity and use the existing lookup. Controlled stop queries the existing D11 Ladder at the authentic #4239 donor suffix. It accepts a source-less EOS only when the actual Ladder operator returns it from the expected winning pair row. The row has pair key 393486451, EOS in slot zero with count nine, and trust counts `[0,8]`. The row selection goes through the same Ladder emission and retry machinery.

Per-pass `post_home_receipt` is null until the boundary is reached. A receipt identifies the first release and both source intervals, the second release index and original period source, the incoming and lookup cursors, and the live forms, packed u32 history, tail, fallback bit and token window. For controlled stop it also records the queried suffix, resolved key, native row evidence, and disposition. The original trace retains `proposal_raw`, `raw`, emission, cursor and provenance for every step. A selected receipt is checked against the terminal, physical EOS step.

## Reproduction on Wick

Copy the six recipe files into `recipe/` under a new directory on the Wick ZFS corpus dataset. Use empty build and cache directories there. The running writer uses the following layout.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
writer="$runs/20261124-codex-posthomerelease/writer"
prior="$runs/20261124-codex-stmtrelease/release"
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum -c --quiet CANDIDATE.sha256 executable.sha256)
(cd "$writer/finite" && sha256sum -c --quiet finite.sha256 inputs.sha256)
```

The finite recipe compared reloaded processes on the 64 archived #4239 cases with a uniform first HOME action. Native matched the old executable and archived raw output after dropping the new receipts. Pending job matched native raw records. STOP reached the verified boundary in 32 of 96 attempts and selected the authentic Ladder EOS each time. All 32 raw prefixes through the home period matched native. The 64 earlier failures retained native behavior.

The older ordinary job-to-home case used the real role reader and D11. Its first attempt exhausted before first selected release. The retry copied both values through the home period at offset 17 and reached offset 18. Native and pending job capped at 48 emissions. STOP selected the stored Ladder EOS at offset 18. A cap of 18 left a physically verified period and an empty receipt, while a cap of 19 permitted the EOS. The original reverse home-to-job attempt and its failed continuation are preserved as a baseline control. The 140 runtime tests cover same-token wrong addresses on either source, an early period, an incorrect first-release phase, an absent donor row, and a repeated gate opportunity. The CLI finite checks reject duplicate grants and an unsupported second action.

An isolated offline rebuild in a different directory produced a distinct executable digest and reproduced the ordinary fixture's native, pending-job and STOP raw outputs byte for byte. The dispatch executable digest is `96efd2ae188b875cf32099f23d7b7301428aae6a27567c1eb00854071f9c0be2`. The [sealed candidate manifest](CANDIDATE.sha256) has digest `1c7a04dcc165fe5daa296172b84ef05b90163524628653854188da26d93cad92`.
