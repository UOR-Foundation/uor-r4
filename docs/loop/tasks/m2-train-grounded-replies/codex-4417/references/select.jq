# Author one pair per article, using only the frozen, previously opened TRAIN roster.
($prompts | INDEX(.case_id)) as $p
| ($truth | INDEX(.case_id)) as $t
| if ($truth|length)!=294 or ($truth|map(select(.expected_ids==null))|length)!=60 then error("wrong TRAIN roster") else . end
| [$truth[] | select(.expected_ids==null)] | group_by(.article)
| map(min_by(.case_id) | . as $a | $t[.swapped_case_id] as $b
      | if ($b.expected_ids|length)<2 or $b.swapped_case_id!=$a.case_id or $b.article!=$a.article or $b.passage_sha256!=$a.passage_sha256 then error("invalid partner") else . end
      | [$a,$b][] | . as $r
      | {case_id, article, question, supported:(.expected_ids!=null), existing_span:.span_text, prompt:$p[.case_id].text}
      | if (.prompt|type)!="string" or (.prompt|endswith($r.question)|not) then error("unmatched literal prompt") else . end)
| sort_by(.case_id)
