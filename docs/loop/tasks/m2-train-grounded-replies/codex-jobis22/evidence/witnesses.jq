def view:
 {exact,terminal,job_address:.job.source,
  is_read:(.is_step|{index,emitted,source,entry}),
  value_step:(.value|{index,emitted,source,incoming_cursor,lookup_cursor,entry,form,kind}),
  first_wrong:(.first_wrong|if .==null then null else {index,relative_to_is,expected,actual} end)};
# Keep one repeatable example for every distinct first/retained exactness pattern
# per ending, including reply families where the new token masks a lost source.
sort_by(.ending,.pair,.intent)
| group_by([.ending,([.native,.successor,.literal]|map([.[0].exact,.[-1].exact]))])
| map(.[0]|{id,pair,intent,ending,prompt_length,expected_value_token:.native[0].expected_entry,
    native:(.native|{first:(.[0]|view),retained:(.[-1]|view)}),
    successor:(.successor|{first:(.[0]|view),retained:(.[-1]|view)}),
    literal:(.literal|{first:(.[0]|view),retained:(.[-1]|view)})})
