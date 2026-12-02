# Current-turn home discovery on Wick

The [order](ORDER.md) follows the [supplied-address home copy experiment](../codex-homevalue23/REPORT.md). The supplied and discovered addresses enter the same existing writer. The early job-address control tests admission; the retained late control supplies the correct address upstream and proposes the rival only at the final value read.

The dispatcher binds six absolute Wick inputs: prior executable, candidate, D11, supplied packet, blind packet and dispatcher. Prior and candidate supplied streams must match byte for byte. The blind packet contains the same ordinary conversation and inherited job coordinate and omits the home coordinate on every row. The locator consumes the role-framed prompt. An early rejection has no steps, attempts or EOS; the ordinary transcript replay remains a separate input-authentication check.

The independent recount reconstructs the current turn and checks its complete labeled home-value token sequence, including the original period, for a unique position. It reconstructs the original job independently in the previous user turn. This uses evaluation references only after generation and differs from the candidate's declaration-prefix scan. First wrong token and first wrong original source are tracked separately for every actual attempt. The calibration recovers the preceding 504 initial and 576 returned physically exact replies, rejects an equal-token replacement of the true home coordinate and treats an empty pass list as no generation. [Independent recount](evidence/recount.jq) · [Calibration](evidence/calibrate-wick.sh)

With the sealed Wick dependencies mounted, replay in a new sibling directory.

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-homelocate23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homelocate
out="$(dirname "$root")/locate-home-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$out"
```

The sealed [evidence archive and checksum](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/661069aee767c1fdf94aa8e8dcda98b03431f1f9/results/codex/homelocate-20261123) contains 5,758 members, including all five raw streams, the captured transcripts, independent grades, candidate executable, and 103 source files that differ from the pinned base. To reconstruct the writer source, unpack the [base source archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst) into an empty `writer/` directory, then unpack the new evidence archive in its parent directory. The Wick archive is at `/mnt/plexpool/uor-r4-corpus/archives/codex-homelocate-20261123`. The SHA-256 for the 26,459,940-byte evidence file is `41984f05bb2c88c2af07e6c4ae7348ef0c7d5609f2c0a90f4f2fb81a806ad277`. A fresh Wick replay reproduced all five raw streams and both grade outputs byte for byte. The archived source and individual members passed restore checks, and separately downloaded Hub and local copies passed checksum verification. [Wick replay](evidence/replay-fresh.check) · [Restore](evidence/archive.check) · [Hub verification](evidence/store-verify.check)

The initial summary exporter read the stop denominator from an absent field and wrote `stop_total: null` in `coverage.json`. The scored rows, first and returned grades and all outcome counts were already present in `joined.json` and `summary.json`. The archived capture and manifest retain that original run. The repository keeps the original exporter, coverage and grade manifest in [grade](grade) for FIT verification. The corrected exporter reads the returned stop denominator and rejects a missing or invalid count. Running it on both original and sibling raw results reproduced the same corrected manifest and coverage, with 360 of 360 stops passing, and the joined and summary grades remained byte-identical to the original. [Corrected coverage](grade/corrected/coverage.json) · [Verification](grade/corrected/replay.check) · [Correction manifest](grade/corrected/correction.sha256)

To reproduce the corrected readback on Wick, use the sealed original directory as the first argument in both invocations and supply an empty output path for each. The original directory retains the pre-dispatch FIT-pinned exporter.

```sh
bash "$unit/grade/corrected/grade-wick.sh" "$root" "$root/results" "$out/corrected-original"
bash "$unit/grade/corrected/grade-wick.sh" "$root" "$out/results" "$out/corrected-replay"
cmp "$out/corrected-original/READBACK.sha256" "$out/corrected-replay/READBACK.sha256"
```
