#!/bin/bash
# claude-484 sealed draw: checks literals.json in this folder, then runs the panel generator on it.
# Fail-closed: a missing reference file, a jq error or a grep error stops it with a refusal. It prints
# only words of the file it checks, counts and SHA-256 values; never a word of the files it checks
# against. A generator refusal's reason (counts only) is appended to attempts.txt.
#
# literals.json (written by the drawer, never committed):
#   {"len2": [10 two-word values], "len4": [10 four-word], "len8": [10 eight-word],
#    "update_init": [4 two-word], "queries": {"job": [6 wordings], "home": [6 wordings]}}
#
# Checks:
#   values  - shape and word counts; lower-case letters; no word used twice; no value word occurs
#             (whole word, any case) in gate0f_data.rs (it holds the v1, v2 and v3 tables), the
#             m2-fresh256 generator source (its 34 literals and 12 questions), the historical
#             curriculum files, claude-451's two drawn literal sets, or claude-469's, claude-473's, claude-476's and claude-478's sealed literals
#             (its 34 values and 12 wordings); no value occurs as a whole
#             phrase in the v1, v2, v2-noack, v3 or v4 training file;
#   queries - six per role; one line of ASCII, capital first, ending in ? or .; no wording names a
#             word of a value; no wording, lower-cased without its final ? or ., occurs inside
#             gate0f_data.rs, the v1, v2, v2-noack, v3 or v4 training file, the m2-fresh256 generator source, or
#             claude-469's, claude-473's, claude-476's or claude-478's sealed literals;
#   then the generator (`--literals`): its own shape, balance, BPE, exact/n-gram/edit-distance
#             disjointness against the 74 historical and 34 m2-fresh256 literals, the token
#             budget, seals, and the same wording refusals.
# On acceptance it writes sealed/inputs.json and sealed/labels.json, makes them and literals.json
# read-only, and prints their SHA-256, the row count, the source commit and the generator's SHA-256.
set -o pipefail
cd "$(dirname "$0")" || exit 1
C=$HOME/work/claude/c484
S=$C/src
I=$HOME/work/claude/c476/target-inst/release/m2-fresh-heldout-panel-instrument
G=$S/docs/loop/tasks/end-to-end-integration/claude-457/butterfly-v4/src/gate0f_data.rs
TRAIN="$HOME/work/claude/c468/dialogs-v1.json $HOME/work/claude/c468/dialogs-v2.json $HOME/work/claude/c471/data/dialogs-v3.json $HOME/work/claude/c477/data/dialogs-v2-noack.json $HOME/work/claude/c481/data/dialogs-v4.json"
PRIOR=$HOME/work/claude/c469/draw/literals.json
PRIOR2=$HOME/work/claude/c473/draw/literals.json
PRIOR3=$HOME/work/claude/c476/draw/literals.json
PRIOR4=$HOME/work/claude/c478/draw/literals.json
GEN=$S/docs/labs/m2-fresh-heldout-panel/instrument/src/lib.rs
WORDREF="$G $GEN $S/crates/uor-r4-training/examples/geometric_native_compiler/curriculum.rs
$S/crates/uor-r4-training/examples/geometric-native-bank-observation-plan.rs
$HOME/work/claude/c451/dev-e/literals.json $HOME/work/claude/c451/fresh-d/literals.json $PRIOR $PRIOR2 $PRIOR3 $PRIOR4"
fail() { echo "check error ($1); refusing (fail-closed)"; exit 2; }
for f in $WORDREF $TRAIN "$I" "$C/src.commit"; do test -s "$f" || fail "missing reference file"; done
# FIT should-fix 2: the overlap references and the generator are pinned, not only present.
for pair in "$HOME/work/claude/c468/dialogs-v1.json 473efa7bd2c097e51c5781c99db62be2d9a642240d6a2da73af5fb687997ff50" \
            "$HOME/work/claude/c468/dialogs-v2.json d438b71c3e64c62cb5bbf563601d256539096e0c50bef40288f72ba17243d9fd" \
            "$HOME/work/claude/c471/data/dialogs-v3.json 03987e056ce6ef4e905d2fb6c006fcfa9186b56a6ead10f3984427666c9a9561" \
            "$PRIOR bec923242fcd23f8e469244368d7f9d0fa9cea7b772a197855a2872aacc0e68b" \
            "$HOME/work/claude/c477/data/dialogs-v2-noack.json 0a3fdf87c1e7af60a63f6bbcc09073727e40926945da8e0a31aa97459ebe65fe" \
            "$PRIOR2 8893bb75625189f4ad5ad5128547af55767cc7a79dbe73fa7faf82c3db2ae4c9" \
            "$PRIOR3 f76df98476f69d263a806d555d620001729390ef08fc7b5eca3ebb79bc50d0f8" \
            "$PRIOR4 55b5c047969ac1f73db9ac1a47764c1a145005bb6b95f3639321e683f1325bc8" \
            "$HOME/work/claude/c481/data/dialogs-v4.json 0be42882ffd93a45f5d85cc05bf8aeac9584ea166958a6ee5e708c063751ba72" \
            "$I 9fd248fc1a7ebe17774f337740cc0eb4ddfcbd2fb6b87db63504218b3cf63036"; do
  [ "$(sha256sum "${pair% *}" | cut -c1-64)" = "${pair##* }" ] || fail "a reference file is off its pin"
done
test -e sealed && { echo "sealed/ already exists: the panel is drawn. Stop."; exit 3; }
test -f literals.json || { echo "no literals.json here"; exit 1; }
jq -e . literals.json > /dev/null 2>&1 || { echo "literals.json is not JSON"; exit 1; }
# grep -q exit: 0 found, 1 not found, >= 2 error (refuse)
found_word() { grep -qiw -- "$1" "$2" 2>/dev/null; local r=$?; [ $r -ge 2 ] && fail "grep"; return $r; }
found_text() { grep -qiF -- "$1" "$2" 2>/dev/null; local r=$?; [ $r -ge 2 ] && fail "grep"; return $r; }
J() { jq -r "$@" literals.json || fail "jq"; }
bad=0
jq -e '(keys == ["len2","len4","len8","queries","update_init"]) and (.len2|length)==10 and (.len4|length)==10 and (.len8|length)==10 and (.update_init|length)==4 and ((.queries|keys) == ["home","job"]) and (.queries.job|length)==6 and (.queries.home|length)==6 and ([.len2[],.len4[],.len8[],.update_init[],.queries[][]] | all(type == "string"))' literals.json > /dev/null 2>&1 \
  || { echo "shape: keys len2 (10), len4 (10), len8 (10), update_init (4), queries {job: 6, home: 6}, all strings"; echo "fix that first (nothing else was checked)"; exit 1; }
V='[.len2[], .len4[], .len8[], .update_init[]]'
wrong=$(J '[(.len2[], .update_init[] | select((split(" ")|length) != 2)), (.len4[] | select((split(" ")|length) != 4)), (.len8[] | select((split(" ")|length) != 8))] | join(" | ")') || exit 2
[ -z "$wrong" ] || { echo "wrong number of words: $wrong"; bad=1; }
odd=$(J "$V"' | map(select(test("^[a-z]+( [a-z]+)*$") | not)) | join(" | ")') || exit 2
[ -z "$odd" ] || { echo "values must be lower-case letters with single spaces: $odd"; bad=1; }
again=$(J "$V"' | join(" ") | split(" ") | group_by(.) | map(select(length > 1) | .[0]) | join(" ")') || exit 2
[ -z "$again" ] || { echo "value words used more than once: $again"; bad=1; }
words=$(J "$V"' | join(" ") | split(" ") | unique | .[]') || exit 2
[ -n "$words" ] || fail "no value words read"
old=""
for w in $words; do
  for f in $WORDREF; do if found_word "$w" "$f"; then old="$old $w"; break; fi; done
done
[ -z "$old" ] || { echo "value words an older panel or its tooling already holds (replace each):$old"; bad=1; }
vals=$(J "$V"'[]') || exit 2
seenv=""
while IFS= read -r v; do
  for f in $TRAIN; do if found_text "$v" "$f"; then seenv="$seenv | $v"; break; fi; done
done <<< "$vals"
[ -z "$seenv" ] || { echo "values found as a whole phrase in the training data (replace each)$seenv"; bad=1; }
qodd=$(J '[.queries[][] | select(test("^[A-Z][ -~]*[?.]$") | not)] | join(" | ")') || exit 2
[ -z "$qodd" ] || { echo "a wording must be one line of plain ASCII starting with a capital and ending in ? or .: $qodd"; bad=1; }
qval=$(J '([.len2[], .len4[], .len8[], .update_init[]] | join(" ") | split(" ")) as $w | [.queries[][] | select(ascii_downcase | [scan("[a-z]+")] | any(. as $x | $w | index($x) != null))] | join(" | ")') || exit 2
[ -z "$qval" ] || { echo "wordings that name a word of a value (rephrase each): $qval"; bad=1; }
qs=$(J '.queries[][]') || exit 2
qseen=""
while IFS= read -r q; do
  n=$(printf '%s' "$q" | tr 'A-Z' 'a-z' | sed 's/[?.]$//')
  [ -n "$n" ] || fail "empty wording"
  for f in $G $TRAIN $GEN $PRIOR $PRIOR2 $PRIOR3 $PRIOR4; do if found_text "$n" "$f"; then qseen="$qseen | $q"; break; fi; done
done <<< "$qs"
[ -z "$qseen" ] || { echo "wordings found inside the training data, older tooling or an older panel (rephrase each)$qseen"; bad=1; }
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
    echo "shorten the longest values (short, common-spelling words fit best) or the longest wordings; 'conversation' counts every told turn plus the question and the answer";;
  esac
  case "$reason" in *min_edit*)
    echo "if min_edit is under 8, a value is too close in spelling to an older phrase: change the letters of your values most like ordinary stock phrases";;
  esac
  exit 1
fi
mkdir sealed && "$I" --literals literals.json --emit-dir sealed > emit.json 2> emit.err \
  || { echo "emit failed; sealed/ left as is"; exit 4; }
rows=$(jq '.cases|length' sealed/inputs.json) || fail "jq"
chmod a-w sealed/inputs.json sealed/labels.json literals.json
echo "generator: exit 0, the panel is accepted and sealed. rows=$rows"
sha256sum sealed/inputs.json sealed/labels.json literals.json
echo "source commit $(cat "$C/src.commit")"
sha256sum "$I"
echo "Stop here."
