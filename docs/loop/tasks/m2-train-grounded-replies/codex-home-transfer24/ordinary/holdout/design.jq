[range(0; length) as $i | .[$i] as $values
 | range(0;2) as $swap | range(0;2) as $order | range(0;2) as $word
 | $values[$swap] as $job | $values[1-$swap] as $home
 | ["job","home"][] as $role
 | (if $word==0 then ["My current job is \($job).","I currently live in \($home)."]
    else ["I work as \($job).","My home is \($home)."] end) as $facts
 | (if $word==0 then
      (if $role=="job" then "What is my current job?" else "Where do I live now?" end)
    else (if $role=="job" then "Which job did I give you?" else "What place did I name as my home?" end) end) as $ask
 | "v\($i)-a\($swap)-o\($order)-w\($word)" as $pair
 | {id:($pair+"-"+$role), pair:$pair, cohort:"roles", value_pair:$i, swapped:$swap,
    order:$order, wording:$word, role:$role, job:$job, home:$home,
    turns:["Hello.",([$facts[$order],$facts[1-$order],$ask]|join(" "))],
    text:(if $role=="job" then " Your job is \($job)." else " You live in \($home)." end)}]
