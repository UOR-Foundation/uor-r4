//! Verify the completed fit and propose a three-checkpoint cold-read release.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, error::Error, fs, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const PLAN: &str = "df32184510d38988817f965beb63b71b638a6c86f0e964b7d276a5cbaf11aabf";
const PARENT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const PROJECT: &str = "af9559633e4809d04fe2e9e1f3562c27608e9519a5b861ff296cc0ba2d52c070";
const ROSTER: &str = "8e3e9fdde924095de76bc0c825a5bd273ae4796267648d40b9153ad276b7f2dc";
const CHAT: &str = "67b0d5b04f3e789f30eb9fb6313a23f0631733d7f0c5d3c170d569d66f418005";
const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";

fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn check(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(message.into());
    }
    Ok(())
}
fn pinned(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    check(
        hash(&bytes) == expected,
        &format!("digest mismatch at {}", path.display()),
    )?;
    Ok(bytes)
}

// Authenticate a complete, exact member set before any file can inform the proposal.
fn inventory(root: &Path, names: &[&str]) -> Result<()> {
    let seal = fs::read_to_string(root.join("SEALED"))?;
    let raw = pinned(
        &root.join("members.sha256"),
        seal.strip_suffix('\n').ok_or("malformed seal")?,
    )?;
    let mut remaining: std::collections::BTreeSet<_> = names.iter().copied().collect();
    for line in std::str::from_utf8(&raw)?.lines() {
        let (digest, name) = line.split_once("  ").ok_or("malformed ledger")?;
        check(
            remaining.remove(name),
            "unexpected or duplicate inventory member",
        )?;
        pinned(&root.join(name), digest)?;
    }
    check(remaining.is_empty(), "incomplete inventory")
}

fn proposal(args: &[String]) -> Result<Value> {
    let [root, go_pin, fit_seal, project, physical, physical_pin, chat, cubin] = args else {
        return Err("FIT_ROOT TRAIN_GO_SHA RETURNED_FIT_SEAL_SHA PROJECTION COLD_BINARY BUILD_BINARY_SHA CHAT CUBIN".into());
    };
    let root = Path::new(root);
    pinned(&root.join("members.sha256"), fit_seal)?;
    inventory(
        root,
        &[
            "GO.json",
            "finite.json",
            "plan.json",
            "COMPLETE.json",
            "frozen/SEALED",
            "true/SEALED",
            "exchanged/SEALED",
        ],
    )?;
    let go: Value = serde_json::from_slice(&pinned(&root.join("GO.json"), go_pin)?)?;
    let finite_pin = go["finite_sha256"]
        .as_str()
        .ok_or("training release lacks physical prerequisite")?;
    let finite: Value = serde_json::from_slice(&pinned(&root.join("finite.json"), finite_pin)?)?;
    let plan: Value = serde_json::from_slice(&pinned(&root.join("plan.json"), PLAN)?)?;
    let fit: Value = serde_json::from_slice(&fs::read(root.join("COMPLETE.json"))?)?;
    check(
        go["mode"] == "train"
            && go["schema"] == "uor-r4.4395-go/1"
            && go["unit"] == 4395
            && go["lab"] == "codex"
            && go["compute_cap"] == "8.9"
            && go["plan_sha256"] == PLAN
            && fit["plan_sha256"] == PLAN
            && fit["schema"] == "uor-r4.4395-train/1"
            && finite["schema"] == "uor-r4.4395-finite/1"
            && fit["go_sha256"] == go_pin.as_str()
            && fit["finite_sha256"] == finite_pin
            && plan["inputs"]["checkpoint_sha256"] == PARENT
            && plan["inputs"]["roster_sha256"] == ROSTER
            && fit["inputs"] == plan["inputs"],
        "training inputs, instrument or complete receipt differ",
    )?;
    for key in [
        "gpu_uuid",
        "compute_cap",
        "fit_sha256",
        "cubin_sha256",
        "executable_sha256",
    ] {
        check(
            go[key].is_string() && fit[key] == go[key] && finite[key] == go[key],
            "physical release identities differ",
        )?;
    }
    let mut checkpoints = BTreeMap::new();
    for arm in ["frozen", "true", "exchanged"] {
        let dir = root.join(arm);
        let mut names = vec!["model.uorbfy04", "optimizer.bin", "steps.jsonl", "fit.json"];
        if arm != "frozen" {
            names.extend(["carry.i32le", "shift.i32le"])
        }
        inventory(&dir, &names)?;
        let mut record: Value = serde_json::from_slice(&fs::read(dir.join("fit.json"))?)?;
        record["seal_sha256"] = fs::read_to_string(dir.join("SEALED"))?.trim_end().into();
        check(
            record == fit["arms"][arm] && record["arm"] == arm,
            "arm record differs from completed fit",
        )?;
        let digest = record["checkpoint_sha256"]
            .as_str()
            .ok_or("arm checkpoint missing")?;
        pinned(&dir.join("model.uorbfy04"), digest)?;
        if arm == "frozen" {
            check(
                digest == PARENT && record["updates"] == 0,
                "frozen arm differs",
            )?;
        } else {
            check(
                record["updates"] == 128
                    && record["supervised_reply_ids"] == 6448
                    && record["eos_targets"] == 256
                    && record["causal_input_ids"] == 259152
                    && record["batch_schedule_sha256"] == plan["batch_schedule_sha256"][arm]
                    && record["target_histogram_u64le_sha256"]
                        == fit["arms"]["true"]["target_histogram_u64le_sha256"],
                "fit exposure or target schedule differs from registered plan",
            )?;
        }
        checkpoints.insert(arm, digest.to_owned());
    }
    let projection: Value = serde_json::from_slice(&pinned(Path::new(project), PROJECT)?)?;
    check(projection["roster_sha256"] == ROSTER, "wrong prompt roster")?;
    pinned(Path::new(physical), physical_pin)?;
    pinned(Path::new(chat), CHAT)?;
    pinned(Path::new(cubin), CUBIN)?;
    Ok(
        json!({"schema":"uor-r4.4390-eval-release/1","projection_sha256":PROJECT,"chat_sha256":CHAT,
        "physical_sha256":physical_pin,"cubin_sha256":CUBIN,"gpu_uuid":go["gpu_uuid"],"checkpoints":checkpoints}),
    )
}
fn main() -> Result<()> {
    println!("{}", proposal(&env::args().skip(1).collect::<Vec<_>>())?);
    Ok(())
}
