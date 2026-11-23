def n(f):map(select(f))|length;
map(select(.cohort=="bound"))|group_by([.outcome,.read,.applied])|
map({outcome:.[0].outcome,consumed:.[0].read,applied:.[0].applied,rows:length,exact:n(.exact),
 gate_errors:n(.wrong!=null and .wrong[0]==.gate),earlier:n(.wrong!=null and .wrong[0]<.gate),
 later:n(.wrong!=null and .wrong[0]>.gate),
 errors:(map(select(.wrong!=null))|group_by([(.wrong[0]-.gate),.wrong[1],.wrong[2],.terminal])|
 map({gate_relative_offset:(.[0].wrong[0]-.[0].gate),expected:.[0].wrong[1],emitted:.[0].wrong[2],
 termination:.[0].terminal,n:length}))})
