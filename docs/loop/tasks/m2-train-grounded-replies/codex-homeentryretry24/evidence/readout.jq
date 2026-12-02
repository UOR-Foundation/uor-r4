# A compact, per-conversation view of the primary grade. The full addressed
# trace and independent reconstruction are retained in the ZFS archive.
def wrong:
  if .==null then null else
    {offset,expected,actual,expected_piece,actual_piece,original_address,
     named:.selected.address,physical:.selected.physical_address,lower_proposal:.selected.native_copy} end;
def home:
  if .==null then null else .reads[0] as $first |
    {expected:.expected_addresses,rival_address,expected_id:.expected_token,expected_next_id,rival_next_id,
     opening:.prefix_exact_through_opener,named_entry:.entry,named_through_period:.through_period,
     physical_exact_entry,physical_through_period,equal_id_wrong_source:.physical_equal_id_wrong_source,
     physical:[.reads[].physical_address],proposed:$first.home_entry.proposed,decision:$first.home_entry.decision,
     refusal:$first.home_entry.reason,selected:$first.physical_address,
     cursor_entry:$first.cursor.transition,cursor_at_period:.reads[-1].cursor.transition} end;
def read:
  {exact,stop,steps,first_wrong:(.first_wrong|wrong),job_opener:.correct_opening,decision,
   first_home:(.units[1]|home)};
.[]|{id,pair,arm:$arm,horizon,completion,wording,fact,order,expected_text,
       reached:.grade.reached,retry:.grade.retry,first:(.grade.first|read),returned:(.grade.returned|read)}
