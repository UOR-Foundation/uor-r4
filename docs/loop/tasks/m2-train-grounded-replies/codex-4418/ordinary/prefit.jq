def require($ok;$msg): if $ok then . else error($msg) end;
def powered: [1,16,256,4096][.];
def transported($s;$c):
  [range(4) as $i| ($i|powered) as $p
   | $table[0][16*(($s/$p|floor)%16)+(($c/$p|floor)%16)]*$p] | add;
def validroute($row;$r):
  if $r.kind=="source" then $r.address as $a | $row.user_bounds as $u |
    ($a.position >= $u[0] and $a.position < $u[1] and $row.prefix_ids[$a.position]==$a.token_id and
     (($row.prefix_ids[$u[0]:$a.position]|map(select(.==$a.token_id))|length)==$a.same_id_ordinal)
      and ($r.source_carry_code|type)=="number" and $r.source_carry_code>=0 and $r.source_carry_code<65536)
  else ($r.kind=="no_source" or $r.kind=="inconclusive" or $r.kind=="no-source") and $r.source_carry_code==null and $r.address==null end;
($inputs|INDEX(.id)) as $opening | ($base|INDEX(.id)) as $stock
| require(length==16 and (map([.id,.seed,.arm])|unique|length)==16 and (map(.id)|unique|length)==4;"incomplete paired streams")
| group_by([.id,.seed])|map(
  require((map(.arm)|sort)==["exposed","masked"] and (.[0].seed|IN(441600,441601));"missing arm")
  | .[0].id as $id | .[0].seed as $seed | $opening[$id] as $input
  | sort_by(.arm) | map(.ordinary) as $o | $o[0].p4_source_writer.route as $r | $stock[$id].ordinary as $ref
  | require(all($o[];.prompt_ids==$input.prefix_ids and .generated_ids==$ref.generated_ids and .stop==$ref.stop
      and .p4_source_writer.route==$r and .p4_source_writer.bytes==66160 and [.p4_steps[].token]==.generated_ids)
      and ($o[0].p4_source_writer.mode=="exposed" and $o[1].p4_source_writer.mode=="masked")
      and validroute($input;$r);"prefix, address, bundle or baseline mismatch")
  | ($o[0].p4_steps|length) as $n
  | [range($n) as $i|$o[0].p4_steps[$i] as $es | $o[1].p4_steps[$i] as $ms |
     $es.source_writer as $e | $ms.source_writer as $m | $e.current_carry_code as $c |
     require($es.prior_winner.token==$es.token and $ms.prior_winner.token==$ms.token
       and $e.route==$r and $m.route==$r and $c==$m.current_carry_code and $m.applied_source_carry_code==null
       and $m.effective_carry_code==$c and $e.applied_source_carry_code==$r.source_carry_code
       and $e.effective_carry_code==(if $r.kind=="source" then transported($r.source_carry_code;$c) else $c end)
       and $es.prefix_sha256==$ms.prefix_sha256 and $es.prefix_sha256==$ref.p4_steps[$i].prefix_sha256
       and ($es.lexical.addresses==$e.lexical_addresses and $ms.lexical.addresses==$m.lexical_addresses);"inconsistent per-step evidence")
     | {carry_changed:($e.effective_carry_code!=$c),slots_changed:($e.lexical_addresses!=$m.lexical_addresses)}] as $steps
  | {id:$id,seed:$seed,steps:$n,route:$r,carry_steps:($steps|map(select(.carry_changed))|length),
      slot_steps:($steps|map(select(.slots_changed))|length),stop:$o[0].stop,first_id:$o[0].generated_ids[0]})
| {rows:.,by_seed:(group_by(.seed)|map({seed:.[0].seed,turns:length,source:map(select(.route.kind=="source"))|length,
     steps:(map(.steps)|add),carry_changed_steps:(map(.carry_steps)|add),slot_changed_steps:(map(.slot_steps)|add)}))}
