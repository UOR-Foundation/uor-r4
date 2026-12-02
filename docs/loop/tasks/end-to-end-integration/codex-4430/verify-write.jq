# jq -es --slurpfile primary evidence/observations.jsonl -f verify-write.jq GATE.jsonl [COLLISION.jsonl]
# Either run may be supplied alone. The primary file supplies the independently matched historical rows.
def check($ok; $message): if $ok then . else error($message) end;
def uint: type=="number" and floor==. and .>=0;
def emit_id: uint and .>=1 and .<=4095;
def present($entry): .admitted | index($entry)!=null;
def ct(f): map(select(f)) | length;
def total(f): map(f) | add // 0;
def nums: .id|split("-")|map(tonumber);
def rowkey: [.scope,.id,.encoder]|join("/");
def refkey: [.split,.id,.encoder]|join("/");
def casekey: [.scope,.id]|join("/");
def arms: ["tapped","direct","tapped_exchanged","constant"];
def gate_scopes: ["train","familiar","changed","write_changed","question_changed","decoy"];
def collision_scopes: ["collision_familiar","collision_changed"];
def names: [["Adela","Annika"],["Aurelia","Cordelia"],["Callahan","Fintan"],["Avalon","Halcyon"],
            ["Bastian","Cillian"],["Celina","Evelina"],["Delphine","Emmeline"]];
def expected($scope):
  (if $scope=="train" then 12 elif ($scope|startswith("collision_")) then 7 else 8 end) as $pairs |
  (if $scope=="changed" or $scope=="collision_changed" then 1 else 0 end) as $f |
  range(0;$pairs) as $p|range(0;2) as $w|range(0;2) as $o|range(0;2) as $s|
  [$p,$f,$w,$o,$s]|join("-");
def historical: .scope=="train" or .scope=="familiar" or .scope=="changed";
def primary_split: if .scope=="train" then "train" else "dev" end;
def counterpart($scope;$p;$f;$w;$o;$s;$a): [$scope,([$p,$f,$w,$o,$s]|join("-")),$a]|join("/");
def valid_read:
  . as $r | nums as [$p,$f,$w,$o,$s] |
  (.visible|uint and .>=2) and (.gold|uint and .>0 and .<=$r.visible) and
  (.other|uint and .>0 and .<=$r.visible) and (.gold!=.other) and
  ((.gold < .other) == ($s==$o)) and (.value_id|emit_id) and
  (.admitted|type=="array" and .==unique and all(.[];uint and .>0 and .<=$r.visible)) and
  (if .scope=="decoy" then (.decoy|uint and .>0 and .<=$r.visible and .!=$r.gold and .!=$r.other)
   else .decoy==null end) and
  (.pair_margin|type=="number" and floor==. and .>=-64 and .<=64) and
  (.ungated_full|type=="boolean") and (.ungated_decode|type=="boolean") and
  ((.ungated_full|not) or .pair_margin>0) and
  (.ties|uint and .<=($r.admitted|length)) and
  (.decode_ties|uint and .>=1 and .<=4095) and
  (if (.admitted|length)==0 then .winner==null and .decoded==null and .ties==0 and .decode_ties==4095
   else (.winner as $step|present($step)) and .ties>=1 and (.decoded|emit_id) end) and
  (.full == (.winner==.gold and .ties==1)) and
  (.value == (.decoded==.value_id and .decode_ties==1)) and
  (if present(.gold) and present(.other) then
     ((.full|not) or .pair_margin>0) and
     ((.winner!=.other or .ties!=1) or .pair_margin<0) and
     (if (.admitted|length)==2 then .ties==(if .pair_margin==0 then 2 else 1 end) and
         .winner==(if .pair_margin>0 then .gold elif .pair_margin<0 then .other else .admitted[0] end)
      else true end) else true end) and
  (if .encoder=="constant" then .pair_margin==0 and .ties==(.admitted|length) and
       .winner==.admitted[0] and (.ungated_full|not) else true end);
def neutral_admitted: .admitted-[.gold,.other]|length;
def counts:
 {rows:length,visible_entries:total(.visible),admitted_entries:total(.admitted|length),
  requested_admitted:ct(present(.gold)),partner_admitted:ct(present(.other)),
  both_fact_entries_admitted:ct(present(.gold) and present(.other)),
  any_fact_entry_admitted:ct(present(.gold) or present(.other)),
  fact_write_opportunities:(length*2),fact_writes_admitted:(ct(present(.gold))+ct(present(.other))),
  neutral_opportunities:total(.visible-2),neutral_admitted:total(neutral_admitted),
  decoy_opportunities:ct(.decoy!=null),decoy_admitted:ct(.decoy!=null and present(.decoy)),
  no_entry:ct((.admitted|length)==0),positive_pair:ct(.pair_margin>0),pair_ties:ct(.pair_margin==0),
  gated_full:ct(.full),ungated_full:ct(.ungated_full),gated_decode:ct(.value),ungated_decode:ct(.ungated_decode),
  gated_full_and_decode:ct(.full and .value)};
def eight:
  group_by(nums[0]) as $parts |
  {actor_pairs:($parts|length),requested_admitted:($parts|ct(all(present(.gold)))),
   both_fact_entries_admitted:($parts|ct(all(present(.gold) and present(.other)))),
   positive_pair:($parts|ct(all(.pair_margin>0))),gated_full:($parts|ct(all(.full))),
   ungated_full:($parts|ct(all(.ungated_full))),gated_decode:($parts|ct(all(.value))),
   ungated_decode:($parts|ct(all(.ungated_decode))),gated_full_and_decode:($parts|ct(all(.full and .value)))};
def verify_historical($reads;$cases):
  . as $r | nums[4] as $side | primary_split as $split |
  $reads[[$split,.id,.encoder]|join("/")].read as $old | $cases[[$split,.id]|join("/")] as $case |
  $old!=null and $case!=null and .pair_margin==$old.pair_margin and
  .visible==$old.visible and .gold==$old.gold_step and .value_id==$old.gold_id and
  .other==$case.value_steps[1-$side] and
  .ungated_full==($old.best_step==$r.gold and $old.entry_ties==1) and
  .ungated_decode==($old.decoded==$r.value_id and $old.decode_ties==1);
. as $events |
[.[]|select(.event=="read")] as $rows | [.[]|select(.event=="complete")] as $complete |
[.[]|select(.event=="collision_case")] as $meta |
check(length==(($rows|length)+($complete|length)+($meta|length));"unknown event") |
check(.[-1].event=="complete";"incomplete evidence") |
($rows|map(.scope)|unique) as $scopes |
($scopes|index("train")!=null) as $gate | ($scopes|index("collision_familiar")!=null) as $challenge |
check(($gate or $challenge) and $scopes==
     ((if $gate then gate_scopes else [] end)+(if $challenge then collision_scopes else [] end)|sort);"unrecognized or missing scopes") |
check(([$rows[]|rowkey]|sort)==
      ([$scopes[] as $scope|expected($scope) as $id|arms[]|[$scope,$id,.]|join("/")]|sort);
      "missing or duplicated factorial read") |
INDEX($rows[];rowkey) as $index |
check(all($rows[];valid_read);"inadmissible entry, pair orientation, winner, decode or abstention") |
check(($rows|group_by(casekey)|all((map([.admitted,.gold,.other,.visible,.value_id,.decoy])|unique|length)==1));
      "gate or annotations differ across frozen encoders") |
check(all($rows[]; . as $r| nums as [$p,$f,$w,$o,$s] |
      $index[counterpart(.scope;$p;$f;$w;$o;1-$s;.encoder)] as $opp |
      $index[counterpart(.scope;$p;$f;$w;1-$o;$s;.encoder)] as $rev |
      $index[counterpart(.scope;$p;$f;1-$w;$o;1-$s;.encoder)] as $swap |
      .gold==$opp.other and .other==$opp.gold and .value_id!=$opp.value_id and
      .value_id==$rev.value_id and .value_id==$swap.value_id); "broken question, positional or factual reversal") |
check(([$meta[]|casekey]|sort)==
      ([if $challenge then collision_scopes[] as $scope|expected($scope)|[$scope,.]|join("/") else empty end]|sort);
      "missing or duplicated lexical-collision case") |
check(all($meta[]; .names==names[nums[0]] and
      (.source_name_end_tokens|length==2 and all(.[];emit_id)) and
      .source_name_end_tokens[0]==.source_name_end_tokens[1] and .query_cue_token==.source_name_end_tokens[0]);
      "collision names or matched final token") |
check(($meta|group_by(nums[0])|all((map(.query_cue_token)|unique|length)==1));"collision token varies within actor pair") |
INDEX($primary[]|select(.event=="read");refkey) as $primary_reads |
INDEX($primary[]|select(.event=="case");[.split,.id]|join("/")) as $primary_cases |
check(all($rows[]|select(historical);verify_historical($primary_reads;$primary_cases));"historical primary mismatch") |
([if $gate then {primary_checks:($rows|ct(historical)),
    independent_decodes:(2*($rows|ct((.scope|startswith("collision_")|not) and nums[0]==0)))} else empty end,
  if $challenge then {primary_checks:0,independent_decodes:(2*($rows|ct((.scope|startswith("collision_")) and nums[0]==0)))} else empty end]
  |sort_by(.primary_checks)) as $expected_checks |
check(($complete|map({primary_checks,independent_decodes})|sort_by(.primary_checks))==$expected_checks and
      all($complete[];.gate_sha=="8647a842aa6c20c2b95804b16a51f7a7b18493032f55753a7e34eff04a21b3a2");
      "historical, decoder cross-check count or fitted gate identity") |
{validated:{events:($events|length),read_records:($rows|length),collision_metadata:($meta|length),checks:$expected_checks},
 results:($rows|group_by([.scope,.encoder])|map(
      {scope:.[0].scope,encoder:.[0].encoder,rows:counts,all_eight:eight,
       per_pair:(group_by(nums[0])|map({pair:(.[0]|nums[0]),rows:counts}))}))}
