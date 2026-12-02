# Per-original-address changes under the same proposer, using only derived native observations.
def need($ok;$msg): if $ok then . else error($msg) end;
def counts(f): group_by(f) | map({key:(.[0]|f|tostring),value:length}) | from_entries;
def numeric: map(select(.!=null)) | sort |
  if length==0 then null else {min:.[0],median:(if length%2==1 then .[length/2|floor] else ((.[length/2-1]+.[length/2])/2) end),max:.[-1]} end;
def positive(x): map(select(x))|length;
def stats($key):
  map(.[$key]) as $d | {
    offered:($d|positive(.source_candidates==1)), wins:($d|positive(.source_rank=="won")),
    rank_one_ties:($d|positive(.true_rank==1 and .gold_tie_count>1)), highest_rank:($d|map(.true_rank)|numeric),
    gold_minus_rival_distance_note:"positive gold_gap favors the exact original tuple",
    rival_minus_gold:($d|map(.gold_gap)|numeric),
    same_feature_alternatives:($d|map(.wrong_feature_aliases//0)|add),
    false_take:($d|positive(.false_take)), ranks:($d|counts(.source_rank))};
def view:
  {cases:length,baseline:stats("b"),candidate:stats("c"),
   gains:positive(.b.source_rank!="won" and .c.source_rank=="won"),
   losses:positive(.b.source_rank=="won" and .c.source_rank!="won"),
   changed_strict_rank:positive(.b.true_rank!=.c.true_rank),
   changed_margin:positive(.b.gold_gap!=.c.gold_gap),
   paired:[group_by(.pair)[] | need(length==2 and (map(.take)|sort)==[false,true];"missing opposed endpoint") |
     {baseline_both_addresses:all(.[];.b.source_rank=="won"),
      candidate_both_addresses:all(.[];.c.source_rank=="won"),
      baseline_both_decisions:all(.[];.b.observed_polarity==.take),
      candidate_both_decisions:all(.[];.c.observed_polarity==.take)}] |
       {pairs:length,baseline_both_addresses:positive(.baseline_both_addresses),candidate_both_addresses:positive(.candidate_both_addresses),
        baseline_both_polarities:positive(.baseline_both_decisions),candidate_both_polarities:positive(.candidate_both_decisions)}};
($before|map(select(.field=="scope"))) as $old | ($after|map(select(.field=="scope"))) as $fit |
$reference[0] as $ref |
need(($old|length)==($ref|length) and ($fit|length)==($ref|length) and
  ($ref|length)==($ref|map(.id)|unique|length) and ($ref|map(.id))==($old|map(.id)) and
  ($ref|map(.id))==($fit|map(.id));"unmatched references") |
[range(0;$ref|length) as $i | $ref[$i] as $r | $old[$i] as $b | $fit[$i] as $c |
  need($b.gold_take==$c.gold_take and $b.gold_take==($r.admission=="take") and $r.fold==$b.fold and $r.fold==$c.fold and
    $b.diagnostic.candidate_count==$c.diagnostic.candidate_count and $b.diagnostic.source_candidates==$c.diagnostic.source_candidates;
    "proposal set, label or held fold changed") |
  {id:$r.id,family:$r.family,pair:$r.admission_pair,take:$b.gold_take,b:$b.diagnostic,c:$c.diagnostic}] |
{all:view,by_family:[group_by(.family)[]|{family:.[0].family,statistics:view}]}
