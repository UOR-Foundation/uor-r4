use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os()
        .nth(1)
        .ok_or("expected frozen tokenizer path")?;
    let bytes = fs::read(path)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes)
        .ok_or("invalid frozen ByteBPE tokenizer")?;
    println!("const TOKEN_PIECES: &[&[u8]] = &[");
    for id in 0..tokenizer.vocab_size() as u32 {
        println!("    &{:?},", tokenizer.decode_bytes(&[id]));
    }
    println!("];");
    Ok(())
}
