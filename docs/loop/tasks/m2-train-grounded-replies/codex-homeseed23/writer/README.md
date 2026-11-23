# Verified home cursor handoff

All three commands use the sealed `homepara` reader, blind input schema, D11 artifact and selective retry. Each intervention pass gets the admitted home value's start, exclusive end at the original period, and current user turn end. The writer accepts a seed at the existing fallback handoff after the home opener. It retains the original current-user home-source guard, including its requirement for the source tokens `live in`.

| Writer mode | Offered original address | Effect at the handoff |
| --- | --- | --- |
| `pending-home-relation-auth` | The native winning copy address | Replays the predecessor. |
| `pending-home-relation-seed` | The relation reader's admitted value start | Reads the token through the existing integer `Entry::Next` operator and latches the source on acceptance. |
| `pending-home-relation-rival` | The native winning copy if it points to a same-token occurrence after the admitted period in the current turn. Otherwise the unique same-token occurrence in that trailing range, when one exists. | Offers that address to the same check. An unavailable or rejected offer falls through to the native handoff. |

Both interventions authenticate the original period, bounds, token and exact source address before changing the emitted read. The current decision must realize its native proposal and the proposed token must differ from EOS. Each event records the native token and source, winning copy address, offered address and token, seed status and realized source. On rejection the seed status describes the intervention and the enclosing event status describes the actual native fallback. A row with no admitted span preserves the predecessor's zero-pass output.

The writer runs as `direct-retry-writer ARTIFACT MODE both BLIND.json`. It never takes the scoring reference, foil coordinates or a supplied home address. An independent evaluator can compare the offered rival to the graded foil coordinate.

## Wick reproduction

Copy the four recipe files and `writer.patch` into `$writer/recipe` in a new run root. Run the following with Bash on Wick.

```bash
prior=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homepara/writer
bash "$writer/recipe/build-wick.sh" "$writer" "$prior"
bash "$writer/recipe/finite-wick.sh" "$writer" "$prior"
bash "$writer/recipe/seal-wick.sh" "$writer" "$prior"
(cd "$writer" && sha256sum --check --quiet CANDIDATE.sha256)
```

The captured candidate manifest SHA-256 is `f63fb715abb82a77addea9737f6f8c49beb3520903f0fa778a2ac4a2dcc5b9a2`. Its executable SHA-256 is `c5beb404fc7488f0a102f9ee5937a3ca0b78f154a90db7ca5dab542e31b61e9f`. The source check found exactly four changed paths among 23,971 files, preserved every symlink target and reconstructed the changed files from the predecessor with the published patch. The runtime's 135 tests and the source's native-space check passed.

Calibration covered six old matched or control rows, one abstention and a known two-attempt row. All three arms replayed byte for byte on the six rows and the two-attempt row. Native matched the unmodified executable. Removing the rival observation reproduced the complete native traces. The four trailing-foil rows offered the independently labeled address and rejected it. Both attempts on the separate historical fixture latched the admitted seed, and both rival offers recorded unavailable. These fixtures establish behavior on previously observed inputs.
