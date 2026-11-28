#![deny(unsafe_code)]

#[cfg(feature = "cuda")]
include!(concat!(env!("OUT_DIR"), "/backend-module.rs"));
#[cfg(feature = "cuda")]
mod finite;
#[cfg(feature = "cuda")]
mod stage;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cuda")]
    {
        let args: Vec<_> = std::env::args().skip(1).collect();
        match args.as_slice() {
            [mode, parent, paired_cubin, paired_sha] if mode == "finite" => {
                finite::run(parent.as_ref(), paired_cubin.as_ref(), paired_sha)
            }
            _ => Err(
                "usage: guarded-paired-opening-update finite PARENT PAIR_CUBIN PAIR_SHA256".into(),
            ),
        }
    }
    #[cfg(not(feature = "cuda"))]
    Err("build with --features cuda for finite GPU qualification".into())
}
