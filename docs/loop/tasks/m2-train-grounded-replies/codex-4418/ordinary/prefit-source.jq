# Detached analysis of the four already captured fit turns. Inputs never reach the writer.
def require($ok;$why): if $ok then . else error($why) end;
def common_prefix($a;$b):
  first(range(0;([($a|length),($b|length)]|min)) as $i | select($a[$i]!=$b[$i]) | $i)
  // ([($a|length),($b|length)]|min);
def original_bounds($s;$old):
  if $s.address==null then null
  else $s.address.position as $p
  | require($s.span_end>$p and $p>=$old.user_bounds[0] and $s.span_end<=$old.user_bounds[1]
            and $old.prefix_ids[$p]==$s.address.token_id;"invalid original span")
  | [$p,$s.span_end] end;
def projected_bounds($span;$a;$b):
  common_prefix($a;$b) as $left
  | common_prefix(($a[$left:]|reverse);($b[$left:]|reverse)) as $right
  | require($left>= $span[0] and (($a|length)-$right)<= $span[1] and $a!=$b;
            "edit requires independent span annotation")
  | [$span[0],$span[1]+($b|length)-($a|length)]
  | require(.[1]>.[0];"empty projected span");
($inp|INDEX(.id)) as $inputs | ($truth|INDEX(.id)) as $targets
| ($prior_truth|INDEX(.prefix_sha256)) as $prior_gold | ($prior_input|INDEX(.prefix_sha256)) as $prior_rows
| .rows
| require(length==8 and (map([.id,.seed])|unique|length)==8 and
          (map(.id)|unique|length)==4 and all(.[];.seed==441600 or .seed==441601);"wrong captured fit rows")
| map(. as $ob | $targets[$ob.id] as $label | $inputs[$ob.id] as $new
  | [$truth[]|select(.case_id==$label.case_id and .variant=="original")] as $matches
  | require($label.pair==2 and ($matches|length)==1 and $label.supported==$matches[0].supported;"case mismatch")
  | $inputs[$matches[0].id] as $old | $prior_gold[$old.prefix_sha256] as $s
  | require($s!=null and $prior_rows[$old.prefix_sha256].prefix_ids==$old.prefix_ids
        and $s.user_bounds==$old.user_bounds and $s.alternate_addresses==[]
        and (($s.address!=null)==$label.supported);"original reference mismatch")
  | original_bounds($s;$old) as $orig
  | (if $orig==null or $label.variant=="original" then $orig
     elif $label.variant=="constructed_edit" then projected_bounds($orig;$old.prefix_ids;$new.prefix_ids)
     else error("unknown variant") end) as $span
  | $ob.route.address.position as $p | $ob.route.kind as $k
  | require(if $k=="source" then $p>=$new.user_bounds[0] and $p<$new.user_bounds[1]
             and $new.prefix_ids[$p]==$ob.route.address.token_id
            else $k=="no_source" and $ob.route.address==null end;"invalid observed address")
  | {id:$ob.id,seed:$ob.seed,variant:$label.variant,supported:$label.supported,
      evidence_interval:$span,selected_address:$ob.route.address,decision:$k,
      location:(if $span==null then (if $k=="no_source" then "correct_no_source" else "source_on_unsupported" end)
                elif $k!="source" then "missed_source" elif $p==$span[0] then "evidence_start"
                elif $p>$span[0] and $p<$span[1] then "evidence_interior" else "outside_evidence" end),
      first_reference_id:$label.target_ids[0],first_generated_id:$ob.first_id})
