#[allow(dead_code)]
mod device {
    include!("../../../codex-4386/historical-device/src/main.rs");

    mod observe;

    const PROJECTION_PIN: &str = "f52b53a9ab6223bb2b9442d1a8987af3379b28f5c69b0cc2a36ebfa29ae6aca4";
    const STOCK_SOURCE: &str = "ed9a17640948e0d5e96aafe13a1d82650dc266a7dc9d56d5fc23c160fbcb0d69";
    const PINS: [(&str, &str); 3] = [
        ("frozen", CHECKPOINT),
        (
            "true",
            "2189f4baf2bb03d8ec7f36aff449bfb51606ea3ce81ea0504c687bdc0f876820",
        ),
        (
            "exchanged",
            "f508d8a27e0d4a2eb95c6b56fa6bdbc42e122ea52c661a9e24400a7879994392",
        ),
    ];

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Release {
        schema: String,
        observer_sha256: String,
        observer_driver_sha256: String,
        gpu_uuid: String,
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
        coarse_q15: Vec<i32>,
        fine_q15_by_slot: Vec<i32>,
        mass_q48_by_original_id: Vec<u64>,
        canonical_sentinels: [(u16, u64); 3],
    }

    fn generate(stock: &str, output: &str) -> Result<()> {
        let source = pinned_bytes(stock, STOCK_SOURCE)?;
        let source = std::str::from_utf8(&source)?;
        let (operators, evaluator) = source
            .split_once("extern \"C\" __global__ void bfy_v4_eval_records_kernel(")
            .ok_or("stock evaluator not found")?;
        let abi = "uint16_t* __restrict__ out_greedy_tok";
        let target = "            if (tid == 0U) {\n                scores_64_to_q24_probs_dev(s_f_scores, loss_code, loss_param, s_p_f);";
        let anchor = "                out_greedy_tok[roff + t + 1U] = vocab_inv[best_c * (uint32_t)HIER_FINE + best_f];\n            }\n            __syncthreads();";
        require(
            evaluator.matches(abi).count() == 1
                && evaluator.matches(target).count() == 1
                && evaluator.matches(anchor).count() == 1,
            "stock observer anchors changed",
        )?;
        let evaluator = evaluator.replace(
            abi,
            r#"uint16_t* __restrict__ out_greedy_tok,
    int32_t* __restrict__ out_coarse,
    int32_t* __restrict__ out_fine,
    uint64_t* __restrict__ out_all_mass,
    int32_t* __restrict__ out_stock_fine"#,
        );
        let target_hook = r#"            if (t + 2U == rlen) {
                for (uint32_t f = tid; f < HIER_FINE; f += bdim) {
                    out_stock_fine[(size_t)r_idx * 2U * HIER_FINE + f] = s_f_scores[f];
                }
            }
"#;
        let evaluator = evaluator.replace(target, &format!("{target_hook}{target}"));
        let hook = r#"
            if (t + 2U == rlen) {
                for (uint32_t c = tid; c < HIER_COARSE; c += bdim) {
                    out_coarse[(size_t)r_idx * HIER_COARSE + c] = s_c_scores[c];
                }
                for (uint32_t f = tid; f < HIER_FINE; f += bdim) {
                    out_stock_fine[((size_t)r_idx * 2U + 1U) * HIER_FINE + f] = s_f_scores[f];
                }
                __syncthreads();
                for (uint32_t c = 0; c < HIER_COARSE; ++c) {
                    block_head_dots_64(
                        s_buf3, readout_emb + (size_t)c * HIER_FINE * dim,
                        s_f_scores, dim, stages
                    );
                    if (tid == 0U) {
                        scores_64_to_q24_probs_dev(s_f_scores, loss_code, loss_param, s_p_f);
                    }
                    __syncthreads();
                    for (uint32_t f = tid; f < HIER_FINE; f += bdim) {
                        const uint32_t slot = c * HIER_FINE + f;
                        const uint32_t id = vocab_inv[slot];
                        out_fine[(size_t)r_idx * vocab + slot] = s_f_scores[f];
                        const uint64_t mass = (uint64_t)s_p_c[c] * (uint64_t)s_p_f[f];
                        out_all_mass[(size_t)r_idx * vocab + id] =
                            id == 0U ? 0ULL : (mass < 1ULL ? 1ULL : mass);
                    }
                    __syncthreads();
                }
            }"#;
        let evaluator = evaluator.replace(anchor, &format!("{anchor}{hook}"));
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        write!(
            file,
            "{operators}extern \"C\" __global__ void bfy_v4_observe_records_kernel({evaluator}"
        )?;
        Ok(())
    }

    fn collect(args: &[String], output: Option<&str>) -> Result<()> {
        let [go, go_sha, projection, condition, checkpoint, canonical, observer] = args else {
            return Err("invalid capture arguments".into());
        };
        let release: Release = serde_json::from_slice(&pinned_bytes(go, go_sha)?)?;
        require(
            release.schema == "uor-r4.4399-eval/1",
            "unexpected GO schema",
        )?;
        let executable = std::env::current_exe()?;
        pinned_bytes(
            executable.to_str().ok_or("non-UTF8 executable path")?,
            &release.observer_driver_sha256,
        )?;
        let (_, artifact_sha) = PINS
            .iter()
            .find(|(name, _)| name == condition)
            .ok_or("unknown checkpoint arm")?;
        let artifact = pinned_bytes(checkpoint, artifact_sha)?;
        let model = ButterflyV4Model::from_bytes(&artifact)?;
        require(
            (model.cfg.dim, model.cfg.layers, model.cfg.vocab) == (512, 10, VOCAB),
            "unexpected frozen model shape",
        )?;
        let canonical = pinned_bytes(canonical, CUBIN)?;
        let observer = pinned_bytes(observer, &release.observer_sha256)?;
        let projection = pinned_bytes(projection, PROJECTION_PIN)?;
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

        let Some(output) = output else {
            println!(
                "preflight PASS arm={condition} rows={} artifact={artifact_sha}",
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
        let rows = observe::capture(&model, &canonical, &observer, &prompts)?;
        let record = serde_json::json!({
            "schema": "uor-r4.4399-first-boundary-capture/1",
            "condition": condition,
            "go_sha256": go_sha,
            "checkpoint_sha256": artifact_sha,
            "projection_sha256": PROJECTION_PIN,
            "observer_driver_sha256": release.observer_driver_sha256,
            "cubins": {"canonical": CUBIN, "observer": release.observer_sha256},
            "gpu_uuid": release.gpu_uuid,
            "vocab_perm": model.vocab_perm,
            "rows": rows,
        });
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(output)?;
        write_json_line(&mut file, &record)
    }

    pub fn execute() -> Result<()> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        match args.as_slice() {
            [command, stock, output] if command == "generate-observer" => generate(stock, output),
            [command, inputs @ ..] if command == "preflight" && inputs.len() == 7 => collect(inputs, None),
            [command, inputs @ .., output] if command == "capture" && inputs.len() == 7 => collect(inputs, Some(output)),
            _ => Err("usage: v4-first-boundary-device generate-observer STOCK_CU NEW_CU | {preflight,capture} GO GO_SHA PROJECTION ARM CHECKPOINT CANONICAL_CUBIN OBSERVER_CUBIN [NEW_OUTPUT]".into()),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    device::execute()
}
