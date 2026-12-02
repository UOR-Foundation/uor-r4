include "link-selections";

def witness($at):
  {bytes:{start:$at,end:($at+1)},tokens:{start:$at,end:($at+1)}};
def fixture:
  ({id:"fixed-case",fold:0,arm:"all",scope_take:true,scope_match:true,
   native:{structurally_present:true, first_role:"job", pending:"stop",
     scope:{affirmed:(witness(7).bytes),excluded:(witness(8).bytes),referenced:(witness(9).bytes)},
     selections:[
       {distance:4,margin:2,status:"chosen",witnesses:[witness(7),witness(8),witness(9)]},
       {distance:8,margin:1,status:"chosen",witnesses:[witness(10),null,null]},
       {distance:9,margin:1,status:"chosen",witnesses:[witness(11),null,null]}
     ]}} | .native.fields=(.native|{scope,first_role,pending})) as $fit |
  {fold:0,excluded_families:[0],sha256:"artifact",reader_sha256:"reader",codec_sha256:"codec"} as $model |
  ({id:$fit.id,fold:0,turns:["first","second"],second_suffix:[range(20)],
   stock:{earlier:{prompt:[0],ids:[13,1],stop:"eos",text:"reply"}}} |
  .stock.prompt=(.stock.earlier.prompt+.stock.earlier.ids+.second_suffix)) as $ref |
  ($fit.native + {origin:"learned",field_origins:origin_list("all"),status:"take",
    binding:{affirmed:witness(7),excluded:witness(8),referenced:witness(9),polarity:"affirmed"},
    original_first_copy:{source:4}}) as $bound |
  {id:$fit.id,exit:0,record:{schema:"uor-r4.uor-chat-discrete-script/1",
    protocol:"uor-r4.literal-role-dialogue/2", requested_turns:2,completed_turns:2,
    artifact_sha256:$model.sha256,role_action_sha256:$model.reader_sha256,tokenizer_sha256:$model.codec_sha256,
    turns:[
      {user:"first",prompt_ids:$ref.stock.earlier.prompt,reply_ids:$ref.stock.earlier.ids,
       reply_text:$ref.stock.earlier.text,stop:"eos",
       role_action_trace:{bound_instruction:{origin:"learned",field_origins:origin_list("all")}}},
      {user:"second",prompt_ids:$ref.stock.prompt,reply_ids:[1],stop:"eos",
       role_action_trace:{user_start:7,user_end:17,stop:"eos",bound_instruction:$bound,fallback:false,steps:[{}]}}
    ]}} as $ordinary |
  {ordinary:$ordinary,ref:$ref,fit:$fit,model:$model};
def linked:
  link_row(.ordinary;.ref;.model;.fit;"learned";"all";"dev");
def rejected(f; $msg):
  (try (f | linked | false) catch contains($msg))==true;

fixture |
insist((linked|.carrier_status)=="take";"positive fixture refused") |
insist((
  .fit.scope_take=false |
  .ordinary.record.turns[1].role_action_trace |=
    (.fallback=true | .steps=[] | .bound_instruction.status="defer" | .bound_instruction.binding.polarity="excluded") |
  linked | .carrier_status)=="defer";"explicit exclusion fixture refused") |
insist((
  .fit.scope_take=null |
  .fit.native |= (.scope=null | .first_role=null | .pending=null | .fields=null |
    .selections=([{distance:4,margin:0,status:"tied",witnesses:[null,null,null]}]+
      [range(2)|{distance:null,margin:null,status:"no_witness",witnesses:[null,null,null]}])) |
  .fit.native as $native |
  .ordinary.record.turns[1].role_action_trace |=
    (.fallback=true | .steps=[] | .bound_instruction=(.bound_instruction+$native+{binding:null,status:"unresolved_fields"})) |
  linked | .carrier_status)=="unresolved_fields";"unresolved fixture refused") |
insist(rejected(
  .ordinary.record.turns[1].role_action_trace.bound_instruction.selections[1].witnesses[0].tokens.start=9;
  "original witness differs"); "changed token address was accepted") |
insist(rejected(
  .ordinary.record.turns[1].role_action_trace.bound_instruction.selections[2].margin+=1;
  "score, margin"); "changed rival distance was accepted") |
insist(rejected(
  .ordinary.record.turns[0].reply_ids[0]=14;
  "original prompt tape"); "changed history was accepted") |
insist(rejected(
  .ordinary.record.artifact_sha256="other-fold";
  "fitted artifact identity"); "changed fold artifact was accepted") |
insist(rejected(
  .ordinary.record.turns[1].role_action_trace.bound_instruction.field_origins[0]="supplied";
  "supplied control entered"); "unexpected supplied field was accepted") |
{valid:3,rejected_perturbations:5}
