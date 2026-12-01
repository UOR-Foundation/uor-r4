#![cfg_attr(not(feature = "physical"), forbid(unsafe_code))]

mod contracts;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    contracts::dispatch()
}
