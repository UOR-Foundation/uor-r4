# Audit reader correction after capture

The first independent audit reached all eleven fresh streams, then stopped on the regress cohort's first `current-` filename. The frozen cohort contains four `prior-` and twelve `current-` IDs. The pre-exposure source and grading calibration had processed those references directly. The full audit's separate shell check accepted only unprefixed and `prior-` IDs.

The v5 runner accepts an optional `prior-` or `current-` prefix followed by exactly 64 lowercase hexadecimal characters. It reports the cohort and filename if that check fails. The change is confined to filename validation in `audit-wick.sh`. The raw capture, frozen targets, integer grading, visibility rules and scoring are byte-identical. Wick preserves the v4 recipe in `audit-source/v4` and the partial audit in `audit-control/rejected-v4-id-whitelist`.

The corrected reader graded all 1,760 processes and passed its structural controls. A genuine `current-` regression replay produced exact replies ending in EOS in both phases. The amended check rejected ten near-miss IDs. All eleven fresh row streams and the fresh projected-baseline comparison were byte-identical between v4 and v5.

| Wick result under `20261125-codex-repeated-value-release` | SHA-256 |
|---|---|
| `audit/audit.sha256` | `bd2405f004eec1e65b21c062c0ea1373022b899638ad6920063311680509294d` |
| `audit-control/whitelist-v5/whitelist.sha256` | `e4a38a11aa8cd2c36e54792c0321dfbed79274d59af3c9ac6bb723d22373412e` |
| `audit-control/whitelist-v5/current-case.json` | `a8c4a391a7f685afb6525b5f83064fa110630f390a9bd0749d5680da6767948b` |
| `audit-control/whitelist-v5/filename-cases.tsv` | `f8ee9dee5524e83e7031c0cf31721288ca1dc8e4296ffe2aa70175c0f86c88fa` |
| `audit-control/whitelist-v5/fresh-v4-v5.tsv` | `affa50c305d445ce0258a47e36798e906b05815514e357c70dbd4218abe10d86` |
| `audit-control/whitelist-v5/v4-v5.diff` | `d1502a391f6e9fbafdd9fb43b905c9548bbd0913a878f500795a31d64f220e8a` |
