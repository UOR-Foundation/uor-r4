($base|INDEX(.id)) as $base |
[$test[] as $r | $base[$r.id].passes as $bp |
  [range(0;([$bp,$r.passes]|map(length)|min)) as $j |
   $bp[$j] as $a | $r.passes[$j] as $b |
   {id:$r.id,pass:$j,gate:($a.index==$b.index and $a.period==$b.period),
    read:($a.read==$b.read),reader:($a.reader==$b.reader),raw:($a.pre==$b.pre)}] as $p |
  {id:$r.id,delta:(($r.passes|length)-($bp|length)),p:$p}] |
{rows:length,extra_attempts:(map(.delta|select(.>0))|add//0),removed_attempts:(map(-.delta|select(.>0))|add//0),
 common_attempts:(map(.p|length)|add),
 disagreements:([.[].p[]|select((.gate and .read and .reader and .raw)|not)]|{total:length,example:first})}
