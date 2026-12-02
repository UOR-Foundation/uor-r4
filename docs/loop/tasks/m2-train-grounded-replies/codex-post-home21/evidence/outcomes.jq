def counts(f): map(select(f))|length;
def frequency(f): map(f)|group_by(.)|map({value:.[0],n:length});
def moved($a;$b): if $a.first==$b.first then "same offset"
 elif $a.exact then "earlier" elif $b.exact then "later"
 elif $a.first<$b.first then "later" else "earlier" end;
def grade($p):
 map(. as $r| .arms[$p] as $a | .arms.baseline as $b |
 {id,pair_id,wording,intent,entered:($a.entry!=null),through_home:$a.through_home,exact:$a.exact,through_text:$a.through_text,
  first:$a.first,expected:$a.expected,actual:$a.actual,expected_piece:$a.expected_piece,actual_piece:$a.actual_piece,
  phase:(if $a.exact then "exact" elif $a.first < .job_boundary then "job" elif $a.first==.job_boundary then "after_job"
      elif $a.first < .home_boundary then "home" elif $a.first==.home_boundary then "after_home" else "later" end),
  gap:(if $a.first==null then null else $a.first-.home_boundary end),
  third_correct_prefix:(if .intent=="extend" and $a.through_home then (($a.first//(.gold|length))-.home_boundary) else null end),
  after:$a.reply[.home_boundary],first_before:$b.first,move:moved($b;$a),changed:($b.reply!=$a.reply),
  gained:($a.exact and ($b.exact|not)),lost:($b.exact and ($a.exact|not))});
def summary:
 {n:length,reached_home:counts(.entered),exact:counts(.exact),entered_exact:counts(.entered and .exact),gained:counts(.gained),lost:counts(.lost),
  through_text:counts(.through_text),changed:counts(.changed),moves:frequency(.move),
  stages:frequency(.phase),boundary_when_entered:(map(select(.entered))|frequency(.after)),
  entered_third_prefix:(map(select(.entered and .intent=="extend"))|frequency(.third_correct_prefix)),
  first_errors:(map(select(.exact|not))|frequency([.phase,.first,.expected_piece,.actual_piece]))};
.rows as $rows | ($rows[0].arms|keys) as $p |
{pairs:.pairs,attempted:($rows|length),policies:(reduce $p[] as $k ({};($rows|grade($k)) as $grades |
 .[$k]={all:($grades|summary),by_intent:($grades|group_by(.intent)|map({key:.[0].intent,value:summary})|from_entries),
           exact_pairs:($grades|group_by(.pair_id)|counts(all(.[];.exact))),
           by_wording:($grades|group_by([.intent,.wording])|map({intent:.[0].intent,wording:.[0].wording,counts:summary}))}))}
