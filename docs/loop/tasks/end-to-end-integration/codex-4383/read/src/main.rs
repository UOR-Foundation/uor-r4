#[cfg(any(feature = "cuda", test))]
mod protocol;
#[cfg(any(feature = "cuda", test))]
mod run;

#[cfg(feature = "cuda")]
fn main() -> std::process::ExitCode {
    match run::dispatch() {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

#[cfg(not(feature = "cuda"))]
fn main() -> std::process::ExitCode {
    eprintln!("Fit and score require a build with --features cuda");
    std::process::ExitCode::FAILURE
}
