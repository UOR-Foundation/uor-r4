def valid($ok;$why): if $ok then . else error($why) end;
def rng($s): if $s==null then null else [$s.start,$s.period] end;
def fakepass($ref):
  $ref.expected as $words | $ref.sources[$ref.role] as $src |
  {reply:$words,terminal:"eos",discarded:false,steps:[$words|to_entries[]|
    {index:.key,emitted:.value,source:(if .key>=3 and .key<($words|length)-1 then $src.start+.key-3 else null end)}]};
def datum($row;$label;$src):
  ($row|.id=$label) as $ref|$ref.role as $role | $ref.sources[$role] as $s |
  ($src|.id=$label) as $rawblind |
  ({id:$label,reader:{role:$role,job:rng($ref.sources.job),home:rng($ref.sources.home)},role:$role,span:rng($s)}
    + (if $ref.answerable then fakepass($ref) as $pass|{status:"admitted",terminal:"eos",reply:$pass.reply,passes:[$pass]}
       else {status:"no_source",terminal:"abstained",reply:[],passes:[]} end)) as $obs |
  {ref:$ref,blind:$rawblind,obs:$obs};
($blind[0].rows|INDEX(.id)) as $b | .rows as $rows |
(first($rows[]|select(.role=="job" and .reached and .conditions.availability=="both"))) as $j |
(first($rows[]|select(.role=="home" and .reached and .conditions.availability=="both"))) as $h |
(first($rows[]|select(.role=="home" and .reached and (.answerable|not)))) as $abs |
(first($rows[]|select(.reached|not))) as $u |
datum($j;"exact-job";$b[$j.id]) as $e | datum($h;"exact-home";$b[$h.id]) as $home |
datum($abs;"genuine-withheld";$b[$abs.id]) as $a |
[$e,$home,$a,
 (datum($j;"equal-token-wrong-address";$b[$j.id]) |
   .ref.sources.foil.start as $foil|.ref.sources.job.start as $real |
   valid($foil!=$real and .blind.prompt[$foil]==.blind.prompt[$real] and .blind.prompt[$foil]==.obs.reply[3];"wrong-address fixture must preserve emitted token")|
   .obs.passes[0].steps[3].source=$foil),
 (datum($j;"wrong-token";$b[$j.id])|
   .obs.reply[0]=1+.obs.reply[0]|.obs.passes[0].reply=.obs.reply|.obs.passes[0].steps[0].emitted=.obs.reply[0]),
 (datum($j;"early-missing";$b[$j.id])|
   .obs.reply=.obs.reply[:4]|.obs.terminal="exhausted"|.obs.passes[0].terminal=.obs.terminal|
   .obs.passes[0].reply=.obs.reply|.obs.passes[0].steps=.obs.passes[0].steps[:4]),
 (datum($abs;"unsupported-eos";$b[$abs.id])|
   .obs.status="admitted"|.obs.terminal="eos"|.obs.reply=[1]|
   .obs.passes=[{discarded:false,reply:[1],terminal:"eos",steps:[{index:0,emitted:1,source:null}]}]),
 {ref:($u|.id="unreached"),blind:null,obs:null}]
| map(if .obs!=null then .obs.passes |= map(.steps |= map(.raw=([range(0;21)|0]+[(.source//4294967295),.emitted]))) else . end)
