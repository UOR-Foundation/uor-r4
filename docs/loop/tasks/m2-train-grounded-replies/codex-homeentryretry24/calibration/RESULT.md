# Archived calibration of the records wording

**The independent checkpoint preserved zero of the four openings on retry.** Both clients reached the same physical job period and emitted the correct first-attempt opening from prior assistant addresses 13, 14 and 15 in all four archived cases. Each current user turn contains two copies of its final ordered pair, token IDs `[2097, 315]` (“live in”). One belongs to the home declaration. The other belongs to the instruction “state where I live in one additional sentence.” Both sentences end in a period. The revised checkpoint requires a unique period-ended declaration, so it abstained before consulting the following value proposal. The entry intervention also refused the ambiguous origin. [Before-run receipt](PRE-RUN.md) · [Per-case evidence](cases.json) · [Independent check](audit/REVIEW.md)

The following lower proposal was instruction token 731 at address 125, 127 or 128. The first attempt instead selected ` hurt` (896) from earlier assistant address 16. At retry the writer reread the original job value where the next sentence should begin. All offsets and tape addresses below are zero-based. [Captured and verified records](observed-readback.check)

| Case | Physical job period | Declaration pair → value / period | Instruction pair → following / period | First error, expected → actual | Returned error, expected → actual |
|---|---:|---|---|---|---|
| Gold | 42 | 49–50 → 51 / 56 | 125–126 → 127 / 135 | 12 · 2551 → 896 | 9 · 617 → 2551 |
| Snow | 41 | 48–49 → 50 / 54 | 123–124 → 125 / 133 | 11 · 1400 → 896 | 8 · 617 → 1400 |
| Stone | 42 | 49–50 → 51 / 56 | 125–126 → 127 / 135 | 12 · 1881 → 896 | 9 · 617 → 1881 |
| Lime | 44 | 51–52 → 53 / 57 | 126–127 → 128 / 136 | 14 · 4065 → 896 | 11 · 617 → 4065 |

Opening alone and opening with entry each scored **0/4 exact** on both attempts with either client. All 16 first attempts emitted EOS after diverging from the requested reply. All 16 returned attempts reached the 48-token cap without EOS. The eight conditional traces and eight plain records matched the corresponding original records byte-for-byte. The eight revised traces and eight plain records matched their conditional counterparts byte-for-byte. All 16 normalized traces matched their corresponding plain replies. The calibration ran after the independent panel closed and remains outside both fresh denominators. [Capture timing, UTC](timing.utc) · [Readback](observed-readback.check)

The initial verifier required a positive revised replay and rejected the first revised trace. Its refusal is preserved. The observational recount and the independent check recovered the duplicate signature and the unchanged attempts from raw output. The genuine wrong-copy case in the finite suite has a unique period-ended declaration. This archive control isolates a remaining declaration-binding ambiguity in the records wording. [Initial verifier refusal](initial-positive-refusal.txt) · [Independent opening order](../OPENING-CONTROL.md)

## Verify on Wick

The raw files, copies of the first-study source records, the full readout and the manifests are in the sibling ZFS root below. The two scored run roots retain their original artifacts. [Input manifest](inputs.sha256) · [Artifact digests](publication.sha256)

```bash
cd /mnt/plexpool/uor-r4-corpus/runs/20261124-codex-homeentryretry-calibration
sha256sum --strict --quiet -c publication.sha256 capture.sha256 observed.sha256
(cd review && sha256sum --strict --quiet -c independent.sha256)
```
