#[allow(dead_code)]
#[path = "../../../claude-448/butterfly-v4/src/cuda_backend.rs"]
mod published_layout;

include!("../../../codex-4404/device/src/device/contract.rs");

mod generate;
mod gpu;

const STOCK_CUBIN: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    driver_sha256: String,
    gpu_uuid: String,
    requests_sha256: String,
    checkpoint_sha256: String,
    stock_sha256: String,
    features_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Request {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Serialize)]
struct Row {
    id: usize,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

fn collect(args: &[String], output: Option<&str>) -> Result<()> {
    let [go, go_sha, requests, checkpoint, stock, features] = args else {
        return Err("invalid feature capture arguments".into());
    };
    let release: Release = serde_json::from_slice(&pinned_bytes(go, go_sha)?)?;
    require(
        release.schema == "uor-r4.4406-features/1" && release.stock_sha256 == STOCK_CUBIN,
        "unexpected GO schema or stock cubin pin",
    )?;
    let executable = std::env::current_exe()?;
    pinned_bytes(
        executable.to_str().ok_or("non-UTF8 executable path")?,
        &release.driver_sha256,
    )?;
    let model =
        ButterflyV4Model::from_bytes(&pinned_bytes(checkpoint, &release.checkpoint_sha256)?)?;
    let cfg = model.cfg;
    require(
        (
            cfg.dim,
            cfg.layers,
            cfg.vocab,
            cfg.reglu_branches,
            cfg.pkm_heads,
            cfg.pkm_sub_keys,
            model.carry_band_code,
        ) == (1024, 6, VOCAB, 4, 8, 16, 1),
        "unexpected frozen model shape",
    )?;
    let stock = pinned_bytes(stock, &release.stock_sha256)?;
    let features = pinned_bytes(features, &release.features_sha256)?;
    let requests = pinned_bytes(requests, &release.requests_sha256)?;
    let rows: Vec<Request> = std::str::from_utf8(&requests)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(!rows.is_empty(), "empty request file")?;
    let mut ids = std::collections::BTreeSet::new();
    for row in &rows {
        validate_prefix(&row.prefix)?;
        require(ids.insert(row.id), "duplicate prefix ID")?;
    }
    let Some(output) = output else {
        println!(
            "preflight PASS rows={} checkpoint={}",
            rows.len(),
            release.checkpoint_sha256
        );
        return Ok(());
    };
    require(
        !std::path::Path::new(output).exists(),
        "output already exists",
    )?;
    launch_environment()?;
    let device = gpu::Device::new(&model, &stock, &features, &release.gpu_uuid)?;
    let mut captured = Vec::with_capacity(rows.len());
    for batch in rows.chunks(32) {
        captured.extend(device.capture(batch)?);
    }
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    let mut writer = std::io::BufWriter::new(file);
    for row in captured {
        write_json_line(&mut writer, &row)?;
    }
    writer.flush()?;
    writer.get_ref().sync_all()?;
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command, stock, output] if command == "generate" => generate::generate(stock, output),
        [command, inputs @ ..] if command == "preflight" && inputs.len() == 6 => {
            collect(inputs, None)
        }
        [command, inputs @ .., output] if command == "capture" && inputs.len() == 6 => {
            collect(inputs, Some(output))
        }
        _ => Err("usage: v4-native-answer-features generate STOCK_CU NEW_CU | {preflight,capture} GO GO_SHA REQUESTS CHECKPOINT STOCK_CUBIN FEATURES_CUBIN [NEW_JSONL]".into()),
    }
}
