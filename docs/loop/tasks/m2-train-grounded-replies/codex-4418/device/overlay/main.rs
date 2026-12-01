use std::error::Error;

pub type Result<T> = std::result::Result<T, Box<dyn Error>>;
fn fail(message: impl Into<String>) -> Box<dyn Error> {
    message.into().into()
}

#[cfg(feature = "cuda")]
mod cuda_driver;
#[cfg(feature = "cuda")]
#[allow(dead_code)]
mod device;
#[cfg(feature = "cuda")]
mod p4_cuda;
#[cfg(feature = "cuda")]
#[allow(dead_code)]
mod source_device;
#[cfg(feature = "cuda")]
mod writer_cold;
#[cfg(feature = "cuda")]
mod writer_finite;
mod writer_packet;
#[cfg(feature = "cuda")]
mod writer_trial;

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        #[cfg(feature = "cuda")]
        [cmd, go, go_sha, fit, fit_sha] if cmd == "released-writer-fit" => {
            writer_trial::released_fit(go, go_sha, fit, fit_sha)
        }
        #[cfg(feature = "cuda")]
        [cmd, go, go_sha, fit, fit_sha] if cmd == "preflight-writer-fit" => {
            writer_trial::preflight_fit(go, go_sha, fit, fit_sha)
        }
        #[cfg(feature = "cuda")]
        [cmd, go, go_sha, fit, fit_sha] if cmd == "released-writer-cold" => {
            writer_cold::released_cold(go, go_sha, fit, fit_sha)
        }
        #[cfg(feature = "cuda")]
        [cmd, go, go_sha, fit, fit_sha] if cmd == "released-writer-finite" => {
            writer_finite::released_finite(go, go_sha, fit, fit_sha)
        }
        _ => Err(fail(
            "expected released-writer-finite, released-writer-fit or released-writer-cold, then GO SHA NONAUTHOR-FIT SHA",
        )),
    }
}
