#![cfg_attr(not(feature = "physical"), forbid(unsafe_code))]

mod subset;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    subset::dispatch(&std::env::args().skip(1).collect::<Vec<_>>())
}
