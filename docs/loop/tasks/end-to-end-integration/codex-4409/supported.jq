# Join by opaque boundary ID, since the supervised presentation order is independent of the capture order.
def index_rows: INDEX(.[]; .id|tostring);
def correct($rows): [$targets[] | . as $t | select($rows[$t.id|tostring].winner == $t.target) | .id] | sort;
def movement($a;$b): {kept:(($a-($a-$b))|length),gained:($b-$a),lost:($a-$b)};
($frozen|index_rows) as $f | ($head|index_rows) as $h | ($pkm|index_rows) as $p |
($targets|map(.id|tostring)|sort) as $ids |
if ($ids|length)!=108 or ($ids|unique|length)!=108 or
   ([$f,$h,$p]|any(.[];keys!=$ids)) then error("unmatched TRAIN labels or trace IDs") else
correct($f) as $cf | correct($h) as $ch | correct($p) as $cp |
{positions:108, correct_original_ids:{frozen:($cf|length),head:($ch|length),pkm:($cp|length)},
 vs_frozen:{head:movement($cf;$ch),pkm:movement($cf;$cp)},head_to_pkm:movement($ch;$cp)}
end
