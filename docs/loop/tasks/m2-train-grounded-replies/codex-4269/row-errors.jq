def first_mismatch($wanted; $got):
  first(range(0;([$wanted,$got]|map(length)|max)) as $j | select($wanted[$j]!=$got[$j]) |
       {offset:$j,expected:$wanted[$j],actual:$got[$j]}) // null;
def origin:
  first([.returned.units[]?.source_entries[]? |
     select(.read != null and (.read.kind==2 or .read.kind==4) and .read.token==.expected_token
         and .read.source!=null and .read.source!=4294967295 and .read.source!=.expected_source)]
     |sort_by(.offset)|.[]) // null;
INDEX($stock[0][];.id) as $signed |
(["id","family","kind","target","arm","offset","expected_id","actual_id","through_eos","explicit_defer",
  "same_id_wrong_source_offset","expected_source","actual_source","paired_admission","paired_role","paired_ending"]|@tsv),
([["previous",$old[0]],["ordered-all",$ordered[0]],["permuted-all",$permuted[0]]][] |
  .[0] as $arm | .[1][] as $r | $signed[$r.id] as $s |
  (if $r.expected_admission=="take" then $r.target else $s.returned.ids end) as $target |
  (if $r.reached then first_mismatch($target; $r.returned.ids//[]) else {offset:0,expected:$target[0],actual:null} end) as $error |
  ($r|origin) as $wrong |
  [$r.id,$r.family,$r.kind,(if $r.expected_admission=="take" then "grounded" else "signed-parent" end),$arm,
   $error.offset,$error.expected,$error.actual,($error==null and $r.reached and $r.returned.stop=="eos"),
   $r.admission.explicit_zero_token_defer,$wrong.offset,$wrong.expected_source,$wrong.read.source,$r.admission_pair,$r.role_pair,$r.pair]|map(if .==null then "-" else . end)|@tsv)
