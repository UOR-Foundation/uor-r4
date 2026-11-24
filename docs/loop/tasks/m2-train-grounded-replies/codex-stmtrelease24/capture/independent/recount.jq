# Independently re-count returned and first-pass evidence from physical token steps.
def first_offset($left; $right):
    first(range(0; ([$left,$right]|map(length)|max)) | select($left[.]!=$right[.])) // null;
def interval($s):
    if $s == null then null else [$s.start,$s.period] end;
def canonical_start($actual; $claim):
    $claim!=null and $actual[:(($claim|length)-1)]==$claim[:-1];
def classify_address($row; $record):
    if $row.role!=$record.role then "other_or_unread_role"
    elif $record.span==interval($row.sources[$row.role]) then
        if $record.span==null then "absent" else "exact" end
    elif $record.span==null then "unbound"
    elif $record.span==interval($row.sources.foil) then "foil"
    elif $record.span==interval($row.sources.focal) then "focal"
    elif $record.span==interval($row.sources[(if $row.role=="job" then "home" else "job" end)]) then "other_fact"
    else "other_address" end;
def pass($w; $p):
    ($p.reply // []) as $seq | ($p.steps // []) as $steps |
    if [$steps[].emitted]!=$seq or ($p.terminal=="eos" and $seq[-1]!=1) or
       any($steps|to_entries[]; .key as $i | .value.source as $s |
           ($s!=null and ($s<0 or $s>=($w.prompt|length)+$i or
             (if $s<($w.prompt|length) then $w.prompt[$s]
              else $seq[$s-($w.prompt|length)] end)!=.value.emitted)))
    then error("physically incoherent trace for "+$w.id) else . end |
    (if $w.answerable then first_offset($w.expected; $seq) else null end) as $tok |
    (first(($w.copy // [])|to_entries[]|select(.value!=null and .value!=$steps[.key].source)|.key)//null) as $addr |
    ($tok==null or $tok>$w.first_period) as $token_prefix |
    ($addr==null or $addr>$w.first_period) as $address_prefix |
    ($p.terminal=="eos" and $seq[-1]==1) as $eos |
    {tokens:$seq,terminal:$p.terminal,physical_eos:$eos,first_token_difference:$tok,first_address_difference:$addr,
      literal_exact:($w.answerable and $eos and $tok==null),
      source_exact:($w.answerable and $eos and $tok==null and $addr==null),
      first_period_exact:($w.answerable and $token_prefix and $address_prefix),
      boundary_token:(if $w.answerable and $token_prefix and $address_prefix then $seq[$w.first_period+1] else null end),
      boundary_expected:(if $w.answerable then $w.expected[$w.first_period+1] else null end),
      spoke:any($seq[]; .!=1),
      focal_claim:canonical_start($seq;$w.claim_tokens.focal),
      foil_claim:canonical_start($seq;$w.claim_tokens.foil)};
($raw[0].rows|INDEX(.id)) as $obs |
if ([.rows[]|select(.reached)|.id]|sort)!=($obs|keys) or ($obs|length)!=($raw[0].rows|length)
then error("candidate row cardinality differs") else . end |
[.rows[] | . as $w |
    if $w.reached then $obs[$w.id] as $r |
        ($r.passes // []) as $passes |
        if ($passes|length)>2 or (($passes|length)>0 and
            ($r.reply!=$passes[-1].reply or $r.terminal!=$passes[-1].terminal)) or
            (($passes|length)==0 and ($r.reply!=[] or $r.terminal!="abstained"))
        then error("invalid retry/return schema for "+$w.id) else . end |
        {id,pair,cohort,conditions,reached,answerable,pending,role,selected_role:$r.role,
         binding:classify_address($w;$r),span:$r.span,retries:([($passes|length)-1,0]|max),
         first:(if $passes==[] then null else pass($w;$passes[0]) end),
         returned:pass($w;($passes[-1] // {reply:$r.reply,terminal:$r.terminal,steps:[]}))}
    else {id,pair,cohort,conditions,reached,answerable,pending,role} end]
