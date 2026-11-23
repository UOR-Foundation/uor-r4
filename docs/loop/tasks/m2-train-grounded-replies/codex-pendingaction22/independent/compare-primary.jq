def attempt:
  {exact,wrong,terminal,reply,first_two,slots:(.slots|map({role,text,physical,start,end})),
   third_job:.third_job.physical,branch_ok,exact_physical};
def independent:
  {exact,wrong,terminal,reply,first_two:.first_two_physical,
   slots:(.sentences|map({role,text,physical,start,end})),third_job:.third_job.physical,
   branch_ok,exact_physical:(.exact and all(.sentences[];.physical))};

.[0] as $primary | .[1] as $joined |
["baseline","none","job","correct","swapped","inferred"] as $arms |
[
  $arms[] as $arm |
  ($primary|INDEX(.id)) as $theirs |
  if ($theirs|length)!=($joined|length) or ($primary|length)!=($joined|length) then
    error("primary case census")
  else
    [$joined[] as $row | $theirs[$row.id] as $other |
      ($other.arms[$arm]|map(attempt)) as $a |
      ($row.arms[$arm].phases|map(independent)) as $b |
      select([$other.order,$other.owed,$other.terminal_action]!=[$row.order,$row.owed,$row.terminal_action]
        or $a!=$b) |
      {id:$row.id, differences: [
        range(0;[$a,$b]|map(length)|max) as $ix |
        (($a[$ix] // {}) + ($b[$ix] // {}) | keys) as $fields |
        {phase:$ix,fields:[$fields[]|select($a[$ix][.]!=$b[$ix][.])]} |
        select(.fields!=[])
      ]}] as $mismatch |
    {arm:$arm,cases:($joined|length),mismatch:$mismatch}
  end
] | if all(.[]; .mismatch==[]) then . else error(tostring) end
