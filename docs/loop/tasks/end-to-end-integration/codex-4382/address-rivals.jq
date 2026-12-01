# Static grader only. The historical writer supplies an independently authenticated address.
def checked(test; reason): if test then . else error(reason) end;
def buckets: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def summary(values): [ .[] | values ] | buckets;

# A rival may match only until the end of its own turn.
def match_length($ids; $start; $gold):
  first(range(0; $gold|length) as $k | select($ids[$start+$k] != $gold[$k]) | $k)
  // ($gold|length);

def compare($a; $b; $g):
  $b | checked(.id==$a.id and .id==$g.id and .pair==$g.pair and .side==$g.side; "row join")
  | checked(.prefix_sha256==$a.prefix_u16le_sha256 and .messages_sha256==$a.messages_sha256 and
            .first_user_sha256==$a.turns[0].content_sha256; "input identity")
  | checked(.true.raw_bytes==[$g.source_original_bytes.start,$g.source_original_bytes.end]; "source bytes")
  | checked((.true.route=="direct")==($g.class=="direct"); "independent direct classification")
  | .passage_bytes as [$lo,$hi]
  | checked(.true.raw_bytes[0] >= $lo and .true.raw_bytes[1] <= $hi; "annotation outside passage")
  | ([$a.turns[0].occurrences[] | select(.original_bytes.start < $hi and .original_bytes.end > $lo
      and .original_bytes.start < .original_bytes.end)] | length) as $passage_ids
  | (if .true.route!="direct" then {route:.true.route}
    else .true.source_range as [$start,$end] | .true.emitted_ids as $gold
    | checked($g.direct_copy_tokens=={start:$start,end:$end}; "historical source address")
    | checked(.expected==($gold+[1]) and ($end-$start)==($gold|length); "writer IDs/EOS")
    | ($a.turns[0].occurrences | map(select(.absolute >= $start and .absolute < $end) | .id)) as $at_gold
    | checked($at_gold==$gold; "target address rejoin")
    | [ $a.turns[] as $t | ($t.occurrences|map(.id)) as $ids
        | $t.occurrences | to_entries[] | . as $r
        | select($r.value.absolute!=$start and $r.value.id==$gold[0])
        | {in_passage:($t.index==0 and $r.value.original_bytes.start<$hi and $r.value.original_bytes.end>$lo
                        and $r.value.original_bytes.start<$r.value.original_bytes.end),
           turn:$t.index, length:match_length($ids;$r.key;$gold)} ] as $rivals
    | checked(($rivals|length)==([$g.first_id_rivals|.same_turn,.earlier_user,.earlier_assistant,.final_question | .//0]|add);
              "independent rival count")
    | {route:"direct",gold_length:($gold|length),whole_direct_window:($start>=$a.search_first_id),
       rivals:($rivals|length),in_passage:([$rivals[]|select(.in_passage)]|length),
       elsewhere_in_first_turn:([$rivals[]|select(.turn==0 and (.in_passage|not))]|length),
       max_shared:([$rivals[].length]|max // 0)}
    end) + {passage_ids:$passage_ids};

checked(($candidates|length)==178 and ($cases|length)==178 and ($grades|length)==178; "row count")
| [range(0;178) as $n | compare($candidates[$n];$cases[$n];$grades[$n])] as $joined
| [$joined[]|select(.route=="direct")] as $d
| {rows:($joined|length),routes:($joined|summary(.route)),direct:($d|length),
   occurrences_touching_annotated_passages:([$joined[].passage_ids]|add),
   direct_full_copy_in_window:([$d[]|select(.whole_direct_window)]|length),
   direct_rival_occurrences:([$d[].rivals]|add),
   direct_rivals_touching_passage_bytes:([$d[].in_passage]|add),
   direct_rivals_elsewhere_in_passage_turn:([$d[].elsewhere_in_first_turn]|add),
   direct_rows_with_same_first_id_elsewhere:([$d[]|select(.rivals>0)]|length),
   direct_rows_with_full_reply_at_wrong_address:([$d[]|select(.max_shared==.gold_length)]|length),
   shortest_unique_gold_prefix_ids_across_all_content:
     ($d|summary(if .max_shared==.gold_length then "ambiguous_through_end" else (.max_shared+1|tostring) end))}
