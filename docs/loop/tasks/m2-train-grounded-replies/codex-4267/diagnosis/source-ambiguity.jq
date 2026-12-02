# Independent tape census for the two trained declaration signatures. Like
# Turn::span, only a period-terminated sentence can supply a COPY source.
def declarations:
  . as $row |
  reduce range(.user_start;.user_end) as $end
    ({start:.user_start,hits:[]};
      if ([1,3,16,33]|index($row.prompt_ids[$end]))==null then .
      else
        if $row.prompt_ids[$end]==16 then
          ([range(.start;$end-2) as $i |
            {source:($i+2),period:$end,signature:$row.prompt_ids[$i:$i+2]}] |
            map(select(.signature==[1541,435] or .signature==[2097,315]))) as $found |
          .hits += $found
        else . end |
        .start=$end+1
      end) | .hits;
def group_counts(field):
    group_by(field)|map({key:(.[0]|field),value:length})|from_entries;
[inputs | . as $row | declarations as $hits |
  [$row.fact_spans[] | . as $gold |
    $row.prompt_ids[.source-2:.source] as $signature |
    if $signature!=[1541,435] and $signature!=[2097,315] then error("unexpected declaration signature") else . end |
    (if $gold.role=="job" then [$hits[]|select(.signature==[1541,435])]
     else [$hits[]|select(.signature==[2097,315])] end) as $matched |
    {role:$gold.role, expected:[$gold.source,$gold.period],hits:$matched,
     resolved:(($matched|length)==1 and [$matched[0].source,$matched[0].period]==[$gold.source,$gold.period])}] as $check |
  {id,family,admission,kind,order,prompt,check:$check,
   both_resolve:all($check[];.resolved)}] as $rows |
($rows|map(select(.both_resolve|not))) as $failed |
{rows:($rows|length), unavailable:($failed|length), unavailable_by_family:($failed|group_counts(.family)),
 unavailable_by_admission:($failed|group_counts(.admission)), unavailable_by_kind:($failed|group_counts(.kind)),
 unavailable_rows:$failed}
