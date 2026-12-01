# Grade the two candidate releases from the unchanged original source address.
# The candidate set has no decision rule and emits no tokens through the client.
if length != 12 then error("unexpected panel size") else . end
| group_by(.pair) | map(
  if length!=2 or map(.condition)!=["stop","continue"] then error("missing matched pair") else . end
  | map(. as $r | .source_range as [$start,$end] |
      if .prompt_ids[$start:$end] != .emitted_ids then error("source was not the emitted span") else . end
      | .expected_ids[(.emitted_ids|length)] as $target
      | {id,pair,split,condition,expected:$target,source_after:.prompt_ids[$end],
         candidate_covers:($target==1 or $target==.prompt_ids[$end])})
  | if .[0].source_after!=.[1].source_after or .[0].source_after<=1 then error("unmatched successor") else . end) | add
