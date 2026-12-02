include "frame";

$bank[0] as $loaded | $control[0] as $padded |
if $loaded.enabled and ($padded.enabled|not) and
  ($loaded|del(.enabled))==($padded|del(.enabled))
then . else error("deployed admission banks differ across the two padded artifacts") end |
(($lofo[0].families|length)*5) as $offset |
$fit[0][$offset] as $all_family |
if $all_family.bank.width==$loaded.width and
  [$all_family.bank.prototypes[].feature]==$loaded.features and
  [$all_family.bank.prototypes[].votes]==$loaded.votes and
  [$all_family.bank.prototypes[].target]==[0,1]
then . else error("deployed bank differs from the all-family fit") end |
[range(0;2) as $class |
 $all_family.origins[$class] as [$row,$slot] |
 $train[$row] as $r |
 (instruction({prompt_ids:$r.prompt_ids,role_action_trace:{user_start:$r.user_start,user_end:$r.user_end}};
    $loaded.signatures).ids[$slot]) as $token |
 if $loaded.distances[$token][$class]==0 and $r.admission==(["defer","take"][$class])
 then {class:$r.admission,id:$r.id,family:$r.family,kind:$r.kind,teacher_row:$row,window_slot:$slot,token:$token}
 else error("named TRAIN origin does not supply its exact prototype token") end] as $origins |
($tokenizer[0].model.vocab | with_entries({key:(.value|tostring),value:.key})) as $pieces |
{fit_offset:$offset,matched_padded:true,width:$loaded.width,votes:$loaded.votes,
 train_origins:[$origins[]|.piece=$pieces[(.token|tostring)]],
 exact_vocab_hits:[range(0;$loaded.distances|length) as $token |
   $loaded.distances[$token] as $d | select(any($d[];.==0)) |
   {token:$token,piece:$pieces[($token|tostring)],distances:$d}]}
