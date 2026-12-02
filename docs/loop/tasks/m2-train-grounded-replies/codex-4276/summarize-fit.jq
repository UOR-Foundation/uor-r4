def ensure($ok; $reason): if $ok then . else error($reason) end;
def row($fold;$arm;$decision;$wrapper):
  [.[]|select(.fold==$fold and .scope=="held" and .arm==$arm and .decision==$decision and .wrapper==$wrapper)]
  | ensure(length==1;"missing or duplicate geometric readback")
  | .[0];
def totals: {four:map(.quartets)|add,before:map(.before_pairs)|add,after:map(.after_pairs)|add,groups:map(.groups)|add};

. as $rows
| ensure(length==182;"wrong device metrics census")
| [range(8) as $f | range(2) as $w |
      {fold:$f,wrapper:(["quoted","negated"][$w]),previous:row($f;"prior-joint";"selected";$w),
       capped:row($f;"capped";"fit";$w),full:row($f;"uncapped";"fit";$w),
       capped_shared:row($f;"capped";"oracle-shared";$w),full_shared:row($f;"uncapped";"oracle-shared";$w),
       capped_wrapper:row($f;"capped";["oracle-quoted","oracle-negated"][$w];$w),
       full_wrapper:row($f;"uncapped";["oracle-quoted","oracle-negated"][$w];$w)}
      | ensure((.previous.groups==64 and .capped.groups==64 and .full.groups==64) and
        .full_wrapper.quartets>=.capped_wrapper.quartets and .capped_wrapper.quartets>=.previous.quartets and
        .capped_wrapper.quartets>=.capped.quartets and .full_wrapper.quartets>=.full.quartets and
        .full_wrapper.quartets>=.full_shared.quartets and .capped_wrapper.quartets>=.capped_shared.quartets;
        "wrapper bound or denominator violated")]
| ensure(all(group_by(.fold)[]; (map(.full_shared.quartets)|add)>=(map(.capped_shared.quartets)|add)
       and (map(.capped_shared.quartets)|add)>=(map(.capped.quartets)|add)
       and (map(.full_shared.quartets)|add)>=(map(.full.quartets)|add));
       "shared optimum inconsistent with an eligible pair")
| ensure((map(select(.fold==1 and .wrapper=="negated"))[0].full_wrapper.quartets)==0
     and (map(.full_shared.quartets)|add)<=960; "violated physical input equality")
| . as $strata
| {by_wrapper:(group_by(.wrapper)|map(. as $g |
    {wrapper:.[0].wrapper,results:(["previous","capped","full","capped_shared","full_shared","capped_wrapper","full_wrapper"] |
      map(. as $key | {key:$key,value:([$g[]|.[$key]]|totals)})|from_entries)})),
   full_train:([$rows[]|select(.fold==8 and .scope=="train")]),
   families:($strata|map({fold,wrapper,previous:.previous.quartets,capped:.capped.quartets,full:.full.quartets,
    capped_shared:.capped_shared.quartets,full_shared:.full_shared.quartets,capped_wrapper:.capped_wrapper.quartets,
    full_wrapper:.full_wrapper.quartets}))}
