include "common";

def policies: ["base", "entry", "eos", "both"];
def states: ["nothing", "home"];
def arm($state;$policy): $state+"-"+$policy;
def correct_arm($row;$policy):
  arm(if $row.intent=="stop" then "nothing" else "home" end;$policy);
def without_fourth: .baseline.passes |= map(del(.fourth_home));
def source_run($p;$expected;$output_start;$address):
  [range(0;$expected|length) as $offset |
    ($p.steps[$output_start+$offset] // null) as $step |
    {index:($output_start+$offset), expected_token:$expected[$offset],
     expected_address:($address+$offset), emitted:$step.emitted, source:$step.source,
     action:$step.action, kind:$step.kind, cursor:$step.lookup_cursor,
     matches:($step.source==($address+$offset) and $step.emitted==$expected[$offset])}];
def phase($i;$g):
  ($g.prefix|length) as $n |
  if $i==null then null
  elif $i<$n then "before-third-release"
  elif $i==$n then "third-release"
  elif $i<$n+($g.home|length) then "inside-fourth-home"
  elif $i==$n+($g.home|length) then "fourth-release"
  else "after-fourth-release" end;
def read($s):
  if $s==null then null else $s|{index,emitted,source,action,kind,form,entry,proposal_raw} end;
def score($p;$g;$row;$span):
  ($g.prefix|length) as $n | ($g.job|length) as $j | ($g.home|length) as $h |
  first_difference($p.reply;$g.gold) as $i |
  ($row.prompt[$row.home_entry_start:$span.home_value_end+1]) as $home_source |
  ($g.job[3:]) as $job_source |
  source_run($p;$job_source;$n-$j+3;$row.job_entry_start) as $third |
  source_run($p;$home_source;$n+3;$row.home_entry_start) as $fourth |
  {exact:($i==null), terminal:$p.terminal, discarded:$p.discarded, reply:$p.reply,
   third_exact:($p.reply[:$n]==$g.prefix), third_choice:$p.reply[$n],
   fourth_exact:($p.reply[:$n+$h]==($g.prefix+$g.home)),
   first_wrong:(if $i==null then null
     else {index:$i, phase:phase($i;$g), expected:$g.gold[$i], actual:$p.reply[$i],
           read:read($p.steps[$i])} end),
   physical_original_second:source_run($p;$home_source;$j+3;$row.home_entry_start),
   physical_original_third:$third, physical_original_fourth:$fourth,
   third_address_exact:all($third[];.matches),
   fourth_address_exact:all($fourth[];.matches),
   first_third_address_divergence:([$third[]|select(.matches|not)][0] // null),
   first_fourth_address_divergence:([$fourth[]|select(.matches|not)][0] // null),
   third_event:$p.third_period, fourth_event:$p.fourth_home};

def envelope($prompt;$a;$name):
  ($a.passes|length) as $n | $a.passes[-1] as $last |
  require(($n==1 or $n==2) and $a.empty_read_retry==($n==2) and
    ($a.passes[0].empty_read|not) and $a.passes[0].discarded==($n==2) and
    $a.passes[0].unresolved_missed==($n==2) and $last.empty_read==($n==2) and
    ($last.discarded|not) and $last.steps==$a.steps and $last.reply==$a.reply;
    "pass disposition differs \($name)") |
  reduce range(0;$n) as $i (.; $a.passes[$i] as $p |
    require($p.unresolved_missed==any($p.miss_events[];.resolution=="unresolved") and
      $p.missed==(($p.miss_events|length)>0) and $p.terminal==expected_terminal($p.reply) and
      ($p.reply|length)==($p.steps|length) and ($p.reply|length)<=48 and
      all($p.reply[:-1][];.!=1);
      "retry, terminal or cap differs \($name)/\($i)") |
    reduce range(0;$p.reply|length) as $k (.; $p.steps[$k] as $step |
      ($prompt+$p.reply[:$k]) as $context |
      $step.raw as $words |
      require($step.index==$k and $step.emitted==$p.reply[$k] and
        ($words|length)==23 and all($words[];is_u32) and
        $step.emitted==$words[22] and $step.source==($words[21]|word_option) and
        $step.kind==$words[0] and $step.form==($words[2]|word_option) and
        $step.entry==$words[16:21] and
        valid_source($context;$step.source) and
        ($step.source==null or $context[$step.source]==$step.emitted);
        "emission or real source differs \($name)/\($i)/\($k)")));

def pre_boundary($state;$base;$active;$name):
  $base.third_period as $third |
  if $state=="nothing" or $third.actual_token!=617 then
    require($base==($active|del(.fourth_home));"inactive trajectory differs \($name)")
  else
    ($third.state_lookup.index+1) as $through |
    require($base.third_period==$active.third_period and
      $base.steps[:$through]==$active.steps[:$through] and
      $base.reply[:$through]==$active.reply[:$through];"pre-opener trajectory differs \($name)")
  end;

def verify_eos($p;$r;$name):
  $p.steps[$r.index] as $step |
  require($r.entry==[1,0,0,0,1] and $r.right==2 and $r.wrong==0 and
    $r.lookup.index==$r.index and $r.lookup.history==$r.history and
    $r.lookup.empty_read==$r.empty and $r.lookup.state=="nothing" and
    ($r.status|IN("installed","collision","form_absent")) and
    [$r.actual_token,$r.actual_source]==[$step.emitted,$step.source];
    "invalid fourth release record \($name)") |
  if $r.overlay_won then
    $r.lookup.winner as $w |
    require($r.status=="installed" and $r.lookup.outcome=="form" and
      $w.form==$r.form and $w.history==$r.history and $w.tail==$r.tail and
      $w.empty==$r.empty and $w.entry==$r.entry and $w.token==1 and
      $step.emitted==1 and $step.source==null and
      any($r.lookup.rows[]; .present and .tier=="own" and
        .form==$r.form and .history==$r.history and .tail==$r.tail and .empty==$r.empty
        and any(.entries[];.status=="qualified" and .entry==$r.entry and .token==1));
      "fourth EOS lacked a native winning row \($name)")
  else
    require($r.lookup.outcome!="ladder" or ($step.kind==2 and $step.source==null);
      "release fallback differs from native ladder \($name)")
  end;

def verify_fourth($row;$addresses;$p;$policy;$name):
  $p.fourth_home as $event |
  if $policy=="base" then require($event==null;"base exposes intervention \($name)")
  else
    $event.gate as $gate | $event.span as $span | $event.eos_release as $release |
    $gate.restore_index as $n |
    $p.third_period.state_lookup.winner as $winner |
    require($event.policy==$policy;"fourth policy metadata differs \($name)") |
    if $span==null then
      require($release==null;"release without source span \($name)")
    else
      $p.home_span.events[0] as $witness |
      require($gate.control_row_won and $n!=null and $gate.authenticated_start==$row.home_entry_start and
        $winner.entry==[1,0,0,0,617] and $winner.form==1553 and
        any($p.third_period.placements[]; .status=="installed" and
          .entry==$winner.entry and .form==$winner.form and .history==$winner.history and
          .tail==$winner.tail and .empty==$winner.empty) and
        $p.third_period.state_lookup.index==$n and $p.steps[$n].source==null and
        $p.reply[$n]==617 and $witness.matched and $witness.source_matches and
        $witness.copy_action=="entry" and $witness.actual_source==$row.home_entry_start and
        $p.steps[$witness.index].source==$row.home_entry_start and $witness.index<$n and
        $span.start==$row.home_entry_start and
        $span.copy_enabled==($policy!="eos") and $span.release_enabled==($policy!="entry") and
        (($span.events|length)==0 or $p.reply[$n:$n+3]==[617,2097,315]);
        "fourth span did not follow true second source and populated Home opener \($name)") |
      reduce range(0;$span.events|length) as $i (.; $span.events[$i] as $sr |
        ($n+3+$i) as $k | ($row.home_entry_start+$i) as $source |
        $p.steps[$k] as $step |
        require($sr.index==$k and $sr.expected_source==$source and
          $source<=$addresses.home_value_end and $sr.expected_token==$row.prompt[$source] and
          $sr.actual_token==$step.emitted and $sr.actual_source==$step.source and
          $sr.matched==($sr.expected_token==$step.emitted) and
          $sr.source_matches==($source==$step.source) and
          ($sr.matched or $i==($span.events|length)-1);
          "invalid bounded fourth span observation \($name)/\($i)") |
        if $policy=="eos" then require($sr.copy_action=="observed";"shadow attributed as a copy \($name)")
        elif ($sr.copy_action|IN("native_entry","native_next")) then
          require($sr.matched and $sr.source_matches and
            ($step.actual_entry // $step.entry)==[3,0,0,0,0] and
            (if $i==0 then $sr.copy_action=="native_entry"
             else $sr.copy_action=="native_next" and
               $step.incoming_cursor==$source-1 and $step.lookup_cursor==$source-1
             end);
            "fourth physical copy did not use native Next \($name)/\($i)")
        else . end) |
      if $span.period_index==null then
        require($release==null;"incidental or mismatched period armed release \($name)")
      else
        $span.events[-1] as $end |
        require($end.matched and $end.expected_token==16 and
          $end.expected_source==$addresses.home_value_end and
          [$span.period_index,$span.period_source]==[$end.index,$end.expected_source] and
          ($release==null or $release.index==$end.index+1) and
          ($policy!="entry" or $release==null) and
          ($release==null or $release.index==$span.release_index);
          "fourth release did not follow source period \($name)") |
        if $release==null then . else verify_eos($p;$release;$name) end
      end
    end
  end;

def verify_shadow_controls($without;$with;$name):
  reduce range(0;[($without|length),($with|length)]|min) as $i (.;
    $without[$i] as $base | $with[$i] as $test |
    $test.fourth_home.eos_release.index as $release |
    if $release==null then
      require($base.reply==$test.reply and $base.steps==$test.steps and
        $base.terminal==$test.terminal and $base.discarded==$test.discarded;
        "shadow without release changed a pass \($name)/\($i)")
    else
      require($base.reply[:$release]==$test.reply[:$release] and
        $base.steps[:$release]==$test.steps[:$release];
        "EOS control changed a pass ahead of its release \($name)/\($i)")
    end);

def counts($rows;$intent;$policy;$pass):
  [$rows[]|select(.intent==$intent)|.arms[correct_arm(.;$policy)][$pass]] as $p |
  [$p[]|select(.!=null)] as $reached |
  {attempted:($p|length), reached_writer:($reached|length),
   reached_third:([$reached[]|select(.third_exact)]|length),
   exact:([$reached[]|select(.exact)]|length),
   exact_given_third:([$reached[]|select(.third_exact and .exact)]|length),
   exact_given_authenticated_opening:([$reached[]|select(.exact and .fourth_event.gate.opener_matched==3)]|length),
   discarded:([$reached[]|select(.discarded)]|length),
   fourth_text:([$reached[]|select(.fourth_exact)]|length),
   fully_emitted_opening:([$reached[]|select(.fourth_event.gate.opener_matched==3)]|length),
   observed_source_period:([$reached[]|select(.fourth_event.span.period_index!=null)]|length),
   physical_source_period:([$reached[]|.fourth_event.span|select(.period_index!=null and .events[-1].source_matches)]|length),
   early_native_eos:([$reached[]|select(.fourth_event.span.stop=="native_eos")]|length),
   release_rows:([$reached[]|.fourth_event.eos_release|select(.!=null)|
     {placement:.status, won:.overlay_won, outcome:.lookup.outcome, token:.actual_token}]|
     group_by(.) | map(.[0]+{count:length})),
   original_addressed_third:([$reached[]|select(.third_address_exact)]|length),
   original_addressed_fourth:([$reached[]|select(.fourth_address_exact)]|length),
   first_wrong:([$reached[].first_wrong|select(.!=null)|del(.read)]
      | group_by(.) | map(.[0]+{count:length}))};

def summary($rows):
  reduce policies[] as $policy ({}; .[$policy]=
    (reduce ("first","retained") as $pass ({}; .[$pass]=
      {stop:counts($rows;"stop";$policy;$pass),
       continue:counts($rows;"continue";$policy;$pass),
       reached_pairs:([$rows|group_by(.pair)[]|
         select(all(.[];.arms[correct_arm(.;$policy)][$pass].third_exact))]|length),
       exact_pairs:([$rows|group_by(.pair)[]|
         select(all(.[];.arms[correct_arm(.;$policy)][$pass].exact))]|length)})));

only_document("reference";$gold) as $ref |
only_document("strict writer input";$dispatch) as $input |
only_document("home addresses";$spans) as $home_spans |
only_document("raw arms";$arms) as $raw |
only_document("historical baseline";$prior) as $old |
($ref|map(.id)|sort) as $ids |
require(($ids|length)==128 and $ids==($ids|unique) and
  ($input.rows|map(.id)|sort)==$ids and ($home_spans|map(.id)|sort)==$ids and
  all($ref|group_by(.pair)[];(map(.intent)|sort)==["continue","stop"]) and
  ($raw|keys)==([states[] as $s|policies[]|arm($s;.)]|sort) and
  ($old|keys)==(states|sort) and all($old[],$raw[];(map(.id)|sort)==$ids);
  "cohort or arm coverage differs") |
INDEX($input.rows[];.id) as $inputs | INDEX($home_spans[];.id) as $spans_by_id |
($raw|map_values(INDEX(.[];.id))) as $by_arm |
($old|map_values(INDEX(.[];.id))) as $by_old |
[$ref[] as $g | $g.id as $id | $inputs[$id] as $row | $spans_by_id[$id] as $span |
  require($row.home_entry_start==$span.home_entry_start and
    $span.home_entry_start>=$span.history_tokens and $row.prompt[$span.home_value_end]==16;
    "home address or terminal source period differs \($id)") |
  reduce states[] as $state (.; $by_arm[arm($state;"base")][$id] as $base |
    require(($base|without_fourth)==$by_old[$state][$id];
      "baseline differs from #4151 \($id)/\($state)") |
    verify_shadow_controls($base.baseline.passes;
      $by_arm[arm($state;"eos")][$id].baseline.passes;"\($id)/\($state)/eos") |
    verify_shadow_controls($by_arm[arm($state;"entry")][$id].baseline.passes;
      $by_arm[arm($state;"both")][$id].baseline.passes;"\($id)/\($state)/both")) |
  {id:$id, pair:$g.pair, intent:$g.intent, wording:$g.wording, gold:$g.gold,
   arms:(reduce ($by_arm|keys[]) as $name ({}; $by_arm[$name][$id] as $a |
     ($name|split("-")) as [$state,$policy] | $by_arm[arm($state;"base")][$id] as $base |
     require($a.prompt==$row.prompt;"native prompt differs \($id)/\($name)") |
     envelope($row.prompt;$a.baseline;"\($id)/\($name)") |
     reduce range(0; [($base.baseline.passes|length),($a.baseline.passes|length)]|min) as $i (.;
       pre_boundary($state;$base.baseline.passes[$i];$a.baseline.passes[$i];"\($id)/\($name)/\($i)")) |
     reduce range(0;$a.baseline.passes|length) as $i (.;
       verify_fourth($row;$span;$a.baseline.passes[$i];$policy;"\($id)/\($name)/\($i)")) |
     .[$name]={first:score($a.baseline.passes[0];$g;$row;$span),
               retained:score($a.baseline.passes[-1];$g;$row;$span)}))}] as $rows |
{attempted:($rows|length), summary:summary($rows), rows:$rows}
