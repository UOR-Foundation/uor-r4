# jq -n --slurpfile grades GRADES --slurpfile traces PREDICTION_ARRAY -f summarize-persistent.jq
def arms: ["promoted", "entry", "continuation", "combined", "current"];
def histogram: group_by(.) | map({key:(.[0]|tostring),value:length}) | from_entries;
def triplet($trace; $a): [$trace[$a].steps[3:6][] | .source];
def pair($a;$b):
  if $a == null and $b == null then "both_exact"
  elif $a == null then "lost" elif $b == null then "recovered"
  elif $b > $a then "later" elif $b < $a then "earlier" else "same_error_offset" end;
def stats($rows):
  [$rows[] | select(.reached)] as $seen |
  {attempted:($rows|length), reached:($seen|length), arms:
    (reduce arms[] as $a ({};
      .[$a] = {exact:([$seen[]|select(.[$a].exact)]|length),
               through_period:([$seen[]|select(.[$a].exact or .[$a].first==((.gold|length)-1))]|length),
               emitted_eos:([$seen[]|select(.[$a].ended_eos)]|length),
               first_wrong:([$seen[]|.[$a].first // "exact"]|histogram),
               vs_promoted:([$seen[]|pair(.promoted.first;.[$a].first)]|histogram)}))};
$grades[0].rows as $rows | ($traces[0] | INDEX(.id)) as $by_id |
[ $rows[] | select(.reached) | . as $g | $by_id[$g.id] as $t |
  {id, role, cohort, wording, value, arms:(reduce arms[] as $a ({};
      .[$a] = {source_at_3_4_5:triplet($t;$a),first_wrong:$g[$a].first,
                expected:$g[$a].expected,actual:$g[$a].actual,exact:$g[$a].exact}))} ] as $details |
{all:stats($rows), strata:($rows|group_by([.cohort,.role,.wording])|
   map({cohort:.[0].cohort,role:.[0].role,wording:.[0].wording,counts:stats(.)})),
 factorial_job_outcomes:([$rows[]|select(.reached and .role=="job")] |
   group_by(.cohort) | map({cohort:.[0].cohort, paired:
     (group_by([.promoted.exact,.entry.exact,.continuation.exact,.combined.exact]) |
     map({n:length, promoted:.[0].promoted.exact, entry:.[0].entry.exact,
          continuation:.[0].continuation.exact, combined:.[0].combined.exact}))})),
 matched_one_step:([$details[]|select(.role=="job" and .arms.current.source_at_3_4_5==[11,12,11])]|. as $matched |
   {count:length, by_arm:(reduce arms[] as $a ({}; .[$a]=([$matched[]|.arms[$a].source_at_3_4_5|tojson]|histogram))),
    paired_first_offset:(reduce arms[] as $a ({}; .[$a]=([$matched[]|[.arms.promoted.first_wrong,.arms[$a].first_wrong]|tojson]|histogram)))}),
 rows:$details}
