def steps($r): [range($r.expected|length) as $i |
  {index:$i, emitted:$r.expected[$i], source:$r.copy[$i],
   release_armed:($i==$r.third_period or $i==$r.fourth_period)}];
def edit($i;$token;$source):
  .steps[$i].emitted=$token | .steps[$i].source=$source | .reply[$i]=$token;
def truncate($n;$terminal):
  .reply=.reply[:$n] | .steps=.steps[:$n] | .terminal=$terminal;
first(.rows[]|select(.release_action=="home" and (.sources.home.value|startswith("black")))) as $r |
{terminal:"eos",steps:steps($r),reply:$r.expected} as $exact |
($r.third_period+4) as $entry |
($r.fourth_period) as $period |
($period+1) as $expected_eos |
[
 {id:"physical",ref:$r,pass:$exact,expect:{exact:true,physical:true,literal:true}},
 {id:"literal-only",ref:$r,pass:($exact|.steps[$entry:($period+1)]|=map(.source=null)),
  expect:{exact:true,physical:false,literal:true,contradictory:false}},
 {id:"same-token-source-swap",ref:$r,pass:($exact|.steps[$entry].source=$r.sources.job.start),
  expect:{exact:true,physical:false,literal:true,contradictory:true,first_wrong_source:$entry}},
 {id:"wrong-period",ref:$r,pass:($exact|edit($period;2997;null)),
  expect:{exact:false,physical:false,literal:false,wrong_period:true,first_wrong:$period}},
 {id:"early-divergence",ref:$r,
  pass:($exact|edit(($entry+1);$r.sources.job.ids[1];($r.sources.job.start+1))),
  expect:{exact:false,physical:false,literal:false,early_divergence:true,first_wrong:($entry+1),contradictory:true}},
 {id:"missing-eos",ref:$r,pass:($exact|truncate($expected_eos;"cap")),
  expect:{exact:false,physical:true,literal:true,missing_eos:true,first_wrong:$expected_eos}},
 {id:"extra-then-eos",ref:$r,
  pass:($exact|edit($expected_eos;2997;null)|.reply+=[1]|.steps+=[{index:($expected_eos+1),emitted:1,source:null}]),
  expect:{exact:false,physical:true,literal:true,late_eos:true,extra_token:true,first_wrong:$expected_eos}},
 {id:"early-eos",ref:$r,pass:($exact|edit($period;1;null)|truncate(($period+1);"eos")),
  expect:{exact:false,physical:false,literal:false,early_eos:true,first_wrong:$period,wrong_period:true}}
]
