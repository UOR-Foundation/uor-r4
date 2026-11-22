#!/usr/bin/env bash
set -euo pipefail
writer=$(realpath "${1:?owned writer}")
prior=$(realpath "${2:?sealed instruction-carry run}")
binary="$writer/target/release/direct-retry-writer"
old_binary="$prior/writer/target/release/direct-retry-writer"
artifact=$(awk 'NR==3 {print $2}' "$prior/results/inputs.sha256")
input="$prior/capture/home-writer-input.json"
mkdir "$writer/calibration"
cd "$writer/calibration"
(cd "$prior/results" && sha256sum -c --quiet raw.sha256 inputs.sha256)
for mode in native nothing home carry disabled inverted carry-stop carry-home ordinary clause; do
    "$binary" "$artifact" "$mode" both "$input" > "$mode.json" 2> "$mode.stderr"
    case "$mode" in
        clause)
            jq -e --arg arm clause --slurpfile control native.json --slurpfile placed nothing.json \
                -f "$prior/writer/verify-calibration.jq" clause.json > clause.check
            ;;
        ordinary)
            "$old_binary" "$artifact" "$mode" both "$input" > old-ordinary.json
            cmp "$mode.json" old-ordinary.json
            ;;
        *) cmp "$mode.json" "$prior/results/$mode.json" ;;
    esac
    printf '%s checked\n' "$mode"
done
jq -e --slurpfile whole carry.json '
  def prefix($end): {
    reply: .reply[:$end],
    steps: .steps[:$end],
    direct_release,
    direct_retry,
    post_job
  };
  . as $clause |
  [range(0;length) as $i |
    $clause[$i] as $candidate |
    $whole[0][$i] as $reference |
    select($candidate.id == $reference.id and $candidate.prompt == $reference.prompt) |
    $candidate.baseline.passes[0] as $c |
    $reference.baseline.passes[0] as $w |
    $c.instruction_carry.feature as $f |
    $c.third_period.state_lookup.index as $pivot |
    select($pivot == $w.third_period.state_lookup.index and
      ($c | prefix($pivot)) == ($w | prefix($pivot)) and
      $c.third_period.placements == $w.third_period.placements and
      $f.token_ids == [$f.clause.token_offsets[] as $index | $candidate.prompt[$index]] and
      all($f.matched_tape_keys[]; .offset as $offset |
        ($f.clause.token_offsets | index($offset) != null and index($offset + 1) != null))) |
    {status:$f.clause.status, state:$c.instruction_carry.written_state}
  ] | select(length == ($clause | length)) |
  {rows:length, states:(group_by(.state) | map({state:.[0].state, count:length})),
   spans:(group_by(.status) | map({status:.[0].status, count:length}))}
' clause.json > clause-prefix.check
sha256sum "$binary" "$old_binary" "$artifact" "$input" "$prior/writer/verify-calibration.jq" > inputs.sha256
sha256sum inputs.sha256 ./*.json ./*.stderr ./*.check > calibration.sha256
sha256sum -c --quiet calibration.sha256
