def require($ok; $reason): if $ok then . else error($reason) end;
def common(members): map(members)|unique|length==1;
def replace_once($value; $marker):
  split($value) | if length==2 then join($marker) else error("nonunique change " + $value) end;
def without($value):
  [.turns[0],(.turns[1]|replace_once($value;"<CHANGE>"))];
def outside_pending: without(.repeat_instruction);
def body_without_scope: .scope_text as $scope | .repeat_instruction|replace_once($scope;"<SCOPE>");
def body_without_job: .repeat_source as $job | .repeat_instruction|replace_once($job;"<JOB>");
def command_without_factors: .repeat_source as $job | body_without_scope|replace_once($job;"<JOB>");
def location_mask:
  .repeat_instruction as $pending | .neutral_clause as $neutral |
  (if .location=="early" then $pending+" "+$neutral else $neutral+" "+$pending end) as $section |
  without($section);
def cell: [.scope_wording,.job_wording];
def expected_roles: [.requested_first_role,.requested_second_role]
    +(if .owed then ["job"] else [] end)
    +(if .terminal_action=="home" then ["home"] else [] end);
def pairs(groups; labels; validate):
  (group_by(groups)|length)==512 and all(group_by(groups)[];
     length==2 and labels and validate);
[["alternate","alternate"],["alternate","familiar"],["plain","alternate"],["plain","familiar"]] as $cells |
require(length==1024 and (map(.id)|unique|length)==1024 and (map(.turns[1])|unique|length)==1024
    and (map(.turns[0])|unique|length)==2 and (map(.job_value)|unique|length)==2
    and (map(.home_value)|unique|length)==2;
    "row and value counts") |
require((group_by(.cube)|length)==4 and all(group_by(.cube)[];
      length==256 and common({job_value,home_value,ending,opening_wording,assignment})
      and (map([.order,.terminal_action,.location,.repeat_wording,.owed,.scope_wording,.job_wording])|unique|length)==256)
    and all(group_by([.repeat_wording,.owed,cell])[];length==32)
    and all(group_by([.location,.repeat_wording,.owed,cell])[];length==16);
    "complete ordered factorial with balanced location") |
require((group_by(.factor_block)|length)==256 and all(group_by(.factor_block)[];
    length==4 and (map(cell)|sort)==$cells and common(outside_pending)
    and common(command_without_factors) and common({repeat_wording,owed,operator_text,count_text,repeat_negator,roles})
    and (map(.scope_text)|unique|length)==2 and (map(.repeat_source)|unique|length)==2);
    "scope by job blocks hold the entire command body, intent and other user bytes") |
require(pairs(.scope_pair; (map(.scope_wording)|sort)==["alternate","plain"];
    common(.repeat_source) and common(body_without_scope) and common(outside_pending));
    "scope-only pairs preserve referent and every other command byte") |
require(pairs(.job_pair; (map(.job_wording)|sort)==["alternate","familiar"];
    common(.scope_text) and common(body_without_job) and common(outside_pending));
    "job-only pairs preserve scope and every other command byte") |
require(pairs(.repeat_pair; (map(.owed)|sort)==[false,true];
      common(outside_pending) and common({repeat_source,scope_text,location})
      and (map(.roles)|unique|length)==2)
    and pairs(.location_pair; (map(.location)|sort)==["early","late"];
      common(location_mask) and common({repeat_instruction,neutral_clause,roles,repeat_source,scope_text}))
    and pairs(.terminal_pair; (map(.terminal_action)|sort)==["home","stop"]; common(without(.request)))
    and pairs(.order_pair; (map(.order)|sort)==["home_first","job_first"]; common(without(.opening_instruction)))
    and pairs(.pair; (map(.ending)|sort)==["now","present"]; common(without(.question)));
    "single-factor pairing for intent, placement, terminal, order and ending") |
require(all(.[]; .roles==expected_roles and .mention_order=="aligned"
  and .mention_first==.requested_first_role and (.stratum==(.scope_wording+"_"+.job_wording))
  and (if .location=="early"
         then (.repeat_instruction+" "+.neutral_clause) as $text | (.turns[1]|contains($text))
         else (.neutral_clause+" "+.repeat_instruction) as $text | (.turns[1]|contains($text)) end));
    "literal requested role order and clause position") |
{rows:length,distinct_pending_commands:(map(.repeat_instruction)|unique|length),
  cubes:(group_by(.cube)|length),factor_blocks:(group_by(.factor_block)|length),
  scope_pairs:(group_by(.scope_pair)|length),job_pairs:(group_by(.job_pair)|length),
  intent_pairs:(group_by(.repeat_pair)|length),location_pairs:(group_by(.location_pair)|length),
  terminal_pairs:(group_by(.terminal_pair)|length),order_pairs:(group_by(.order_pair)|length),
  ending_pairs:(group_by(.pair)|length),
  cells_by_intent:(group_by([.location, .repeat_wording,.owed,cell])|
    map({location:.[0].location,family:.[0].repeat_wording,owed:.[0].owed,
      scope:.[0].scope_wording,job:.[0].job_wording,rows:length}))}
