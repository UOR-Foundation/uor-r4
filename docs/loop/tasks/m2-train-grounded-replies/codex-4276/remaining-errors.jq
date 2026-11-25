# Among complete four-way admission successes, locate what still spoils the returned replies.
def details($arm):
  map(. as $row | .result[$arm] as $read |
    {id,expected,placement,family,
     strict:(if .expected=="take" then $read.chose_take else $read.explicit_stock_defer end),
     exact:(if .expected=="take" then $read.returned.original_source_exact_through_eos
            else ($read.explicit_stock_defer and $read.returned.exact_through_eos) end),
     stock_stop:$row.stock_stop,wrong_token:$read.returned.first_wrong,
     wrong_origin:$read.returned.first_wrong_origin});
INDEX(.rows[]; .id) as $rows |
[$reference[0][] | . as $r | $rows[$r.id] as $observed |
 if $observed == null then error("missing ordinary conversation") else . end |
 {key:[.family_id,.fact,.order,.wrapper,.requested_role,.requested_horizon],
  id,family,placement,expected:.admission,stock_stop:$observed.stock.stop,result:$observed.results}] |
group_by(.key) |
if length!=128 or any(.[]; length!=4 or (map([.placement,.expected])|unique|length)!=4)
then error("incomplete four-prompt groups") else . end |
. as $all |
["matched","displaced"] | map(. as $arm |
 [$all[] | details($arm) | select(all(.[]; .strict)) |
  {family:.[0].family,ids:map(.id),
   bad_active:map(select(.expected=="take" and (.exact|not))),
   bad_defer:map(select(.expected=="defer" and (.exact|not)))}] as $groups |
 {reader:$arm,strict:($groups|length),
  failure_split:($groups|group_by([(.bad_active|length)>0,(.bad_defer|length)>0]) |
     map({active_failed:(.[0].bad_active|length>0),defer_failed:(.[0].bad_defer|length>0),groups:length})),
  failed_deferrals_by_stock_stop:([$groups[].bad_defer[]]|group_by(.stock_stop)|map({stop:.[0].stock_stop,rows:length})),
  first_wrong_among_failed_active:([$groups[].bad_active[]]|group_by([.wrong_token.index,.wrong_token.reason])|
     map({index:.[0].wrong_token.index,reason:.[0].wrong_token.reason,rows:length})),
  groups:$groups})
