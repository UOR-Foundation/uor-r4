def main_pass:
  {exact,terminal,wrong:(.first_wrong|if .==null then null else [.offset,.expected,.emitted] end),
   winner:.winning_row,token:.emitted,written,used,disposition};
def independent_pass:
  {exact,terminal,wrong:(.wrong|if .==null then null else [.index,.expected,.actual] end),
   winner:.winner.form,token:(.token//.winner.token),written:(.written_state//.written),used:.state,
   disposition:.interpretation.disposition};
($independent[0]|INDEX(.id)) as $audit |
($disabled[0]|INDEX(.id)) as $no_state |
if length!=($audit|length) or length!=($no_state|length) or length!=(map(.id)|unique|length)
then error("different ID sets") else . end |
map(. as $main | $audit[.id] as $a | $no_state[.id] as $d |
  if {id,pair,intent,ending,wording}!=($a|{id,pair,intent,ending,wording})
  then error("case designation "+.id) else . end |
  {clause:$a.arms.clause,unsigned:$a.arms["action-buffer"],global:$a.arms["global-negator"],
   bound:$a.arms["bound-negator"],disabled:$d.passes,
   correct:(if .intent=="stop" then $a.arms["carry-stop"] else $a.arms["carry-home"] end),
   swapped:(if .intent=="stop" then $a.arms["carry-home"] else $a.arms["carry-stop"] end)} as $ind |
  ($ind|keys[]) as $arm |
  if ($main.arms[$arm]|map(main_pass))==($ind[$arm]|map(independent_pass))
  then {id,arm:$arm,passes:($ind[$arm]|length)}
  else error("grader mismatch "+.id+" "+$arm)
  end
) |
{rows:(map(.id)|unique|length),arms:(map(.arm)|unique|length),rows_across_arms:length,passes:(map(.passes)|add)}
