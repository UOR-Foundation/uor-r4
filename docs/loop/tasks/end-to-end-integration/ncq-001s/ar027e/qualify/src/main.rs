use uor_r4_native_vector::butterfly_relation_transport::RelationTransport;
fn main() {
 let mut t=RelationTransport::default();
 t.enable_cross_plane_coupling(1).unwrap();
 let x=[1234i32;64];
 assert_eq!(t.apply_head(&x,1),x);
 let v=std::array::from_fn(|i|if i/2%2==0 {1000} else {-1000});
 assert_eq!(t.apply_head(&v,1),v.map(|x|2*x));
 let mut perm=RelationTransport::default();
 perm.enable_cross_plane_coupling(7).unwrap();
 assert_eq!(perm.apply_head(&v,1),v.map(|x|2*x));
 let mut raw=[0i32;64];
 raw[0]=4000;raw[2]=-1500;raw[62]=1600;
 let mut upstream=[0i32;64]; upstream[0]=1000; upstream[2]=400;
 let mut theta=[0i64;32];
 let adj=t.backward_head(&raw,&upstream,1,&mut theta);
 let obj=|x:&[i32;64]| -> i64 {
     t.apply_head(x,1).iter().zip(upstream).map(|(&v,g)|i64::from(v)*i64::from(g)).sum()
 };
 let mut plus=raw;plus[0]+=32;
 let mut minus=raw;minus[0]-=32;
 assert_ne!(adj[0],0);
 assert_eq!((obj(&plus)-obj(&minus)).signum(),i64::from(adj[0]).signum());
 let mut disabled=RelationTransport::default();
 assert!(disabled.enable_cross_plane_coupling(0).is_err());
 disabled.enable_cross_plane_coupling(7).unwrap();
 assert!(disabled.enable_cross_plane_coupling(1).is_err());
 println!("AR027E_NATIVE_FORWARD_ADJOINT_QUALIFICATION=PASS");
}
