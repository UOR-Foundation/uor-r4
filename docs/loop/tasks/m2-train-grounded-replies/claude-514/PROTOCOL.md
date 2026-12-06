# claude-514 PROTOCOL — sentence-pooled ceiling probe [claude]

Written before any real input was read. The ORDER's "Red-team revision" is the specification; this file fixes commands, recipes, splits and gates. No sealed panel is read. Wick CPU, 4 pinned cores, nice 10.

## Inputs (pinned by hash in every report)
- Dialogs: the claude-477 `v2-noack` TRAIN file, sha256 0a3fdf87c1e7af60a63f6bbcc09073727e40926945da8e0a31aa97459ebe65fe.
- Tokenizer: sha256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377 (the tool refuses any other).
- Model, gated: `f0` (sha256 8b67ccef…, recorded in full by `extract`). Reported beside it, same commands: claude-468 s5000 and Stage 2 `stage5`.

## Commands (binary `claude514-ceiling`, built with `cargo build --release` in `claude-514/u`; for the 1,024-wide models `f0` and claude-468, `cargo build --release --features d1024`, added 6 Dec after `extract` stopped on a width assertion with no number produced)
```
extract   --model <UORBFY04> --tokenizer <json> --dialogs <json> --out <dir>
selfcheck --dir <dir> --model <UORBFY04> --tokenizer <json> --dialogs <json>
fit   --dir <dir> --split new-dialogs  --out <dir>/maps-nd.bin --report <dir>/fit-nd.json
score --dir <dir> --split new-dialogs  --maps <dir>/maps-nd.bin --report <dir>/score-nd.json
fit   --dir <dir> --split new-wordings --out <dir>/maps-nw.bin --report <dir>/fit-nw.json
score --dir <dir> --split new-wordings --maps <dir>/maps-nw.bin --report <dir>/score-nw.json
fit   --dir <dir> --split new-wordings --shuffle-labels --out <dir>/maps-nw-shuf.bin --report <dir>/fit-nw-shuf.json
score --dir <dir> --split new-wordings --maps <dir>/maps-nw-shuf.bin --report <dir>/score-nw-shuf.json
```
`f0` carries no in-context read; for it `extract` and `selfcheck` take `--attach-kv-seed 20261130`, which attaches the untrained read the trainer attaches (trunk unchanged) so the frame `n` and the maps' initial values exist. Its native baseline is then an untrained read and is labelled so. Added 6 Dec after the first `extract` stopped with "model must carry a KV read"; no number had been produced.

`selfcheck` must exit 0 before any `fit`. Each command runs once per model; outputs are never overwritten.

## Elections
One per reply. Candidates: sentences of user-message content before the question, cut at the full-stop token and at message ends, no BOS or role-marker token in any range. Question: the last sentence of the latest user message. Query and keys: integer floor means of the normalised frame `n` (512 coordinates) over the sentence. Gold: the candidate holding the whole gold span (longest reply run found in the user text). Elections with no gold or one candidate are counted and take no part in fits or rates.

## Splits
- `new-dialogs`: FNV-1a 64 of the dialog id, mod 5 = 4 is held out.
- `new-wordings`: within each kind, FNV-1a 64 of the question string (an earlier-stated capitalised name replaced by `{NAME}`), mod 4 = 3 is held out.

## Fit recipes (claude-499's, unchanged)
Training pairs: gold against each other candidate of a fit election. Butterfly-class map (the candidate): initialised from the snapshot's own Wq and Wk, Adam in f64, 2,000 steps, claude-499's loss and constants. Full-rank bilinear (reported only, not an upper bound in the strict sense: it overfit in claude-499): ridge λ = 1e-3 × mean kernel diagonal, conjugate gradients, on the first 8,192 pairs. No softmax, sigmoid, tanh or exponential anywhere.

## Reported, on held-out elections with at least two candidates
Butterfly, bilinear, raw pooled dot, chance (mean of 1/candidates), most recent statement, native single-frame score; each overall, per kind, per candidate count (2, 3, 4+), per gold position (first, middle, last). Control (i): query taken from another held-out election with a different question. Control (ii): the label-shuffled fit, a pipeline check with no gate.

## Gates (copied from the ORDER, revision item 5; butterfly-class map, model `f0`)
- **PASS:** new dialogs ≥ 90%; new question wordings ≥ 80%; at least 10 points above the best baseline on both axes; ≥ 75% on elections with four or more candidates (if under 200 such elections exist, a draw of the same generator with three to five stated attributes is added before the fit); control (i) within 5 points of chance.
- **KILL:** new question wordings < 65%, or under 5 points above the best baseline on either axis, or control (i) fails.
- Each gold position with at least 200 elections must clear the KILL bar on its own.
- **Between:** unresolved, one decision review, no second probe.

## Stated before the run
The numbers of candidates per election in this file are not yet known. `extract.json` reports the histogram first; if fewer than 200 held-out elections have four or more candidates the added draw is generated and its hash recorded before any fit.

## Result note (6 Dec, after the run)
Run on Wick 05:13Z to 06:11Z, head ff62e50a, binary sha256 febba37c…2a28a1 (`--features d1024`). Report hashes, f0: extract d8451542…219d88, fit-nd 773ea06f…f48268, fit-nw 5f1dda9f…f014b6c, fit-nw-shuf 1f48a1d6…8fa048, score-nd 9f59e95c…e56cfd9, score-nw 7a2c4d5a…a9ca59e, score-nw-shuf dbf050e4…1a6d31. claude-468: extract e2e36549…f1361c4, fit-nd f8961623…bee242, fit-nw de528b24…0a16398, score-nd 41bd3114…25c81c3a7, score-nw 705ac2d8…4219a56. Deviation: the conditional added draw for four-or-more-candidate elections (164 and 187 held out, under 200) was not generated before the fits; that gate is not counted (REPORT negative 3).
