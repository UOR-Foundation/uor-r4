# Exact role-word collision audit on the 4392 TRAIN fixture

The Identity words yield an exact ceiling of **6,720/7,168** anchored mentions. Nine of 197 keys with three-role gold contain different role labels, covering 1,024 mentions. The Positional words separate all **7,168/7,168** mentions into 214 unmixed keys. Both analyses use only the 32 projected words as the lookup key. The label counts come from detached gold after the projection has run. The bounds apply to an arbitrary deterministic lookup on this finite roster. The fit and transfer of D24's three-centroid reader are unmeasured here.

All 7,296 graded mention endpoints joined by original complete token prefix and exact half-open span. The three-role denominator contains 1,536 requested, 4,608 excluded and 1,024 incidental endpoints. The 128 ambiguous endpoints occupy 24 keys in each arm. All 24 keys are exclusive to those endpoints within each arm. Ambiguous endpoints have no unique three-role target and are excluded from that ceiling.

The mention ceiling sums the largest label count within each key. The Identity arm forces 256 excluded misses at any mention optimum. Its one tied key contains 192 requested and 192 excluded labels, so choosing either label forces 192 more misses for the other. The exact requested, excluded and incidental miss ranges are respectively 0–192, 256–448 and 0. The 448 total misses are fixed across both tie choices. Positional has zero forced or tie-dependent misses for every role.

## Matched role changes

Each factorial trio holds the actors, wording family, ordered fact signature and all four variant bits fixed while changing the focal clause's role. The rival remains excluded. Each pair asks whether one deterministic word-to-role mapping can recover the focal in both prompts or both mentions in both prompts.

| Contrast | Pairs | Identity individually feasible, both mentions | Identity simultaneous max, focal only | Identity simultaneous max, both mentions | Identity simultaneous max, both mentions at mention optimum |
| --- | ---: | ---: | ---: | ---: | ---: |
| Requested and excluded | 1,024 | 768 | 768 | 640 | 640 |
| Requested and incidental | 1,024 | 1,024 | 1,024 | 896 | 896 |
| Excluded and incidental | 1,024 | 1,024 | 1,024 | 1,024 | 768 |
| All contrasts | 3,072 | 2,816 | 2,560 | 2,304 | 2,304 |

The Positional arm satisfies all 3,072 pairs simultaneously with both mentions in both prompts and reaches its mention ceiling at the same time. The Identity combined simultaneous maximum optimizes one shared mapping over all contrasts. The individual contrast maxima can require conflicting assignments. For any feasible pair the audit merges its exact key-to-role requirements. Keys demanded with one role can always take that role. The audit evaluates every assignment of the contested keys to their demanded roles, at most (2^9=512) for this fixture. To find the simultaneous maximum at the mention ceiling, it first retains pairs whose every required label is a modal label for its key.

The Identity focal collision in the request–exclude contrast covers all 256 pairs in the `root_order` wording family. For example, zero-based rows 1856 and 1860 hold `root_order-0`, both direct facts, both actors, both values, and both order bits fixed. Alice occupies `[46,48)` in both prompts. The requested clause says “please keep rather than drop Alice” and the excluded clause says “please drop rather than keep Alice.” Their Identity words are exactly equal.

```text
 2   2  -4  -6  -4  -2  -6  -6
-6  18   6  -4  10  -6   2   0
-10 14   6  -4  10  -2   6  -4
-10 10  -4   4   4   4  -4   4
```

## Independent order controls

| Matched change | Non-ambiguous pairs | Both endpoint vectors unchanged, Positional | Both endpoint vectors unchanged, Identity |
| --- | ---: | ---: | ---: |
| Fact order only | 1,792 | 1,792 | 1,792 |
| Mention-clause order only | 1,792 | 0 | 0 |

Each endpoint changed in all 1,792 mention-order pairs for both arms. The 32 ambiguous pairs per control had the same invariance and change pattern. Role targets are constant in the non-ambiguous order controls. D24's Identity mode is order-neutral in its accumulation, while changing the question clause can still change the sequence inside the observed token window.

## Reproduction on Wick

The [full receipt](collision-summary.json) binds raw projection SHA-256 `b61b368e1d7bc8dd546c4fd351066baa6a36daab09bd1c23435f4fb6b0fbd967` and detached grade SHA-256 `4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8`. The receipt SHA-256 is `35bab0bf5e85d3cca74708c8e36f07f86d6a2b8d31097d7271f4b156a1a7d167`. The first sealed analysis is in `analysis.pmYTbEe7` under the retained run. The raw files remain on Wick.

```sh
set -eu
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4393/analysis
run=/mnt/plexpool/uor-r4-corpus/runs/codex-4393-role-projection.qORD8VKx
fixture=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8/panel-dev.xIOGZJiC/fixture-v3
raw="$run/project.WiFy9FnF/raw/features.jsonl"
trial=$(mktemp -d "$run/analysis-replay.XXXXXXXX")
printf '%s  %s\n' b61b368e1d7bc8dd546c4fd351066baa6a36daab09bd1c23435f4fb6b0fbd967 "$raw" | sha256sum --strict -c -
CARGO_TARGET_DIR="$trial/target" cargo test --offline --locked --manifest-path "$unit/Cargo.toml"
CARGO_TARGET_DIR="$trial/target" cargo run --offline --locked \
  --manifest-path "$unit/Cargo.toml" -- "$raw" "$fixture/grade.json" > "$trial/collision-summary.json"
cmp "$trial/collision-summary.json" "$unit/collision-summary.json"
```

Four finite tests passed. They check five corrupt joins, exact agreement with an independent planted assignment enumeration, both outcomes of an ambiguous mode tie, and a case where two individually feasible pairs conflict. A complete requested–excluded label permutation preserves each arm's ceiling and pair maxima and exchanges the class counts and error ranges. A label-encoded key gives 7,168/7,168 mentions and 3,072/3,072 simultaneous pairs. A constant key gives the 4,608/7,168 majority floor and zero feasible focal pairs. These controls run only in the detached grader.
