# Compare the full adjudicated affirmative head with the candidate's embedded support.
def norm: ascii_downcase|gsub("^ +| +$";"")|gsub(" +";" ");
[.[]|select(.conditions.target_status=="asserted")|
 . as $row | ($row.focal.head|norm) as $head | ($support[0][$row.role]|map(norm)) as $w |
 {role:$row.role,family:$row.conditions.family,head:$head,exact_witness:($w|index($head)!=null)}]
| group_by([.role,.family])
| map({role:.[0].role,family:.[0].family,positive_rows:length,
       unique_head_count:([.[].head]|unique|length),
       rows_exact_witness:(map(select(.exact_witness))|length),
       rows_no_exact_witness:(map(select(.exact_witness|not))|length)})
