# Matched stock capture at the third-job release

All 64 stock first replies emitted EOS and became genuine history in the
second turn. Every stock second reply first differed at offset 2, where the
reference calls for ` is` (435), and reached the 48-token cap. Zero reproduced
the first job through its period or completed the requested reply through EOS.
A separate process per row in a fresh directory reproduced all 192 raw files
and all 17 packets byte for byte. [Stock census](receipts/primary/census.json) ·
[Replay receipt](receipts/readback.check)

## Archived calibration

The sealed [#4245](https://github.com/UOR-Foundation/uor-r4/pull/4245) executable
replayed `value-job` in a new Wick process using the six packets from the
verified archive. Stdout and stderr matched the archived stream byte for byte.
All 32 repeat requests entered the original job through `Entry::Next`,
traversed its physical addresses through the inclusive period, armed release,
and executed the next lookup with the period cursor and no active copy. Four
ended exactly at the requested EOS. On the other 28, the lookup returned
` You` from the first home opener and emitted it without a named source. Of
those, 16 reached the 48-token cap and 12 ended on a late EOS. The 32 archived
two-sentence stops all ended exactly through EOS. [Calibration receipt](receipts/calibration/summary.json)

The first calibration check incorrectly required every overlong reply to cap.
Its replay was byte-identical, and the gate then distinguished cap from late
EOS. The first fresh stock verifier also compared the fourth source field
between both members of each pair. Since that field records the fourth
requested source, the corrected verifier compares physical sources through
the third sentence and checks the fourth source separately. Both failed
attempts remain on Wick. [Calibration failure](receipts/calibration/failure.txt) ·
[Stock verifier failure](receipts/stock-first-attempt/failure.txt)

## Fresh stock panel

The 32 pairs cross eight new same-color job/home combinations with four
request wordings. One member stops after the original job, original home,
and repeated original job. The other asks for a fourth sentence repeating
the original home and then stops. Only the final action phrasing differs
within a pair. Both turns use the stock client under the pinned D11,
tokenizer and protocol 2 with a 48-token cap. The actual first assistant
reply and its EOS are part of the second prompt. The two decoys and the
final job question are inherited from #4245. Each original job and home
has the same first value token and unequal second token IDs. The third
job copy references the same original addresses as the first, and the
requested fourth home references the same original addresses as the second.
Expected replies take 26–31 IDs through EOS on STOP and 35–41 on HOME.
[Paired verification](receipts/primary/paired.check) · [Length census](receipts/physical-lengths.json) ·
[Literal pair and stock replies](receipts/pair-example.json)

The overlap screen checked 328 archived manifests, covering 92,943 rows,
plus the pinned training stream. None shared a script ID, a full second
turn, or any of the 16 complete fact values with the new panel. The archive
screen checks for complete values as literal substrings. The training screen
checks exact token encodings, with and without an initial space. The
inherited greeting occurs in the archive. [Novelty receipt](receipts/primary/novelty.json)

## Wick replay

The capture lives at
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-thirdjobaction/capture`.
Stage the recipe in a fresh Wick capture directory. The upstream hashes pin
the #4245 source. The overlay only changes the capture, reference and
verification logic.

```sh
runs=/mnt/plexpool/uor-r4-corpus/runs
bash calibrate-wick.sh .
bash stage.sh "$runs/20261124-codex-jobvalueentry/capture"
bash collect.sh prepare
bash collect.sh seal
bash collect.sh capture primary
bash collect.sh verify primary
bash replay.sh . primary replay-stock
bash check-wick.sh .
```

The six runtime inputs are `blind.json`, `spans.json`, `first-home.json`,
`pending.json`, `rival.json`, and `successor-rival.json`. `first-home.json`
supplies `home` and `pending.json` supplies `job` on all 64 rows. The rival
packets point at the actual inherited user decoys on each prompt tape.
The score-time `reference.json` holds the action, the output IDs including
EOS, and a parallel map of zero-based source addresses on each copied value
and inclusive period. Frame tokens and EOS have null source. `third_period`
and `fourth_period` locate periods in the expected reply, and `fourth_period`
is null on STOP. All raw stock files and packet hashes are in the
[primary manifest](receipts/primary/CAPTURE.sha256) and the
[replay manifest](receipts/replay-stock/CAPTURE.sha256).
