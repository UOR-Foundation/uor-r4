use serde_json::{json, Value};
use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, design] = args.as_slice() else {
        return Err("expected tokenizer and sealed design".into());
    };
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?).ok_or("tokenizer")?;
    let mut manifest: Vec<Value> = serde_json::from_slice(&fs::read(design)?)?;
    for row in &mut manifest {
        let text = row["text"].as_str().ok_or("missing reference")?;
        let mut ids = codec.encode(text);
        if ids.is_empty() || ids.contains(&1) || codec.decode(&ids) != text {
            return Err("invalid literal tokenization".into());
        }
        ids.push(1);
        if ids.len() > 48 { return Err("reference exceeds cap".into()); }
        row["expected"] = json!(ids);
    }
    println!("{}", serde_json::to_string(&manifest)?);
    Ok(())
}
