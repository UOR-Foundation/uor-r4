# Audit recorded ordinary winners against the two reference opening cells.
def cell($id): ($perm[0][$id] / 64 | floor);
def count_where(f): map(select(f)) | length;
.rows as $rows |
[range(0; 64) as $i |
  $truth[$i] as $t | $truth[if $i%2==0 then $i+1 else $i-1 end] as $other |
  $rows[$i] as $r |
  {split:$t.split, domain:$t.domain, id:$i,
   target_cell:cell($t.expected[0]), partner_cell:cell($other.expected[0]),
   emitted_cell:cell($r.emitted[0]), correct_id:($r.emitted[0]==$t.expected[0]),
   partner_id:($r.emitted[0]==$other.expected[0])}] |
group_by([.split,.domain]) | map({
  split:.[0].split,domain:.[0].domain,rows:length,
  same_reference_cell_rows:count_where(.target_cell==.partner_cell),
  won_target_cell:count_where(.emitted_cell==.target_cell),
  emitted_outside_both_cells:count_where(.emitted_cell!=.target_cell and .emitted_cell!=.partner_cell),
  won_target_cell_lost_fine:count_where(.emitted_cell==.target_cell and (.correct_id|not)),
  emitted_requested:count_where(.correct_id),emitted_partner:count_where(.partner_id)
})
