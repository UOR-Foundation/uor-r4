use super::*;
use serde_json::Value;

fn sealed(root: &Path, members: &[&str]) -> Result<(String, BTreeMap<String, String>)> {
    let ledger = fs::read(root.join("members.sha256"))?;
    let seal = digest(&ledger);
    require(
        fs::read(root.join("SEALED"))? == format!("{seal}\n").as_bytes(),
        "fit ledger differs from the seal",
    )?;
    let mut inventory = BTreeMap::new();
    for line in std::str::from_utf8(&ledger)?.lines() {
        let (sha, name) = line.split_once("  ").ok_or("invalid fit member ledger")?;
        require(
            valid_sha(sha) && members.contains(&name) && !inventory.contains_key(name),
            "unknown or duplicate fit member",
        )?;
        let mut file = File::open(root.join(name))?;
        let mut hasher = Sha256::new();
        std::io::copy(&mut file, &mut hasher)?;
        require(
            format!("{:x}", hasher.finalize()) == sha,
            &format!("fit member SHA-256 mismatch: {name}"),
        )?;
        inventory.insert(name.into(), sha.into());
    }
    require(inventory.len() == members.len(), "missing fit members")?;
    Ok((seal, inventory))
}

pub(super) fn verify(go: &Go) -> Result<()> {
    let complete_path = Path::new(&go.fit_complete.path);
    require(
        complete_path
            .file_name()
            .is_some_and(|name| name == "COMPLETE.json"),
        "expected a top-level fit COMPLETE.json",
    )?;
    let root = complete_path.parent().ok_or("missing fit directory")?;
    let (_, top) = sealed(
        root,
        &[
            "GO.json",
            "finite.json",
            "plan.json",
            "COMPLETE.json",
            "one/SEALED",
            "four/SEALED",
        ],
    )?;
    let complete: Value = serde_json::from_slice(&go.fit_complete.bytes()?)?;
    let dispatch: Value = serde_json::from_slice(&go.run_go.bytes()?)?;
    go.fit.bytes()?;
    require(
        top["COMPLETE.json"] == go.fit_complete.sha256
            && top["GO.json"] == go.run_go.sha256
            && complete["schema"] == "uor-r4.4402-train/1"
            && complete["go_sha256"] == go.run_go.sha256
            && complete["fit_sha256"] == go.fit.sha256
            && complete["finite_sha256"] == top["finite.json"]
            && complete["plan_sha256"] == top["plan.json"]
            && complete["inputs"]["checkpoint_sha256"] == FROZEN
            && complete["inputs"]["tokenizer_sha256"] == TOKENIZER
            && complete["gpu_uuid"] == go.gpu_uuid
            && dispatch["mode"] == "train"
            && dispatch["fit_sha256"] == go.fit.sha256
            && dispatch["gpu_uuid"] == go.gpu_uuid
            && dispatch["finite_sha256"] == complete["finite_sha256"]
            && dispatch["plan_sha256"] == complete["plan_sha256"]
            && dispatch["executable_sha256"] == complete["executable_sha256"]
            && dispatch["cubin_sha256"] == complete["cubin_sha256"]
            && complete["eos_shifts"]["one"] == 0
            && complete["eos_shifts"]["four"] == 2,
        "fit completion and admitted training release disagree",
    )?;
    for (arm, model) in [("one", "aligned1x"), ("four", "aligned4x")] {
        let arm_dir = root.join(arm);
        let (seal, members) = sealed(
            &arm_dir,
            &[
                "carry.i32le",
                "shift.i32le",
                "steps.jsonl",
                "model.uorbfy04",
                "optimizer.bin",
                "fit.json",
            ],
        )?;
        let checkpoint = &go.checkpoints[model];
        let mut arm_receipt: Value = serde_json::from_slice(&fs::read(arm_dir.join("fit.json"))?)?;
        arm_receipt["seal_sha256"] = seal.into();
        require(
            arm_receipt == complete["arms"][arm]
                && arm_receipt["arm"] == arm
                && arm_receipt["updates"] == 128
                && arm_receipt["checkpoint"] == format!("{arm}/model.uorbfy04")
                && arm_receipt["optimizer"] == format!("{arm}/optimizer.bin")
                && arm_receipt["optimizer_sha256"] == members["optimizer.bin"]
                && arm_receipt["checkpoint_sha256"] == checkpoint.sha256
                && members["model.uorbfy04"] == checkpoint.sha256
                && Path::new(&checkpoint.path) == arm_dir.join("model.uorbfy04"),
            &format!("{arm} checkpoint, ledger or receipt does not match its sealed fit"),
        )?;
    }
    Ok(())
}
