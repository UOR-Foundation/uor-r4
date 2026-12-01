use kv_sequential_driver::{ordinary, require, sha, Result};
use serde_json::json;
use std::{env, fs, path::Path};
fn pinned(path: &str, hash: &str) -> Result<Vec<u8>> {
    let entry = Path::new(path);
    require(
        entry.is_absolute()
            && entry.canonicalize()?.as_os_str() == entry.as_os_str()
            && entry.metadata()?.is_file(),
        "noncanonical input",
    )?;
    let bytes = fs::read(entry)?;
    require(sha(&bytes) == hash, "pinned input digest differs")?;
    Ok(bytes)
}
fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [mode, p, ph, c, ch] if mode == "dry-plan" => {
            let plans = ordinary::parse(&pinned(p, ph)?, &pinned(c, ch)?)?;
            println!(
                "{}",
                json!({"device_execution":false,"rows":plans.len(),"consumed":plans.iter().map(|p|p.history.len()).sum::<usize>()})
            );
        }
        #[cfg(feature = "cuda")]
        [mode, p, ph, c, ch, artifact, cp, stock, stock_pin, go, go_pin, arm]
            if mode == "device-playback" =>
        {
            require(
                fs::read_link("/proc/self/fd/9")? == Path::new("/tmp/uor-r4-wick-gpu0.lock"),
                "expected inherited Wick lock",
            )?;
            let permit: serde_json::Value = serde_json::from_slice(&pinned(go, go_pin)?)?;
            let exe = fs::read_link("/proc/self/exe")?;
            require(
                permit["schema"] == "uor-r4.kv-linear-ordinary-go/1"
                    && permit["decision"] == "GO"
                    && permit["scope"] == "two-article-natural-train-only"
                    && permit["binary"]["path"].as_str() == exe.to_str()
                    && permit["binary"]["sha256"] == sha(&fs::read(&exe)?)
                    && [
                        "frozen",
                        "stock-unmasked",
                        "zero-redirection",
                        "omit-asked",
                        "omit-rival",
                    ]
                    .contains(&arm.as_str())
                    && permit["checkpoints"][arm] == json!({"path":artifact,"sha256":cp}),
                "playback executable/release differs",
            )?;
            let plans = ordinary::parse(&pinned(p, ph)?, &pinned(c, ch)?)?;
            let mut result = kv_sequential_driver::gpu::replay_ordinary(
                &pinned(artifact, cp)?,
                &pinned(stock, stock_pin)?,
                &plans,
            )?;
            result["arm"] = json!(arm);
            result["go_sha256"] = json!(go_pin);
            result["projection_sha256"] = json!(ph);
            result["ordinary_capture_sha256"] = json!(ch);
            println!("{result}");
        }
        _ => return Err("expected dry-plan or separately reviewed device-playback".into()),
    }
    Ok(())
}
