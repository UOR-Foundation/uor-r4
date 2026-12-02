# Compare first three observations, including every read candidate, to signed anchor.
def core: {earlier_reply_ids,first,retry,role,native_forms,selected_forms};
($anchor|INDEX(.id)) as $base |
if (map(.id)|sort)!=($anchor|map(.id)|sort) then error("different issued prefix IDs")
else {issued:length, changes:[.[] as $row |
  ($base[$row.id]) as $signed |
  select(($signed|core)!=($row|core)) |
  {id,order,wording,completion,
   first:($row.first!=$signed.first), retry:($row.retry!=$signed.retry),
   role:($row.role!=$signed.role), earlier:($row.earlier_reply_ids!=$signed.earlier_reply_ids)}]} end
