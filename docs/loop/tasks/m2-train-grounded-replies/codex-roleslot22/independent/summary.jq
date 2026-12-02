def count($where): map(select($where))|length;
def hist: group_by(.)|map({value:.[0],n:length});
def outcomes:
  {
    exact:count(.exact),
    physical:count(.exact_physical),
    opener:count(.opener_ok),
    first_two:count(.first_two),
    after_two:count(.branch_ok),
    opportunity:count(.opportunity!=null),
    retry:count(.retry),
    eos:count(.terminal=="eos"),
    wrong:([.[]|.wrong]|hist),
    pending:([.[]|.pending.bit]|hist),
    binding:([.[]|[.binding.status,.binding.fallback,.binding.effective_first]]|hist)
  };
def paired($arm;$axis):
  group_by(.[$axis+"_pair"]) |
  map(sort_by(if $axis=="mention" then .mention_first else .order end) |
    map(.arms[$arm][-1]) |
    {both_exact:all(.[];.exact),both_physical:all(.[];.exact_physical),
     both_openers:all(.[];.opener_ok),
     stable_reply:(.[0].reply==.[1].reply),
     stable_start:(.[0].opening_role==.[1].opening_role),
     first_errors:map(.wrong),opens:map(.opening_role),exact:map(.exact)});
. as $rows |
{n:length,
 arms:[["current","bound","job","home","correct","swapped"][] as $arm |
  {arm:$arm,
   initial:($rows|map(.arms[$arm][0])|outcomes),
   returned:($rows|map(.arms[$arm][-1])|outcomes),
   matched:[
     ["mention","order"][] as $axis |
     ($rows|paired($arm;$axis)) as $pairs |
     {axis:$axis,n:($pairs|length),both_exact:($pairs|count(.both_exact)),
      both_physical:($pairs|count(.both_physical)),both_openers:($pairs|count(.both_openers)),
      stable_reply:($pairs|count(.stable_reply)),stable_start:($pairs|count(.stable_start)),
      opener_pairs:($pairs|map(.opens)|hist),exact_pairs:($pairs|map(.exact)|hist)}],
   cells:($rows|group_by([.order,.mention_first,.owed,.terminal_action,.ending])|map(
     {cell:(.[0]|{order,mention_first,owed,terminal_action,ending}),
      counts:(map(.arms[$arm][-1])|
        {rows:length,exact:count(.exact),physical:count(.exact_physical),opener:count(.opener_ok),
         opportunity:count(.opportunity!=null),first_two:count(.first_two),after_two:count(.branch_ok),
         pending_bits:([.[]|.pending.bit]|hist)})}))}],
 protected_current_regression:[$rows[]|select(.arms.current[-1].exact and (.arms.bound[-1].exact|not))|
    {id,order,mention_first,owed,terminal_action,ending,wrong:.arms.bound[-1].wrong}],
 retained_gains:[$rows[]|select((.arms.current[-1].exact|not) and .arms.bound[-1].exact)|.id]}
