def need($ok; $message): if $ok then . else error($message) end;
.cases |
need(length==768 and ([.[] | select(.preserved_successor==true)]|length)==16 and any(.[];.truth==true and .signed==true) and any(.[];.truth==true and .signed==false)
  and any(.[];.truth==false) and any(.[];.gold==null);
  "Independently reconstructed panel lacks a signed or unresolved decision control") |
need([.[].terminal_action]|unique==["home","stop"];
  "Panel lacks a stopped or continuing terminal control") |
need(any(.[];. as $r | $r.prompt[$r.bounds.job[0]]==$r.prompt[$r.bounds.home[0]]
  and $r.bounds.job[0]!=$r.bounds.home[0] and $r.truth==true and $r.signed==true);
  "No true repeat has a same-token wrong original first-value address") |
{rows:length, determinate:([.[]|select(.gold!=null)]|length),
 same_token_original_value_addresses:([.[]|select(. as $r | $r.prompt[$r.bounds.job[0]]==$r.prompt[$r.bounds.home[0]])]|length),
 design:(group_by([.condition,.truth,.signed,.terminal_action,.order])|
    map({condition:.[0].condition,truth:.[0].truth,signed:.[0].signed,terminal:.[0].terminal_action,
      order:.[0].order,rows:length}))}
