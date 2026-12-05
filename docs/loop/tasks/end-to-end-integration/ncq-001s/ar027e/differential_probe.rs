// Fixed-degree integer ring differential, research-only. No source labels.
fn transform(x: &[i32;64], stride: usize, shift: u32) -> [i32;64] {
    std::array::from_fn(|i| {
        let p=i/2; let j=i%2;
        let a=i64::from(x[i]);
        let b=i64::from(x[2*((p+stride)%32)+j]);
        let c=i64::from(x[2*((p+32-stride)%32)+j]);
        (a+((2*a-b-c)>>shift)).clamp(-(1<<22),1<<22) as i32
    })
}
#[test] fn constant_mode_preserved() {
    assert_eq!(transform(&[1234;64],1,2),[1234;64]);
}
#[test] fn differential_mode_amplified() {
    let x=std::array::from_fn(|i| if i/2%2==0 {1000} else {-1000});
    assert_eq!(transform(&x,1,2),x.map(|v|2*v));
}
#[test] fn bounded() {
    let x=std::array::from_fn(|i| if i/2%2==0 {1<<22} else {-(1<<22)});
    assert_eq!(transform(&x,1,2),x);
}
