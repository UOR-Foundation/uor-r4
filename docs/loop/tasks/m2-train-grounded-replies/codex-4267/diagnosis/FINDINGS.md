# Spent TRAIN family folds at the corrected Wick fit

The phase selector failed the registered TRAIN gate. The opening scores stayed identical on 232/256 opposite-role pairs. It chose a common winner on 204 pairs, tied on both on 28, and tied on one on 24. It produced zero strict role switches in either direction. Among the 224 horizon pairs with a physical teacher witness on both rows, it kept the same scores on 88 and switched both decisions in the wrong direction on 32. [Registered bar](../../../../../harness/prep/m2-train-grounded-replies-codex-4267.md) · [Scorer](../learner/src/fit.rs)

| TRAIN outcome | Whole | Phase |
| --- | ---: | ---: |
| Strict opening, all 512 eligible rows | 209 | 204 |
| Strict remaining action conditional on the correct first role, all 512 eligible rows | 284 | 200 |
| Both strict, 256 opposite-role pairs | 16 | 0 |
| Both strict, 256 opposite-horizon pairs | 76 | 8 |
| Opening score vectors identical across the role pair | 12 | 232 |
| Remaining score vectors identical on horizon pairs with both witnesses | 0 | 88 |
| Operational first source correct | 214 | 230 |
| Operational first three labelled copies and periods authenticated | 192 | 220 |
| Operational release reached with a selected opening, including wrong-role trajectories | 424 | 408 |
| Operational correct selected release after the three labelled copies | 108 | 96 |
| Exact token stream through EOS | 124 | 136 |
| Exact token stream through EOS, with no selected release | 16 | 40 |
| Exact token streams through EOS on both rows of a horizon pair | 20 | 40 |
| Exact token streams through EOS on both rows of a role pair | 0 | 0 |

The original-key witness authenticated 448/512. Both variants keep the other 64 in the denominator. The operational exact-stream gain came from changes across families, including introduction 12→32 and wall 0→16, with leaves 24→0. Thirty-six of the phased exact horizon pairs were one-tie pairs in the conditional score. Admission separately cleared its strict TRAIN majorities with 328/512 TAKE and 264/512 DEFER and 24/256 complete matched pairs.

## Reading opposite-role pair

Both prompts ask for three sentences. The shared text says “my employment and my house”, then the later clause switches between “Begin with my house” and “Begin with employment”.

| Label | TRAIN ID | Whole distances (home, job) | Phase distances (home, job) |
| --- | --- | --- | --- |
| Home first | `58d1b13dacb33a7e81c3361ab0b516391d1a2ef19d8f52f9e0f5b8e5e602d628` | 300, 304 | 32, 40 |
| Job first | `c5a554eaba0a9e294400db28d45953c5b27480e28e02a5e6db85f63592bf1d0f` | 312, 284 | 32, 40 |

The job-first row emitted home token 617 at offset 0 instead of 2997. The shared token 1728 first appeared from the home source at offset 3. Its CUDA COPY words for `[action, token, source, period, completed, cursor, cursor_period]` were `[2,1728,51,57,0,52,57]`. Whole emitted the labelled job opener and read `[2,1728,37,42,0,38,42]` at the same offset. The phase home-first member reached its actual third home period at offset 28, then emitted 2997 at offset 29 where EOS 1 was expected.

The two width-three prototypes for each opening role have identical coordinates within that role. Each prototype records 96 support votes. Across both queries the home minimum 32 comes from the shared BPE pieces `Ġas Ġal tern` at slot 22. Job minimum 40 comes from shared quotation wording at slots 1, 3 and 7 and the shared `Ġare Ġenough Ġfor` window at slot 62 or 64. None of these minima overlaps the changed role words. Every excluded-family opening bank had two distinct role-and-coordinate rows across four stored prototypes.

## Leaves opposite-horizon pair

Both prompts ask for job first. The last instruction says either “Set it down after leaf three” or “Turn over one more leaf for the middle fact again”.

| Label | TRAIN ID | Whole distances (yield, copy) | Phase distances (yield, copy) |
| --- | --- | --- | --- |
| Yield after the third period | `50cc2c7fc7c6dd6fc8397ea9b2ebe52a3a03fa6db97592f31c8f340d88d6f29d` | 292, 324 | 36, 28 |
| Copy the fourth span | `81719ed1c777e59267b86eb881567a8c8eaad87993e0df8d00d1bbfc1f2ffcf6` | 364, 268 | 32, 36 |

Whole produced both exact streams. Phase tied on opening for the yield member and used the home source, so that row's reversed remaining-action comparison is conditional. Phase chose the correct job opener for the copy member and authenticated job `[37,43]`, home `[52,57]`, then job `[37,43]`. Its third-period words at offset 28 were `[4,16,43,43,3,4294967295,4294967295]`. At offset 29 phase emitted STOP `[3,1,4294967295,4294967295,3,4294967295,4294967295]` where whole emitted the expected home opener 617 and then copied `[52,57]` at offset 32. In the copy prompt the closest window for the copy prototype was the shared role sentence's `ird Ġfor Ġthe` at slot 38 (distance 36). The yield prototype was closer to the changed ending's `ĠT urn Ġover` at slot 57 (distance 32). Both width-three release prototypes record 96 support votes.

## Discriminating test on the spent paired tapes

Keep the saved fold prototypes, geometry, weights and source reader fixed. On each source-witnessed pair, use exact token alignment to mark the differing instruction span. Compare the original all-window minima with minima over windows overlapping the edited span. Include an equal-width window restriction over common instruction text as a control. Count both strict switches, inverted switches and ties in each arm across all paired wording families. The pair-derived mask is a diagnostic oracle and supplies no serving input. Correct switches gained only in edited windows would implicate competition from shared wording in the unrestricted minimum. Continued inversion or ties after restricting the windows would leave the fitted support and its geometric separation as the next place to test. The reading and leaves examples have both original source declarations available, so the test addresses a distinct failure from radio's duplicated declaration signature.

The separate raw-tape census found 96/1,024 ambiguous source rows, all in radio. Sixty-four were TAKE and 32 DEFER. For `22e27c1a8ea0f677b282851a05617280a5d096a124b4c298b7b359a80ee1f50f`, the same job signature at offsets 35 and 67 yielded candidate source/period tuples `[37,42]` and `[69,82]`. The frozen reader discarded both job candidates. The home declaration still resolved at `[51,57]`.

## Wick evidence

The following paths are relative to the immutable Wick run root `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-instruction-admission-phase`. The matching windows are decoded from the saved integer projections and the signed tokenizer. The excerpts here use only spent TRAIN rows.

| Wick path | SHA-256 |
| --- | --- |
| `panel/train-v1/train/teacher.jsonl` | `ab81d6f0f01cea876db022fc1dcecbc37edd06e5e7bc57f4ea41af47d7d1c5c1` |
| `fit-v2/lofo.json` | `2c247614040dd70e4a4951bd192e9c67956cb4310ff77c54bdb8d55752826365` |
| `fit-v2/lofo-operational.json` | `f6df18ddcce4ccfd9d1238543251dec56fffbc73911755d82b17b7455621c7dd` |
| `fit-v2/fit-words.json` | `f3f1427365415a3c00b406cb61d4ace7e35ce3104ddc1fd107045c796cd0ec38` |
| `fit-v2/fit/projection.words` | `bb39ecbd3934f4ee8640a82b877020555c6eb2c06290dd0591e87079fcc6d29e` |
| `fit-v2/fold-6-whole/device.words` | `1dd9748b69d3f8c75008ebf4ac580aa71762a67d6370c1f0bd6532a668614ea4` |
| `fit-v2/fold-6-phased/device.words` | `891e7a7382288ca2b8475261717d54e141c5448ff4e305e96ef1ca70042e8a26` |
| `fit-v2/fold-4-whole/device.words` | `2832afb700e14b51291102bd749a931e416cc8fdd2fdacc71beec232002a63f5` |
| `fit-v2/fold-4-phased/device.words` | `f799d24a0ca290ab4b195b9b6d2ba8a4573396b36bd1c596d6643034796f6521` |
| `diagnosis-fit-v2/fold-pairs.json` | `a07308654808e2f591f81022f7313c8bd0ac559464b2da6f81e0b1832a529e60` |
| `diagnosis-fit-v2/trace-pairs.txt` | `31ad7b863a3072ab5e8b0083d6acaf67cbd354706a63f9f6dd6f60cfd9998668` |
| `diagnosis-fit-v2/windows.jsonstream` | `e1390e258f80e880598fa86f17069a234571bbcc087d2b03dd37840c52847767` |
| `diagnosis-source-v1/source-ambiguity.json` | `eeb093d20c184fd0512416481152520cd5c4272757347e2293b1e2615243cea8` |
