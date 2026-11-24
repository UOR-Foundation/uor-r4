// Recompute the ordinary first-party reader output for perturbed finite fixtures.
use serde_json::{json, Value};
use std::{env, fs, io};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [artifact, packet] = args.as_slice() else { return Err("ARTIFACT PACKET".into()) };
    let model = IntegerDiscreteModel::from_bytes(&fs::read(artifact)?)?;
    let reader = model.question_reader().ok_or("missing reader")?;
    let mut packet: Value = serde_json::from_slice(&fs::read(packet)?)?;
    for row in packet["rows"].as_array_mut().ok_or("missing rows")? {
        let prompt: Vec<u32> = serde_json::from_value(row["prompt"].clone())?;
        let (reply, _, _) = reader.asked.reply_words(&reader.ladder, &prompt, 48);
        row["ordinary_reply"] = json!(reply);
    }
    serde_json::to_writer(io::stdout().lock(), &packet)?;
    Ok(())
}
