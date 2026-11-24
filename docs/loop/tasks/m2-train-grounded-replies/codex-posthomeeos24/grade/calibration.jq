# Use one actual #4239 job/home prefix and alter only finite synthetic cases.
include "guard";
include "physical";
def assert($b;$why): if $b then $why else error("calibration failed: "+$why) end;
def rejected(f): try (f|false) catch true;
def exhausted($p;$i):
  $p|.reply=.reply[:$i]|.steps=.steps[:$i]|.terminal="exhausted"|.post_home_receipt=null;
def change_source($i;$a): .steps[$i].source=$a|.steps[$i].raw[-2]=$a;
def build_step($i;$id;$source;$action):
  {index:$i,emitted:$id,source:$source,stock_source:null,stock_token:$id,action:$action,
   raw:([2]+[range(1;20)|0]+[$id,($source//4294967295),$id]),
   proposal_raw:([2]+[range(1;20)|0]+[$id,4294967295,$id])};

($archive[0].rows|INDEX(.id)) as $raw |
([.rows[] | select(.pending=="home") | . as $w |
  $raw[.id].passes[] | select(verified_home(($w|.home_period=(.expected|length)-2);.))|
  [$w,.]][0]) as [$archived,$pass] |
($archived|.pending="stop"|.home_period=(.expected|length)-2|.third_period=null|
 .sources.third=.sources.job) as $stop |
($stop|.pending="job"|.third_period=(.home_period+1+.first_period)|
 .expected=(.expected[0:-1]+.expected[:.first_period+1]+[1])|
 .copy=(.copy[0:-1]+.copy[:.first_period+1]+[null])) as $three |
($stop.home_period+1) as $k | $donor[0].stop.suffix as $suffix |
(exhausted($pass;$k)) as $prefix |
(build_step($k;1;null;"native_eos")|.release_pending=true|.incoming_cursor=$stop.sources.home.period|
 .lookup_cursor=.incoming_cursor) as $eos |
({index:$k,period_index:$k-1,first_release_index:$stop.first_period+1,
  period_source:$stop.sources.home.period,incoming_cursor:$stop.sources.home.period,lookup_cursor:$stop.sources.home.period,
  job_span:endpoint($stop;"job"),home_span:endpoint($stop;"home"),pending:"stop",status:"selected",
  live_forms:[],live_history:[0,0,0,0,0,0,0,1],live_tail:0,live_empty:false,
  live_window:($stop.prompt+$prefix.reply|.[-20:]),
  donor_suffix:$suffix,donor_pair_key:393486451,selected_layer:"ladder",selected_slot:0,selected_count:9,ladder_origin:"row",
  ladder_read:{window:$suffix,winner:"row",copy_token:null,output_order:2,token:1,
   rows:[{key:393486451,order:2,present:true,output:1,slots:[[0,1,9]],trust:[0,8]}]}}) as $receipt |
($prefix|.steps+=[$eos]|.reply+=[1]|.terminal="eos"|.post_home_receipt=$receipt) as $auth |
($auth|.steps=.steps[:-1]|.reply=.reply[:-1]|
 reduce range($k;($three.expected|length)) as $i (.;$three.expected[$i] as $id|
   .reply+=[$id]|.steps+=[build_step($i;$id;$three.copy[$i];(if $id==1 then "native_eos" else "released" end))])|
 .steps[$k].release_pending=true|.steps[$k].incoming_cursor=$receipt.incoming_cursor|
 .steps[$k].lookup_cursor=$receipt.lookup_cursor|
 .post_home_receipt=($receipt|.pending="job"|.status="native"|.donor_suffix=null|.donor_pair_key=null|
 .ladder_read=null|.ladder_origin=null|.selected_layer=null|.selected_slot=null|.selected_count=null)) as $complete_three |
($stop.first_period) as $first |
($auth|change_source($stop.home_period;$stop.sources.job.period)) as $wrong_second_period |
([range(3;$first) as $i | range(0;($stop.prompt|length)) as $a |
  select($a!=$stop.copy[$i] and $stop.prompt[$a]==$stop.expected[$i])|[$i,$a]][0]) as [$i,$a] |
($auth|change_source($i;$a)) as $same_word_wrong_source |
($prefix|.reply+=[1]|.steps+=[$eos]|.terminal="cap") as $false_eos |
($auth|.post_home_receipt.period_index=$first) as $early_receipt |
($auth|.post_home_receipt=[.post_home_receipt,.post_home_receipt]) as $double_receipt |
$auth|verify_pass($stop;.)|verify_gate($stop;.;"stop";$suffix) |
$complete_three|verify_pass($three;.)|verify_gate($three;.;"job";$suffix) |
[
 assert((score($stop;$auth)|.exact and .eos_at_true_release);"positive exact two sentences and actual EOS"),
 assert((score($three;$complete_three)|.exact and .third_through_period and .eos_at_true_release);
        "positive exact third source span and actual EOS"),
 assert((score($three;$auth)|.eos_early and (.exact|not) and .after_home.actual.id==1 and .after_home.expected.id==2997);
        "authentic but early EOS damages the third request"),
 assert((score($stop;$prefix)|.eos_missing and (.exact|not) and .after_home.actual==null and .after_home.expected.id==1);
        "exhaustion at the right boundary is a missing EOS"),
 assert(rejected($false_eos|verify_pass($stop;.));"false EOS terminal metadata rejected"),
 assert((($same_word_wrong_source|verify_pass($stop;.)|score($stop;.))|.literal_exact and (.exact|not) and .first_wrong_source.offset==$i);
        "same token at the wrong physical job address stays literal only"),
 assert(rejected($same_word_wrong_source|verify_gate($stop;.;"stop";$suffix));"same-token wrong-address trigger rejected"),
 assert((($wrong_second_period|verify_pass($stop;.)|score($stop;.))|.literal_exact and (.home_through_period|not) and .first_wrong_source.phase=="home_period");
        "correct literal period at the first span cannot close the second span"),
 assert(rejected($wrong_second_period|verify_gate($stop;.;"stop";$suffix));"second-period crossing trigger rejected"),
 assert(rejected($auth|verify_gate($stop;.;"job";$suffix));"wrong supplied direction rejected"),
 assert(rejected($early_receipt|verify_gate($stop;.;"stop";$suffix));"premature receipt rejected"),
 assert(rejected($double_receipt|verify_gate($stop;.;"stop";$suffix));"duplicated receipt rejected"),
 assert(rejected($auth|.post_home_receipt.donor_pair_key=0|verify_gate($stop;.;"stop";$suffix));"wrong saved row rejected"),
 assert(rejected($auth|.post_home_receipt.ladder_read.rows[0].slots=[]|verify_gate($stop;.;"stop";$suffix));"row without observed EOS slot rejected"),
 assert(rejected($auth|.steps[$i].raw[4]=999 |
          {role:"job",passes:[.]} as $tampered |
          compare_arm($stop;{role:"job",passes:[$auth]};$tampered;"stop";$suffix));
        "changed native pre-release word rejected"),
 assert(rejected($auth|.post_home_receipt.live_history[0]=999 |
          {role:"job",passes:[.]} as $tampered |
          compare_arm($stop;{role:"job",passes:[$auth]};$tampered;"stop";$suffix));
        "changed live history at the allowed lookup rejected")
]
