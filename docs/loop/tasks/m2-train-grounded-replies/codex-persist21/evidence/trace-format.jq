# Input is one prediction object. Use --arg mode pack or unpack.
def opt($word): if $word == 4294967295 then null else $word end;
def expand_raw($i;$w):
  {index:$i,kind:$w[0],form_index:opt($w[1]),form:opt($w[2]),empty_pass:$w[3],
   empty_row:$w[4],cursor:opt($w[14]),source:opt($w[21]),entry:$w[16:21],
   emitted:$w[22],fallback:($w[0]>=2),raw:$w};
def pack_event:
  if .raw[:21] != .proposal_raw[:21] then error("unexpected proposal layout") else
  [.raw,(if .proposal_raw==.raw then null else .proposal_raw[21:23] end),
   .active_before,.active_after,.attempt_source,.action] end;
def unpack_event($i):
  . as [$w,$delta,$before,$after,$to,$action] |
  (if $delta==null then $w else ($w[:21]+$delta) end) as $proposal |
  expand_raw($i;$w) + {proposal_raw:$proposal,stock_source:opt($proposal[21]),
    stock_token:$proposal[22],active_before:$before,active_after:$after,attempt_source:$to,action:$action};
def pack_arm: del(.steps,.reply) | .passes |= map(.steps |= map(pack_event));
def unpack_arm:
  .passes |= map(.steps |= (to_entries|map(.key as $i | .value | unpack_event($i)))) |
  . + {reply:.passes[-1].reply,steps:.passes[-1].steps};
if $mode=="pack" then
  . as $full |
  .lexical.steps |= map(.raw) |
  reduce ["current","entry","continuation","combined"][] as $a (.;
    .[$a] = (if $full[$a]==$full.promoted then null else $full[$a]|pack_arm end)) |
  .promoted |= pack_arm
elif $mode=="unpack" then
  .lexical.steps |= (to_entries|map(expand_raw(.key;.value))) |
  .promoted |= unpack_arm |
  reduce ["current","entry","continuation","combined"][] as $a (.;
    .[$a] = (if .[$a]==null then .promoted else .[$a]|unpack_arm end))
else error("expected pack or unpack") end
