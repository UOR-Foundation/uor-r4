use std::{
    error::Error,
    fs,
    io::{self, Write},
};
use uor_r4_tokenizer::{
    ByteBpeTokenizer,
    dialogue::{DialogueProtocol, Message},
};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [tokenizer, mode] = args.as_slice() else {
        return Err("usage: cold-tokens TOKENIZER prefix|decode:ID".into());
    };
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    if mode == "prefix" {
        let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
        let bound = protocol.bind(&tok)?;
        let row = bound.encode_assistant_prefix(&[Message {
            role: "user",
            content: "Hello.",
        }]);
        if row.emitted_turns != 1
            || row.special_token_occurrences != 0
            || row.tokens.first() != Some(&0)
        {
            return Err("unexpected synthetic prompt encoding".into());
        }
        println!("{:?}", row.tokens);
    } else if let Some(id) = mode.strip_prefix("decode:") {
        let id: u32 = id.parse()?;
        if id == 0 || id as usize >= tok.vocab_size() {
            return Err("invalid opening token".into());
        }
        if id != 1 {
            io::stdout().lock().write_all(&tok.decode_bytes(&[id]))?;
        }
    } else {
        return Err("unrecognized token mode".into());
    }
    Ok(())
}
