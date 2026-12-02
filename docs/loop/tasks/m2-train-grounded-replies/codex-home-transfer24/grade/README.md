# Fourth-home offline scoring

The scorer receives the immutable runtime output and independent physical
references. On each of the 32 matched pairs it chooses the correct constant
third action after generation, retaining both constant-action views in the
per-case scores. Each of the five arms has 32 STOP and 32 HOME requests.
Every raw stream contains all 64 issued IDs in order. The 10 full streams
exercise both directions for every prompt.

Per attempt, the scorer verifies emitted IDs and physical addresses against
the original and generated tape, records the first wrong token and first
missing or wrong source, and distinguishes literal fourth-home alignment
from physical reading through the period. It reports early or missing EOS,
extra tokens, wrong or early period, terminal source, retries, raw step
counts, and paired release outcomes. It checks whether all STOP raw passes
and the common first-through-third-period prefixes match across arms. It
preserves the original runtime receipts, including the next ordinary
decision and original-versus-selected source addresses. Stock provides
tokens and stop labels but no physical reader steps.

Finite calibration uses an archived black case and eight labelled traces
to distinguish exact physical copy, literal-only alignment, an equal-token
source swap, a wrong period, early divergence, missing EOS, an extra token
before EOS, and early EOS. As an integration check, the scoring shell also
reproduced the predecessor's 28/32 literal fourth periods, 0/32 physical
fourth periods, 0/32 exact HOME, 32/32 exact STOP, and 0/64 exact stock.
That path reused identical predecessor streams as each arm, so it checks
denominators and action selection independently of the new writer.

On Wick, score without opening the model:

```sh
bash grade-wick.sh ../capture/primary/reference.json /path/to/raw /path/to/new-grades
```

Use raw filenames `native.json`, `entry.json`, `eos.json`, `both.json`,
and `decoy.json` for constant Home. Add `-stop` before the extension for
all five constant-Stop streams. The `decoy` arm
is the same-color original job source used in the fourth-home slot.
