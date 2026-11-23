def require($ok; $reason): if $ok then . else error($reason) end;
def common(members): map(members)|unique|length==1;
def remove($value): split($value) | if length==2 then join("") else error("nonunique difference") end;
def without_repeat: .repeat_instruction as $phrase | [.turns[0],(.turns[1]|remove($phrase))];
def without_terminal: .request as $phrase | [.turns[0],(.turns[1]|remove($phrase))];
def without_opening: .opening_instruction as $phrase | [.turns[0],(.turns[1]|remove($phrase))];
def case_keys: [.order,.ending,.owed,.terminal_action,.repeat_wording];
def expected_roles: [.requested_first_role,.requested_second_role]
    +(if .owed then ["job"] else [] end)
    +(if .terminal_action=="home" then ["home"] else [] end);
["held_a","held_b","repeat_contrast","restate_omit"] as $families |
require(length==512 and (map(.id)|unique|length)==512 and (map(.turns[1])|unique|length)==512
    and (map(.turns[0])|unique|length)==8 and (map(.job_value)|unique|length)==8
    and (map(.home_value)|unique|length)==8;
    "row and value counts") |
require((group_by(.cube)|length)==16 and all(group_by(.cube)[];
    length==32 and (map(case_keys)|unique|length)==32 and common({job_value,home_value,ending,opening_wording,assignment})
    and (map(.order)|unique)==["home_first","job_first"]
    and (map(.owed)|unique)==[false,true] and (map(.terminal_action)|unique)==["home","stop"]
    and (map(.repeat_wording)|unique)==$families);
    "complete wording × order × repeat × terminal cubes") |
require((group_by(case_keys)|length)==64 and all(group_by(case_keys)[]; length==8)
    and all(group_by([.opening_wording,.order,.ending,.owed,.terminal_action,.repeat_wording])[]; length==4)
    and all(group_by([.assignment,.order,.ending,.owed,.terminal_action,.repeat_wording])[]; length==4);
    "question ending, opening family and assignment balance") |
require((group_by(.wording_group)|length)==128 and all(group_by(.wording_group)[];
    length==4 and common(without_repeat) and common(expected_roles)
    and (map(.repeat_wording)|sort)==$families
    and (map(.repeat_instruction)|unique|length)==4);
    "same intended reply across matched paraphrases") |
require((group_by(.repeat_pair)|length)==256 and all(group_by(.repeat_pair)[];
    length==2 and common(without_repeat) and (map(.owed)|sort)==[false,true]
    and common({opening_wording,ending,order,terminal_action,repeat_wording,stratum,job_value,home_value}));
    "true intent flips retain every other user byte and factor") |
require((group_by(.terminal_pair)|length)==256 and all(group_by(.terminal_pair)[];
    length==2 and common(without_terminal) and (map(.terminal_action)|sort)==["home","stop"]);
    "terminal flips retain every other user byte") |
require((group_by(.order_pair)|length)==256 and all(group_by(.order_pair)[];
    length==2 and common(without_opening) and (map(.order)|sort)==["home_first","job_first"]);
    "order flips retain every other user byte") |
require(all(.[]; .roles==expected_roles and .mention_order=="aligned" and .mention_first==.requested_first_role
    and .stratum==(if .repeat_wording=="repeat_contrast" then "recognized_anchor"
      elif .repeat_wording=="restate_omit" then "predecessor_gap" else "held_transfer" end));
    "roles and strata") |
{rows:length, values:(map(.job_value)|unique|length), openings:(map(.opening_wording)|unique),
 cubes:(group_by(.cube)|length), wording_groups:(group_by(.wording_group)|length),
 intent_pairs:(group_by(.repeat_pair)|length), terminal_pairs:(group_by(.terminal_pair)|length),
 order_pairs:(group_by(.order_pair)|length),
 strata:(group_by(.stratum)|map({key:.[0].stratum,value:length})|from_entries),
 families:(group_by(.repeat_wording)|map({key:.[0].repeat_wording,value:length})|from_entries)}
