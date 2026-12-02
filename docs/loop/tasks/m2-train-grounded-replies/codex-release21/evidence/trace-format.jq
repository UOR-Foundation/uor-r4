# Transform each reached prediction independently with --arg mode pack or unpack.
def optional($v): if $v==4294967295 then null else $v end;
def packstep:
  if .raw[:21]!=.proposal_raw[:21] then error("unexpected proposal shape") else
  [.raw,(if .raw==.proposal_raw then null else .proposal_raw[21:23] end),
   .active_before,.active_after,.attempt_source,.action,.incoming_cursor,.release_pending,
   .release_consumed,.release_armed] end;
def unpackstep($i):
  . as [$w,$delta,$before,$after,$attempt,$action,$incoming,$pending,$consumed,$armed] |
  (if $delta==null then $w else $w[:21]+$delta end) as $p |
  {index:$i,kind:$w[0],form_index:optional($w[1]),form:optional($w[2]),
   empty_pass:$w[3],empty_row:$w[4],cursor:optional($w[14]),source:optional($w[21]),
   entry:$w[16:21],emitted:$w[22],fallback:($w[0]>=2),raw:$w,proposal_raw:$p,
   stock_source:optional($p[21]),stock_token:$p[22],active_before:$before,active_after:$after,
   attempt_source:$attempt,action:$action,incoming_cursor:$incoming,lookup_cursor:optional($w[14]),
   release_pending:$pending,release_consumed:$consumed,release_armed:$armed};
def pack: del(.reply,.steps) | .passes |= map(.steps |= map(packstep));
def unpack: .passes |= map(.steps |= (to_entries|map(.key as $i|.value|unpackstep($i)))) |
  . + {reply:.passes[-1].reply, steps:.passes[-1].steps};
if $mode=="pack" then
  . as $full | reduce ["signal","forced"][] as $a (.;
    .[$a]=(if $full.baseline==$full[$a] then null else $full[$a]|pack end)) | .baseline |= pack
elif $mode=="unpack" then
  .baseline |= unpack | reduce ["signal","forced"][] as $a (.;
    .[$a]=(if .[$a]==null then .baseline else .[$a]|unpack end))
else error("expected pack or unpack") end
