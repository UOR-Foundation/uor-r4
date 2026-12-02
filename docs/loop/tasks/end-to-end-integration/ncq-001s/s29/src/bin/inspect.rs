use std::fs;
use uor_r4_tokenizer::ByteBpeTokenizer;
fn main(){let t=ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(std::env::args().nth(1).unwrap()).unwrap()).unwrap();for s in [" carried"," carry"," the"," arrow"," balloon"," What did","?",".","Adela carried the arrow."," What did Adela carry?"]{println!("{s:?}: {:?}",t.encode(s));}}
