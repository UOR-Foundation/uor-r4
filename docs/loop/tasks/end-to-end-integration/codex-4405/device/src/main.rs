#[allow(dead_code)]
#[path = "../../../claude-448/butterfly-v4/src/cuda_backend.rs"]
mod published_layout;

include!("../../../codex-4404/device/src/device/contract.rs");

mod capture;
mod generate;
mod gpu;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Release {
    schema: String,
    driver_sha256: String,
    gpu_uuid: String,
    projection_sha256: String,
    stock_sha256: String,
    splice_sha256: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Pair {
    id: usize,
    recipient_prefix: Vec<u16>,
    donor_prefix: Vec<u16>,
    splice_after: usize,
    sham_after: usize,
    prompt_len: usize,
}

impl Pair {
    fn validate(&self) -> Result<()> {
        validate_prefix(&self.recipient_prefix)?;
        validate_prefix(&self.donor_prefix)?;
        require(
            self.recipient_prefix.len() == self.donor_prefix.len()
                && 0 < self.sham_after
                && self.sham_after <= self.splice_after
                && self.splice_after < self.prompt_len
                && self.prompt_len <= self.recipient_prefix.len(),
            "invalid paired boundaries",
        )?;
        let mut edits = self
            .recipient_prefix
            .iter()
            .zip(&self.donor_prefix)
            .enumerate()
            .filter_map(|(i, (a, b))| (a != b).then_some(i));
        let first = edits.next();
        let last = edits.last().or(first);
        require(
            first == Some(self.sham_after) && last == Some(self.splice_after - 1),
            "cut does not bracket exactly the edited IDs",
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Direction {
    Recipient,
    Donor,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
enum Arm {
    Identity,
    Carry,
    Shift,
    Full,
    Sham,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Fingerprint {
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Boundary {
    winner: u16,
    #[serde(flatten)]
    state: Fingerprint,
    coarse_q15: Vec<i32>,
    fine_q15_by_original_id: Vec<i32>,
    rank_by_original_id: Vec<u16>,
}

#[derive(Serialize)]
struct Row {
    id: usize,
    direction: Direction,
    arm: Arm,
    initial: Fingerprint,
    boundary: Boundary,
    generated: Vec<u16>,
    generated_states: Vec<Fingerprint>,
}

fn collect(args: &[String], output: Option<&str>) -> Result<()> {
    let [go, go_sha, projection, condition, checkpoint, stock, splice] = args else {
        return Err("invalid capture arguments".into());
    };
    let release: Release = serde_json::from_slice(&pinned_bytes(go, go_sha)?)?;
    require(
        release.schema == "uor-r4.4405-eval/1",
        "unexpected GO schema",
    )?;
    let executable = std::env::current_exe()?;
    pinned_bytes(
        executable.to_str().ok_or("non-UTF8 executable path")?,
        &release.driver_sha256,
    )?;
    let (band, artifact_sha) = match condition.as_str() {
        "band0" => (
            0,
            "e0100cc7b03bbeb7a39f9080816f03221ec13f87740ff7c0a5b32f18f8f5e871",
        ),
        "band1" => (
            1,
            "ae25575d9375a1c05a7c203d02c1c06a264368e3358702733f3f91aeffdcb1ad",
        ),
        _ => return Err("unknown checkpoint arm".into()),
    };
    let model = ButterflyV4Model::from_bytes(&pinned_bytes(checkpoint, artifact_sha)?)?;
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
        ) == (1024, 6, VOCAB, 4, 8, 16, band),
        "unexpected frozen model shape",
    )?;
    let stock = pinned_bytes(stock, &release.stock_sha256)?;
    let splice = pinned_bytes(splice, &release.splice_sha256)?;
    let projections = pinned_bytes(projection, &release.projection_sha256)?;
    let pairs: Vec<Pair> = std::str::from_utf8(&projections)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(pairs.len() == 8, "expected eight pairs")?;
    let mut ids = std::collections::BTreeSet::new();
    for pair in &pairs {
        pair.validate()?;
        require(ids.insert(pair.id), "duplicate pair ID")?;
    }

    let Some(output) = output else {
        println!(
            "preflight PASS arm={condition} pairs={} artifact={artifact_sha}",
            pairs.len()
        );
        return Ok(());
    };
    require(
        !std::path::Path::new(output).exists(),
        "output already exists",
    )?;
    launch_environment()?;
    let device = gpu::Device::new(&model, &stock, &splice, &release.gpu_uuid)?;
    let rows = capture::capture(&device, &pairs)?;
    let record = serde_json::json!({
        "schema": "uor-r4.4405-state-splice/1",
        "condition": condition,
        "checkpoint_sha256": artifact_sha,
        "projection_sha256": release.projection_sha256,
        "go_sha256": go_sha,
        "gpu_uuid": release.gpu_uuid,
        "carry_band_code": band,
        "driver_sha256": release.driver_sha256,
        "cubins": {"stock": release.stock_sha256, "splice": release.splice_sha256},
        "vocab_perm": model.vocab_perm,
        "rows": rows,
    });
    let file = fs::OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(output)?;
    write_json_line(file, &record)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command, stock, output] if command == "generate" => generate::generate(stock, output),
        [command, inputs @ ..] if command == "preflight" && inputs.len() == 7 => collect(inputs, None),
        [command, inputs @ .., output] if command == "capture" && inputs.len() == 7 => collect(inputs, Some(output)),
        _ => Err("usage: v4-banded-state-splice generate STOCK_CU NEW_CU | {preflight,capture} GO GO_SHA PROJECTION ARM CHECKPOINT STOCK_CUBIN SPLICE_CUBIN [NEW_OUTPUT]".into()),
    }
}
