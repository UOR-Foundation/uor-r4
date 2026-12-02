# Matched fourth-home capture

The panel crosses eight new job/home values with four new instruction wordings.
Within each pair the last instruction alone selects stop or a fourth home
sentence. Each pair shares job and home value head token IDs and differs at
the second value token. The job address is the equal-token wrong-source
control for home entry. The inherited user-opener and successor decoys and
question remain fixed. The original values, wording, per-prompt scripts and
expected token strings were sealed before the held stock capture.

All 64 stock rows reached the second turn after their genuine first assistant
reply and actual EOS. The scorer reconstructs the second tape from that stock
history and a typed protocol encoding of the original second user turn. It
locates both original spans, including each physical period, inside the
second user turn. Expected output and expected addresses come from the
declared values and original user tape. The stock replies only supply the
preceding history, the raw prompt tape and the baseline result.

Expected targets take 25–33 tokens for STOP and 33–43 for HOME, including
EOS. All 64 stock second replies first differ from the reference at offset 2
and reach the 48-token cap. A new stock process per case reproduced all 192
raw files and 17 packets byte for byte.

The overlap screen checks 342 prior manifests, 93,711 rows, 187,134 archived
turns, and the pinned training stream. All 16 complete values and 64 full
second turns have zero matches. Prior complete values are checked as
case-insensitive literal substrings and full second turns as exact strings.
The training checks tokenize each value and full second turn with and
without a preceding space. The greeting was deliberately inherited.

## Reproduce on Wick

Stage the four top-level recipe files in the new capture directory. The
recipe verifies the predecessor sources and reuses the archived capture
calibration with the pinned D11 and tokenizer.

```sh
bash run-wick.sh prepare
bash run-wick.sh collect
```

The sealed source, scripts, raw files, packets and stock replay stay at
`/mnt/plexpool/uor-r4-corpus/runs/20261124-codex-hometransfer/capture`.
The six writer inputs are `primary/{blind,spans,first-home,pending,rival,successor-rival}.json`.
`primary/reference.json` is reserved for scoring. The inherited panel generator
uses the same pair prefix for its pair IDs. Each issued script ID is a hash
of its two original user turns and has zero prior matches.
