# jq --slurpfile truth truth.json -f assignment.jq teacher/ARM.json
# For the very same answer prefix, vary the input that asks for it.
($truth[0].rows | INDEX(.id | tostring)) as $criteria
| (.rows | INDEX([.id,.target_id] | join("/"))) as $probe
| [.rows[] | select(.id == .target_id)
   | . as $own
   | $criteria[.id | tostring] as $row
   | $probe[[$row.partner_id,.id] | join("/")] as $other
   | if $other.expected != .expected or (.predicted|length) != (.expected|length)
        or ($other.predicted | length) != (.expected|length) then error("probe association") else . end
   | {id,pair:$row.pair,domain:$row.domain,cohort:$row.cohort,
      positions:[range(.expected|length) as $i |
          {position:$i, target:.expected[$i], own:.predicted[$i], other:$other.predicted[$i]}]}
  ]
| group_by([.domain,.cohort])
| map(. as $rows | [.[].positions[]] as $positions |
      {domain:.[0].domain,cohort:.[0].cohort,rows:length,
       lexical:($positions | map(select(.target != 1)) |
         {targets:length,changed_top_id:map(select(.own!=.other))|length,
          correct_only_with_own:map(select(.own==.target and .other!=.target))|length,
          correct_only_with_other:map(select(.other==.target and .own!=.target))|length}),
       eos:($positions | map(select(.target == 1)) |
         {targets:length,correct_only_with_own:map(select(.own==1 and .other!=1))|length,
          correct_only_with_other:map(select(.other==1 and .own!=1))|length}),
       pairs_both_references_favor_own_lexical:(
          $rows | group_by(.pair) | map(select(length == 2 and all(.[];(.positions|map(select(.target != 1))) as $p |
          ($p|map(select(.own==.target))|length) > ($p|map(select(.other==.target))|length)))) | length)
      })
