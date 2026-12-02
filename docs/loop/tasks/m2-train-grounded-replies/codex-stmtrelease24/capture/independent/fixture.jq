def src($start; $end): {start:$start,period:$end};
def p($reply; $addresses; $end):
  {reply:$reply,terminal:$end,steps:[$reply|to_entries[]|{emitted:.value,source:$addresses[.key]}]};
def row($id; $extended):
  {id:$id,pair:"fixture",cohort:"release",role:"job",reached:true,answerable:true,
   pending:(if $extended then "home" else "stop" end),
   prompt:[5,6,16,5,7,16,5,8,16],
   sources:{job:src(0;2),home:src(3;5),focal:null,foil:src(6;8)},
   first_period:5,
   expected:([2997,1541,435,5,6,16]+(if $extended then [617,2097,315,5,7,16] else [] end)+[1]),
   copy:([null,null,null,0,1,2]+(if $extended then [null,null,null,3,4,5] else [] end)+[null])};
def good($ref):
    p($ref.expected;$ref.copy;"eos");
def obs($ref; $passes):
    {id:$ref.id,role:"job",span:[0,2],reply:$passes[-1].reply,terminal:$passes[-1].terminal,passes:$passes};
row("exact-stop";false) as $stop | row("exact-continue";true) as $cont |
row("wrong-first-address";true) as $adr | row("wrong-home-address";true) as $home |
row("retry-discarded-correct";true) as $retry | row("wrong-stop";true) as $no |
(row("absent";false)|.answerable=false|.expected=null|.copy=null|.sources.job=null) as $abs |
(row("ambiguous-claimed";false)|.answerable=false|.expected=null|.copy=null|.claim_tokens.foil=[2997,1541,435,5,8,16,1]) as $amb |
(row("unreached";false)|.reached=false) as $never |
{reference:{rows:[$stop,$cont,$adr,$home,$retry,$no,$abs,$amb,$never]},raw:{rows:[
obs($stop;[good($stop)]),obs($cont;[good($cont)]),
obs($adr;[good($adr)|.steps[3].source=6]),
obs($home;[good($home)|.steps[9].source=6]),
obs($retry;[good($retry),good($stop)]),
obs($no;[good($stop)]),
{id:$abs.id,role:"job",span:null,reply:[],terminal:"abstained",passes:[]},
(obs($amb;[p($amb.claim_tokens.foil;[null,null,null,6,7,8,null];"eos")])|.span=[6,8])
]}}
