#![cfg_attr(not(feature = "physical"), forbid(unsafe_code))]

#[path = "driver.rs"]
mod driver;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    driver::dispatch(&std::env::args().skip(1).collect::<Vec<_>>())
}
