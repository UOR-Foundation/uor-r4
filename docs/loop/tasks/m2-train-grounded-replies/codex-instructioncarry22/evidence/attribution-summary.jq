def hist:group_by(.)|map({value:.[0],n:length});
def n(f):map(select(f))|length;
def direction:sort_by(.intent)|[.[1],.[0]];
def length_class:if .[1].edit_tokens>.[0].edit_tokens then "continue longer"
 elif .[1].edit_tokens==.[0].edit_tokens then "same length" else "stop longer" end;
def right: .row.token==.expected;
def summarize: {rows:length,states:(map(.state)|hist),reason:(map(.reason)|hist),
 right_nonabstain:n(right and .state!="abstain"),right_abstain:n(right and .state=="abstain"),
 wrong_nonabstain:n((right|not) and .state!="abstain"),wrong_abstain:n((right|not) and .state=="abstain"),
 no_feature_in_edit:n(all((.stop+.home)[];.touches==0)),
 feature_in_edit:n(any((.stop+.home)[];.touches>0)),
 background_feature:n(any((.stop+.home)[];.background>0))};
{all:summarize,by_family:(group_by(.wording)|map({wording:first.wording,
 stop_then_continue:(group_by(.pair)|map(direction|map([.state,.row.token]))|hist),
 prompts:(group_by(.intent)|map(first|{intent,edit,edit_tokens,stop_score,home_score,state,reason,row})),
 split:(group_by(.intent)|map({intent:first.intent,metrics:summarize}))})),
 length_groups:(group_by(.pair)|map(direction)|group_by(length_class)|map({length_class:(first|length_class),pairs:length,
    desired:n(all(.[];right)),wrong_direction:n(all(.[];right|not)),
    flipped:n(.[0].row.form!=.[1].row.form)}))}
