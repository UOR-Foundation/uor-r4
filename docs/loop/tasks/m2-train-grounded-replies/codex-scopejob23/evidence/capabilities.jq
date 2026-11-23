def hist:group_by(.)|map({values:.[0],n:length});
def keys_for($a):if $a=="scope" then [true,false] elif $a=="job" then [false,true] elif $a=="both" then [true,true] else [false,false] end;
. as $rows|[("baseline","scope","job","both") as $a|
 [ .[] as $r|$r.arms[$a][] as $p|$p.pending.reader_inference as $reader|
 {id:$r.id,location:$r.location,scope:$r.scope_wording,job:$r.job_wording,
 features:[($reader.scope_evidence!=null),($reader.job_reference_evidence!=null)],right:($reader.bit==$r.owed),
 status:$reader.status,scope_status:$reader.scope_evidence.status,reference_status:$reader.job_reference_evidence.status}] as $out|
 {arm:$a,shape:($out|map(.features)|hist),expected_shape:keys_for($a),
  receipts:($out|map([.location,.scope,.job,.status,.scope_status,.reference_status,.right])|hist)}]
