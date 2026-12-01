# Input is the archived TRAIN grade array. Never pass a held grade file.
def slots:
  if .construction=="for-rather" then "For (?<requested>\\w+) rather than (?<excluded>\\w+), give the item\\.$"
  elif .construction=="excluding-before" then "Excluding (?<excluded>\\w+), what did (?<requested>\\w+) keep\\?$"
  elif .construction=="ignoring-by" then "Ignoring (?<excluded>\\w+), which item was kept by (?<requested>\\w+)\\?$"
  elif .construction=="regarding" then "Regarding (?<requested>\\w+), what did the line name\\?$"
  elif .construction=="belongs-to" then "Which item belongs to (?<requested>\\w+)\\?$"
  elif .construction=="for-ignore" then "Find the item for (?<requested>\\w+)\\. Ignore (?<excluded>\\w+), please\\.$"
  elif .construction=="beside" then "For (?<requested>\\w+), beside the mention of (?<incidental>\\w+), name the item\\.$"
  elif .construction=="between" or .construction=="either" or .construction=="ordinary" then null
  else error("unknown TRAIN query template") end;
def state($person; $row):
  [$row.assertions[] | select(.person == $person)] as $assertions
  | if ($assertions|length)==0 then "absent"
    elif all($assertions[]; .affirmed==false) then "negated"
    elif all($assertions[]; .affirmed==true) then
      if ([$assertions[].value]|unique|length)==1 then "asserted" else "conflict" end
    else error("unclassified mixed assertions") end;
length as $prompts
| [.[] | . as $row | slots as $pattern | select($pattern!=null)
  | if (.prompt|test($pattern)) then (.prompt|capture($pattern)) else error("template mismatch") end
  | . as $names
  | if (($names.requested!=null)==($row.query_start!=null))
       and (($names.excluded!=null)==($row.excluded_start!=null))
    then ($names|to_entries[] | {role:.key,state:state(.value;$row)})
    else error("role and annotated endpoint mismatch") end] as $mentions
| if $prompts!=1824 or ($mentions|length)!=2304 then error("unexpected D12 TRAIN denominator") else
  {prompts:$prompts, mentions:($mentions|length),
   roles:($mentions | group_by(.role) | map({(.[0].role):
     (group_by(.state) | map({(.[0].state):length}) | add | .quoted=0)}) | add)}
  end
