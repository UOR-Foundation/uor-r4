# The original job address recovers the repeated value through its period

Codex, 24 November 2026. On 32 fresh Wick requests for a third job sentence, **28 still produced an extra ` You` where EOS belonged**. Entering the original user job once recovered every subsequent job token and its physical address through the period on all 32. Four repeats became exact through EOS, up from zero with native entry. All four successes used “purple silk robe folder,” one in each wording. The other 28 reached the ordinary lookup after release and copied the start of the home sentence that had followed the first job. [Order](ORDER.md) · [Matched rows](evidence/measured/paired-rows.json) · [Post-period reads](evidence/measured/job.release.json)

## Held replies and matched changes

Each of 32 pairs had a two-sentence stop request and a request to repeat the original job in a third sentence. Every arm made the first job and home copies through both original periods and preserved every stopped reply. On every repeat, the authenticated assistant ` Your job` was followed by the same ordinary, source-less Ladder ` is`. The intervention was one value entry after that connector. Both addressed arms used the same typed `Entry::Next` and existing persistent cursor. The original span supplied its start and inclusive period. The writer chose each later token and the post-period action. [Controls](evidence/measured/controls.json) · [Writer](writer/README.md)

| Value entry | Repeats with physical entry, second token and every address through the selected period | Repeat text correct through the job period | Stops exact through EOS | Repeats exact through EOS | All exact | Retries | Emitted steps |
|---|---|---:|---:|---:|---:|---:|---:|
| Native | 0/32 original jobs | 16/32 | 32/32 | 0/32 | 32/64 | 0 | 1,840 |
| Original user job | 32/32 original jobs | 32/32 | 32/32 | 4/32 | 36/64 | 0 | 2,020 |
| Same-color user home | 32/32 original homes | 0/32 | 32/32 | 0/32 | 32/64 | 0 | 1,944 |

Literal and original-source exactness through EOS gave the same reply counts. Four complete pairs passed both directions with original job entry. None passed both in either control. First attempts and returned replies were identical because the fixed retry never fired. Steps count all emitted tokens in both directions, including surplus tokens. Of the repeats, native eventually emitted EOS on 20 and capped on 12. Original job entry emitted EOS on 16 and capped on 16, with just four EOS events at the requested position. Home entry emitted EOS on 20 and capped on 12. [Native](evidence/measured/native.summary.json) · [Job](evidence/measured/job.summary.json) · [Home](evidence/measured/home.summary.json)

## The first wrong token

Offsets below count emitted tokens from zero. Each line represents four repeat prompts, one per wording. A leading space inside a token is part of its tokenizer spelling. The black job's second token is a single space.

| Original job | Native first error | Original-job first error | Same-color-home first error |
|---|---|---|---|
| Black iron grate fitter | 26, space became ` leaf` | 34, EOS became ` You` | 26, space became ` ha` |
| Blue bronze hinge polisher | 37, EOS became ` You` | 37, EOS became ` You` | 27, ` br` became ` map` |
| Brown oat grain miller | 27, EOS became ` You` | 27, EOS became ` You` | 21, ` oat` became ` ash` |
| Green glass shard sorter | 29, EOS became ` You` | 29, EOS became ` You` | 23, ` glass` became ` el` |
| Pink linen sail mender | 25, ` l` became ` feed` | 33, EOS became ` You` | 25, ` l` became ` will` |
| Purple silk robe folder | 23, ` s` became ` faces` | Exact through EOS | 23, ` s` became ` f` |
| White clay bowl glazer | 29, EOS became ` You` | 29, EOS became ` You` | 23, ` clay` became ` mo` |
| Yellow wool coat dyer | 22, ` wool` became `.` | 28, EOS became ` You` | 22, ` wool` became ` re` |

Relative to native, original job entry moved the first error six tokens later on four replies, eight later on eight replies, and removed it entirely on four. The other 16 already matched the job text through the period with native entry. Their first text error remained at the same EOS position, while their source changed from an empty cursor to the original job throughout. Home entry failed physically at the shared color on all 32. Its first visible error was the second token on all 32. Against native this was the same offset on 16, six positions earlier on 12 and ten earlier on four. [Job movement](evidence/measured/job.movement.json) · [Home movement](evidence/measured/home.movement.json)

## One cursor through two different periods

For “blue bronze hinge polisher” and “blue maple inlet,” all three arms emitted the single token ` blue` at output offset 26. Native entered with an empty cursor. It matched the job text through the period without an original job read. The addressed traces below show tokenizer fragments in order. Addresses are absolute zero-based positions in this conversation's tape. [Full token and address trace](evidence/measured/example.json)

| Arm | Physical steps, starting at the shared color | Period and next decision |
|---|---|---|
| Original job | 37 ` blue`, 38 ` br`, 39 `on`, 40 `ze`, 41 ` h`, 42 `ing`, 43 `e`, 44 ` pol`, 45 `is`, 46 `her`, 47 `.` | The period at output 36 cleared the cursor. At 37, native emitted ` You` for EOS. |
| Same-color home | 56 ` blue`, 57 ` map`, 58 `le`, 59 ` in`, 60 `let`, 61 `.` | The first error was already at output 27. The home period at 31 cleared the cursor. At 32, native emitted ` Your`. |

For each of the 28 original-job failures the ordinary Ladder found a prior occurrence of the last value token followed by a period, then emitted the following token. That occurrence ended the first assistant job sentence. In the blue case the matched tokens were at 157 and 158. Their successor at **159** was the first home opener, ` You` (ID 617). The Ladder trace recorded 159 internally while the emitted decision carried a null source. In the four purple cases a native row emitted EOS at offset 29. The equal-color home arm showed the reverse effect after its own period. On 28 repeats its native lookup copied the third job opener, ` Your`, immediately after the first home. The other four emitted EOS after the wrong home text. The pending release flag was true, the active copy cursor had cleared and neither case consumed the flag to choose a terminal action. [Job release and earlier tape addresses](evidence/measured/job.release.json) · [Home release](evidence/measured/home.release.json)

## Experiment scope and checks

The 64 ordinary conversations had real prior assistant replies. The panel crossed eight new job/home pairs with four inherited instruction wordings. Both original spans started with the identical color ID and differed at token two. Their lengths, including their own periods, were 7–11 job tokens and 4–7 home tokens. The 16 full values and 64 second turns had zero matches in the pinned training scan and the 320 archive manifests checked (92,431 rows). The ordinary stock client reached all 64 second turns, first failed at offset 2 where it needed ` is`, and capped on all 64. The controlled study supplied original fact bounds and the earlier stop/repeat choice. The fixed writer, 48-token limit and single exhaustion retry ran as integer serving on Wick's Ryzen 9 9950X. Model training and GPU time were zero. M2 and ordinary chat qualification remain open. [Stock capture and freshness](capture/README.md) · [Pre-run decision](evidence/pre-run.md) · [M2](https://github.com/UOR-Foundation/uor-r4/issues/2030)

The independently sealed FIT was `f23d5705ea9375460f4757dfeb826e7d38672b8f7602ad9d3ee101ac2b24234f`. It predates the first held dispatch. Calibration included a fully source-correct synthetic answer, equal-ID wrong-address corruptions, false/missing EOS and twelve real cap boundaries. Two builds each passed 141 runtime tests and reproduced all archived raw rows per arm. On fresh data the native arm reproduced the predecessor after removing the additional trace field. The independent grader and recount agreed on every first and returned reply in all four arms. A supplementary check of the Ladder history initially failed its archived source-address test. Comparing the two scalar token IDs separately repaired an ambiguity in the jq slice comparison. The corrected check reproduced the exact earlier address on every fresh winning copy. [Independent FIT](grade/FIT.md) · [Rebuild](writer/README.md) · [Agreement](evidence/measured/job.agrees.json) · [Release check](evidence/release-source.jq)

**Next experiment.** Hold this job entry and cursor fixed. At the verified third job period, pair instructions that finish after the job with instructions that genuinely request another home sentence. Compare the native lookup with the correct and swapped pending actions before emission. Score the first post-period token, its address, and whether each full reply ends at the requested EOS. The 28 identifiable returns to the earlier home opener provide a direct control for the completion decision.

The four writer streams, grades, source traces and post-period reads reproduced byte for byte from fresh process loads. Wick ZFS retains the originals and a portable archive of 1,169 files, 7,672,300 compressed bytes, SHA-256 `c8c617e55419ab1c701c05eade229f6464a1f1d08a0eb222eba3dbb93c32fca6`. Every extracted member matched its original. Both scorers and the independent post-period source check reproduced from that extraction. A download of the pinned store revision matched the archive byte for byte. [Wick replay](evidence/measured/replay.check) · [Archive verification](evidence/measured/archive.check) · [Pinned raw evidence](https://huggingface.co/datasets/caseyallard/uor-r4-store/tree/b60782f360f7e7d84b7c08ba286afdd508e99d96/results/codex/job-value-entry-20261124) · [Restore and regrade](evidence/RESTORE.md)
