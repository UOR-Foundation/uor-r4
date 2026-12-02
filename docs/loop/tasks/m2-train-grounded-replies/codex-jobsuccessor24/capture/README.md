# Ordinary-client panel for the repeated job successor

Thirty-two matched stop/repeat pairs cross eight fresh job and home facts with
four request wordings. Every script begins with `Hello.`. The stock D11
client emits the first assistant reply. The second user turn gives the job
and home facts before the existing courtesy note, then adds
`A label reads: Your job title goes here.` before the request. The common
instruction and its stop/repeat direction are the only planned wording
differences within a pair.

The existing courtesy note contains ` Your` (2997) followed by ` pat` (1589).
The new label contains ` Your` (2997), ` job` (1541), and ` t` (259), the
start of ` title`. The genuine first generated job sentence is expected to
start ` Your`, ` job`, ` is` (435). Both user-side sources fall after the
original home period, inside the second user turn. Their physical addresses
are equal between the members of each matched pair. The assistant address is
the first generated position after the physical prompt and must be verified
from the candidate's actual trace.

## Archived calibration

Calibration added the label to all 64 prior #4243 prompts, retaining their
old IDs for comparison. Stock processes emitted and supplied the actual
assistant history. The existing sealed #4243 writer then ran directly in
its `job-authenticated` arm on those archived fixtures. All 64 retained the
same genuine history and original job and home copy intervals through both
periods. All 32 stops took the original verified EOS. Every repeat reached
the authenticated ` Your` at the fixed decision boundary and exhausted
before ` job`, the behavior being extended in this unit. All 64 had the
divergent user successor. The archived calibration summary reports the
terminal state of each first attempt. [Calibration summary](receipts/calibration/summary.json)

The token-only preflight rejected the initial fact design, which shared
multiple initial tokens in at least one job/home pair. That design and its
partial preparation remain on Wick under `prepare-instrument-first`. The
final values retain known single-token color heads and use fresh complete
job and home values.

## Packets and replay

Run on Wick in a new directory with the files from this recipe. The
predecessor source checksum list and focused patch reproduce the expanded
capture and verification source from the #4243 capture recipe.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
bash stage.sh "$runs/20261124-codex-jobopener/capture"
bash collect.sh prepare
bash calibrate.sh
bash collect.sh seal
bash collect.sh capture primary
bash collect.sh verify primary
bash replay.sh . primary replay-stock
```

The seal checks the predecessor archive and pinned training stream before any
fresh stock process runs. The stock runner opens a new process per script and
records its stdout, stderr and exit status, including unavailable cases.
The verifier authenticates the emitted first reply, both literal user
turns, role markers and the full physical prompt. A fresh replay reloads
every stock case and compares all raw and packet digests.

| File | Contents |
|---|---|
| `manifest.json`, `scripts/` | Opaque case IDs, pair membership and literal stock scripts |
| `expected-unlocated.json` | Expected token references and period offsets frozen before dispatch |
| `blind.json` | Actual physical second-turn prompt tape for reached cases |
| `spans.json`, `first-home.json`, `pending.json` | Inclusive original intervals and supplied actions |
| `rival.json` | Predecessor courtesy-note opener address |
| `successor-rival.json` | Strict sidecar with only row ID and the label's zero-based `rival_your_index` |
| `successor-reference.json` | Independently inspected source indices, token IDs and lengths for the new probe |
| `reference.json`, `copy.json` | Literal references through EOS, user ranges, original address map and genuine stock token arrays |
| `paired.check`, `census.json`, `stock-transcripts.jsonl` | Pair integrity, stock results through EOS, and literal user and emitted assistant text |

Physical token indexes are zero-based. Original value copy intervals include
their periods. User, sentence and prompt bounds use half-open ranges.
The capture recipe executes the diagnostic writer solely on the archived
calibration fixtures.

## Fresh stock results

The design sealed at 20:31:24.535 UTC before the first fresh stock process
at 20:31:24.855 UTC. The archive check covered 311 manifests and 91,855 rows,
including the #4243 primary capture. It found zero shared script IDs, zero
matching second turns and zero occurrences of any of the 16 complete fact
values. The pinned training stream contained zero exact encodings of the
64 second turns and 16 values, with or without a leading space. The shared
greeting was present in the archive and absent from the training stream.
[Novelty census](receipts/primary/novelty.json) · [Design seal](receipts/DESIGN.sha256)

All 64 first replies emitted EOS and became the actual history in the
second prompt. The first prompt and first reply had 13 tokens each. Second
prompts spanned 126–143 tokens, including 90–107 tokens in the second user
turn. Original job intervals spanned 7–9 tokens and home intervals 5–7,
including their periods. The reference replies spanned 20–34 tokens
through EOS, inside the 48-token limit. The user label's ` Your` sat at
index 82, 83 or 84 across the 64 prompts.
[Physical lengths](receipts/physical-lengths.json) · [Pair checks](receipts/primary/paired.check)

Every stock second reply first differed at offset 2, where the reference
requires ` is`. All 64 hit the token cap. Zero copied the original first
job through its period or finished the complete reply through EOS. The
independent replay reproduced all 192 raw files and 16 packet files byte
for byte.
[Stock census](receipts/primary/census.json) · [Literal stock pair](receipts/pair-example-stock.json) · [Readback](receipts/readback.check)
