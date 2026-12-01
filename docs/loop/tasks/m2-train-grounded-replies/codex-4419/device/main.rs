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
#[allow(dead_code)]
mod source_device;
mod writer_cold;
#[allow(dead_code)]
mod writer_packet;
#[allow(dead_code)]
mod writer_trial;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [cmd, go, go_sha] if cmd == "preflight-crossed-cold" => {
            writer_cold::preflight(go, go_sha)
        }
        [cmd, go, go_sha, fit, fit_sha] if cmd == "released-crossed-cold" => {
            writer_cold::released_cold(go, go_sha, fit, fit_sha)
        }
        _ => Err(fail(
            "expected preflight-crossed-cold GO SHA or released-crossed-cold GO SHA NONAUTHOR-FIT SHA",
        )),
    }
}
