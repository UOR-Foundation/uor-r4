#[allow(dead_code)]
mod device {
    include!("../../../codex-4386/historical-device/src/main.rs");

    mod instrument;
    mod observe;

    #[derive(Deserialize)]
    struct Release {
        schema: String,
        projection_sha256: String,
        candidate_ids_sha256: String,
        cubin_sha256: String,
        observer_sha256: String,
        observer_driver_sha256: String,
        gpu_uuid: String,
        checkpoints: BTreeMap<String, String>,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Prompt {
        id: usize,
        prefix: Vec<u16>,
        messages: String,
        messages_sha256: String,
    }

    #[derive(Serialize)]
    struct Row {
        id: usize,
        prefix_u16le_sha256: String,
        winner: u16,
        carry_i32le_sha256: String,
        shift_hist_i32le_sha256: String,
        h_last_i32: Vec<i32>,
        coarse_q15: Vec<i32>,
        fine_q15_by_original_id: BTreeMap<u16, i32>,
        elected_cell: usize,
        elected_fine_slot: usize,
        pkm_cells_and_weights_q15: Vec<i32>,
        canonical_candidate_mass_q48: [u64; 2],
        emitted: Vec<u16>,
        stop: Stop,
        state_boundaries: Vec<Boundary>,
    }

    const FACT_CAP: usize = 8;

    const PINS: [(&str, &str); 3] = [
        ("frozen", CHECKPOINT),
        (
            "true",
            "8c3b7f8fd6488b79e96c3076b1b71d5a9c31f2c463e6e4cd2703127558be414f",
        ),
        (
            "exchanged",
            "e1d55b0f9c559d40f5242023a14ada3aff05fda7ad31cadc2d60c1f65735e8a6",
        ),
    ];

    pub fn execute() -> Result<()> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        match args.as_slice() {
            [command, stock, output] if command == "generate-observer" => {
                instrument::generate(stock, output)
            }
            [command, inputs @ ..] if command == "preflight" && inputs.len() == 8 => {
                collect(inputs, None)
            }
            [command, inputs @ .., output] if command == "capture" && inputs.len() == 8 => {
                collect(inputs, Some(output))
            }
            _ => Err("usage: v4-frozen-fact-device generate-observer STOCK_CU NEW_CU | {preflight,capture} GO GO_SHA PROJECTION CANDIDATE_IDS ARM CHECKPOINT CANONICAL_CUBIN OBSERVER_CUBIN [NEW_OUTPUT]".into()),
        }
    }

    fn collect(args: &[String], output: Option<&String>) -> Result<()> {
        let [go, go_sha, projection, candidate_ids, arm, checkpoint, canonical, observer] = args
        else {
            return Err("invalid capture arguments".into());
        };
        let release: Release = serde_json::from_slice(&pinned_bytes(go, go_sha)?)?;
        require(
            release.schema == "uor-r4.4396-eval/1",
            "unexpected GO schema",
        )?;
        require(
            release.checkpoints.len() == PINS.len(),
            "GO arm count changed",
        )?;
        for (name, pin) in PINS {
            require(
                release.checkpoints.get(name).map(String::as_str) == Some(pin),
                "GO checkpoint differs from the 4395 release",
            )?;
        }
        require(
            release.cubin_sha256 == CUBIN,
            "GO canonical cubin differs from the 4395 release",
        )?;
        let executable = std::env::current_exe()?;
        pinned_bytes(
            executable.to_str().ok_or("non-UTF8 executable path")?,
            &release.observer_driver_sha256,
        )?;
        let artifact_sha = release
            .checkpoints
            .get(arm)
            .ok_or("unknown checkpoint arm")?;
        let artifact = pinned_bytes(checkpoint, artifact_sha)?;
        let canonical = pinned_bytes(canonical, &release.cubin_sha256)?;
        let observer = pinned_bytes(observer, &release.observer_sha256)?;
        let projection = pinned_bytes(projection, &release.projection_sha256)?;
        let prompts: Vec<Prompt> = std::str::from_utf8(&projection)?
            .lines()
            .map(serde_json::from_str)
            .collect::<std::result::Result<_, _>>()?;
        require(
            prompts.len() == 64,
            "projection must contain exactly 64 rows",
        )?;
        for (index, row) in prompts.iter().enumerate() {
            validate_prefix(&row.prefix)?;
            require(
                row.id == index
                    && row.messages == format!("{index:03}.json")
                    && row.messages_sha256.len() == 64
                    && row
                        .messages_sha256
                        .bytes()
                        .all(|byte| byte.is_ascii_hexdigit()),
                "projection original row or message identity changed",
            )?;
        }
        let candidates: [u16; 2] =
            serde_json::from_slice(&pinned_bytes(candidate_ids, &release.candidate_ids_sha256)?)?;
        require(
            candidates == [677, 924],
            "common candidate ID orientation changed",
        )?;
        let model = ButterflyV4Model::from_bytes(&artifact)?;
        require(
            (model.cfg.dim, model.cfg.layers, model.cfg.vocab) == (512, 10, VOCAB),
            "unexpected frozen model shape",
        )?;
        let Some(output) = output else {
            println!(
                "preflight PASS arm={arm} rows={} artifact={artifact_sha}",
                prompts.len()
            );
            return Ok(());
        };
        require(
            !std::path::Path::new(output).exists(),
            "physical output already exists",
        )?;
        launch_environment()?;
        observe::verify_gpu(&release.gpu_uuid)?;
        let inputs: Vec<_> = prompts
            .iter()
            .map(|row| (row.prefix.as_slice(), FACT_CAP))
            .collect();
        let captures = evaluate(&artifact, &canonical, &inputs, true)?;
        let observed = observe::observe(&model, &observer, &canonical, &prompts, &candidates)?;
        let rows = prompts
            .into_iter()
            .zip(captures)
            .zip(observed)
            .map(|((prompt, capture), observation)| {
                observe::join(&model, prompt, capture, observation)
            })
            .collect::<Result<Vec<_>>>()?;
        let record = serde_json::json!({
            "schema": "uor-r4.4396-physical-capture/1",
            "go_sha256": go_sha,
            "checkpoint_sha256": artifact_sha,
            "projection_sha256": release.projection_sha256,
            "candidate_ids_sha256": release.candidate_ids_sha256,
            "observer_driver_sha256": release.observer_driver_sha256,
            "cubins": {"canonical": release.cubin_sha256, "observer": release.observer_sha256},
            "gpu_uuid": release.gpu_uuid,
            "cap": FACT_CAP,
            "vocab_perm": model.vocab_perm,
            "rows": rows,
        });
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        write_json_line(&mut file, &record)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    device::execute()
}
