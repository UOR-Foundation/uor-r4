use sha2::{Digest, Sha256};
use std::{fs, path::PathBuf, process::Command};

fn main() {
    // The original record fingerprints a subset of native files. Bind the full compiled
    // native and tokenizer crates as well, including their manifests and build inputs.
    let root = PathBuf::from("../../../../../..").canonicalize().unwrap();
    let pin = "1e9e1503a119746708667c462ccb665b11a4f3cc";
    let original = "docs/loop/tasks/end-to-end-integration/ncq-001s/s22";
    let mut legacy = Sha256::new();
    let native = root.join("crates/uor-r4-native-vector/src");
    for path in [
        "src/main.rs",
        "src/grade.rs",
        "src/train.rs",
        "src/replay.rs",
        "src/roster.rs",
        "Cargo.toml",
        "Cargo.lock",
    ]
    .map(|p| root.join(original).join(p))
    .into_iter()
    .chain(
        [
            "source_credit.rs",
            "butterfly_rotor_v4.rs",
            "butterfly_kvread.rs",
            "butterfly_rotor.rs",
        ]
        .map(|p| native.join(p)),
    ) {
        let bytes = fs::read(path).unwrap();
        legacy.update((bytes.len() as u64).to_le_bytes());
        legacy.update(bytes);
    }
    let digest = format!("{:x}", legacy.finalize());
    assert_eq!(
        digest,
        "d0b950dedb4906bfc34f4514e088b866ca712ddc20452a9430540cf75dba72ed"
    );
    println!("cargo:rustc-env=S22_ORIGINAL_SOURCE_SHA={digest}");
    let paths = [
        "crates/uor-r4-native-vector".into(),
        "crates/uor-r4-tokenizer".into(),
        format!("{original}/src"),
        format!("{original}/Cargo.toml"),
        format!("{original}/Cargo.lock"),
    ];
    for p in &paths {
        println!("cargo:rerun-if-changed={}", root.join(p).display());
    }
    let status = Command::new("git")
        .current_dir(&root)
        .args(["diff", "--quiet", "--no-ext-diff", pin, "--"])
        .args(&paths)
        .status()
        .unwrap();
    assert!(
        status.success(),
        "original S22 sources or full native/tokenizer crates differ from registered source"
    );
    let unexpected = Command::new("git")
        .current_dir(root)
        .args(["ls-files", "--others", "--exclude-standard", "--"])
        .args(paths)
        .output()
        .unwrap();
    assert!(
        unexpected.status.success() && unexpected.stdout.is_empty(),
        "unregistered input under pinned source roots"
    );
}
