include "physical";
include "reference";
read_references |
(. | map(select(.reference.reached))) as $reached |
(. | map(.reference)) as $refs |
need(($refs|length)==64 and ($refs|map(.pair)|unique|length)==32 and ($reached|length)==64 and
     ($refs|map(.conditions.fact)|unique|length)==8 and ($refs|map(.conditions.family)|unique|length)==4 and
     all(($refs|group_by([.conditions.fact,.conditions.family]))[];
         (map(.release_action)|sort)==["home","stop"]);
     "incomplete preregistered design or uneven family/state coverage") |
{issued:($refs|length),reached:($reached|length),pairs:($refs|map(.pair)|unique|length),
 facts:($refs|map(.conditions.fact)|unique|length),families:($refs|map(.conditions.family)|unique|length),
 rows:[$reached[] | {id:.reference.id,pair:.reference.pair,state:.reference.release_action,
                      expected_length:(.original.expected|length),third:.original.third.period,
                      fourth:.original.fourth.period,
                      original_job:[.original.job.first_source,.original.job.last_source],
                      original_home:[.original.home.first_source,.original.home.last_source]}]}
