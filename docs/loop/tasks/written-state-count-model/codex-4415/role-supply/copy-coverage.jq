# Original-ID containment only. EOS is graded separately from the answer body.
def part($hay;$needle):
  ($needle|length) as $m |
  any(range(0;($hay|length)-$m+1);. as $j| all(range(0;$m);. as $k|$hay[$j+$k]==$needle[$k]));
if length!=28 or (map(.id)|unique|length)!=28 then error("unexpected row set") else . end |
map(.prompt_ids as $h | .ordinary_reference.ids_with_eos as $ids |
    if ($ids|length)<2 or $ids[-1]!=1 or ($ids[0:-1]|index(1))!=null then error("bad answer boundary") else . end |
    $ids[0:-1] as $a | {licensed:.licensed_requested_fact,
     complete_contiguous:part($h;$a),
     all_ids_available:(all($a[];. as $id|$h|index($id)!=null)),
     first_id_available:($h|index($a[0])!=null)}) |
group_by(.licensed)|map({licensed:.[0].licensed,rows:length,
   complete_contiguous:(map(select(.complete_contiguous))|length),
   all_ids_available:(map(select(.all_ids_available))|length),first_id_available:(map(select(.first_id_available))|length)})
