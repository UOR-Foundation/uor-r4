#![deny(unsafe_code)]

#[cfg(feature = "cuda")]
include!(concat!(env!("OUT_DIR"), "/backend-module.rs"));
#[cfg(feature = "cuda")]
mod intake;
#[cfg(feature = "cuda")]
mod stage;
#[cfg(feature = "cuda")]
mod store;
#[cfg(feature = "cuda")]
mod train;
#[cfg(feature = "cuda")]
mod witness;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "cuda")]
    {
        let args = std::env::args().skip(1).collect::<Vec<_>>();
        match args.as_slice() {
            [flag, intake] if flag == "--check-input" => {
                let pairs = intake::read(intake.as_ref())?;
                println!("{}", serde_json::json!({
                    "pairs":pairs.len(), "rows":pairs.len()*2, "labels":intake::LABELS,
                    "transitions":intake::TRANSITIONS, "first_pair":pairs[0].id, "last_pair":pairs[pairs.len()-1].id,
                }));
                Ok(())
            }
            [arm, parent, paired, intake, output] => {
                train::run(arm, parent.as_ref(), paired.as_ref(), intake.as_ref(), output.as_ref())
            }
            _ => Err("usage: matched-human-train zero|paired PARENT PAIRED_CUBIN INTAKE RUN_DIR | --check-input INTAKE".into()),
        }
    }
    #[cfg(not(feature = "cuda"))]
    Err("build with --features cuda for native paired training".into())
}
