def movement($p):
  {exact:$p.exact,terminal:$p.terminal,wrong:($p.wrong|if .==null then null else {offset,expected,actual} end),
   got:$p.boundary.actual,actual_address:$p.boundary.source,original_address:$p.boundary.assistant_address,
   original_you:$p.boundary.exact_source,relative_wrong:$p.wrong.from_job_end,release:$p.boundary.index};
($native[0]|INDEX(.id)) as $n | ($same[0]|INDEX(.id)) as $i |
map(. as $r | $n[.id] as $orig | $i[.id] as $self |
  if $orig!=$self or $orig.gold!=$r.gold then error("identity or reference diverged") else . end |
  {id,pair,wording,intent,key:$r.passes[0].boundary.global,effective:$r.passes[0].boundary.effective,
   physical_original_first_assistant:$r.first_assistant.first_address,
   actual_next_at_original_address:$r.passes[-1].boundary.assistant_next_token,
   native_first:movement($orig.passes[0]),native_returned:movement($orig.passes[-1]),
   swap_first:movement($r.passes[0]),swap_returned:movement($r.passes[-1]),
   swap_exhaustion:$r.passes[-1].exhaustion,native_retry:$orig.retry,swap_retry:$r.retry})
