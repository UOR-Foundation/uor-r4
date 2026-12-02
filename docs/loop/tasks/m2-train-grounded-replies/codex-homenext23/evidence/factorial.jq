def piece: if .==null then null elif .==1 then "<EOS>" else $tokens[0][.]|implode end;
def step($p;$i): $p.steps[$i]|if .==null then null else {i:.index,form,token:(.emitted|piece),source,incoming_cursor,action} end;
def counts(f): map(select(f))|length;
def hist(f): group_by(f)|map({value:(.[0]|f),n:length});
def missed($p): [$p.miss_events[]|select(.resolution=="unresolved")|[.index,.form]];
def resolutions($p): [$p.miss_events[]|select(.index==2)|[.form,.resolution]];
def wrong($q;$p):
 if $q.wrong==null then null else $q.wrong[0] as $i | {offset:$i,expected:($q.wrong[1]|piece),actual:($q.wrong[2]|piece),
    previous:step($p;$i-1),step:step($p;$i),following:step($p;$i+1)} end;
def state($r;$p): {first:$r.passes[0].physical,last:$r.passes[-1].physical,retry:$r.retry,
 first_terminal:$p[0].terminal,last_terminal:$p[-1].terminal,
 first_error:wrong($r.passes[0];$p[0]),last_error:wrong($r.passes[-1];$p[-1])};
def summary: {rows:length,attempts:(length+counts(.trial.retry)),first_exact:counts(.trial.first),retries:counts(.trial.retry),
 returned_exact:counts(.trial.last),accepted_inexact_first:counts((.trial.retry|not) and (.trial.first|not)),discarded_exact:counts(.trial.retry and .trial.first),
 fallback_rescues:counts((.trial.first|not) and .trial.last and .trial.retry),lost_returned:counts(.baseline.last and (.trial.last|not)),
 errors:hist([.trial.first_error.offset,.trial.first_error.expected,.trial.first_error.actual]),
 returned_errors:hist([.trial.last_error.offset,.trial.last_error.expected,.trial.last_error.actual]),terminal:hist(.trial.first_terminal),
 offset2_resolutions:hist(.resolutions),first_unresolved:hist(.missed[0]),home_gate:hist([.gate.phase,.gate.opener_matched]),
 same_reader:counts(.same_reader),same_prefix:counts(.same_prefix),same_first_steps:counts(.same_first_steps),
 all_retry_passes_match_when_both_retry:counts(.retry_pass_same)};
($raw[0]|INDEX(.id)) as $raw|($native[0]|INDEX(.id)) as $n|($base|INDEX(.id)) as $b|($cond[0]|INDEX(.id)) as $t|
map(. as $r|$raw[.id] as $w|$w.baseline.passes as $p|$n[.id] as $old|$old.baseline.passes as $op|
 $old.home_locator as $l|($op[0].job_open.status=="latched") as $target|
 ($op[0].home_gate.job_period_index // ($op[0].reply|index(16))) as $end|
 {id,question:$t[.id].question_id,fact:$t[.id].fact_id,terminal:$t[.id].terminal_action,target:$target,
  baseline:state($b[.id];$op),trial:state($r;$p),
  same_reader:($w.prompt==$old.prompt and $w.home_locator==$l),
  same_prefix:($end!=null and $p[0].steps[:($end+2)]==$op[0].steps[:($end+2)]),
  same_first_steps:($p[0].steps==$op[0].steps),
  retry_pass_same:(if ($p|length)==2 and ($op|length)==2 then $p[1]==$op[1] else null end),
  missed:missed($p[0]),resolutions:resolutions($p[0]),gate:$p[0].home_gate,job_end:$end,
  home_first_steps:(if $end==null then [] else [range($end+1;$end+7)|step($p[0];.)] end),
  assistant_offer:$p[0].assistant_successor,proof:$p[0].job_evidence}) |
 {all:summary,targeted:(map(select(.target))|summary),untargeted:(map(select(.target|not))|summary),
 by_question:(group_by(.question)|map({q:.[0].question,r:summary})),
 witnesses:(group_by([.target,.trial.retry,.trial.first_error.actual,.trial.last_error.actual])|map(.[0]))}
