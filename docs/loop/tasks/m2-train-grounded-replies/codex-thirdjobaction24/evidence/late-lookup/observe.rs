use serde::Deserialize;
use serde_json::json;
use std::{env, error::Error, fs};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Query {
    key: String,
    prefix: Vec<u32>,
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args().collect();
    let [_, artifact, packet] = args.as_slice() else {
        return Err("usage: late-ladder-observer D11 QUERIES".into());
    };
    let model = IntegerDiscreteModel::from_bytes(&fs::read(artifact)?)?;
    if model.artifact_sha256() != "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302"
        || model.question_reader_sha256()
            != Some("9db7e8348bb0bdadee7502a35716d39dacb8e9c25e57f76338fe3fea91e1227b")
    {
        return Err("unexpected frozen D11 or embedded reader".into());
    }
    let reader = model.question_reader().ok_or("missing reader")?;
    let queries: Vec<Query> = serde_json::from_slice(&fs::read(packet)?)?;
    let mut observations = Vec::with_capacity(queries.len());
    for query in queries {
        if query.prefix.iter().any(|&token| token >= reader.vocabulary) {
            return Err("prefix token outside reader vocabulary".into());
        }
        observations.push(json!({
            "key": query.key,
            "ladder": reader.asked.observe_ladder_prefix(&reader.ladder, &query.prefix),
        }));
    }
    println!("{}", serde_json::to_string(&observations)?);
    Ok(())
}
