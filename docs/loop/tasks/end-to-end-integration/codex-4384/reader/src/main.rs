#![cfg_attr(not(feature = "cuda"), allow(dead_code))]

mod contract;
#[cfg(feature = "cuda")]
mod device;
mod finite;
mod probe;
#[cfg(feature = "cuda")]
mod score;

#[cfg(feature = "cuda")]
fn main() -> std::process::ExitCode {
    match score::dispatch() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "cuda"))]
fn main() -> std::process::ExitCode {
    eprintln!("source-rank finite and score require a build with --features cuda");
    std::process::ExitCode::FAILURE
}
