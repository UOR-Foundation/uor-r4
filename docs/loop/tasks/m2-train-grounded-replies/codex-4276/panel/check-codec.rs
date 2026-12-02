//! Emit the full signed tokenizer vocabulary, framed by id and byte length.
//! Compile once against the predecessor and once against the bounded-buffer version.
use std::{
    env, fs,
    io::{self, Write},
};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = env::args_os().nth(1).ok_or("missing codec")?;
    let codec =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(path)?).ok_or("invalid codec")?;
    let mut out = io::BufWriter::new(io::stdout().lock());
    #[cfg(bounded)]
    let mut buffer = [0_u8; 4096];
    for id in 0..codec.vocab_size() as u32 {
        #[cfg(bounded)]
        let raw = {
            let length = codec.decode_token_into(id, &mut buffer).unwrap_or(0);
            &buffer[..length]
        };
        #[cfg(not(bounded))]
        let owned = codec.decode_bytes(&[id]);
        #[cfg(not(bounded))]
        let raw = owned.as_slice();
        out.write_all(&id.to_le_bytes())?;
        out.write_all(&(raw.len() as u32).to_le_bytes())?;
        out.write_all(raw)?;
    }
    out.flush()?;
    Ok(())
}
