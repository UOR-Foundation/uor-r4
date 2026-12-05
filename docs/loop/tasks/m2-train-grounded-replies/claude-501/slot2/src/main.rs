//! claude-501 slot2. USAGE: slot2 gen <train|val> SEED BASES   (prints items.jsonl to stdout, sha256 to stderr)
mod data;
mod gen;
mod model;
mod rng;
mod stats;
fn main() {
    let a: Vec<String> = std::env::args().collect();
    match a.get(1).map(String::as_str) {
        Some("gen") => {
            let val = a[2] == "val";
            let items = gen::gen(a[3].parse().unwrap(), val, a[4].parse().unwrap());
            let b = gen::to_jsonl(&items);
            use sha2::{Digest, Sha256};
            eprintln!("sha256 {:x} items {} identities {}", Sha256::digest(&b), items.len(), gen::identity_hash());
            use std::io::Write;
            std::io::stdout().write_all(&b).unwrap();
        }
        _ => eprintln!("usage: slot2 gen <train|val> SEED BASES"),
    }
}
