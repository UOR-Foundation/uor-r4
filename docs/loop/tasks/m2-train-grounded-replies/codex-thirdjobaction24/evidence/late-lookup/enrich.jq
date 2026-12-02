def require($ok; $reason): if $ok then . else error($reason) end;
def region($q;$address):
  if $address==null then null
  elif $address >= $q.prompt_length then
    ($address - $q.prompt_length) as $i
    | if $i <= $q.generated_periods[0] then "generated first job"
      elif $i <= $q.generated_periods[1] then "generated second home"
      elif $i <= $q.generated_periods[2] then "generated third job"
      elif $i <= $q.generated_periods[3] then "generated fourth home"
      else "generated beyond target" end
  elif $address >= $q.earlier_assistant[0] and $address < $q.earlier_assistant[1]
    then "prior assistant turn"
  elif $address >= $q.original_home[0] and $address <= $q.original_home[1]
    then "original user home"
  elif $address >= $q.original_job[0] and $address <= $q.original_job[1]
    then "original user job"
  elif any($q.user_ranges[]; $address >= .[0] and $address < .[1])
    then "other user content"
  else "prompt marker or separator" end;
def present_row($copy): if .==null then null else
  {order,key,slots,output,trust,agrees_with_copy:(if $copy==null then null else .output==$copy end)} end;
($observed[0]|INDEX(.key)) as $reads |
require(($reads|keys)==([.[].key]|sort); "observer query IDs differ") |
[.[]|. as $q | $reads[$q.key].ladder as $ladder |
 $ladder.next as $next | $ladder.copy_candidate as $copy |
 ($q.kind==2 and $q.proposal_kind==2) as $ladder_step |
 require(($ladder.floor >= 0 and $ladder.inventory.window==$q.prefix[$ladder.floor:])
    and ($copy==null or ($q.prefix[$copy.address]==$copy.token and
        $q.prefix[$copy.address-2:$copy.address]==$copy.match_pair and
        $q.prefix[-2:]==$copy.match_pair))
    and ($ladder_step|not or ($q.proposal_token==$q.emitted and $next.token==$q.emitted
        and $q.emitted_source==null and $q.active_before==null
        and ($q.release_pending|not) and $q.action=="released"));
   "trace mismatch at "+$q.key) |
 del(.prefix,.earlier_assistant,.user_ranges,.generated_periods,.proposal_kind,.proposal_token)
 + {floor:$ladder.floor, last_pair:$q.prefix[-2:],
    winner:(if $ladder_step then $next.winner else null end),
    winning_copy_address:(if $ladder_step then $next.copy_address else null end),
    winning_copy_role:(if $ladder_step then region($q;$next.copy_address) else null end),
    copy_candidate:($copy|if .==null then null else .+{role:region($q;.address)} end),
    longest_output:(([$ladder.inventory.rows[]|select(.output!=null)]|first) | present_row($copy.token)),
    trust_judge:(([$ladder.inventory.rows[]|select(.order==$ladder.inventory.trust_order)]|first)|present_row($copy.token)),
    populated_rows:[$ladder.inventory.rows[] | select(.present) | present_row($copy.token)]}]
