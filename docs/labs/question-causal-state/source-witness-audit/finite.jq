include "common";

def group_key: [.duplicate,.wrong_native_source,.later_miss];
def event: [.misses[]|select(.certificate!=null)] | only_document("scoped H+3 event";.);
def unresolved: [.misses[]|select(.resolution=="unresolved")|.index];
def fixture($rows):
  INDEX($rows[];.policy) as $p |
  ($p.off|group_key) as $k |
  $k[0] as $dup | $k[1] as $wrong_read | $k[2] as $later |
  ($p.off | event) as $off |
  ($p.verified | event) as $yes |
  ($p.absent | event) as $absent |
  ($p["wrong-address"] | event) as $wrong |
  $yes.certificate.expected_source as $address |
  $p.off.prompt[$address] as $token |
  require(($rows|length)==4 and ($p|keys)==["absent","off","verified","wrong-address"] and
    all($rows[]; . as $r | .fixture=="source_witness_native" and .prompt==$p.off.prompt and
      .steps==$p.off.steps and .discarded==((unresolved|length)>0) and
      ((event).certificate.policy==.policy) and
      ((event).index==13) and ((event).certificate.anchor_index==10) and
      ((event).certificate.expected_source==$address) and
      [.misses[]|del(.certificate,.resolution)]==[$p.off.misses[]|del(.certificate,.resolution)] and
      (.steps[3].action=="entry_latch" and .steps[3].attempt_source==$address and
        .steps[3].raw[21:23]==[$address,$token]) and
      (.steps[13].proposal_raw==.steps[13].raw));
    "fixture changed a native decision or did not bind a prior original source") |
  require($off.certificate.outcome=="policy_off" and
    $off.resolution=="unresolved" and $p.off.discarded and
    $absent.certificate.outcome=="absent_witness" and $absent.certificate.presented_source==null and
    $absent.certificate.presented_token==null and $p.absent.discarded and
    $absent.resolution=="unresolved" and $p["wrong-address"].discarded and $wrong.resolution=="unresolved";
    "native off/absence/wrong-address control resolved") |
  require(if $wrong_read then
      $yes.certificate.outcome=="wrong_source_address" and $yes.resolution=="unresolved" and
      $yes.certificate.presented_source!=$address and
      $yes.certificate.presented_token!=$token and
      $p.off.steps[13].raw[21:23]==[$yes.certificate.presented_source,$yes.certificate.presented_token]
    else
      $yes.certificate.outcome=="accepted" and $yes.resolution=="selected_job_source" and
      $p.off.steps[13].raw[21:23]==[$address,$token] and
      $yes.certificate.presented_source==$address and $yes.certificate.presented_token==$token
    end; "verified native source control is not discriminating") |
  require(if $dup then
      $wrong.certificate.outcome=="wrong_source_address" and $wrong.certificate.presented_source!=$address and
      $p.off.prompt[$wrong.certificate.presented_source]==$wrong.certificate.presented_token and
      $wrong.certificate.presented_token==$p.off.steps[13].raw[22] and
      $wrong.certificate.presented_source!=$p.off.steps[13].raw[21] and
      $wrong.certificate.presented_source!=null
    else $wrong.certificate.outcome=="no_alternate_address" and $wrong.certificate.presented_source==null
    end; "duplicate-token control was absent or did not use a distinct actual address") |
  require(if $later then
      ($p.verified|unresolved)==(($p.off|unresolved)-[13]) and
      any(($p.verified|unresolved)[]; .>13) and $p.verified.discarded
    else ($p.verified.discarded==$wrong_read)
    end; "later native unresolved misses were changed or did not preserve retry") |
  {flags:$k, original_source:$address,original_token:$token,
   checks:[$rows[]|{policy,discarded,certificate:(event|.certificate),unresolved:unresolved}]};

require(length==16 and (map(group_key)|unique)==
    [[false,false,false],[true,false,false],[true,false,true],[true,true,false]];
    "finite control coverage differs") |
group_by(group_key) | map(fixture(.))
