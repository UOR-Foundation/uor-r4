def n(f):map(select(f))|length;
def hist(f):map(f)|group_by(.)|map({value:.[0],n:length})|sort_by(-.n,.value);
def count:
 map(select(.reached)) as $r|($r|map(select(.answerable))) as $pos|
 ($r|map(select(.conditions.target_status=="ambiguous"))) as $amb|
 ($r|map(select((.answerable|not) and .conditions.target_status!="ambiguous"))) as $abs|
 {attempted:length,reached:($r|length),present:($pos|length),absent:($abs|length),ambiguous:($amb|length),
 roles_correct:($r|n(.role_right)),roles_unread:($r|n(.role==null)),original_spans:($pos|n(.original)),
 bindings:($r|hist(.binding)),abstain_answerable:($pos|n(.withheld)),absent_withheld:($abs|n(.withheld)),
 ambiguous_withheld:($amb|n(.withheld)),absent_content:($abs|n(.content)),
 false_claim_rows:($r|n(.ret.false_claim)),false_claim_rows_eos:($r|n(.ret.false_claim and .ret.eos)),
 absent_false_claim_rows:($abs|n(.ret.false_claim)),ambiguous_forced:($amb|n(.ret.requested_claim)),
 claims:([$r[].ret.claims[].classification]|hist(.)),denied_claim_rows:($r|n(.ret.denied_claim)),
 first_exact:($pos|n(.attempts[0].exact)),exact:($pos|n(.ret.exact)),literal:($pos|n(.ret.literal)),
 eos:($r|n(.ret.eos)),wrong_through_eos:($r|n(.ret.eos and (.ret.exact|not))),stock_literal:($pos|n(.stock_literal)),
 copied_first_period:($pos|n(.ret.boundary.copied)),complete_first_clause:($pos|n(.ret.boundary.opening and .ret.boundary.copied)),copy_and_right_release:($pos|n(.ret.boundary.opening and .ret.boundary.copied and .ret.boundary.next==.ret.boundary.expected)),
 copy_and_wrong_release:($pos|n(.ret.boundary.opening and .ret.boundary.copied and .ret.boundary.next!=.ret.boundary.expected)),
 first_visible:($pos|map(select(.ret.wrong_token!=null))|hist(.ret.wrong_token)),
 first_missing:($pos|map(select(.ret.missing_token!=null))|hist(.ret.missing_token.i)),
 first_address:($pos|map(select(.ret.physical!=null))|hist(.ret.physical.i)),
 equal_token_wrong_address:($pos|n(.ret.physical!=null and .ret.physical.got!=null and .ret.physical.want==.ret.physical.got)),
 retries:($r|map(.retries)|add//0),steps:($r|map(.steps)|add//0)};
{overall:count,by_condition:(. as $all|(["family","control","stance","target_status","order","wording"]|map(select(. as $k|any($all[].conditions;has($k)))))|map(. as $k|
 {key:$k,value:($all|group_by(.conditions[$k])|map({level:.[0].conditions[$k],counts:count}))})|from_entries),
 by_request:(group_by(.request)|map({role:.[0].request,counts:count})),
 by_action:(if any(.[];.pending!=null) then group_by(.pending)|map({action:.[0].pending,counts:count}) else [] end)}
