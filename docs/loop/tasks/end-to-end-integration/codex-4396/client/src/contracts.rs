#![allow(dead_code)]
include!("../../../codex-4390/eval/src/main.rs");

#[path = "driver.rs"]
mod driver;

pub(super) fn dispatch() -> Result<()> {
    driver::dispatch(&std::env::args().skip(1).collect::<Vec<_>>())
}
