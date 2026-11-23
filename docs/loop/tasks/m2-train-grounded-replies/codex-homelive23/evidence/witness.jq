def word($id):
 if $id==null then null elif $id==1 then "<EOS>" else $pieces[0][$id]|implode end;
def stepword: if .==null then null else {token:.emitted,word:word(.emitted),source,form} end;
def w:if .==null then null else {index:.[0],expected:word(.[1]),actual:word(.[2]),expected_source:.[3],actual_source:.[4]} end;
def facts($key):
 {literal:(.[$key].wrong|w),physical:(.[$key].physical_wrong|w),live:(.[$key].live_step|stepword),inside:(.[$key].in_step|stepword),
  entry:(.[$key].entry_step|stepword),period:(.[$key].period_step|stepword),exact:.[$key].physical};
.sample | map({id,terminal,gate:.b.gate,order,owed,home,
 actual_assistant_live:.e.expected_source,foil:.f.proposed_source,baseline:facts("b"),auth:facts("a"),wrong:facts("w")})
