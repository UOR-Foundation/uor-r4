#!/usr/bin/env python3
"""Independent S40 integer feedback/experimental gate audit; never reruns native model."""
import argparse,hashlib,json,math
from collections import Counter
from pathlib import Path
SEEDS=(40,41,42,43);MAGS=(0,1,4,16,256)
MODEL="672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e"
TOK="a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
def sha(path):return hashlib.sha256(Path(path).read_bytes()).hexdigest()
def trunc(n,d):return (abs(n)//d)*(1 if n>=0 else -1)
def main():
 p=argparse.ArgumentParser()
 for field in ("receipt","model","tokenizer","summary"):p.add_argument(field)
 a=p.parse_args()
 rows=[json.loads(t) for t in Path(a.receipt).read_text().splitlines() if t.strip()]
 assert rows and rows[0]["stage"]=="inputs"
 inp=rows[0]
 assert inp["schema"]=="ncq001s40/integer-error-feedback/1"
 assert inp["model_sha256"]==sha(a.model)==MODEL
 assert inp["tokenizer_sha256"]==sha(a.tokenizer)==TOK
 assert not inp["sealed_s21_test_opened"] and not inp["semantic_source_oracle"]
 assert inp["original_serving_forward_unchanged"]
 assert tuple(inp["registered_seeds"])==SEEDS and tuple(inp["registered_magnitudes"])==MAGS
 assert (inp["micro_steps"],inp["fitting_steps"],inp["fitting_examples"])==(32,8,16)
 assert (inp["lr_q8"],inp["wd_shift"],inp["eps"])==(512,20,16)
 assert (inp["first_moment_scale"],inp["second_moment_scale"],inp["weight_step_residual_scale"])==(256,256,256)
 counts=Counter(x["stage"] for x in rows)
 assert counts["inputs"]==1 and counts["micro_zero"]==256 and counts["micro"]==2560
 assert counts["micro_gate"]==counts["fit_gate"]==counts["ntp_gate"]==1
 zero={(x["seed"],x["arm"],x["step"]):x["wq_first_shear"] for x in rows if x["stage"]=="micro_zero"}
 assert set(zero)=={(seed,arm,st) for seed in SEEDS for arm in ("legacy","feedback") for st in range(1,33)}
 data={}
 for x in rows:
  if x["stage"]!="micro":continue
  key=(x["seed"],x["arm"],x["magnitude"],x["sign"],x["step"])
  assert key not in data
  data[key]=x
 assert set(data)=={(sd,arm,g,sgn,st) for sd in SEEDS for arm in ("legacy","feedback") for g in MAGS for sgn in (-1,1) for st in range(1,33)}
 for seed in SEEDS:
  for arm in ("legacy","feedback"):
   for mag in MAGS:
    for sign in (-1,1):
     m=v=rem=0
     for step in range(1,33):
      x=data[(seed,arm,mag,sign,step)]
      g=mag*sign
      if step>1:assert x["before"]==data[(seed,arm,mag,sign,step-1)]["after"]
      assert x["zero_after"]==zero[(seed,arm,step)]
      assert x["net_vs_zero"]==x["after"]-x["zero_after"]
      if arm=="feedback":
       m=trunc(7*m+256*g,8)
       v=(63*v+256*g*g)//64
       assert int(x["first_moment"])==m,(seed,mag,sign,step,m,x["first_moment"])
       assert int(x["second_moment"])==v
       # Actual full native feedback WQ first shear is Q15 and receives decay.
       denom=16*math.isqrt(v)+256*16
       gradstep=max(-2048,min(2048,trunc(m*512,denom)))
       raw_wd=x["before"]*512
       wd=trunc(raw_wd,1<<20)
       total=gradstep+wd+rem
       integer_delta=trunc(total,256)
       expected=max(-32767,min(32767,x["before"]-integer_delta))
       assert x["after"]==expected,(seed,mag,sign,step,expected,x["after"])
       newrem=total-256*integer_delta
       rem=newrem if expected==x["before"]-integer_delta else 0
       # Harness exposes last *nonzero-gradient* feedback coordinate; for
       # g=0 it reports None/zero although the full zero-gradient optimizer
       # may still carry its legitimate weight-decay remainder internally.
       if mag==0:
        assert x["step_residual"]==0
       else:
        assert x["step_residual"]==rem,(seed,mag,sign,step,rem,x["step_residual"])
       assert abs(rem)<256
      else:
       m=trunc(7*m+g,8)
       v=(63*v+g*g)//64
       assert int(x["first_moment"])==m
       assert int(x["second_moment"])==v
       assert x["step_residual"]==0
      if mag==0:assert x["net_vs_zero"]==0
 # Explicitly verify feedback zero-gradient trajectory is the Q8 decay remainder.
 for seed in SEEDS:
  w=9144;residual=0
  for step in range(1,33):
   wd=trunc(w*512,1<<20)
   total=wd+residual
   q=trunc(total,256)
   residual=total-256*q
   w-=q
   assert zero[(seed,"feedback",step)]==w
 get=lambda sd,arm,mag,sgn:data[(sd,arm,mag,sgn,32)]["net_vs_zero"]
 zero_ok=all(get(sd,arm,0,sign)==0 for sd in SEEDS for arm in ("legacy","feedback") for sign in (-1,1))
 small=0;allmag=0
 for sd in SEEDS:
  plus=get(sd,"feedback",4,1);minus=get(sd,"feedback",4,-1)
  small+=int(plus<0 and minus>0 and abs(plus+minus)<=2)
  allmag+=int(all(get(sd,"feedback",mag,1)<0 and get(sd,"feedback",mag,-1)>0
       and abs(get(sd,"feedback",mag,1)+get(sd,"feedback",mag,-1))<=2 for mag in (4,16,256)))
 micro=[x for x in rows if x["stage"]=="micro_gate"][0]
 assert (micro["no_zero_drift"],micro["small_gradient_signed_symmetric_seeds"],micro["all_magnitudes_signed_symmetric_seeds"],micro["pass"])==(zero_ok,small,allmag,zero_ok and small>=3 and allmag>=3)
 fit=[x for x in rows if x["stage"]=="fit"]
 fit_gate=[x for x in rows if x["stage"]=="fit_gate"][0]
 ntp_gate=[x for x in rows if x["stage"]=="ntp_gate"][0]
 fit_result={}
 if micro["pass"]:
  assert fit_gate["performed"] and counts["fit"]==4*3*8
  assert {(x["seed"],x["arm"],x["step"]) for x in fit}=={(sd,arm,st) for sd in SEEDS for arm in ("legacy","feedback","zero") for st in range(1,9)}
  for sd in SEEDS:
   for arm in ("legacy","feedback","zero"):
    z=sorted((x for x in fit if x["seed"]==sd and x["arm"]==arm),key=lambda x:x["step"])
    assert all(x["examples"]==16 for x in z)
    assert all(len(x["geometry_before"])==len(x["geometry_after"])==64 for x in z)
    assert all((x["wq_nonzero"]==0 if arm=="zero" else x["wq_nonzero"]>0) for x in z)
    assert all(int(x["before_loss_squared"])==int(z[i-1]["after_loss_squared"]) for i,x in enumerate(z) if i)
    assert int(z[0]["before_loss_squared"])==int(z[0]["initial_loss_squared"])
    fit_result[(sd,arm)]=int(z[-1]["after_loss_squared"])
  bz=sum(fit_result[(sd,"feedback")]<fit_result[(sd,"zero")] for sd in SEEDS)
  bl=sum(fit_result[(sd,"feedback")]<=fit_result[(sd,"legacy")] for sd in SEEDS)
  fsum=sum(fit_result[(sd,"feedback")] for sd in SEEDS)
  lsum=sum(fit_result[(sd,"legacy")] for sd in SEEDS)
  passed=bz==4 and bl>=3 and fsum<=lsum
  assert (fit_gate["feedback_better_than_zero_count"],fit_gate["feedback_noninferior_legacy_count"],fit_gate["feedback_aggregate_squared_loss"],fit_gate["legacy_aggregate_squared_loss"],fit_gate["pass"])==(bz,bl,str(fsum),str(lsum),passed)
  assert (ntp_gate["performed"],ntp_gate["pass"])==(micro["pass"] and passed,micro["pass"] and passed)
 else:
  assert counts["fit"]==0 and not fit_gate["performed"] and not fit_gate["pass"]
  assert not ntp_gate["performed"] and not ntp_gate["pass"]
 if ntp_gate["performed"]:
  assert counts["ntp"]==24 and counts["ntp_replay"]==384
  for arm in ("legacy","feedback","zero"):
   for st in range(1,9):
    r=[x for x in rows if x["stage"]=="ntp" and x["arm"]==arm and x["step"]==st]
    assert len(r)==1 and r[0]["supervised_tokens"]==(0 if arm=="zero" else 2)
    assert len([x for x in rows if x["stage"]=="ntp_replay" and x["arm"]==arm and x["step"]==st])==16
 else:assert counts["ntp"]==counts["ntp_replay"]==0
 # Feedback is deterministic and ignores the legacy stochastic step_seed.
 # The four nominal seed runs therefore need NOT be independent candidate
 # optimizer trials; report unique trajectories rather than exaggerating them.
 feedback_trajectories={
   tuple((mg,sgn,st,data[(sd,"feedback",mg,sgn,st)]["after"],
          data[(sd,"feedback",mg,sgn,st)]["step_residual"])
         for mg in MAGS for sgn in (-1,1) for st in range(1,33))
   for sd in SEEDS
 }
 distinct_feedback_trajectories=len(feedback_trajectories)
 out={
  "schema":"ncq001s40/independent-audit/1","receipt_sha256":sha(a.receipt),
  "receipt_rows":len(rows),"stage_counts":dict(counts),
  "input_sha256_verified":True,"source_oracle_used":False,
  "all_feedback_integer_moments_and_delta_remainders_rederived":True,
  "micro_gate":micro,"fit_gate":fit_gate,"ntp_gate":ntp_gate,
  "distinct_feedback_micro_trajectories_across_four_seeds":distinct_feedback_trajectories,
  "four_feedback_seeds_are_independent_stochastic_trials":False,
  "fit_final_loss_by_seed_and_arm":{str(seed):{arm:fit_result[(seed,arm)] for arm in ("legacy","feedback","zero")} for seed in SEEDS} if fit_result else {},
  "independent_native_operator_backward_proof":False,
  "semantic_generalization_qualified":False
 }
 Path(a.summary).write_text(json.dumps(out,indent=2,sort_keys=True)+"\n")
 print(json.dumps(out,indent=2,sort_keys=True))
if __name__=="__main__":main()
