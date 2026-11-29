//! Bounded native V4 full-reply fitting on released QuAC TRAIN pairs.
#[cfg(feature = "cuda")]
#[allow(dead_code)]
#[path = "../../../antigravity-7/butterfly-v4/src/cuda_backend.rs"]
mod backend;
#[cfg(feature = "cuda")]
mod finite;
#[path = "../../../../written-state-count-model/codex-4389/audit/src/input.rs"]
mod input;
mod plan;
#[cfg(feature = "cuda")]
mod train;
#[cfg(feature = "cuda")]
#[path = "../../../codex-4402/trainer/weighting.rs"]
mod weighting;

use serde_json::Value;
use std::{env, error::Error, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn run() -> Result<Value> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    match args.as_slice() {
        [command, parent, tape, roles, candidates, tokenizer, roster] if command == "plan" => {
            Ok(plan::prepare(parent, tape, roles, candidates, tokenizer, roster)?.summary())
        }
        #[cfg(feature = "cuda")]
        [command, out, go, pin] if command == "finite-weighting" => weighting::finite(out, go, pin),
        [command, parent, tokenizer, roster, roster_pin] if command == "plan-weighting" => {
            Ok(plan::prepare_weighting(parent, tokenizer, roster, roster_pin)?.summary())
        }
        #[cfg(feature = "cuda")]
        [
            command,
            parent,
            tokenizer,
            roster,
            roster_pin,
            finite,
            out,
            go,
            pin,
        ] if command == "train-weighting" => {
            let prepared = plan::prepare_weighting(parent, tokenizer, roster, roster_pin)?;
            weighting::fit(prepared, finite, out, go, pin)
        }
        #[cfg(feature = "cuda")]
        [command, out, go, pin] if command == "finite" => train::finite(out, go, pin),
        #[cfg(feature = "cuda")]
        [
            command,
            parent,
            tape,
            roles,
            candidates,
            tokenizer,
            roster,
            finite,
            out,
            go,
            pin,
        ] if command == "train" => {
            let prepared = plan::prepare(parent, tape, roles, candidates, tokenizer, roster)?;
            train::fit(prepared, finite, out, go, pin)
        }
        _ => Err(concat!(
            "usage: v4-full-reply-train plan PARENT TAPE ROLES CANDIDATES TOKENIZER ROSTER\n",
            "       v4-full-reply-train finite OUT GO GO_SHA (CUDA build)\n",
            "       v4-full-reply-train train PARENT TAPE ROLES CANDIDATES TOKENIZER ROSTER ",
            "FINITE_RECEIPT OUT GO GO_SHA (CUDA build)\n",
            "       v4-full-reply-train plan-weighting PARENT TOKENIZER ROSTER ROSTER_SHA\n",
            "       v4-full-reply-train finite-weighting OUT GO GO_SHA (CUDA build)\n",
            "       v4-full-reply-train train-weighting PARENT TOKENIZER ROSTER ROSTER_SHA ",
            "FINITE_RECEIPT OUT GO GO_SHA (CUDA build)"
        )
        .into()),
    }
}

fn main() -> Result<()> {
    println!("{}", serde_json::to_string(&run()?)?);
    Ok(())
}
