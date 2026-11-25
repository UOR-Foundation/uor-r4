# Only exact spent TRAIN teacher order, family indices and the verified paired IDs.
def row_tokens($row; $unavailable):
  ($unavailable[$row.id] // null) as $ambiguous |
  (if $ambiguous==null then ($row.fact_spans|map(.period))
   else [$ambiguous.check[]|select(.resolved)|.hits[0].period] end) as $periods |
  ([$row.user_start, (($periods|max // ($row.user_start-1))+1), $row.user_end-128]|max) as $start |
  $row.prompt_ids[$start:$row.user_end];
($train|to_entries|INDEX(.value.id)) as $teach |
($diagnosis[0].rows|INDEX(.id)) as $diag |
($source[0].unavailable_rows|INDEX(.id)) as $unavailable |
$diagnosis[0].pair_rows | to_entries[] | .key as $axis | .value[] as $pair |
($pair.ids|map($diag[.])) as [$a,$b] |
($pair.ids|map($teach[.])) as [$ta,$tb] |
if ($pair.ids|length)!=2 or
    [$ta.value.cohort,$tb.value.cohort,$ta.value.admission,$tb.value.admission]!=["train","train","take","take"] or
    [$ta.value.family,$tb.value.family]!=[$a.family,$b.family] or
    $a.family!=$b.family or $a.family!=$pair.family or $a.witness!=$b.witness or
    $a.phased.operational.fold!=$b.phased.operational.fold
then error("invalid matched TRAIN cohort") else . end |
(if $axis=="role" and $a.category<2 and $b.category>=2 then 2
 elif $axis=="release" and $b.category==($a.category+1) and ($a.category%2)==0
 then 3+($a.category/2) else error("invalid axis category") end) as $bank |
[$pair.id,$a.family,$a.phased.operational.fold,$bank,$ta.key,$tb.key,
 (if $a.witness then 1 else 0 end),(if $b.witness then 1 else 0 end),
 (row_tokens($ta.value; $unavailable)|map(tostring)|join(" ")),
 (row_tokens($tb.value; $unavailable)|map(tostring)|join(" "))] | @tsv
