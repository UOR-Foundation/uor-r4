# Independently check both natural targets against both full serving candidate sets.
def keyed:
  reduce .[] as $row ({}; if has($row.case_id) then error("duplicate case ID") else .[$row.case_id] = $row end);
def banks:
  type=="array" and length==16 and all(to_entries[];
    .value as $code | ($code|type)=="number" and ($code|floor)==$code and
    $code>=.key*256 and $code<(.key+1)*256);
def interval:
  type=="array" and length==2 and all(.[];type=="number" and floor==. and .>=0 and .<65536) and .[0]<=.[1];
def feature_valid:
  . as $r
  | $r.arm=="geometry" and ([$r.user,$r.fact,$r.question]|all(.[];interval)) and
    $r.user[0]<=$r.fact[0] and $r.fact[1]<=$r.user[1] and
    $r.user[0]<=$r.question[0] and $r.question[1]<=$r.user[1] and
    ($r.fact[1]<=$r.question[0] or ($r.fact[1]==$r.question[1] and
      $r.fact[0]<=$r.question[0] and $r.question[1]-$r.question[0]<=32)) and
    ($r.no_read_keys|banks) and ($r.candidates|type)=="array" and
    ($r.candidates|all(.[]; ([.start,.end]|interval) and .end>.start and
     (.end-.start)<=8 and .start>=$r.fact[0] and .end<=$r.fact[1] and (.keys|banks))) and
    ([$r.candidates[]|[.start,.end]] | . == unique);
def admitted($feature;$label):
  if $label.start==null and $label.end==null then true
  else any($feature.candidates[]; .start==$label.start and .end==$label.end) end;
($features|keyed) as $f | ($gold|keyed) as $g |
if ($features|map(.case_id))!=($gold|map(.case_id)) then error("unmatched capture roster/order")
elif any($features[]; feature_valid|not) then error("malformed tokenizer-native feature")
else
  [
    $gold[] as $a | $g[$a.swapped_case_id] as $b | select($a.case_id < $b.case_id)
    | $f[$a.case_id] as $fa | $f[$b.case_id] as $fb
    | [$a,$b] as $pair
    | {first:$a.case_id,second:$b.case_id,group:$a.group,
       supported:([$pair[]|select(.start!=null)]|length),
       candidates:[($fa.candidates|length),($fb.candidates|length)],
       restrictions:[
         if ($fa.candidates|length)==0 or ($fb.candidates|length)==0 then "no_competing_span" else empty end,
         if $fa.fact!=$fb.fact then "different_fact_interval" else empty end,
         if admitted($fa;$a)|not then "first_own_span_missing" else empty end,
         if admitted($fa;$b)|not then "first_exchanged_span_missing" else empty end,
         if admitted($fb;$b)|not then "second_own_span_missing" else empty end,
         if admitted($fb;$a)|not then "second_exchanged_span_missing" else empty end
       ]}
  ]
  | if length*2!=($gold|length) then error("not all original reciprocal pairs were joined") else . end
end
