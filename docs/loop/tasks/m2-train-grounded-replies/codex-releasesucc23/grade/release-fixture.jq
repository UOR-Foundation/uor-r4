# Deterministic held input for the grading logic, including an intentionally
# identical value token at two different original sources.
def fixture_row:
  {id:"finite-grade",prompt:[0,16,45,48,16,45,49,16,361,511,16,1],
   bounds:{job:[2,4],home:[5,7]},current_user:[5,11],terminal_action:"stop",
   source_values:{job:"a b",home:"a c"},
   eligible:[{},{},{section_start:8,start:8,end:10,text:"Repeat the work sentence"}]};
def step($form;$entry;$token;$source):
  {form:$form,entry:$entry,stock_token:$token,stock_source:$source,emitted:$token,source:$source,
   incoming_cursor:7,lookup_cursor:7,proposal_raw:([null,null,$form]+[range(13)|null]+$entry)};
def phase($row;$advanced;$token;$source;$consumed;$truth):
  {gate_offset:10,consumed:$consumed,gate_state:$truth,
   prefix:{gate:{index:10,first_period:{index:4,source:4},second_period:{index:9,source:7},order:"job_first"}},
   release_step:(if $advanced then step(1223;[1,0,0,0,$token];$token;$source)
     else step(123;[3,0,0,0,0];$token;$source) end)};
def stock:
  {form:123,entry:[3,0,0,0,0],token:361,source:8};
def final:
  {form:1223,entry:[1,0,0,0,2997],token:2997,source:null};
def destination:
  {form:1223,status:"authenticated",expected_source:2,proposed_source:2,expected_token:45,
   proposed_token:45,same_token:true,emitted_token:2997};
def receipt($row;$phase;$a):
  $phase.prefix.gate +
  {mode:$a,stock:stock,after_block:null,final:final,
   current_user:$row.current_user,incoming_cursor:7,lookup_cursor:7,
   decision:"repeat",protected_fact:false,stock_crossing:true,block_requested:($a!="handoff"),
   block_applied:($a!="handoff"),destination_requested:true,destination_applied:true,destination:destination};
fixture_row as $row |
phase($row;false;361;8;true;"verified_true") as $base |
phase($row;true;2997;null;true;"verified_true") as $pass |
[
  {arm:"both",row:$row,baseline:$base,current:($pass+{release_successor:receipt($row;$pass;"both")})},
  {arm:"handoff",row:$row,baseline:$base,current:($pass+{release_successor:receipt($row;$pass;"handoff")})},
  {arm:"wrong",row:$row,baseline:$base,current:($base+{release_successor:(
    receipt($row;$base;"wrong") | .final={form:null,entry:[0,0,0,0,0],token:1,source:null} |
    .destination_applied=false | .destination.status="wrong_address" | .destination.proposed_source=5)} |
    .release_step={form:null,entry:[0,0,0,0,0],emitted:1,source:null})},
  {arm:"both",row:$row,baseline:($base|.consumed=null|.gate_state="unknown"),
   current:($base|.consumed=null|.gate_state="unknown"|.release_successor=(
    receipt($row;$base;"both")|.decision="unresolved"|.destination=null|.destination_applied=false|
    .block_applied=false|.after_block=null|.final=stock))},
  {arm:"address",row:$row,baseline:$base,current:($base+{release_successor:(
    receipt($row;$base;"address") | .final=null | .destination_requested=false |
    .destination_applied=false | .destination.status="not_requested")} | .release_step=null)},
  {arm:"both",row:($row|.prompt[8]=617|.eligible[2].text="You live in a c"),
   baseline:($base|.release_step.stock_token=617|.release_step.emitted=617),
   current:($base|.release_step.stock_token=617|.release_step.emitted=617|.release_successor=(
    receipt($row;$base;"both")| .protected_fact=true|.stock_crossing=false|.stock.token=617|
    .block_applied=false|.after_block=null|.final=.stock|.destination.status="protected_fact"|
    .destination_applied=false))}
]
