def word($id):
 if $id==null then null elif $id==1 then "<EOS>" else $pieces[0][$id]|implode end;
def words($ids):[$ids[]|word(.)]|join("");
def mismatch: if .==null then null else {index:.[0],expected:word(.[1]),actual:word(.[2]),expected_source:.[3],actual_source:.[4]} end;
def view:
 {visible:(.literal|mismatch),physical:(.physical|mismatch),entered,copied,source_run:.sources,incoming:.incoming,lookup:.lookup,
  output_period:.period.index,source_period:.period.source,release_index:.span_released,next_index:.next.index,next_token:word(.next.emitted),
  terminal,eos_release,raw_proposal:.value_read};
($refs[0]|INDEX(.id)) as $g |
.examples|map(. as $x | $g[.id] as $r |
 {id,order,owed,start_output:.a.entry.index,current_home:words($r.home[3:-1]),previous_job:words($r.job[3:-1]),home_source:.home,job_source:.job,
  equal_first:($r.home[3]==$r.job[3]),first_token:$r.home[3],first_piece:word($r.home[3]),
  first_value_difference:(first(range(3;([$r.job,$r.home]|map(length)|max)) as $j|select($r.job[$j]!=$r.home[$j])|$j-3)//null),
  baseline:(.b|view),auth:(.a|view),wrong:(.w|view)})
