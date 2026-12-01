use std::error::Error;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn fail(message: impl Into<String>) -> Box<dyn Error> {
    message.into().into()
}

#[allow(dead_code)]
mod cuda_driver;
#[allow(dead_code)]
mod device;
#[allow(dead_code)]
mod p4_cuda;
mod prior_export;
#[allow(dead_code)]
mod source_device;
#[allow(dead_code)]
mod writer_packet;
#[allow(dead_code)]
mod writer_trial;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, go, sha] if cmd == "preflight" => prior_export::preflight(go, sha),
        [cmd, go, sha, fit, fit_sha] if cmd == "released-export" => {
            prior_export::run(go, sha, fit, fit_sha)
        }
        _ => Err(fail(
            "expected preflight GO SHA or released-export GO SHA NONAUTHOR-FIT SHA",
        )),
    }
}
