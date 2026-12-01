#![cfg_attr(not(feature = "physical"), forbid(unsafe_code))]
#[allow(dead_code)]
mod stock {
    include!("../../../codex-4390/eval/src/main.rs");
    pub mod paired {
        include!("../../../codex-4396/client/src/driver.rs");
        include!("paired.rs");
        include!("score.rs");
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    stock::paired::run_paired()
}
