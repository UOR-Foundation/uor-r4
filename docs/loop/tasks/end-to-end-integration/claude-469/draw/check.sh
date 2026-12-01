#!/bin/bash
# claude-469 sealed draw: checks literals.json in this folder, then runs the panel generator on it.
# Fail-closed. It prints only words of the file it checks, counts and SHA-256 values; never a word
# of the files it checks against. A refusal's reason is appended to attempts.txt.
#
# literals.json (written by the drawer, never committed):
#   {"len2": [10 two-word values], "len4": [10 four-word], "len8": [10 eight-word],
#    "update_init": [4 two-word], "queries": {"job": [6 wordings], "home": [6 wordings]}}
#
# Checks, all fail-closed:
#   values  - shape and word counts; lower-case letters; no word used twice; no value word occurs
#             (whole word, any case) in gate0f_data.rs (it writes both v1 and v2), the v1 and v2
#             training files, the m2-fresh256 generator source (its 34 literals and 12 questions),
#             the historical curriculum files, or claude-451's two drawn literal sets;
#   queries - six per role; no wording, lower-cased without its final ? or ., occurs inside
#             gate0f_data.rs, the v1 or v2 training file, or the m2-fresh256 generator source;
#   then the generator (`--literals`): its own shape, balance, BPE, exact/n-gram/edit-distance
#             disjointness against the 74 historical and 34 m2-fresh256 literals, and seals.
# On acceptance it writes sealed/inputs.json and sealed/labels.json, makes them read-only and
# prints their SHA-256 and row count. Nothing else of the panel is printed.
cd "$(dirname "$0")" || exit 1
C=$HOME/work/claude/c469
S=$C/src
I=$C/target-inst/release/m2-fresh-heldout-panel-instrument
G=$S/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0f_data.rs
TRAIN="$HOME/work/claude/c468/dialogs-v1.json $HOME/work/claude/c468/dialogs-v2.json"
GEN=$S/docs/labs/m2-fresh-heldout-panel/instrument/src/lib.rs
OLD="$G $TRAIN $GEN
$S/crates/uor-r4-training/examples/geometric_native_compiler/curriculum.rs
$S/crates/uor-r4-training/examples/geometric-native-bank-observation-plan.rs
$HOME/work/claude/c451/dev-e/literals.json
$HOME/work/claude/c451/fresh-d/literals.json"
for f in $OLD "$I"; do test -s "$f" || { echo "missing reference file; the check cannot run (fail-closed)"; exit 2; }; done
test -e sealed && { echo "sealed/ already exists: the panel is drawn. Stop."; exit 3; }
test -f literals.json || { echo "no literals.json here"; exit 1; }
jq -e . literals.json > /dev/null 2>&1 || { echo "literals.json is not JSON"; exit 1; }
bad=0
jq -e '(keys == ["len2","len4","len8","queries","update_init"]) and (.len2|length)==10 and (.len4|length)==10 and (.len8|length)==10 and (.update_init|length)==4 and ((.queries|keys) == ["home","job"]) and (.queries.job|length)==6 and (.queries.home|length)==6' literals.json > /dev/null \
  || { echo "shape: keys len2 (10), len4 (10), len8 (10), update_init (4), queries {job: 6, home: 6}"; bad=1; }
V='[.len2[], .len4[], .len8[], .update_init[]]'
wrong=$(jq -r '[(.len2[], .update_init[] | select((split(" ")|length) != 2)), (.len4[] | select((split(" ")|length) != 4)), (.len8[] | select((split(" ")|length) != 8))] | join(" | ")' literals.json)
[ -z "$wrong" ] || { echo "wrong number of words: $wrong"; bad=1; }
odd=$(jq -r "$V"' | map(select(test("^[a-z]+( [a-z]+)*$") | not)) | join(" | ")' literals.json)
[ -z "$odd" ] || { echo "values must be lower-case letters with single spaces: $odd"; bad=1; }
again=$(jq -r "$V"' | join(" ") | split(" ") | group_by(.) | map(select(length > 1) | .[0]) | join(" ")' literals.json)
[ -z "$again" ] || { echo "value words used more than once: $again"; bad=1; }
old=""
for w in $(jq -r "$V"' | join(" ") | split(" ") | unique | .[]' literals.json); do
  if echo "$OLD" | xargs grep -qiw -- "$w" 2>/dev/null; then old="$old $w"; fi
done
[ -z "$old" ] || { echo "value words an older panel, its tooling or the training data already holds (replace each):$old"; bad=1; }
qodd=$(jq -r '[.queries[][] | select(test("^[A-Z][ -~]*[?.]$") | not)] | join(" | ")' literals.json)
[ -z "$qodd" ] || { echo "a wording must be one line of plain ASCII starting with a capital and ending in ? or .: $qodd"; bad=1; }
qseen=""
while IFS= read -r q; do
  n=$(printf '%s' "$q" | tr 'A-Z' 'a-z' | sed 's/[?.]$//')
  [ -n "$n" ] || continue
  for f in $G $TRAIN $GEN; do
    if tr 'A-Z' 'a-z' < "$f" | grep -qF -- "$n"; then qseen="$qseen | $q"; break; fi
  done
done < <(jq -r '.queries[][]' literals.json)
[ -z "$qseen" ] || { echo "wordings found inside the training data or older tooling (rephrase each)$qseen"; bad=1; }
rm -f .ids.json
if "$I" --encode literals.json .ids.json > /dev/null 2>&1; then
  echo "generator budget: a value with its period <= 32 tokens; any turn <= 128; a whole conversation <= 128"
  echo "longest of yours in tokens:"
  jq -r --slurpfile L literals.json '(to_entries[] | select(.key != "queries") | .key as $k | .value | to_entries[] | "\(.value | length) \($k): \($L[0][$k][.key])"), (.queries | to_entries[] | .key as $k | .value | to_entries[] | "\(.value | length) queries.\($k): \($L[0].queries[$k][.key])")' .ids.json | sort -rn | head -6
fi
rm -f .ids.json
[ "$bad" -eq 0 ] || { echo "fix the lines above, then run this again (the generator was not run)"; exit 1; }
"$I" --literals literals.json > audit.json 2> audit.err
code=$?
if [ "$code" -ne 0 ]; then
  reason=$(tail -1 audit.err | cut -c1-200)
  echo "$reason" >> attempts.txt
  echo "generator: exit $code: $reason"
  case "$reason" in *"token budget"*)
    echo "shorten the longest values (8-word values of short, common-spelling words fit best) or the longest wordings";;
  esac
  case "$reason" in *min_edit*)
    echo "if min_edit is under 8, a value is too like an older phrase; your three nearest by a rough count (letters to change):"
    jq -r "$V"'[]' literals.json | awk -v H="$C/hist-d.txt" -f "$C/lev.awk" | sort -n | head -3;;
  esac
  exit 1
fi
mkdir sealed && "$I" --literals literals.json --emit-dir sealed > emit.json 2> emit.err \
  || { echo "emit failed (exit $?); sealed/ left for inspection by the drawer only"; exit 4; }
rows=$(jq '.cases|length' sealed/inputs.json)
chmod a-w sealed/inputs.json sealed/labels.json literals.json
echo "generator: exit 0, the panel is accepted and sealed. rows=$rows"
sha256sum sealed/inputs.json sealed/labels.json literals.json
echo "Stop here."
