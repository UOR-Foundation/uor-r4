# [codex] Fact-side counterpart to the fixed-query comparison

Both D24 feature vectors changed in every one of the 256 matched direct-versus-denied pairs. The requested name had one exact original-ID occurrence and one stock ordered-role candidate inside each of the 512 earlier fact ranges. Every match immediately followed token 16, a delimiter in the authenticated D24 paired parent.

| Earlier focal fact | Rows | Unique exact name and stock candidate | Unique candidate after parent delimiter |
| --- | ---: | ---: | ---: |
| Direct assertion | 256 | 256 | 256 |
| Denial | 256 | 256 | 256 |
| Unendorsed hypothetical quote | 256 | 0 | 0 |
| Missing fact | 256 | 0 | 0 |

All 256 quote ranges were present. None contained the exact original token sequence of the requested name. All 256 missing facts had a null occurrence range. No row had an ambiguous exact sequence or a unique exact sequence that the stock projector failed to admit. The direct–quote, denial–quote and direct–missing comparisons each had zero pairs with admitted earlier features on both sides. The script rechecks identical query windows and full query feature words on all 768 opposite-eligibility pairs.

The decoder and assertion policy did not run. This is an address-level diagnostic on supplied detached ranges. It measures differences between the fact-side feature vectors and checks a preceding-token predicate. It leaves the deployed assertion-head classification, selection and behavior unmeasured.

## Worked original-token example

In rows 0–3 the query-name tape for Alice is `[2849,552]`. The direct fact spans `[9,15)` and the denial spans `[9,16)`. Both contain that whole sequence once, at `[9,11)`, and token 8 is delimiter 16 in both. The quoted fact spans `[9,43)`. At `[14,16)` the same visible name is tokenized as `[3938,552]`, immediately after quote token 319. An exhaustive scan of the quoted interval finds no `[2849,552]`. The missing-fact occurrence is null. These coordinates are zero-based and half-open.

## Reproduce on Wick

Run from the repository root. The paired parent header supplies delimiter IDs `[16,28]`. The complete artifact is checked before reading only the header. The stock feature stream was produced from blind prompt tokens before this diagnostic joins the grade.

```sh
set -eu
umask 077
unit=docs/loop/tasks/written-state-count-model/codex-4393/interface
root=/mnt/plexpool/uor-r4-corpus/runs/codex-4393-role-projection.qORD8VKx
grade=/mnt/plexpool/uor-r4-corpus/runs/codex-4392-role-assertions.AwzItIB8/panel-dev.xIOGZJiC/fixture-v3/grade.json
features=$root/project.WiFy9FnF/raw/features.jsonl
artifact=/home/callard/uor-codex/20261118-ordered-role-transfer/assets/seed1-paired.d11
trial=$(mktemp -d "$root/fact-repro.XXXXXXXX")

printf '%s  %s\n' \
  b78c4ddc9dfca0b0c0f7f6fcab84ad6c09bdcb3c9c404a817dda7fa2548b3c33 "$artifact" \
  4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8 "$grade" \
  b61b368e1d7bc8dd546c4fd351066baa6a36daab09bd1c23435f4fb6b0fbd967 "$features" | sha256sum -c -
test "$(head -c 8 "$artifact")" = UORLUT01
n=$(od -An --endian=little -j 8 -N 8 -t u8 "$artifact" | tr -d ' ')
test "$n" = 11383
dd if="$artifact" bs=1 skip=16 count="$n" status=none |
  jq -e '{schema,delimiters:.paired.delimiters}' > "$trial/parent.json"
jq -n --slurpfile grade "$grade" --slurpfile parent "$trial/parent.json" \
  -f "$unit/fact.jq" < "$features" > "$trial/fact.json"
cmp "$unit/fact.json" "$trial/fact.json"
```

Two Wick readbacks were byte-identical. The [receipt](fact.json) SHA-256 is `e54d6d8aa78528eb0d873e4b983e50541eaa76b3b2e21dcc6a5d90202fbccb86`. Moving the first graded fact start to 11 or dropping stock candidate `[9,11)` each failed the worked original-address check before output. The check also exposed a jq 1.8.1 array-slice equality error in the initial instrument. The revised instrument compares canonical integer tapes, which distinguish the unequal slices.
