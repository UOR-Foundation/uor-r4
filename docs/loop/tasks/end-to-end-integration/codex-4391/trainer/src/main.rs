//! Released 4391 native V4 paired opening contrast and frozen control.
#[cfg(feature = "cuda")]
mod device;
#[path = "../../../../written-state-count-model/codex-4389/audit/src/input.rs"]
mod input;
#[cfg(feature = "cuda")]
mod optimizer_witness;
mod train;

use serde_json::Value;
use std::{env, error::Error, path::PathBuf};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn run() -> Result<Value> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    match args.as_slice() {
        [command, parent, tape, roles, candidates, tokenizer] if command == "plan" => {
            Ok(train::prepare(parent, tape, roles, candidates, tokenizer)?.summary())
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
            finite,
            out,
            go,
            pin,
        ] if command == "train" => {
            let prepared = train::prepare(parent, tape, roles, candidates, tokenizer)?;
            train::fit(prepared, finite, out, go, pin)
        }
        _ => Err(concat!(
            "usage: v4-paired-opening-contrast-train plan PARENT TAPE ROLES CANDIDATES TOKENIZER\n",
            "       v4-paired-opening-contrast-train finite OUT GO GO_SHA (CUDA build)\n",
            "       v4-paired-opening-contrast-train train PARENT TAPE ROLES CANDIDATES TOKENIZER ",
            "FINITE_RECEIPT OUT GO GO_SHA (CUDA build)"
        )
        .into()),
    }
}

fn main() -> Result<()> {
    println!("{}", serde_json::to_string(&run()?)?);
    Ok(())
}
