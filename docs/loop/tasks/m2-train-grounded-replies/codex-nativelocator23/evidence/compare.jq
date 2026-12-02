def hist:group_by(.)|map({value:.[0],n:length});
def stats:{n:length,bits:map(.read)|hist,correct_bits:map(select(.intent!=null and .read==.intent))|length,
  wrong_bits:map(select(.intent!=null and .read!=null and .read!=.intent))|length,
  branch_ok:map(select(.expected!=null and .expected==.actual))|length,exact:map(select(.exact==true))|length,
  addressed_command:map(select(.span==.command))|length,addressed_other:map(select(.span==.other))|length,
  retries:map(.retry)|add,terminal:map(.terminal)|hist};
def shift($a;$b):
  if $a.wrong==$b.wrong then "unchanged" elif $b.exact then "exact gain" elif $a.exact then "exact loss"
  elif $b.wrong[0]>$a.wrong[0] then "later" elif $b.wrong[0]<$a.wrong[0] then "earlier" else "same offset" end;
def subtotal($name):[.[]|.[$name]]|{all:stats,location:(group_by(.location)|map({location:.[0].location,total:stats})),
  pairs:(group_by(.pair)|{n:length,both_exact:map(select(length==2 and all(.[];.exact)))|length,
    same_reply:map(select(length==2 and .[0].reply==.[1].reply))|length})};
. as $r | (map(INDEX(.id))) as [$p,$s,$c,$o] |
[$r[0][]|.id as $id|{positional:$p[$id],content:$s[$id],command:$c[$id],other:$o[$id]}] as $joined |
($joined|map(select(.content.condition=="determinate"))) as $d |
($joined|map(select(.content.condition=="conflict"))) as $f |
if ($joined|length)!= (($d|length)+($f|length)) or ($f|length)==0 or ($d|length)==0 then error("missing strata") else
{determinate:{positional:($d|subtotal("positional")),content:($d|subtotal("content")),command:($d|subtotal("command")),other:($d|subtotal("other")),
 equal_reply_to_command:($d|map(select(.content.reply==.command.reply))|length),
 equal_bit_to_command:($d|map(select(.content.read==.command.read))|length),
 statuses:($d|map([.content.locator_status,.content.candidates,(.content.admitted|length)])|hist),
 moves:($d|map(shift(.positional;.content))|hist),
 moved_tokens:($d|map(select(.positional.wrong!=.content.wrong)|[.positional.wrong,.content.wrong])|hist),
 bits_gained:($d|map(select(.positional.read==null and .content.read==.content.intent)|[.content.location,.content.family,.content.scope,.content.job,.content.read])|hist),
 unresolved:($d|map(select(.content.read==null)|[.command.status,.content.locator_status])|hist)},
 conflict:{rows:($f|length),status:($f|map([.content.locator_status,.content.read,.content.candidates,(.content.admitted|length)])|hist),
  forced:($f|map([.command.read,.other.read])|hist),positional:($f|map([.positional.location,.positional.read])|hist),
  actual_next:($f|map([.content.actual,.content.terminal])|hist),
  forced_distinct:($f|map(select(.command.read!=null and .other.read!=null and .command.read!=.other.read))|length),
  equal_reply_on_swap:($f|map(.content)|group_by(.pair)|map(select(length==2 and .[0].reply==.[1].reply))|length)}} end
