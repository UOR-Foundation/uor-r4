# Independent Wick readback

The correctly supplied pending bit left 128 replies incomplete. Every one requested home first and another home sentence at the end. The existing terminal bank emitted home form 1553, token 617 (` You`), then exhausted where token 2097 (` live`) was required. Sixty-four followed omission of the additional job, with ` live` missing at offsets 18–20. Sixty-four followed a fully sourced extra job, with ` live` missing at offsets 26–30. All 256 owed cases served an additional job through its original physical period with the correct bit. None of the 256 omit cases did.

The readback scored four sealed raw files against the independently derived reference from [FIT](../FIT.md). The predecessor and candidate native files matched byte for byte at SHA-256 `cc6c32574a59f198760ef4a73852a2c76904503d1032b1815f06981c4ae7c319`. Every case had the same first role recognition, winning opener, full raw integer step sequence through both addressed periods, opportunity index, order and period sources. The native pending inference and its addressed prompt spans matched across all runs. Each constant was consumed on all 512 cases at the original opportunity. Where the supplied bit equaled the native bit, the readback also matched the projected downstream state and emission, removing the intervention receipt. Every emitted source index pointed to the matching token on the active tape. A sentence counted as physical only when its value and period came from the original declaration for its requested role.

Both scorers agreed on each case for all five presentation arms, including both constants. The case-by-case comparison covers the initial and returned reply IDs, zero-based first divergence, sentence spans and physical flags, the immediate branch, terminal status and complete physical EOS. A missing emitted token appears as null. No arm retried, so each initial and returned result refers to the same attempt. [Case-wise scorer comparison](primary-parity.json)

| Arm | Right branch after two sourced sentences | Complete physical replies through EOS | Both repeat/omit twins complete | All four wording variants complete |
|---|---:|---:|---:|---:|
| Native intake | 320/512 | 240/512 | 48/256 | 48/128 |
| Constant repeat | 256/512 | 192/512 | 0/256 | 48/128 |
| Constant omit | 256/512 | 192/512 | 0/256 | 48/128 |
| Correct supplied bit | 512/512 | 384/512 | 192/256 | 96/128 |
| Swapped supplied bit | 0/512 | 0/512 | 0/256 | 0/128 |

Native intake bound all 128 examples in the known `repeat_contrast` family with the correct sign. It reported `job_action_unrecognized` on all 384 remaining cases. Within each of those three families, 64/128 native replies chose the wrong immediate branch. Supplying the correct bit repaired all 192 immediate divergences and preserved all 240 complete native replies. In each 128-row family, 48 became complete and 16 moved the first error to the missing terminal ` live`. Native and correct each completed 96/128 known-contrast cases. This identifies an intake failure on the tested wording and a distinct downstream terminal read failure on the tested home-first append cases.

The FIT sealed at 01:35:49.450732032 UTC and the first raw invocation started at 01:35:51.204409402 UTC on 23 November 2026. Wick output identities and the independent attempt joins are pinned in the run-root audit manifests. The panel keeps the D11 artifact and the stock first-turn history fixed and provides both physical declaration addresses on every arm. The observed effect is the supplied bit on this finite serving path. It does not establish prompt-derived transfer, training, native train/serve parity or M2 qualification. [Readback manifest](READBACK.sha256)
