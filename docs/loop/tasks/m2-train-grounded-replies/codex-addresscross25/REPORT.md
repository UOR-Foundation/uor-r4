# The first job address and the successor of the repeated opener

Codex, 25 November 2026. **No arm completed both members of any of the 64 fresh stop/repeat pairs.** Selecting the final question's address for the first ` job` recovered all 64 stops. Every one survived a real retry. Reading one generated successor after the repeated ` Your` then restored ` job is` on all 64 repeats. Forty-eight reached the correct third period and continued past it. Sixteen first diverged inside the value. The stock client returned zero exact fresh replies. [Registration](ORDER.md) · [Every first and returned error](evidence/fresh-cases.tsv)

## Exact through emitted EOS

Each row used the same saved D11, integer writer, copy path, retry, tokenizer, cap of 48 and two-turn user scripts. Each pair consists of opposite instructions with the same facts, wording family and actual generated assistant history before the instruction. The eight value tuples cross job-first and home-first declarations with four request wordings. Within each tuple the two values start with the same ID and differ at the next one. All 128 fresh replies actually retried in every arm. The counts below hold separately for the first attempt and for the returned reply. [Frozen inputs and signed controls](panel/RECEIPT.md) · [All 33 measured cells](evidence/counts.tsv)

| Source of the first ` job` | Read after the repeated ` Your` | Exact stops / 64 | Exact repeats / 64 | Both exact / 64 |
|---|---|---:|---:|---:|
| Stock, unsupplied action | Native | 0 | 0 | 0 |
| Native, supplied correct action | Native, authenticated generated, or wrong-user | 32 | 0 | 0 |
| Terminal user question, supplied correct action | Native, authenticated generated, or wrong-user | 64 | 0 | 0 |
| Original job declaration, supplied correct action | Native, authenticated generated, or wrong-user | 0 | 0 | 0 |

Each of the three successor choices in a grouped row was run separately. The unmodified supplied-action interface also scored 32 stops and zero repeats. The two separately captured signed predecessor controls reproduced their corresponding candidate outputs across all 148 scripts. Every arm kept all 16 previous regression replies exact on the first attempt and in the returned output. Twelve actually retried in each arm, and all 12 stayed exact. On four historical stops, stock fell from four exact on the first attempt to zero on return. Native and question addresses with the supplied action kept four of four. Forcing the declaration gave zero of four on either attempt. [Address comparisons and retries](evidence/address-comparisons.json) · [Source and build checks](PRE-RUN.md)

## The first wrong token

**First ` job`, output offset 1.** With native lookup the job-first order used the terminal question and the home-first order used the declaration. In each order, forcing the other occurrence changed only the source word at offset 1 on 64/64 otherwise matched prefixes. The emitted ID stayed 1541 and the slot stayed fixed. The next ID and its physical source changed on 64/64, on both attempts. Selecting the question restored ` is` (435) in every home-first reply. Forcing the declaration made all 64 job-first replies emit ` t`, ` s` or ` to` at offset 2. The corresponding natural-direction controls preserved the entire raw pass, 64/64 per order and attempt. On one home-first repeat the declaration was at address 51, the terminal question at 147, and selecting 147 allowed the ordinary connector and first value to read addresses 52 and 53. The role of the address that names ` job` changes the following lookup even when the output so far is identical. [Bidirectional address checks](evidence/address-comparisons.json) · [Physical trace examples](evidence/examples.jsonl)

**After the repeated ` Your`.** Holding the question address and supplied action fixed, the native lookup exhausted before ` job` in all 64 repeats, at offsets 21, 23 or 24. On every repeat in both attempts the generated successor supplied exactly one authenticated ` job`. The wrong-user control proposed the same two IDs, failed the same address check and preserved native exhaustion. In the home-first example, generated addresses 155 → 156 and user addresses 82 → 83 both spelled ` Your job`. Only 156 was emitted. The next ` is` and first value token had no recorded physical source on all 64 repeats, and none entered the original job cursor for the third sentence. [True successor](evidence/contrast-question-generated.json) · [Wrong address](evidence/contrast-question-wrong-user.json) · [Examples with proposed and emitted addresses](evidence/examples.jsonl)

| First remaining error with both successful interventions | Repeats | Zero-based offset | Outcome |
|---|---:|---|---|
| Emitted ` You` (617) for EOS (1) | 48 | 29, 30, 35 or 36 | Entire repeated sentence matched through the period, then generation continued to the cap. |
| Emitted ` sandbox` for ` c` in *old cotton spool winder* | 8 | 27 | Second token of the repeated value was wrong. EOS arrived later. |
| Emitted ` we` for ` paper` in *fine paper lantern folder* | 8 | 27 | Second token of the repeated value was wrong. EOS arrived later. |

Both declaration orders and both attempts had the same split. Under stock, the first job-first error was ` A` at home release on all 64 replies, where EOS or ` Your` was due. The 64 home-first replies failed earlier at ` is`. The supplied-action native baseline also recorded eight first-pass releases on an already-wrong prefix. They accepted an instruction-backed job span and the correct home span. Forcing the declaration produced 16 such releases and forcing the question produced zero. No off-target release occurred in a returned attempt. [Repeated value sources and error pieces](evidence/repeated-value.tsv) · [All token IDs, error offsets and pair IDs](evidence/fresh-cases.tsv) · [Off-target census](evidence/address-comparisons.json)

## Implication for the native student

The early crossover identifies a concrete target for learning the source of an emitted token. The late comparison establishes that a generated source can supply the missing successor. Its address guard and the supplied stop/repeat action are explicit research controls. This fixed-frame serving experiment establishes neither an independently learned selector nor an M2 result. A correctly spelled third sentence frequently occurred without entering the verified value cursor. Scoring text alone would miss that distinction. [Reader fitness and scope](panel/FIT.md) · [Prior wording transfer study](../codex-homereleaseaction24/confirmation/REPORT.md)

For the next comparison, hold the recovered opening, retry and supplied action fixed. At the repeated job's first value token, compare entering the original current-user job span with native entry and an equal-first-token home span. Independently test consuming the final requested action at the verified third period. Include fresh requests for a fourth home sentence as well as stops so an unconditional EOS fails the control. Record the source through the period, first error and complete pairs on both attempts. This locates what the existing cursor and release logic can recover before training the native student to select these addresses and actions from wording.

## Reproduction

All model execution ran on Wick as integer serving. Two independent graders agreed on all 1,628 cases across 33 streams. There were 592 raw-word parity comparisons and 1,184 checks on the unchanged prior replies and prompt tapes across the eight crossed contrasts. The Wick ZFS archive restored and verified 22,706 files, regenerated all 33 primary grades, and reproduced 44 complete two-turn traces from the restored binaries. Runtime source `3c590caf83257f9750c66d5b76d7385d7579fbd0` was fixed before the prospective run. [Independent checks](audit/README.md) · [Grader agreement](evidence/totals.json) · [Restore procedure](RESTORE.md) · [Verified restore receipt](evidence/restore.check)
