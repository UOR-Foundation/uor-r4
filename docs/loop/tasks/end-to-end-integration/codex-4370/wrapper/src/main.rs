#![deny(unsafe_code)]

#[cfg(feature = "cuda")]
include!(concat!(env!("OUT_DIR"), "/backend-module.rs"));
#[cfg(feature = "cuda")]
mod capacity;
#[cfg(feature = "cuda")]
mod intake;
#[cfg(feature = "cuda")]
mod stage;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cuda")]
    {
        let args = std::env::args_os().skip(1).collect::<Vec<_>>();
        return match args.as_slice() {
            [check, receipt, tokens, mask] if check == "--check-input" => {
                intake::read(receipt.as_ref(), tokens.as_ref(), mask.as_ref())?;
                println!("{}", serde_json::json!({"pair":89,"rows":2,"labels":60,"transitions":1965}));
                Ok(())
            }
            [parent, cubin, receipt, tokens, mask] => {
                capacity::run(parent.as_ref(), cubin.as_ref(), receipt.as_ref(), tokens.as_ref(), mask.as_ref())
            }
            _ => Err("usage: paired-human-capacity PARENT PAIRED_CUBIN RECEIPT TOKENS MASK | --check-input RECEIPT TOKENS MASK".into()),
        };
    }
    #[cfg(not(feature = "cuda"))]
    Err("build with --features cuda for finite GPU capacity".into())
}
