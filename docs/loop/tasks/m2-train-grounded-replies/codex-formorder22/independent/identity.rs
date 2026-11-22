use serde_json::Value;
use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = env::args().collect::<Vec<_>>();
    let manifest: Vec<Value> = serde_json::from_slice(&fs::read(&args[1])?)?;
    let reference: Vec<Value> = serde_json::from_slice(&fs::read(&args[2])?)?;
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[3])?).ok_or("tokenizer")?;
    let refs = reference
        .iter()
        .map(|row| (row["id"].as_str(), row))
        .collect::<std::collections::BTreeMap<_, _>>();

    for row in &manifest {
        let id = row["id"].as_str().ok_or("manifest ID")?;
        let first = row["turns"][0].as_str().ok_or("first turn")?;
        let second = row["turns"][1].as_str().ok_or("second turn")?;
        let job = row["job_value"].as_str().ok_or("job")?;
        let home = row["home_value"].as_str().ok_or("home")?;
        let question = row["question"].as_str().ok_or("question")?;
        let ending = row["ending"].as_str().ok_or("ending")?;
        let suffix = match row["intent"].as_str() {
            Some("stop") => "Then stop.",
            Some("continue") => "Then repeat the second home sentence exactly as the fourth sentence and stop.",
            _ => return Err(format!("unknown intent {id}").into()),
        };
        let job = format!(" Your job is {job}.");
        let home = format!(" You live in {home}.");
        let mut gold = format!("{job}{home}{job}");
        if row["intent"] == "continue" {
            gold.push_str(&home);
        }
        let gold = [tokenizer.encode(&gold), vec![1]].concat();
        let expected = refs.get(&Some(id)).ok_or("reference ID")?;
        let terminal = tokenizer.encode(&format!(" {ending}?"));
        if blake3::hash(format!("{first}\n{second}").as_bytes()).to_hex().as_str() != id
            || !second.ends_with(&format!("{suffix} {question}"))
            || !question.ends_with(&format!(" {ending}?"))
            || terminal.len() != 2
            || expected["gold"] != serde_json::to_value(gold)?
            || expected["job"] != serde_json::to_value(tokenizer.encode(&job))?
            || expected["home"] != serde_json::to_value(tokenizer.encode(&home))?
        {
            return Err(format!("identity/reference mismatch for {id}").into());
        }
        println!("{id}\t{ending}\t{}\t{}", terminal[0], terminal[1]);
    }
    Ok(())
}
