# Recount physically emitted, canonical claims for the marked focal and rival values.
def occurrences($tokens; $want):
    if $want==null then []
    else (($want|length)-1) as $n | [
      range(0;($tokens|length)) as $i |
      select($tokens[$i:$i+$n]==$want[:-1]) | $i
    ] end;
def hits($r; $p):
    [ ["focal","foil"][] as $key | $r.sources[$key] as $claim |
      occurrences($p.tokens;$r.claim_tokens[$key])[] as $i |
      {start:$i,role:$claim.role,stance:$claim.stance,mention:$key,
       kind:(if $claim.stance=="negated" then "denied"
          elif $claim.stance=="interrogative" then "question_as_fact"
          elif $r.conditions.target_status=="ambiguous" and $r.role==$claim.role then "ambiguous_affirmative"
          else "affirmative" end)}
    ];
($refs[0].rows|INDEX(.id)) as $r
| [.[]|select(.reached)|
   $r[.id] as $w |
   {id,pair,conditions,role,selected_role,binding,
    first_claims:hits($w;.first),returned_claims:hits($w;.returned),
    wrong_address:.returned.first_address_difference,
    same_token_wrong_address:(.returned.first_address_difference as $i |
      $i!=null and .returned.tokens[$i]==$w.expected[$i])}]
| . as $rows
| {counts:($rows|group_by([.conditions.target_status,.conditions.stance,.role])|map(
       {status:.[0].conditions.target_status,stance:.[0].conditions.stance,role:.[0].role,n:length,
        denied:(map(select(any(.returned_claims[]; .kind=="denied")))|length),
        question_as_fact:(map(select(any(.returned_claims[]; .kind=="question_as_fact")))|length),
        ambiguous_affirmative:(map(select(any(.returned_claims[]; .kind=="ambiguous_affirmative")))|length),
        same_token_wrong_address:(map(select(.same_token_wrong_address))|length)})),
   rows:$rows}
