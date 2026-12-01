use super::*;
use serde::Serialize;
use std::path::PathBuf;

const OBSERVER: &str = "169e40d4b6389c89b6976701ed57c213b79119747931d31f1245eb16624df071";
const FINITE_DRIVER: &str = "f62d025ed05c934b3eb8394dcab42b11caf497dca341f032e3632086c48a8c53";
const WICK_RUNS: &str = "/mnt/plexpool/uor-r4-corpus/runs";
const LIVE: &str = "real-wick-device";
const TEST: &str = "SYNTHETIC-HOST-ONLY";

#[derive(Clone, Deserialize, Serialize, PartialEq, Debug)]
#[serde(deny_unknown_fields)]
pub struct FilePin {
    pub path: String,
    pub sha256: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Go {
    schema: String,
    scope: String,
    decision: String,
    issued_by: String,
    fitter_author: String,
    pub binary: FilePin,
    pub host_verifier: FilePin,
    pub launcher: FilePin,
    pub sources: FilePin,
    pub finite: FilePin,
    pub parent: FilePin,
    pub packet_members: FilePin,
    pub candidates: FilePin,
    pub tokenizer: FilePin,
    stock_cubin: String,
    omission_cubin: String,
    device: String,
    optimizer: String,
    sweeps: usize,
    plans: [String; 4],
    pub out: String,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Fit {
    schema: String,
    scope: String,
    disposition: String,
    reviewer: String,
    go: FilePin,
    binary: FilePin,
    host_verifier: FilePin,
    sources: FilePin,
    finite: FilePin,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Physical {
    schema: String,
    scope: String,
    exit_code: u32,
    command: String,
    device: String,
    sm: [u8; 2],
    stdout: FilePin,
    driver: FilePin,
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Finite {
    schema: String,
    device: String,
    lane_lengths: [u32; 4],
    stride: usize,
    source_a: [usize; 4],
    source_b: [usize; 4],
    decoy: [usize; 4],
    stock_cubin: String,
    observer_cubin: String,
    omission_cubin: String,
    driver_sha256: String,
    stock_group_words: usize,
    stock_supervised: usize,
    arms: [FiniteArm; 4],
}
#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct FiniteArm {
    arm: String,
    sink_nonzero: usize,
    full_signed_flat_parity: bool,
    carry_shift_loss_count_parity: bool,
    joint_weights_and_moments_parity: bool,
}

impl FilePin {
    fn canonical(&self) -> Result<PathBuf> {
        let path = Path::new(&self.path);
        ensure(
            path.is_absolute()
                && path.canonicalize()?.as_os_str() == path.as_os_str()
                && path.metadata()?.is_file(),
            "identity path must be canonical regular file",
        )?;
        Ok(path.to_path_buf())
    }
    fn read(&self) -> Result<Vec<u8>> {
        pinned(self.canonical()?, &self.sha256)
    }
    fn parse<T: serde::de::DeserializeOwned>(&self) -> Result<T> {
        Ok(serde_json::from_slice(&self.read()?)?)
    }
}

fn closure(pin: &FilePin) -> Result<()> {
    let manifest = pin.read()?;
    let root = Path::new(&pin.path)
        .parent()
        .ok_or("manifest root absent")?;
    let mut paths = BTreeSet::new();
    for line in std::str::from_utf8(&manifest)?.lines() {
        let (digest, relative) = line.split_once("  ").ok_or("bad source manifest line")?;
        let rel = Path::new(relative);
        ensure(
            rel.components()
                .all(|c| matches!(c, std::path::Component::Normal(_)))
                && paths.insert(relative),
            "unsafe or duplicate source path",
        )?;
        FilePin {
            path: root.join(rel).to_str().ok_or("nonUTF8 source path")?.into(),
            sha256: digest.into(),
        }
        .read()?;
    }
    for item in [
        "driver/src/main.rs",
        "driver/src/release.rs",
        "driver/src/device.rs",
        "driver/src/compare.rs",
        "driver/src/reused-batch.inc",
        "driver/src/reused-launch.inc",
        "driver/src/reused-optimizer.inc",
        "driver/build.rs",
        "driver/Cargo.toml",
        "driver/Cargo.lock",
        ".cargo/config.toml",
        "aot/stock.cu",
        "aot/stock-backend.rs",
        "aot/stock.sm89.cubin",
        "aot/observer-v2.cu",
        "aot/observer-v2.sm89.cubin",
        "aot/omit-kv.cu",
        "aot/omit-kv.sm89.cubin",
        "dispatch.sh",
        "launch-checks.sh",
        "build-offline.sh",
    ] {
        ensure(paths.contains(item), "closure is missing a material source")?;
    }
    for tree in ["crates", "third_party", "vendor"] {
        ensure(
            paths.iter().any(|p| p.starts_with(&format!("{tree}/"))),
            "dependency tree absent in closure",
        )?;
    }
    fn tree(dir: &Path, root: &Path, paths: &BTreeSet<&str>) -> Result<()> {
        for entry in fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_dir() {
                tree(&path, root, paths)?;
            } else {
                ensure(
                    kind.is_file()
                        && paths.contains(
                            path.strip_prefix(root)?
                                .to_str()
                                .ok_or("nonUTF8 source path")?,
                        ),
                    "dependency outside reviewed closure",
                )?;
            }
        }
        Ok(())
    }
    for dir in [
        "crates",
        "third_party",
        "vendor",
        "driver/src",
        "aot",
        ".cargo",
    ] {
        tree(&root.join(dir), root, &paths)?;
    }
    Ok(())
}

fn qualify(pin: &FilePin, scope: &str) -> Result<()> {
    let receipt: Physical = pin.parse()?;
    ensure(
        receipt.schema == "uor-r4.kv-finite-physical-capture/1"
            && receipt.scope == scope
            && receipt.command == "synthetic-device"
            && receipt.exit_code == 0
            && receipt.device == DEVICE
            && receipt.sm == [8, 9],
        "finite capture identity or exit differs",
    )?;
    let finite: Finite = receipt.stdout.parse()?;
    let physical_driver = "/mnt/plexpool/uor-r4-corpus/runs/private-kv-omission-aot.VGc3lgec/driver/target/release/v4-kv-omission-qualifier";
    if scope == LIVE {
        ensure(
            receipt.driver.path == physical_driver
                && receipt.driver.sha256 == FINITE_DRIVER
                && Path::new(&pin.path).starts_with(WICK_RUNS)
                && Path::new(&receipt.stdout.path).parent() == Path::new(&pin.path).parent()
                && Path::new(&receipt.stdout.path)
                    .file_name()
                    .and_then(|n| n.to_str())
                    == Some("synthetic-device.stdout.json"),
            "finite driver or sealed capture path outside allowlist",
        )?;
    }
    receipt.driver.read()?;
    ensure(
        finite.schema == "uor-r4.synthetic-kv-omission-device/1"
            && finite.driver_sha256 == receipt.driver.sha256
            && finite.device == DEVICE
            && finite.lane_lengths == [21, 22, 21, 20]
            && finite.stride == 24
            && finite.source_a == [1, 2, 3, 4]
            && finite.source_b == [9, 10, 11, 12]
            && finite.decoy == [5, 6, 7, 8]
            && finite.stock_supervised == 24
            && finite.stock_group_words > 3 * 6144
            && finite.stock_cubin == STOCK
            && finite.observer_cubin == OBSERVER
            && finite.omission_cubin == OMIT,
        "finite stdout fixture, cubin, driver, or physical device differs",
    )?;
    for (i, (arm, expected)) in finite
        .arms
        .iter()
        .zip(["null", "asked", "rival", "explicit_synthetic_decoy"])
        .enumerate()
    {
        ensure(
            arm.arm == expected
                && arm.full_signed_flat_parity
                && arm.carry_shift_loss_count_parity
                && arm.joint_weights_and_moments_parity
                && (arm.sink_nonzero == 0) == (i == 0)
                && arm.sink_nonzero <= 4 * 2 * 6144,
            "finite signed checks or planted K/V nonzeros did not pass",
        )?;
    }
    Ok(())
}

pub fn authorize(
    go_pin: FilePin,
    fit_pin: FilePin,
    binary: &Path,
    launcher: &Path,
    synthetic: bool,
) -> Result<Go> {
    let scope = if synthetic { TEST } else { LIVE };
    let go: Go = go_pin.parse()?;
    let fit: Fit = fit_pin.parse()?;
    ensure(
        go.scope == scope
            && go.schema == "uor-r4.real-kv-go/2"
            && go.decision == "GO"
            && !go.issued_by.trim().is_empty()
            && !go.fitter_author.trim().is_empty()
            && go.device == DEVICE
            && go.stock_cubin == STOCK
            && go.omission_cubin == OMIT
            && go.optimizer == "write"
            && go.sweeps == EPOCHS
            && go
                .plans
                .iter()
                .map(String::as_str)
                .eq(Plan::ALL.map(Plan::name)),
        "GO scope, identity or experiment settings differ",
    )?;
    ensure(
        fit.scope == scope
            && fit.schema == "uor-r4.real-kv-fit/2"
            && fit.disposition == "PASS"
            && !fit.reviewer.trim().is_empty()
            && !fit
                .reviewer
                .trim()
                .eq_ignore_ascii_case(go.fitter_author.trim())
            && !fit
                .reviewer
                .trim()
                .eq_ignore_ascii_case(go.issued_by.trim())
            && fit.go == go_pin
            && fit.binary == go.binary
            && fit.host_verifier == go.host_verifier
            && fit.sources == go.sources
            && fit.finite == go.finite,
        "non-author FIT does not bind exact GO and evidence identities",
    )?;
    ensure(
        binary == go.binary.canonical()? && launcher == go.launcher.canonical()?,
        "launched executable or launcher path differs",
    )?;
    go.binary.read()?;
    go.host_verifier.read()?;
    go.launcher.read()?;
    closure(&go.sources)?;
    qualify(&go.finite, scope)?;
    ensure(
        go.parent.sha256 == PARENT
            && go.packet_members.sha256 == MANIFEST
            && go.candidates.sha256 == CANDIDATES
            && go.tokenizer.sha256 == TOKENIZER,
        "GO changed the frozen inputs",
    )?;
    if !synthetic {
        for item in [
            &go.parent,
            &go.packet_members,
            &go.candidates,
            &go.tokenizer,
        ] {
            item.read()?;
        }
        let root = Path::new(WICK_RUNS);
        let out = Path::new(&go.out);
        ensure(
            out.parent() == Some(root)
                && out.file_name().is_some()
                && [binary, launcher, Path::new(&go.sources.path)]
                    .iter()
                    .all(|p| p.starts_with(root)),
            "output or launch materials outside Wick private staging",
        )?;
    }
    Ok(go)
}

pub fn verified_host(args: &[String], synthetic: bool) -> Result<Go> {
    let [go, go_sha, fit, fit_sha, binary, launcher] = args else {
        return Err("expected GO GO_SHA FIT FIT_SHA BIN LAUNCHER".into());
    };
    authorize(
        FilePin {
            path: go.into(),
            sha256: go_sha.into(),
        },
        FilePin {
            path: fit.into(),
            sha256: fit_sha.into(),
        },
        Path::new(binary),
        Path::new(launcher),
        synthetic,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, data: &[u8]) -> FilePin {
        fs::write(path, data).unwrap();
        FilePin {
            path: path.to_str().unwrap().into(),
            sha256: sha(data),
        }
    }
    fn json_file(path: &Path, data: &impl Serialize) -> FilePin {
        write(path, &serde_json::to_vec(data).unwrap())
    }
    #[test]
    fn synthetic_release_joins_exact_artifacts_and_rejects_opaque_evidence() {
        let stage = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let scratch = fs::canonicalize(env::temp_dir())
            .unwrap()
            .join(format!("kv-v2-host-only-{}", std::process::id()));
        fs::create_dir(&scratch).unwrap();
        let binary = write(&scratch.join("standin-binary"), b"SYNTHETIC HOST ONLY");
        let launcher = write(&scratch.join("standin-launcher"), b"SYNTHETIC HOST ONLY");
        let finite_driver = write(
            &scratch.join("standin-finite-driver"),
            b"SYNTHETIC HOST ONLY FINITE",
        );
        let source = stage.join("source-closure.sha256");
        let sources = FilePin {
            path: source.to_str().unwrap().into(),
            sha256: sha(&fs::read(&source).unwrap()),
        };
        let mut finite = Finite {
            schema: "uor-r4.synthetic-kv-omission-device/1".into(),
            device: DEVICE.into(),
            lane_lengths: [21, 22, 21, 20],
            stride: 24,
            source_a: [1, 2, 3, 4],
            source_b: [9, 10, 11, 12],
            decoy: [5, 6, 7, 8],
            stock_cubin: STOCK.into(),
            observer_cubin: OBSERVER.into(),
            omission_cubin: OMIT.into(),
            driver_sha256: finite_driver.sha256.clone(),
            stock_group_words: 800_000,
            stock_supervised: 24,
            arms: std::array::from_fn(|i| FiniteArm {
                arm: ["null", "asked", "rival", "explicit_synthetic_decoy"][i].into(),
                sink_nonzero: i,
                full_signed_flat_parity: true,
                carry_shift_loss_count_parity: true,
                joint_weights_and_moments_parity: true,
            }),
        };
        let stdout_path = scratch.join("synthetic-device.stdout.json");
        let capture_path = scratch.join("capture.json");
        let mut capture = Physical {
            schema: "uor-r4.kv-finite-physical-capture/1".into(),
            scope: TEST.into(),
            exit_code: 0,
            command: "synthetic-device".into(),
            device: DEVICE.into(),
            sm: [8, 9],
            stdout: json_file(&stdout_path, &finite),
            driver: finite_driver,
        };
        let fake = |pin: &str| FilePin {
            path: "SYNTHETIC-UNREAD".into(),
            sha256: pin.into(),
        };
        let mut go = Go {
            schema: "uor-r4.real-kv-go/2".into(),
            scope: TEST.into(),
            decision: "GO".into(),
            issued_by: "planted owner".into(),
            fitter_author: "planted writer".into(),
            binary: binary.clone(),
            host_verifier: launcher.clone(),
            launcher: launcher.clone(),
            sources,
            finite: json_file(&capture_path, &capture),
            parent: fake(PARENT),
            packet_members: fake(MANIFEST),
            candidates: fake(CANDIDATES),
            tokenizer: fake(TOKENIZER),
            stock_cubin: STOCK.into(),
            omission_cubin: OMIT.into(),
            device: DEVICE.into(),
            optimizer: "write".into(),
            sweeps: EPOCHS,
            plans: Plan::ALL.map(|p| p.name().into()),
            out: "SYNTHETIC-UNUSED".into(),
        };
        let go_path = scratch.join("review-subject.json");
        let fit_path = scratch.join("review-control.json");
        let fit_for = |g: &Go, pin: FilePin| Fit {
            schema: "uor-r4.real-kv-fit/2".into(),
            scope: TEST.into(),
            disposition: "PASS".into(),
            reviewer: "planted reviewer".into(),
            go: pin,
            binary: g.binary.clone(),
            host_verifier: g.host_verifier.clone(),
            sources: g.sources.clone(),
            finite: g.finite.clone(),
        };
        let check = |g: FilePin, f: FilePin, file: &str, sim: bool| {
            authorize(g, f, Path::new(file), Path::new(&launcher.path), sim)
        };
        let go_pin = json_file(&go_path, &go);
        let mut fit = fit_for(&go, go_pin.clone());
        let fit_pin = json_file(&fit_path, &fit);
        assert!(check(go_pin.clone(), fit_pin.clone(), &binary.path, true).is_ok());
        assert!(check(go_pin.clone(), fit_pin.clone(), &binary.path, false).is_err());
        let same_go = write(&scratch.join("wrong-go.json"), &go_pin.read().unwrap());
        assert!(check(same_go, fit_pin.clone(), &binary.path, true).is_err());
        let wrong_binary = write(&scratch.join("wrong-binary"), &binary.read().unwrap());
        assert!(check(go_pin.clone(), fit_pin, &wrong_binary.path, true).is_err());
        let empty_fit = write(&fit_path, b"");
        assert!(check(go_pin.clone(), empty_fit, &binary.path, true).is_err());
        fit.reviewer = go.fitter_author.clone();
        assert!(check(go_pin, json_file(&fit_path, &fit), &binary.path, true).is_err());
        let rescope = |g: &Go| {
            let g_pin = json_file(&go_path, g);
            let f_pin = json_file(&fit_path, &fit_for(g, g_pin.clone()));
            check(g_pin, f_pin, &binary.path, true)
        };
        go.finite = write(&capture_path, b"");
        assert!(rescope(&go).is_err());
        capture.stdout = write(&stdout_path, b"");
        go.finite = json_file(&capture_path, &capture);
        assert!(rescope(&go).is_err());
        finite.arms[2].full_signed_flat_parity = false;
        capture.stdout = json_file(&stdout_path, &finite);
        go.finite = json_file(&capture_path, &capture);
        assert!(rescope(&go).is_err());
        finite.arms[2].full_signed_flat_parity = true;
        finite.stock_cubin = OMIT.into();
        capture.stdout = json_file(&stdout_path, &finite);
        go.finite = json_file(&capture_path, &capture);
        assert!(rescope(&go).is_err());
        finite.stock_cubin = STOCK.into();
        finite.arms[1].sink_nonzero = 0;
        capture.stdout = json_file(&stdout_path, &finite);
        go.finite = json_file(&capture_path, &capture);
        assert!(rescope(&go).is_err());
        fs::remove_dir_all(scratch).unwrap();
    }
}
