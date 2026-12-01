use kv_sequential_driver::{histories, require, sha, Result};
use serde_json::{json, Value};
use std::{
    env, fs,
    path::{Path, PathBuf},
};

const GPU: &str = "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41";
const STOCK: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const SEQ: &str = "5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74";
const FIXTURE: &str = "4819d50248b33d681ab60343e75cdd6add0248f5636273b86ea4e95eec6a3553";
const SEED: u64 = 1141992067;
const SYN: &str = "synthetic-finite-wick-device";

fn pinned(path: &str, digest: &str) -> Result<Vec<u8>> {
    let p = Path::new(path);
    require(
        p.is_absolute()
            && p.canonicalize()?.as_os_str() == p.as_os_str()
            && p.metadata()?.is_file(),
        "expected canonical regular file",
    )?;
    let data = fs::read(p)?;
    require(sha(&data) == digest, "digest mismatch")?;
    Ok(data)
}
fn string<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v[k].as_str().ok_or_else(|| format!("missing {k}").into())
}
fn fixture(path: &str) -> Result<(Vec<u16>, Vec<u16>)> {
    let value: Value = serde_json::from_slice(&pinned(path, FIXTURE)?)?;
    require(
        value["schema"] == "uor-r4.kv-sequential-synthetic-fixture/1" && value["seed"] == SEED,
        "fixture differs",
    )?;
    let warmup = serde_json::from_value(value["warmup"].clone())?;
    let cont = serde_json::from_value(value["continuation"].clone())?;
    let (warmup, cont): (Vec<u16>, Vec<u16>) = (warmup, cont);
    histories(&warmup, &cont)?;
    Ok((warmup, cont))
}
struct Authorized {
    go: Value,
    warmup: Vec<u16>,
    continuation: Vec<u16>,
    stock: Vec<u8>,
}
fn authorize(args: &[String], expected: &Path) -> Result<Authorized> {
    let [go_path, go_sha, fit_path, fit_sha, _, members] = args else {
        return Err("expected GO GO_SHA FIT FIT_SHA DEVICE_BINARY MEMBERS_SHA".into());
    };
    let go: Value = serde_json::from_slice(&pinned(go_path, go_sha)?)?;
    let fit: Value = serde_json::from_slice(&pinned(fit_path, fit_sha)?)?;
    let reviewer = string(&fit, "reviewer")?.trim();
    let issuer = string(&go, "issuer")?.trim();
    let author = string(&go, "author")?.trim();
    require(
        go["schema"] == "uor-r4.kv-sequential-finite-go/1"
            && go["issue"] == 73
            && go["scope"] == SYN
            && go["decision"] == "GO"
            && go["members_sha256"] == *members
            && go["gpu_uuid"] == GPU
            && go["stock"]["sha256"] == STOCK
            && go["observer_sha256"] == SEQ
            && go["fixture"]["sha256"] == FIXTURE
            && !issuer.is_empty()
            && !author.is_empty(),
        "finite GO differs",
    )?;
    require(
        fit["schema"] == "uor-r4.kv-sequential-finite-fit/1"
            && fit["scope"] == SYN
            && fit["disposition"] == "PASS"
            && fit["go"] == json!({"path":go_path,"sha256":go_sha})
            && fit["members_sha256"] == *members
            && fit["binary"] == go["binary"]
            && !reviewer.is_empty()
            && !reviewer.eq_ignore_ascii_case(issuer)
            && !reviewer.eq_ignore_ascii_case(author),
        "independent finite FIT differs",
    )?;
    let path = string(&go["binary"], "path")?;
    require(Path::new(path) == expected, "device executable differs")?;
    pinned(path, string(&go["binary"], "sha256")?)?;
    let stock = pinned(string(&go["stock"], "path")?, STOCK)?;
    let (warmup, continuation) = fixture(string(&go["fixture"], "path")?)?;
    let out = Path::new(string(&go, "out")?);
    require(
        out.parent() == Some(Path::new("/mnt/plexpool/uor-r4-corpus/runs"))
            && out.file_name().is_some(),
        "output must be a fresh Wick result child",
    )?;
    Ok(Authorized {
        go,
        warmup,
        continuation,
        stock,
    })
}

#[cfg(feature = "cuda")]
fn execute(auth: Authorized) -> Result<()> {
    use uor_r4_native_vector::{
        butterfly_rotor::LossKind,
        butterfly_rotor_v4::{ButterflyV4Config, ButterflyV4Model, CARRY_BAND_OCTAVE},
    };
    let mut model = ButterflyV4Model::new(ButterflyV4Config {
        vocab: 4096,
        dim: 1024,
        layers: 6,
        reglu_branches: 4,
        pkm_heads: 8,
        pkm_sub_keys: 16,
        loss_kind: LossKind::HuiBelkinRescaledSquare { pos_weight_k: 1 },
        seed: SEED,
    })?;
    model.carry_band_code = CARRY_BAND_OCTAVE;
    let bytes = model.to_bytes();
    let result = kv_sequential_driver::gpu::compare_reachable(
        &bytes,
        &auth.stock,
        &auth.warmup,
        &auth.continuation,
    )?;
    println!(
        "{}",
        json!({"schema":"uor-r4.kv-sequential-finite-result/1","gpu_uuid":GPU,"stock_sha256":STOCK,
        "observer_sha256":SEQ,"fixture_sha256":FIXTURE,"binary":auth.go["binary"],
        "synthetic_parent_sha256":sha(&bytes),"geometry":"4096/1024/6/4/8/16/octave","finite":result})
    );
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice(){
        [mode,f] if mode=="dry-run" => {
            let (warmup,cont)=fixture(f)?;
            println!("{}",json!({"device_execution":false,"constructed_model":false,"fixture_sha256":FIXTURE,
              "warmup":warmup.len(),"continuation":cont.len(),"stock_transitions":2*warmup.len()+cont.len(),
              "sequential_transitions":warmup.len()+cont.len(),"stock_sha256":STOCK,"observer_sha256":SEQ}));
        }
        [mode, tail @ ..] if mode=="preflight" => {
            let auth=authorize(tail,&PathBuf::from(tail.get(4).ok_or("missing binary")?))?;
            println!("{}",json!({"device_execution":false,"out":auth.go["out"],"gpu_uuid":GPU,
              "warmup":auth.warmup.len(),"continuation":auth.continuation.len(),"stock_bytes":auth.stock.len()}));
        }
        #[cfg(feature="cuda")]
        [mode,tail @ ..] if mode=="device" => {
            let own=fs::read_link("/proc/self/exe")?;
            require(fs::read_link("/proc/self/fd/9")?==Path::new("/tmp/uor-r4-wick-gpu0.lock"),"expected dispatch lock descriptor")?;
            execute(authorize(tail, &own)?)?;
        }
        _=>return Err("expected dry-run FIXTURE, preflight GO GO_SHA FIT FIT_SHA DEVICE_BINARY MEMBERS_SHA, or separately reviewed device invocation".into())
    }
    Ok(())
}
