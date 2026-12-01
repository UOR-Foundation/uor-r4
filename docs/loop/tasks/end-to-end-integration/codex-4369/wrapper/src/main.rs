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
                finite::run(parent.as_ref(), paired_cubin.as_ref(), paired_sha, None)
            }
            [mode, parent, paired_cubin, paired_sha, output] if mode == "finite-export" => {
                finite::run(parent.as_ref(), paired_cubin.as_ref(), paired_sha, Some(output.as_ref()))
            }
            [mode, parent, output] if mode == "verify-export" => {
                finite::verify_export(parent.as_ref(), output.as_ref())
            }
            _ => Err("expected finite PARENT PAIR_CUBIN PAIR_SHA256, finite-export PARENT PAIR_CUBIN PAIR_SHA256 NEW_DIR, or verify-export PARENT DIR".into()),
        }
    }
    #[cfg(not(feature = "cuda"))]
    Err("build with --features cuda for finite GPU qualification".into())
}
