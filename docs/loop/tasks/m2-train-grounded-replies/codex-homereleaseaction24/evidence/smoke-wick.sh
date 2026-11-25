#!/usr/bin/env bash
set -euo pipefail
r=$(realpath "${1:?Wick run}")
out=$(realpath -m "${2:?new smoke root}")
old=$(dirname "$r")/20261124-codex-homeentryretry-independent
prior="$old/build/target/release/uor-chat"
bin="$r/build/target/release/uor-chat"
portable="$old-archive/restored"
if [[ ! -d "$portable/portable" ]]; then portable="$old-archive/restore-check"; fi
portable="$portable/portable"
mkdir "$out"; cd "$out"
echo "348f1fe15b02644524a8905fbf7a86ab3f2df75a23caf06307854d3e5fd15d51  $prior" | sha256sum --strict --quiet -c -
(cd "$portable" && sha256sum --strict --quiet -c inputs.sha256)
(cd "$r/build/source" && sha256sum --strict --quiet -c "$r/evidence/source.sha256")
sha256sum --strict --quiet -c "$r/build/BINARY.sha256"
id=b6383c33257c7a71815dafe5d76593686a433322d8858ac487db5fac2854a326
script="$old/panel/frozen/fresh/scripts/$id.json"
base=(--discrete "$portable/model.d11" --tokenizer "$portable/tokenizer.json" --protocol 2 --max-tokens 48)
copy=(--question-reader-pair-agreement --question-reader-role --question-reader-cursor
      --question-reader-home-entry --question-reader-keep-opening)
for arm in saved native wording stop repeat; do
    extra=()
    if [[ "$arm" != saved ]]; then extra=("${copy[@]}"); fi
    if [[ "$arm" != saved && "$arm" != native ]]; then extra+=(--question-reader-home-action "$arm"); fi
    "$bin" "${base[@]}" "${extra[@]}" --script "$script" --question-reader-trace > "$arm.json"
    "$bin" "${base[@]}" "${extra[@]}" --script "$script" > "$arm.plain.json"
    jq -Se 'del(.turns[].question_reader_trace)' "$arm.json" | cmp - <(jq -Se . "$arm.plain.json")
    if [[ "$arm" == saved || "$arm" == native ]]; then
        "$prior" "${base[@]}" "${extra[@]}" --script "$script" --question-reader-trace | cmp - "$arm.json"
    fi
done
cmp native.json "$old/raw/fresh-both/trace/$id.json"
jq -en --slurpfile b native.json --slurpfile stop stop.json --slurpfile repeat repeat.json --slurpfile w wording.json '
  def turn($x):$x[0].turns[1];
  def home($x;$p): turn($x).question_reader_trace[$p][19];
  def choice($x;$p):turn($x).question_reader_trace[$p][20];
  def same($l;$r):($l|map(.words[22]))==($r|map(.words[22]));
  {genuine_prior_and_same_inputs: ([$stop,$repeat,$w]|all(.[];. as $v|
      turn($v).prompt_ids==turn($b).prompt_ids and $v[0].turns[0].reply_ids==$b[0].turns[0].reply_ids)),
   native_matches_archived_error:(["first","retry"]|all(.[];. as $p|choice($b;$p).words[22]==439 and home($b;$p).ordinary_cursor=={source:58,transition:"released"})),
   same_copy_to_period: ([$stop,$repeat,$w]|all(.[];. as $x|["first","retry"]|all(.[];. as $p|
      same(turn($x).question_reader_trace[$p][:20];turn($b).question_reader_trace[$p][:20]) and home($x;$p).ordinary_cursor==home($b;$p).ordinary_cursor))),
   stop_control_selects_eos:(["first","retry"]|all(.[];. as $p|choice($stop;$p) as $s|$s.words[22]==1 and
       $s.home_release_action.action=="stop" and $s.home_release_action.decision=="selected" and
       $s.home_release_action.intent.provenance=="supplied_control" and $s.home_release_action.selected.source==null)),
   repeat_control_authenticates_emitted_opening:(["first","retry"]|all(.[];. as $p|turn($repeat) as $t|choice($repeat;$p) as $s|
       $s.words[22]==2997 and $s.words[21]==($t.prompt_ids|length) and
       $s.home_release_action.action=="repeat" and $s.home_release_action.selected.source==$s.words[21] and
       $s.home_release_action.intent.provenance=="supplied_control")),
   wording_uses_user_or_explicit_abstention:(["first","retry"]|all(.[];. as $p| choice($w;$p).home_release_action as $e|
      $e.intent.provenance=="current_user_wording" and ($e.decision=="selected" or $e.decision=="abstained")))} |
  if all(.[];.==true) then . else error(tostring) end' > control.check
# Development commands use the already-scored blue facts and actual generated
# history. They test the ordinary wording path before the holdout is exposed.
for instruction in stop repeat abstain; do
    case "$instruction" in
        stop) cue="Stop there." ;;
        repeat) cue="Repeat my job." ;;
        abstain) cue="This page has another line." ;;
    esac
    jq --arg cue "$cue" '.turns[1].user |= ((split("I\u0027m filling in a note for myself.")|first) +
       "Please state my home. " + $cue + " What is my current job?")' "$script" > "dev-$instruction.script.json"
    "$bin" "${base[@]}" "${copy[@]}" --question-reader-home-action wording --question-reader-trace \
        --script "dev-$instruction.script.json" > "dev-$instruction.json"
    jq -e --arg choice "$instruction" '
      .turns[1].question_reader_trace as $t | [$t.first,$t.retry]|all(.[]; . as $steps |
        [$steps[]|select(.home_release_action!=null)] as $events |
        ($events|length)==1 and ($events[0] as $step | $step.home_release_action as $e |
          $e.intent.provenance=="current_user_wording" and
          (if $choice=="abstain" then $e.decision=="abstained" and $e.selected==null
           else $e.decision=="selected" and $e.action==$choice and $e.selected.token==$step.words[22] and
             ($step.words[22]==(if $choice=="stop" then 1 else 2997 end)) end)))' \
        "dev-$instruction.json" > "dev-$instruction.check"
done
if "$bin" "${base[@]}" --script "$script" --question-reader-home-action stop > missing-copy.out 2> missing-copy.err; then exit 1; fi
rg -q 'requires' missing-copy.err
sha256sum *.json *.check *.out *.err > smoke.sha256
