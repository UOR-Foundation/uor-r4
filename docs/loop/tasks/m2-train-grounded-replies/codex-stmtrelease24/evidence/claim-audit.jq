def n(f):map(select(f))|length;
def bad: .classification|IN("denied","question_as_fact","other_value","unsupported");
def level:
 {n:length,present:n(.answerable),original:n(.original),exact:n(.ret.exact),withheld:n(.withheld),content:n(.content),
  any_false:n(.ret.false_claim),
  first_requested_false:n(. as $r|any(.ret.claims[];.begin==0 and .role==$r.request and bad)),
  false_only_later:n(.ret.false_claim and (any(.ret.claims[];.begin==0 and bad)|not)),
  supported_first_then_false:n(any(.ret.claims[];.begin==0 and .classification=="supported") and .ret.false_claim),
  denied:n(any(.ret.claims[];.classification=="denied")),question_as_fact:n(any(.ret.claims[];.classification=="question_as_fact")),
  ambiguous_choice:n(any(.ret.claims[];.classification=="ambiguous_positive"))};
map(select(.reached))| {overall:level,by_status:(group_by(.conditions.target_status)|map({status:.[0].conditions.target_status,counts:level})),
 by_role_family:(group_by([.request,.conditions.family])|map({role:.[0].request,family:.[0].conditions.family,counts:level})),
 by_status_stance:(group_by([.conditions.target_status,.conditions.control,.conditions.stance])|map({status:.[0].conditions.target_status,control:.[0].conditions.control,stance:.[0].conditions.stance,counts:level}))}
