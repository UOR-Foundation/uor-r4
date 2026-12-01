use std::{env, fs, path::PathBuf};

fn main() {
    // Reuse the ordinary panel's helpers and unchanged packet/grade modules.
    // The panel CLI entry point is the only section excluded.
    let panel = fs::canonicalize("../../../panel/src").expect("locate 4411 panel sources");
    for name in ["main.rs", "packet.rs", "grade.rs"] {
        println!("cargo:rerun-if-changed={}", panel.join(name).display());
    }
    let original = fs::read_to_string(panel.join("main.rs")).expect("read panel CLI source");
    let helpers = original
        .strip_prefix("mod grade;\nmod packet;\n")
        .and_then(|body| body.split_once("\nfn main() -> Result<()> {"))
        .expect("ordinary panel CLI structure changed")
        .0;
    let shared = format!(
        "#[path = {:?}] mod grade;\n{}",
        panel.join("grade.rs"),
        helpers
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").expect("Cargo output directory"));
    fs::write(out.join("panel-common.rs"), shared).expect("write shared panel helpers");
}
