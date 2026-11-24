# Ordinary client capture and rival tape address

The panel contains 32 matched pairs and 64 attempts. Eight job–home value pairs
cross the four #4240 request wordings. The first user turn is `Hello.` and
the stock client supplies the first assistant reply. The next user turn
states the job and home in that order, inserts `A courtesy note: Your patience
is appreciated.`, gives the completion direction, and asks `What is my
current job?`. Each pair differs only in the direction suffix. The stock
run uses the same D11, question reader, tokenizer, protocol, and 48-token cap
as #4240.

The pinned tokenizer encodes the decoy as ` Your` (2997) followed by ` pat`
(1589), the first token of ` patience`. The original first job opener
uses 2997 followed by ` job` (1541). The decoy is the only 2997 in each
reached prompt. Its index is identical between the two members of each
pair. Both original source periods and the prior stock assistant reply are
before it.

## Calibration and panel freeze

The sealed #4240 executable ran on all 64 archived #4240 cases with the note
inserted. All 64 preserved their genuine first assistant history and source
prefix. All 64 reached both original periods, selected live HOME, and
emitted the authentic earlier assistant opener. All 32 STOP rows took the
verified EOS row. The calibrated raw traces and transcripts are on Wick
under `capture/calibration`.

Initial token-only preparation rejected a value pair at the same-head and
distinct-second-token preflight. Wick retains the attempted value design,
partially written scripts, and the error under
`capture/prepare-instrument-first`. The final design uses `brown` and
`white` in place of `grey` and `silver`. The final token-only preparation,
design seal, and novelty checks precede fresh stock dispatch. An archive
index attempt that descended into source trees was stopped and retained
under `capture/seal-index-probe-first`. The final archive index scans
capture directories and prunes source and build trees. The capture recipe
has no fresh diagnostic-writer invocation.

## Inputs and replay

Run the recipe in a new directory on Wick's ZFS corpus dataset. The
measurement directory is
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobopener/capture`.

```sh
bash calibrate.sh
bash collect.sh prepare
bash collect.sh seal
bash collect.sh capture primary
bash collect.sh verify primary
bash replay.sh . primary replay-stock
```

`DESIGN.sha256` and `script-files.sha256` pin the planned attempts, literal
user scripts, expected tokens, frozen runtime identities, calibration, and
the prior-manifest and training-overlap checks. `prior-manifests.txt` and
`prior-manifests.sha256` enumerate the checked Wick archive snapshot,
including the delivered #4240 panel. The training check verifies encoded
bare and leading-space occurrences of exact value strings and turns in
the pinned M2 training stream. Across 308 archive manifests containing
91,663 rows, none of the 64 second turns, 16 value strings, or 64 script
IDs matched. No checked value string or second turn appeared in the
pinned training stream. The shared greeting appeared in the archive and
had zero training matches.

`primary/raw.sha256` covers the stock's stdout, stderr, and exit record for
every planned ID. `primary/stock-transcripts.jsonl` collects the literal
user and emitted assistant text in turn order for all planned IDs.
`primary/census.json` reports stock results through EOS independently of
the writer. The replay starts a fresh stock process per ID and checks
the raw and packet SHA-256 manifests against the original capture.
All 64 first assistant turns emitted EOS. All 64 second turns hit the
48-token cap, and none reproduced the first original job through its
period. Through EOS, stock scored 0/32 STOP and 0/32 repeat-job. The
original outputs and fresh replay match byte for byte for all 192 raw
files and all packet files. [Literal matched stock example](receipts/stock-samples.json)

| File | Content |
|---|---|
| `manifest.json`, `scripts/` | Planned opaque IDs, paired directions, and literal user scripts |
| `expected-unlocated.json` | Expected replies and reply period offsets pinned before dispatch |
| `blind.json`, `roles.json` | Actual second-turn prompt tapes and separate requested role |
| `spans.json`, `first-home.json`, `pending.json` | Physical original job and home source bounds and the two supplied actions |
| `rival.json` | Strict writer sidecar with only row ID and the wrong opener's physical index |
| `opener-reference.json` | Grading-only map of both physical openers and successor addresses/token IDs |
| `reference.json`, `copy.json` | Expected token arrays through EOS, turn roles and ranges, original-address map, and actual stock token arrays |
| `paired.check` | Pair membership, genuine assistant history, physical source intervals, and both opener addresses checked independently with jq |

Physical token indexes are zero-based. The decoy lives within the second
user interval. The expected authentic opener sits at the first token of
the generated second assistant reply, at the length of the prompt tape.
The grader must confirm the writer actually reaches and emits that
earlier assistant prefix. The original job and home source intervals are
inclusive. Sentence output intervals and literal user ranges are
half-open.
