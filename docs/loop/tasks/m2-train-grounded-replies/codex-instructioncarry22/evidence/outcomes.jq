def arms:"native","disabled","carry","inverted","same_bank_correct","same_bank_swapped","correct","swapped";
def freq:group_by(.)|map({value:first,count:length});
def n(f):map(select(f))|length;
def good:.boundary!=null and .at_token==.expected_at;
def actualrow: if .boundary==null then null else [.selected.winner.form,.selected.winner.token] end;
def expectedrow: if .expected_at==1 then [1223,1] elif .expected_at==617 then [1553,617] else null end;
def rowgood: .boundary!=null and actualrow==expectedrow;
def mismatch: if .first_wrong==null then null else [.first_wrong.offset,.first_wrong.expected,.first_wrong.emitted] end;
def relative:if .first_wrong==null then "exact" elif .boundary==null then "unreached"
 elif .first_wrong.offset < .boundary then "before" elif .first_wrong.offset == .boundary then "at_period" else "later" end;
def metrics:
 [arms as $a|
 {arm:$a,n:length,retry:n((.[$a]|length)>1),first_exact:n(.[$a][0].exact),returned_exact:n(.[$a][-1].exact),
  reached:n(.[$a][-1].boundary!=null),right_token:n(.[$a][-1]|good),right_row:n(.[$a][-1]|rowgood),
  actual_rows:(map(.[$a][-1]|actualrow)|freq),terminal:(map(.[$a][-1].terminal)|freq),
  first_wrong:(map(.[$a][0]|mismatch)|map(select(.!=null))|freq),
  returned_wrong:(map(.[$a][-1]|mismatch)|map(select(.!=null))|freq),
  relative:(map(.[$a][-1]|relative)|freq)}];
def flips:
 [arms as $a|
 [group_by(.pair)[]|sort_by(.intent)|map(.[$a][-1])|
  {both_exact:all(.[];.exact),both_choices_good:all(.[];good),both_rows_good:all(.[];rowgood),
   direction:([.[1],.[0]]|map(actualrow)),both_reached:all(.[];.boundary!=null)}] as $p|
 {arm:$a,pairs:($p|length),both_reached:($p|n(.both_reached)),exact_pairs:($p|n(.both_exact)),desired_token_flip:($p|n(.both_choices_good)),
  desired_row_flip:($p|n(.both_rows_good)),different_row:($p|n(.both_reached and (.direction[0][0]!=null and .direction[1][0]!=null) and .direction[0]!=.direction[1])),
  stop_then_continue:($p|map(.direction)|freq)}];
def movement($from):
 map(.[$from][-1] as $old|.carry[-1] as $new|
 if $old.exact and $new.exact then "stayed exact" elif $old.exact then "regressed" elif $new.exact then "recovered"
 elif $old.first_wrong.offset<$new.first_wrong.offset then "moved later" elif $old.first_wrong.offset>$new.first_wrong.offset then "moved earlier"
 elif ($old|mismatch)==($new|mismatch) then "same first error" else "different error at same offset" end)|freq;
{overall:metrics,pairs:flips,movement_vs_native:movement("native"),movement_vs_disabled:movement("disabled"),
 ending_intent:(group_by([.ending,.intent])|map({ending:first.ending,intent:first.intent,arms:(metrics|map({arm,n,retry,right_token,right_row,first_exact,returned_exact}))})),
 wording:(group_by(.wording)|map({wording:first.wording,flips:flips,by_intent:(group_by(.intent)|map({intent:first.intent,
  carry:(metrics|map(select(.arm=="carry")|{n,retry,right_token,right_row,first_exact,returned_exact,relative})|first)}))}))}
