use sha2::{Digest,Sha256};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model,ButterflyV4Prepared};
use uor_r4_native_vector::butterfly_kvread::{kv_top_k,kv_sparsemax};
#[cfg(feature="hook")]
#[path="/Users/casey.allard/uor-r4/.worktrees/codex-causal-latch/docs/loop/tasks/end-to-end-integration/codex-4432/latch/src/readout.rs"]
mod readout;
fn main()->Result<(),Box<dyn std::error::Error>>{
 let changed=std::env::args().nth(1).is_some();
 let raw=std::fs::read("/Users/casey.allard/uor-r4-ncq-inputs/kv-ptr.uorbfy04")?;
 let m=ButterflyV4Model::from_bytes(&raw)?;
 let p=ButterflyV4Prepared::from_model(&m)?;
 let mut s=p.new_session();
 let mut next=2;
 for (i,supplied) in [Some(2),Some(42),Some(128),Some(92),Some(42),Some(128),Some(81),Some(364),Some(22),Some(123),None,None,None,None,None,None,None,None].into_iter().enumerate(){
  let tok=supplied.unwrap_or(next);
  #[cfg(not(feature="hook"))]{next=p.step_greedy(tok,&mut s)?;}
  #[cfg(feature="hook")]{
   let (out,all)=readout::step(&p,tok,&mut s,|_,_,z|{
    if changed && !z.is_empty(){let slot=(i/3)%z.len();z[slot]=*z.iter().max().unwrap()+1_000_000;}
   })?;next=out;
   let top=kv_top_k(&all.effective);
   let c=s.kv_last.as_ref().unwrap();
   assert_eq!(c.picked,top.iter().map(|(e,_)|e+s.kv_mem.start).collect::<Vec<_>>());
   assert_eq!(c.z,top.iter().map(|(_,s)|*s).collect::<Vec<_>>());
   assert_eq!(c.p,kv_sparsemax(&c.z).0);
   if !changed{assert_eq!(all.effective,all.original);}
  }
  let c=s.kv_last.as_ref().unwrap();
  let state=format!("{:?}{:?}{:?}{:?}{:?}{:?}{:?}",s.carry,s.shift_hist,s.kv_mem,c,s.last_hidden_coarse_q15(),s.last_hidden_fine_q15(),(s.tokens_seen,next));
  println!("{i} {tok} {next} {:x}",Sha256::digest(state));
 }
 Ok(())
}
