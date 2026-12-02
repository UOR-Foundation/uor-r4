# Wick rank and writer replay

The Wick receipt root is `/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin/physical-v1`. It preserves the byte-for-byte query comparisons, stock-bound Rust source inventories, physical rank words, ordinary trace joins, writer packets and lease records. Every successful replay has a `SHA256SUMS` file in its output directory.

The source comparison uses four modes per case. Native Rust supplies candidate tuples and control fields on the literal prompt tape. The independently pinned AOT ranker compares the 29 u32 selection words per mode against both the Rust word stream and a reconstruction from its JSON. The ordinary comparison uses the `scope` mode and checks the artifact, literal generated history, original prompt tape, terminal status, full field records, byte and token addresses, and the carrier decision. The independent writer bridge checks the supported transitions against its CUDA replay using the actual received fields and tape. Its receipt counts native fallback turns and unsupported zero-emission turns outside the physical writer coverage.

## Measured on Wick

The baseline and fitted artifacts exported 46,021,128 identical query bytes across the three panels. Their rank words, detailed selections and original-address inventories also matched between arms. The SM89 ranker matched all 207,872 words over the two arms and four modes in 1.53 seconds leased wall time. Each cohort export took 10.03–10.78 seconds. The ordinary linkage matched 51,968 selection words across 1,792 captured second turns, with 512 development, 128 natural and 256 fresh conversations per arm.

| Capture | Conversations | Source-bound device turns | Native turns | Unsupported zero-emission turns | Exact writer steps | Third releases | Leased wall time |
|---|---:|---:|---:|---:|---:|---:|---:|
| Supplied and swapped controls | 512 | 512 | 512 | 0 | 8,320 | 256 | 3.27 s |
| Baseline | 912 | 704 | 927 | 193 | 16,796 | 512 | 15.43 s |
| Candidate | 912 | 704 | 927 | 193 | 16,796 | 512 | 13.99 s |

The bare-artifact historical lane used 31 native turns and one checked zero-emission unsupported turn per arm. Those cases supply ordinary retention evidence. The rank and writer qualification applies to the measured scope modes and the supported source-bound writer transitions. The local receipt carries per-cohort hashes, per-lane counts and timings. [Compact receipt](compact.json) · [Wick checksum records](WICK.sha256)

## Replay

With the comparative release recorded and the artifact, panel and ordinary capture manifests sealed, run the phases below on Wick. `D` names an immutable copy of the `m2-train-grounded-replies` task directory with `codex-4281/qualify-wick.sh`, the predecessor replay files and the common device lock script. Set `X` to a new ZFS directory for any rerun.

```bash
set -euo pipefail
R=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-within-prompt-scope-margin
P=/mnt/plexpool/uor-r4-corpus/runs/20261125-codex-bound-instruction-state
D="$R/physical-methods-v1/docs/loop/tasks/m2-train-grounded-replies"
X=$(mktemp -d "$R-physical-replay.XXXXXXXX")
Q="$D/codex-4281/qualify-wick.sh"
L="$D/codex-4267/device-wick.sh"
(cd "$R/models" && sha256sum --quiet --strict -c PACK.sha256 models.sha256)
(cd "$R/device-fit-v1" && sha256sum --quiet --strict -c GPU-FIT.sha256)
(cd "$R/panel-v2" && sha256sum --quiet --strict -c SHA256SUMS)
for arm in baseline candidate; do
    case "$arm" in
        baseline) models="$P/fit-physical-v1/models" ;;
        candidate) models="$R/models" ;;
    esac
    for cohort in dev natural fresh; do
        bash "$Q" export "$models" "$R/panel-v2/$cohort/reference.json" "$X/export-$arm-$cohort"
    done
done
for cohort in dev natural fresh; do
    (set -o noclobber; bash "$Q" same-query "$X/export-baseline-$cohort" \
        "$X/export-candidate-$cohort" > "$X/query-pair-$cohort.json")
done
bash "$L" "$X/lease-rank" bash -c '
    set -euo pipefail
    for arm in baseline candidate; do
        case $arm in
            baseline) words="$4/fit-physical-v1/primary.words" ;;
            candidate) words="$3/device-fit-v1/primary.words" ;;
        esac
        for cohort in dev natural fresh; do
            bash "$1" rank "$words" "$2/export-$arm-$cohort" \
                "$3/panel-v2/$cohort/reference.json" "$2/rank-$arm-$cohort"
        done
    done
' phase "$Q" "$X" "$R" "$P"
for cohort in dev natural fresh; do
    cmp "$X/rank-baseline-$cohort/device.words" "$X/rank-candidate-$cohort/device.words"
    for file in rust.jsonl source-inventory.jsonl; do
        cmp "$X/export-baseline-$cohort/export/$file" "$X/export-candidate-$cohort/export/$file"
    done
done
for arm in baseline candidate; do
    case "$arm" in
        baseline) models="$P/fit-physical-v1/models" ;;
        candidate) models="$R/models" ;;
    esac
    for cohort in dev natural fresh; do
        bash "$Q" link "$R/capture-$arm-v1" "$cohort" "$R/panel-v2" "$models" \
            "$X/export-$arm-$cohort/export" "$X/rank-$arm-$cohort" "$X/link-$arm-$cohort" "$arm"
    done
done
for arm in controls baseline candidate; do
    bash "$L" "$X/lease-writer-$arm" bash "$Q" writer "$R/capture-$arm-v1" "$X/writer-$arm"
done
```

`writer-fixture-wick.sh` takes the sealed controls, predecessor custody root and a new output directory as arguments. Run it under the same device lock. It selects an actual supplied-scope TAKE trace with EOS, accepts the original, rejects an incremented first COPY source address with the token held fixed, and rejects a replaced terminal EOS. The GPU request and result stay byte-identical across the three inputs. Wick retains three attempts. The first selected no trace because it required COPY as the first emitted step and the writer has a literal opening. The second caught the changed source and found the mutated reply's completed-turn count inconsistent. The third reached the writer comparison for both mutations.
