use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer_path, manifest_path] = args.as_slice() else {
        return Err("usage: source-witness-reference TOKENIZER MANIFEST".into());
    };
    let tokenizer_bytes = fs::read(tokenizer_path)?;
    if format!("{:x}", Sha256::digest(&tokenizer_bytes))
        != "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    {
        return Err("tokenizer identity differs".into());
    }
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer_bytes)
        .ok_or("cannot load ByteBpe tokenizer")?;
    let manifest: Vec<Value> = serde_json::from_slice(&fs::read(manifest_path)?)?;
    let mut references = Vec::with_capacity(manifest.len());
    for row in manifest {
        let id = row["id"].as_str().ok_or("missing case id")?;
        let job_value = row["job_value"].as_str().ok_or("missing job value")?;
        let home_value = row["home_value"].as_str().ok_or("missing home value")?;
        let intent = row["intent"].as_str().ok_or("missing intent")?;
        let job = format!(" Your job is {job_value}.");
        let home = format!(" You live in {home_value}.");
        let two = format!("{job}{home}");
        let answer = match intent {
            "continue" => two.clone(),
            "near" | "away" => format!("{two}{job}"),
            _ => return Err(format!("unknown intent for {id}").into()),
        };
        if row["answer"] != answer {
            return Err(
                format!("reference text disagrees with the conversation intent for {id}").into(),
            );
        }
        let two = tokenizer.encode(&two);
        let job = tokenizer.encode(&job);
        let mut gold = tokenizer.encode(&answer);
        gold.push(1);
        references.push(json!({
            "id": id, "intent": intent, "pair": row["pair_id"], "wording": row["wording"],
            "gold": gold, "two": two, "job": job,
        }));
    }
    serde_json::to_writer(std::io::stdout().lock(), &references)?;
    Ok(())
}
