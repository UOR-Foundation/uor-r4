include "raw";
include "events";

def words($cursor;$source;$id;$tag): [range(0;14)|0]+[$cursor,4294967295,$tag,0,0,0,0,$source,$id];
def selected($source;$id;$tag): {source:$source,token:$id,entry:[$tag,0,0,0,0]};
def fixture:
  [0,0,8,9,16,6,7,8,10,16,5,6,7] as $prompt |
  {job:{source:2,period:4},home:{source:7,period:9},home_opening:[5,6,7]} as $loci |
  [3,4,11,8,9,16,5,6,7,8,10,16,3,4,11,8,9,16,1] as $ids |
  {job:{origin:$loci.job,generated_value:16,generated_period:18},
   home:{origin:$loci.home,generated_value:22,generated_period:24}} as $witness |
  {at:12,read:selected(13;3;5),witness:$witness,exact_copied_opener:true} as $repeat |
  {policy:"original",decision:"selected",reason:null,output:15,opener_output:12,
   original:$loci.job,rival:$loci.home,candidate:selected(16;8;4),native:selected(null;8;0),
   proposed:selected(2;8;7),selected:selected(2;8;7),emitted:selected(2;8;7)} as $entry |
  {policy:"stop",action:"stop",decision:"selected",reason:null,output:18,
   release:{origin:$loci.job,generated_value:28,generated_period:30},
   home_opening:selected(19;5;7),home_opening_earlier:10,
   candidate:null,native:null,selected:selected(null;1;0),emitted:selected(null;1;0)} as $release |
  {stop:"eos",ids:$ids,steps:[range(0;($ids|length)) as $i | {words:words(4294967295;4294967295;$ids[$i];0)}],
   receipt:{entry:$entry,release:$release}} |
  .steps[6].words=words(4;10;5;2) |
  .steps[7].words=words(10;11;6;3) |
  .steps[8].words=words(11;12;7;3) |
  .steps[15]={words:words(4294967295;2;8;7),ordinary_cursor:{transition:"acquired",source:2,period:4},repeat_value_entry:$entry} |
  .steps[16]={words:words(2;3;9;3),ordinary_cursor:{transition:"advanced",source:3,period:4}} |
  .steps[17]={words:words(3;4;16;3),ordinary_cursor:{transition:"released",source:4}} |
  .steps[18]={words:words(4;4294967295;1;0),third_release_action:$release} |
  {prompt:$prompt,loci:$loci,repeat:$repeat,lane:.};
def refused_fixture:
  .lane.steps[15].words=words(4294967295;4294967295;8;0) |
  .lane.steps[15].ordinary_cursor={transition:"idle"} |
  .lane.steps[15].repeat_value_entry |= (.policy="rival" | .decision="refused" | .reason="address_mismatch" |
    .proposed=selected(7;8;7) | .selected=null | .emitted=.native) |
  .lane.receipt.entry=.lane.steps[15].repeat_value_entry;
def check_entry($policy): entry(.lane;.prompt;.loci;.repeat;$policy);
def check_release:
  . as $f | trajectory(.lane;.prompt;15;.loci.job) as $trajectory |
  third($f.lane;$f.prompt;$f.loci;$f.repeat;$trajectory;$f.lane.ids;18;"stop");
def rejected(test): try (test | false) catch true;

fixture as $f | ($f|refused_fixture) as $r |
$stock[0].turns[1].question_reader_trace as $old |
{
  accepted_original:($f|check_entry("original")|.actual.source==2 and .candidate.source==16),
  refused_equal_id:($r|check_entry("rival")|.same_id_home_refused and .actual.source==null and .proposed.source==7),
  rejects_same_spelling_wrong_source:($f|.lane.steps[15].words[21]=7|rejected(check_entry("original"))),
  rejects_spurious_rival_source:($r|.lane.steps[15].repeat_value_entry.proposed.source=2|
    .lane.receipt.entry=.lane.steps[15].repeat_value_entry|rejected(check_entry("rival"))),
  real_stop_follows_verified_period:($f|check_release|.action=="stop" and .target_prefix_exact),
  rejects_period_spelled_with_wrong_read:($f|.lane.steps[17].words[21]=9|rejected(check_release)),
  rejects_period_without_verified_cursor:($f|.lane.steps[17].ordinary_cursor.transition="idle"|rejected(check_release)),
  rejects_spoofed_home_opening:($f|.lane.steps[18].third_release_action.home_opening.source=10|
    .lane.receipt.release=.lane.steps[18].third_release_action|rejected(check_release)),
  rejects_counterfeit_home_prefix_with_same_address_and_tag:($f|.lane.ids[6]=99|.lane.steps[6].words[22]=99|
    .lane.steps[18].third_release_action.home_opening.token=99|
    .lane.receipt.release=.lane.steps[18].third_release_action|rejected(check_release)),
  rejects_early_eos_in_raw_steps:($old|.first[0].words[22]=1|. as $bad|rejected(capture($bad;"first"))),
  detects_missing_eos:(first_error([8,1];[8];[];0).reason=="missing"),
  distinguishes_cap_and_exhaustion:(stop_kind([range(0;48)|8])=="limit" and stop_kind([8])=="no_read"),
  detects_same_id_hidden_source_corruption:($stock[0] as $signed |
    ($signed|.turns[1].question_reader_trace.first[0].words[21]=7) as $bad |
    ($signed|control_projection)!=($bad|control_projection))
} | require(all(.[];.==true); "damaged fixture escaped independent recount")
