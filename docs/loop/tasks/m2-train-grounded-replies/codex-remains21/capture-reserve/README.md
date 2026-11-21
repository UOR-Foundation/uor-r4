# Separately sealed reserve capture

The reserve has 16 matched pairs and 32 conversations. It uses the primary panel's 16 job and home assignments with the wording from the prior value-release capture's w0 family. The primary and reserve share the exact set of 16 first user turns and have distinct second turns and opaque IDs. The [overlap check](paired-capture-overlap-check.json) verifies those identities. The pinned TRAIN scan found zero bare or leading-space matches for all 48 distinct complete user turns.

The reserve was presealed before any fresh state run, as a separate test of opportunities for the native post-period lookup if the primary panel supplies fewer than 16 matched pairs reaching it after a correct first sentence. The primary panel keeps its original denominator and the reserve is reported separately when exercised.

All 32 processes exited zero, emitted first-turn EOS, and reached the second question. All 32 ordinary second replies hit the 48-token cap. The [source checker](source-check.json) verified all 32 original user spans and their dispatch rows.

The Wick root is `/mnt/plexpool/uor-r4-corpus/runs/20261121-codex-remaining-form/capture-reserve`. Reproduce from the [primary capture recipe](../capture/README.md) using this directory's [tool](tool), the binary `remaining-form-reserve-capture`, and an expected source-check count of 32.
