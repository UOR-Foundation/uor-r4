# Wick capture for repeated job value entry

The unmodified D11 client failed at the connector on all 64 fresh second
replies. The first wrong token was at zero-based offset 2, where the
reference requires ` is` (435). All 64 replies reached the 48-token cap.
Zero copied the first job through its period or completed the reply through
EOS. Each first reply reached EOS and became the actual history in its
second prompt. [Stock census](receipts/primary/census.json) ·
[Literal stock pair](receipts/pair-example.json)

## Archived cancel probe

The sealed [#4244](https://github.com/UOR-Foundation/uor-r4/pull/4244)
`next-authenticated` executable ran in a fresh process using all 64 original
#4244 ordinary-client fixtures and the six sealed writer inputs. Its
complete output matched the released #4244 output byte for byte. All 64
first attempts copied both original facts through their own source periods.
All 32 STOP cases ended with the verified EOS after the second sentence.
All 32 repeats reached the authenticated ` Your job`, emitted the next
` is` from the ordinary Ladder with no source or outgoing cursor, and then
emitted the shared color with no physical source. Both original candidate
spans were valid and had different second token IDs in all 64 cases.
[Calibration summary](receipts/calibration/summary.json) ·
[Wick checksums](receipts/WICK.sha256)

## Fresh matched pairs

The study crosses eight new job/home pairs with the four request families
from #4244. Within each pair, the requested third sentence is the planned
difference. The greeting, original fact order, both user decoys, and final
job question retain the #4244 wording. Each row's two physical spans share
a color token and diverge on the next token. The eight color codes are
distinct. Job spans take 7–11 tokens through the period and home spans take
4–7, yielding six distinct job/home length combinations. Both periods map
to token 16 within the second user's original text. The literal references
take 18–38 tokens through EOS. [Pair checks](receipts/primary/paired.check) ·
[Physical lengths](receipts/physical-lengths.json)

The design was sealed at 21:15:30.581 UTC on 24 November 2026. The first
stock process started at 21:15:30.934 UTC. The archive check covered
320 manifests and 92,431 rows, including the released #4244 primary
capture. It found zero shared script IDs, exact second-turn matches or
occurrences of any of the 16 complete fact values. The pinned training
stream contained zero exact token encodings of the 16 values and 64
complete second turns, with or without an initial space. The greeting occurs
in the archive and has zero exact encodings in the pinned training stream.
[Design seal](receipts/DESIGN.sha256) · [Novelty census](receipts/primary/novelty.json)

## Reproduction and readback

The verified Wick capture is under
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-jobvalueentry/capture`.
To reproduce it in a new capture directory, stage this recipe there and
run the following on Wick. The [predecessor checksums](predecessor.sha256)
pin each reused recipe file. The focused patch assigns this unit's pair
prefix, seals its archived cancel probe, and adds verification of each
physical value span to the packet. During staging, the first patch attempt
failed to apply its last hunk. The partial application was preserved under
`stage-first-attempt`, and the final patch applied cleanly to fresh copies
before panel preparation.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
bash cancel-wick.sh
bash stage.sh "$runs/20261124-codex-jobsuccessor/capture"
bash collect.sh prepare
bash collect.sh seal
bash collect.sh capture primary
bash collect.sh verify primary
bash replay.sh . primary replay-stock
bash check-wick.sh .
```

The writer inputs are `blind.json`, `spans.json`, `first-home.json`,
`pending.json`, `rival.json`, and `successor-rival.json`. The grader
reference, originals, and physical tape cross-checks are in
`reference.json`, `copy.json`, and `value-reference.json`. Value bounds are
zero-based and include the period. User bounds are half-open. Every
attempt retains stdout, stderr, and exit status. A new client process ran
each case in both collections. The second collection reproduced all 192
raw files and all 17 packets byte for byte. [Readback](receipts/readback.check) ·
[Checksums](receipts/WICK.sha256)
