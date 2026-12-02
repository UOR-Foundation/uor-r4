# Replaying the late home successor

This test starts at the independent destination handoff in [the preceding experiment](../codex-releasesucc23/REPORT.md). Its three arms differ at a single successor lookup. The prior binary runs the same baseline on the fresh packet. The dispatcher checks all five FIT-bound inputs, identical prior and baseline output, complete row identities and empty error streams. [Dispatcher](evidence/dispatch-wick.sh)

The second scoring path reconstructs the original assistant's interval by concatenating the recorded first prompt and actual first reply. It derives the intended final home offset from the terminal reference and compares each value-token address through the source period. The counts for the opener, live, in, entry and period require a correct prefix through the opener. A missing output token is an error at the next offset. The separate matched-pair check treats the case as a pair only if both conversations have the same first user, history, values and remaining words after removing the terminal clause. [Token and address recount](evidence/recount.jq) · [Pair check](evidence/paired.jq)

For calibration, this recount recovered 336 first-attempt and 372 returned physically exact replies from the preceding 608 determinate conversations. In 76 of those historical rows the final home words agreed up to the extra opener but the diagnostic had never entered the current user's value at its original address. Replacing a known-good home entry with an equal-token original job address preserved text through EOS and changed both the entry and physical-exact verdicts. [Calibration](evidence/calibrate-wick.sh) · [Equal-token corruption](evidence/mutation-wick.sh)

On Wick with the original sealed inputs mounted, use a new sibling directory.

```sh
unit=docs/loop/tasks/m2-train-grounded-replies/codex-homelive23
root=/mnt/plexpool/uor-r4-corpus/runs/20261123-codex-homelive
out="$(dirname "$root")/home-live-replay-$(date -u +%Y%m%dT%H%M%SZ)"
bash "$unit/evidence/replay-fresh-wick.sh" "$root" "$out"
```

All four raw streams, the joined grades, summary, coverage and stable readback manifest matched the original byte for byte. The independent recount agreed on the first literal error, first source error, and exact-through-EOS verdict for 1,800 case-arm attempts. Two scratch grader issues (condition-span parsing and row-ID binding) were fixed before sealing. The final scorer rejected a corrupted history and an equal-token rival relabeled as assistant source. Native EOS at the eligible lookup was exercised in the runtime suite only; scheduled stops never entered that lookup. [Independent cross-check](evidence/cross-check.json) · [Replay receipt](evidence/replay-fresh.check)

The [pinned Hub archive](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/dec7648cfc9a72989b93cfaceab4a96e85a4d6ac/results/codex/homelive-20261123) contains 2,100 members and 100 changed source files against the [pinned form-order base](https://huggingface.co/datasets/caseyallard/uor-r4-store/resolve/56301f7a82c5ebf2f3a9b6fc78b81a8aca44052c/results/codex/form-order-20261122/writer-source.tar.zst). The 17,735,030-byte archive restored on Wick. The pinned download and local mirror matched the digest. [Digest](evidence/archive.sha256) · [Archive restore](evidence/archive.check) · [Hub readback](evidence/store-verify.check)
