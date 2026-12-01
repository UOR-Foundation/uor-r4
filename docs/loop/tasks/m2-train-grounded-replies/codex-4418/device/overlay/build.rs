use std::{env, fs, path::PathBuf};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    if env::var_os("CARGO_FEATURE_CUDA").is_none() {
        return Ok(());
    }
    let objects = PathBuf::from("../../../../../../objects").canonicalize()?;
    for (name, binding, digest_binding) in [
        ("p4.sm_89.cubin", "P4_QUAL_CUBIN", None),
        (
            "source-writer.sm_89.cubin",
            "LEXICAL_CUBIN",
            Some("LEXICAL_CUBIN_SHA"),
        ),
        (
            "source_entry.sm_89.cubin",
            "SOURCE_ENTRY_CUBIN",
            Some("SOURCE_ENTRY_CUBIN_SHA"),
        ),
    ] {
        let path = objects.join(name);
        println!("cargo:rerun-if-changed={}", path.display());
        println!("cargo:rustc-env={binding}={}", path.display());
        if let Some(digest_binding) = digest_binding {
            let bytes = fs::read(&path)?;
            use sha2::{Digest, Sha256};
            println!(
                "cargo:rustc-env={digest_binding}={:x}",
                Sha256::digest(bytes)
            );
        }
    }
    let bfs = objects.join("lexical-bfs.bin");
    println!("cargo:rerun-if-changed={}", bfs.display());
    fs::copy(
        bfs,
        PathBuf::from(env::var("OUT_DIR")?).join("lexical-bfs.bin"),
    )?;
    Ok(())
}
