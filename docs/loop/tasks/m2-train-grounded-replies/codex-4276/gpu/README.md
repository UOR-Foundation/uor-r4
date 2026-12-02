# Physical Wick admission quartet search

The executable reuses the preceding study's native row layout, slot iterator, ordered-pair distance, candidate collector and balanced 16-point family sampler. The candidate coordinates are the paired signed i16[32] windows already used by the D11 reader. Each class keeps a separate pool. The uncapped pool deduplicates coordinates across in-fold families, retaining the earliest original row and slot. The capped pool must match the predecessor's complete origin table in order before a search starts.

The CUDA distance table holds the minimum to each class point over the reader's at most 32 eligible starts. Identical query sets are exact sets of the same eligible ordered coordinates. Identical quartets preserve wrapper, placement and class ordering, and keep their literal multiplicity. These two identities omit positions only in the distance-table search. Selected points are read again on the original physical rows to recover distances and slots. A score maximizes the number of groups whose smaller signed margin over all four prompts is strictly positive. The next key is the sum of those smallest margins clipped to [-64, 64]. The last key is the ordered pair of origin indexes.

Each of the eight excluded-family folds fits on the other seven families, with fold 8 reserved for the all-family training fit. The held-label diagnostic uses the same in-fold candidate pools and optimizes the shared pair across both wrappers, plus a separate pair for each wrapper. Each selected pair is read with the same bank at both positions and in both wrappers. The relabel check swaps the held-family class labels and wrapper names in every fold and reconstitutes the training inputs. Candidate origins and coordinates, weighted query groups and query addresses remain exactly equal in both arms.

## Wick receipt

| Held selection | Quoted quartets / 512 | Negated quartets / 512 | Shared pair |
| --- | ---: | ---: | --- |
| Prior joint fit | 0 | 0 | Yes |
| Capped quartet fit | 0 | 0 | Yes |
| Uncapped quartet fit | 0 | 0 | Yes |
| Capped held oracle | 352 | 320 | Yes |
| Uncapped held oracle | 448 | 320 | Yes |
| Capped wrapper-only oracles | 448 | 384 | Separate |
| Uncapped wrapper-only oracles | 512 | 448 | Separate |

For each objective evaluated on its designated wrapper or wrappers in this table, the before-placement and after-placement two-sided counts each equal the corresponding quartet numerator. A bank chosen for one wrapper can produce different counts on the other wrapper. The all-family training read grew from 128/1,024 under the prior fit to 240/1,024 under either quartet objective. The two all-family admission objects are byte-identical. Excluded-family banks differ for folds 1, 5 and 6. Family 1's negated wrapper-only ceiling remains 0/64 with the uncapped points.

| Fold | Capped defer | Capped take | Uncapped defer | Uncapped take | Distinct training quartets | Distinct held quartets |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 0 | 105 | 106 | 574 | 575 | 52 | 8 |
| 1 | 107 | 107 | 574 | 576 | 52 | 8 |
| 2 | 105 | 107 | 570 | 575 | 52 | 8 |
| 3 | 106 | 107 | 597 | 600 | 52 | 8 |
| 4 | 105 | 107 | 575 | 579 | 52 | 8 |
| 5 | 105 | 107 | 602 | 606 | 54 | 6 |
| 6 | 105 | 107 | 586 | 589 | 52 | 8 |
| 7 | 105 | 107 | 587 | 591 | 54 | 6 |
| 8 | 120 | 122 | 659 | 663 | 60 | — |

The searches exhausted 104,736 capped training and 90,096 capped diagnostic point pairs, plus 3,173,349 uncapped training and 2,736,432 uncapped diagnostic point pairs. Each held search evaluates its three objectives in one pass. The physical Wick RTX 4090 ran the executable in 0.38 s wall, including 0.25 s user and 0.13 s system CPU time and 226,144 KiB peak RSS. The lease wrapper took 1.42 s wall including manifest, source-layout and device-code checks. Per-search observations rounded down to zero milliseconds at the recorded resolution.

The first finite check failed because a synthetic take-side margin underflowed relative to the synthetic defer distance. The corrected finite check uses valid distances and requires a choice with a strict four-way win to beat a choice with more double-sided placement wins. It also verifies weighted clipping, exact ties, earliest-origin ordering and a swapped-query control. The first audit found reciprocal lowering from dynamic block indexing. A two-dimensional CUDA launch removes the divide and the audited binary carries two SM89 images and no PTX. The second finite check passed in 0.11 s under the physical lock. Both failed attempts remain in the run directory.

## Restore and read back

Build `device.cu` in the repository layout on Wick using `/usr/local/cuda/bin/nvcc -O3 -std=c++17 -gencode arch=compute_89,code=sm_89 --ptxas-options=-v`. The executed binary SHA-256 is `a48d0d9883f7e97d1cf97cbe865a9de83b0ec1ddb9549f5a1e14174d53d08b38`. Use `run-wick.sh DEVICE PREDECESSOR_PHYSICAL GROUPS NEW_OUTPUT` with the established exclusive Wick lease and FIT. The device release requires predecessor matched-panel admission ranks to match for all 4,096 rows in both the held and full reads, including per-class distances and slots. It also requires prior D11 targets and votes to match in all 18 fitted admission objects.

The sealed result sits in `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-admission-quartets/gpu-results-v1` with receipt SHA-256 `eaf1ec9fe4729c37fb8e2e1575d1b2784c5b435b8386a45e1ba4a29a088a5485`. `fit-objectives.tsv` and `oracle-objectives.tsv` carry separate winning origins, exact search support, candidate products and objectives. `metrics.tsv` gives literal group denominators, four-way wins, both placement doubles, all four class/placement strict-win counts, ties and clipped margins. The wrapper-specific rows give both wrapper readings of each selected point pair. Only the capped and uncapped training subdirectories carry admission objects usable by the D11 packer.
