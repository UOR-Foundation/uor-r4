def ret($raw; $id; $tokens; $locations; $terminal; $span):
    $raw.rows += [{
      id:$id,role:"job",span:$span,reply:$tokens,terminal:$terminal,status:"admitted",
      passes:[{reply:$tokens,terminal:$terminal,steps:[$tokens|to_entries[]|
        {emitted:.value,source:$locations[.key]}]}]
    }];
def denied($id; $s):
    {id:$id,pair:"claim-fixture",role:"job",reached:true,answerable:false,prompt:[5,6,16,5,7,16,5,8,16],
      conditions:{target_status:"unsupported",stance:$s},copy:null,expected:null,
      sources:{job:null,home:null,focal:{role:"job",ids:[5,8],stance:$s,start:6,period:8},foil:null}};
def augment:
    .reference.rows |= map(
      .user_ranges=[[0,9]] |
      if .id=="absent" then .conditions.target_status="missing"
      elif .id=="ambiguous-claimed" then .conditions.target_status="ambiguous" |
        .sources.job=null | .sources.foil += {role:"job",ids:[5,8],stance:"affirmative"}
      else .conditions.target_status="asserted" end
    ) |
    .raw.rows |= map(. as $row | .passes |= (to_entries | map(.value |
        .discarded=(.reply!=$row.reply and ($row.passes|length)==2) |
        .steps |= (to_entries | map(.key as $i | .value | .index=$i |
            .raw=([range(21)|0]+[(.source//4294967295),.emitted]))))));
.reference.rows += [denied("explicit-negative";"negated"),denied("explicit-question";"interrogative"),
  (.reference.rows[1]|.id="exhausted-after-period"),(.reference.rows[0]|.id="wrong-opener-right-boundary")] |
([2997,1541,435,5,8,16,1]) as $claim | ([null,null,null,6,7,8,null]) as $addr |
.raw |= ret(.; "explicit-negative"; $claim; $addr; "eos"; [6,8]) |
.raw |= ret(.; "explicit-question"; $claim; $addr; "eos"; [6,8]) |
.raw |= ret(.; "exhausted-after-period"; [2997,1541,435,5,6,16]; [null,null,null,0,1,2]; "exhausted"; [0,2]) |
.raw |= ret(.; "wrong-opener-right-boundary"; [2997,321,435,5,6,16,1]; [null,null,null,0,1,2,null]; "eos"; [0,2]) |
augment
