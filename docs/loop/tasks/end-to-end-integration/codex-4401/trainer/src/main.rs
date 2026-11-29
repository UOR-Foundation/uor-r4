//! Bounded native V4 full-reply fitting on released ordinary-token fit pairs.
#[cfg(feature = "cuda")]
#[allow(dead_code)]
#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod backend;
#[cfg(feature = "cuda")]
#[path = "../../../codex-4395/trainer/src/finite.rs"]
mod finite;
mod plan;
#[cfg(feature = "cuda")]
mod target;
#[cfg(feature = "cuda")]
mod train;

use serde_json::Value;
use std::{env, error::Error, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn run() -> Result<Value> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    match args.as_slice() {
        [command, parent, roster, roster_pin] if command == "plan" => {
            Ok(plan::prepare(parent, roster, roster_pin)?.summary())
        }
        #[cfg(feature = "cuda")]
        [command, parent, roster, roster_pin, out, go, pin] if command == "finite" => {
            let prepared = plan::prepare(parent, roster, roster_pin)?;
            train::finite(&prepared, out, go, pin)
        }
        #[cfg(feature = "cuda")]
        [command, parent, roster, roster_pin, finite, out, go, pin] if command == "train" => {
            let prepared = plan::prepare(parent, roster, roster_pin)?;
            train::fit(prepared, finite, out, go, pin)
        }
        _ => Err(concat!(
            "usage: v4-finality-train plan PARENT FIT_ROSTER FIT_ROSTER_SHA\n",
            "       v4-finality-train finite PARENT FIT_ROSTER FIT_ROSTER_SHA OUT GO GO_SHA (CUDA build)\n",
            "       v4-finality-train train PARENT FIT_ROSTER FIT_ROSTER_SHA ",
            "FINITE_RECEIPT OUT GO GO_SHA (CUDA build)"
        )
        .into()),
    }
}

fn main() -> Result<()> {
    println!("{}", serde_json::to_string(&run()?)?);
    Ok(())
}
