map(INDEX(.id)) as $arms|if ($arms|length)!=4 or ([$arms[]|keys]|unique|length)!=1 then error("arm census") else . end|
[$arms[0]|keys[] as $k|.[$k] as $r|$arms[2][$k].passes as $job|$arms[3][$k].passes as $home|
 $r|del(.passes)+{arms:{current:$r.passes,bound:$arms[1][$k].passes,job:$job,home:$home,
 correct:(if $r.order=="job_first" then $job else $home end),swapped:(if $r.order=="job_first" then $home else $job end)}}]
