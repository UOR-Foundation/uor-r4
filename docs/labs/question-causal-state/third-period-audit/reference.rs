use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer_path, manifest_path] = args.as_slice() else {
        return Err("usage: third-period-reference TOKENIZER MANIFEST".into());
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
        let three = format!("{job}{home}{job}");
        let answer = match intent {
            "stop" => three.clone(),
            "continue" => format!("{three}{home}"),
            _ => return Err(format!("unknown intent for {id}").into()),
        };
        if row["answer"] != answer || row["first_sentence"] != job {
            return Err(format!("reference text differs for {id}").into());
        }
        let job = tokenizer.encode(&job);
        let home = tokenizer.encode(&home);
        let prefix = tokenizer.encode(&three);
        let mut gold = tokenizer.encode(&answer);
        let expected = if intent == "stop" {
            prefix.clone()
        } else {
            [prefix.as_slice(), home.as_slice()].concat()
        };
        if gold != expected
            || prefix != [job.as_slice(), home.as_slice(), job.as_slice()].concat()
            || prefix.last() != Some(&16)
            || gold.len() >= 48
            || gold.contains(&1)
        {
            return Err(format!("sentence or cap boundaries differ for {id}").into());
        }
        gold.push(1);
        references.push(json!({
            "id": id, "intent": intent, "pair": row["pair_id"], "wording": row["wording"],
            "gold": gold, "prefix": prefix, "home": home, "job": job,
        }));
    }
    serde_json::to_writer(std::io::stdout().lock(), &references)?;
    Ok(())
}
