def symbols:
  reduce .[] as $s ({seq:[],last:null};
    if $s.source==null then .seq+=[$s.emitted]
    elif (.last==null or $s.source!=.last+1) then .seq+=[4096] else . end | .last=$s.source) | .seq;
# Exact base-8192 accumulation in four base-2^32 limbs per eight symbols.
def pack:
  reduce .[] as $s ([0,0,0,1]; . as $w |
    [range(0;4) as $i |
     (($w[$i]%524288)*8192 + (if $i==3 then $s else ($w[$i+1]/524288|floor) end))]);
def address: .[-16:] | (.[0:8]|pack)+(.[8:16]|pack);
# A second lookup, when present, must use physical provenance for every
# emitted token. This makes leakage of the one-decision key falsifiable.
all(.[]; all(.baseline.passes[];
  . as $p | .post_job as $q |
  if $q==null then true else
    ($p.steps[:$q.index]|symbols|address)==$q.global_history and
    ($p.steps[$q.index+1]==null or
     ($p.steps[:$q.index+1]|symbols|address)==$p.steps[$q.index+1].proposal_raw[6:14])
  end))
