def attempt:
  {wrong,exact,reply,terminal,prebranch_ok,first:.first.authenticated,
   second:.second.authenticated,third:.third.authenticated,fourth:.fourth.authenticated};
def recomputed:
  {wrong,exact,reply,terminal,prebranch_ok,first:.sentences[0].physical,
   second:.sentences[1].physical,third:.sentences[2].physical,
   fourth:(if .sentences[3]==null then null else .sentences[3].physical end)};
.[0] as $primary |
["baseline","veto","source","wrong"] as $labels |
. as $inputs |
[
  range(0;$labels|length) as $ix |
  $labels[$ix] as $arm | ($inputs[$ix+1]|INDEX(.id)) as $independent |
  if ($independent|length)!=($primary|length) then error("case count for "+$arm) else . end |
  [$primary[] as $row | $independent[$row.id] as $mine | $row.arms[$arm] as $theirs |
    select($mine==null or $mine.order!=$row.order or $mine.pair!=$row.pair or
      ([$theirs[]|attempt]!=[$mine.phases[]|recomputed])) | $row.id] as $discordant |
  {arm:$arm,cases:($independent|length),discordant:$discordant}
] | if all(.[]; .discordant==[]) then . else error(tostring) end
