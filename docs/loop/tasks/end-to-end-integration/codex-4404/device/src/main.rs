#[allow(dead_code)]
mod device {
    #[path = "../../../../claude-448/butterfly-v4/src/cuda_backend.rs"]
    mod published_layout;

    include!("device/contract.rs");

    mod observe;

    const STOCK_SOURCE: &str = "d21b42e04ffd92b03c0afa3642725f9a2538e0849120c96be4dd3e4ea9426181";

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Release {
        schema: String,
        observer_sha256: String,
        observer_driver_sha256: String,
        gpu_uuid: String,
        projection_sha256: String,
        stock_sha256: String,
    }

    #[derive(Deserialize)]
    #[serde(deny_unknown_fields)]
    struct Prompt {
        id: usize,
        prefix: Vec<u16>,
    }

    #[derive(Serialize)]
    struct Row {
        id: usize,
        prefix_u16le_sha256: String,
        winner: u16,
        carry_i32le_sha256: String,
        shift_hist_i32le_sha256: String,
        coarse_q15: Vec<i32>,
        fine_q15_by_original_id: Vec<i32>,
        rank_by_original_id: Vec<u16>,
        mass_q48_by_original_id: Vec<u64>,
        canonical_sentinels: [(u16, u64); 3],
        pkm_slots_by_layer_head: Vec<Vec<[u32; 4]>>,
    }

    fn generate(stock: &str, output: &str) -> Result<()> {
        let source = pinned_bytes(stock, STOCK_SOURCE)?;
        let source = std::str::from_utf8(&source)?;
        let (operators, evaluator) = source
            .split_once("extern \"C\" __global__ void bfy_v4_eval_records_kernel(")
            .ok_or("stock evaluator not found")?;
        let (_, pkm_and_rest) = operators
            .split_once("__device__ void block_mhpkm_read_v4(")
            .ok_or("stock PKM reader not found")?;
        let (pkm_body, _) = pkm_and_rest
            .split_once("\n}\n")
            .ok_or("stock PKM reader end not found")?;
        let pkm_abi = "int32_t* pkm_out";
        let pkm_read = "        for (uint32_t j = tid; j < hd; j += bdim) {";
        let pkm_call = "            block_mhpkm_read_v4(";
        let pkm_call_tail = "                s_pkm_w,\n                s_buf4\n            );";
        require(
            pkm_body.matches(pkm_abi).count() == 1
                && pkm_body.matches(pkm_read).count() == 1
                && evaluator.matches(pkm_call).count() == 1
                && evaluator.matches(pkm_call_tail).count() == 1,
            "stock PKM observer anchors changed",
        )?;
        let pkm_body = pkm_body.replace(pkm_abi, "int32_t* pkm_out, uint32_t* observed_slots");
        let pkm_hook = r#"        if (observed_slots != nullptr && tid == 0U) {
            for (uint32_t k = 0U; k < (uint32_t)PKM_TOP_K; ++k) {
                observed_slots[(size_t)mh * PKM_TOP_K + k] = s_slots[k];
            }
        }
"#;
        let pkm_body = pkm_body.replace(pkm_read, &format!("{pkm_hook}{pkm_read}"));
        let evaluator = evaluator.replace(pkm_call, "            block_mhpkm_observe_v4(");
        let evaluator = evaluator.replace(
            pkm_call_tail,
            r#"                s_pkm_w,
                s_buf4,
                t + 2U == rlen
                    ? out_pkm_slots + (((size_t)r_idx * layers + l) * pkm_heads * PKM_TOP_K)
                    : nullptr
            );"#,
        );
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
    int32_t* __restrict__ out_stock_fine,
    uint32_t* __restrict__ out_pkm_slots"#,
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
            "{operators}__device__ void block_mhpkm_observe_v4({pkm_body}\n}}\n\nextern \"C\" __global__ void bfy_v4_observe_records_kernel({evaluator}"
        )?;
        Ok(())
    }

    fn collect(args: &[String], output: Option<&str>) -> Result<()> {
        let [go, go_sha, projection, condition, checkpoint, canonical, observer] = args else {
            return Err("invalid capture arguments".into());
        };
        let release: Release = serde_json::from_slice(&pinned_bytes(go, go_sha)?)?;
        require(
            release.schema == "uor-r4.4404-eval/1",
            "unexpected GO schema",
        )?;
        let executable = std::env::current_exe()?;
        pinned_bytes(
            executable.to_str().ok_or("non-UTF8 executable path")?,
            &release.observer_driver_sha256,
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
        let artifact = pinned_bytes(checkpoint, artifact_sha)?;
        let model = ButterflyV4Model::from_bytes(&artifact)?;
        require(
            (
                model.cfg.dim,
                model.cfg.layers,
                model.cfg.vocab,
                model.cfg.reglu_branches,
                model.cfg.pkm_heads,
                model.cfg.pkm_sub_keys,
                model.carry_band_code,
            ) == (1024, 6, VOCAB, 4, 8, 16, band),
            "unexpected frozen model shape",
        )?;
        let canonical = pinned_bytes(canonical, &release.stock_sha256)?;
        let observer = pinned_bytes(observer, &release.observer_sha256)?;
        let projection = pinned_bytes(projection, &release.projection_sha256)?;
        let prompts: Vec<Prompt> = std::str::from_utf8(&projection)?
            .lines()
            .map(serde_json::from_str)
            .collect::<std::result::Result<_, _>>()?;
        require(
            !prompts.is_empty() && prompts.len() <= 512,
            "invalid projection row count",
        )?;
        let mut ids = std::collections::BTreeSet::new();
        for row in &prompts {
            validate_prefix(&row.prefix)?;
            require(ids.insert(row.id), "duplicate projection row ID")?;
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
            "schema": "uor-r4.4404-first-boundary-capture/2",
            "condition": condition,
            "go_sha256": go_sha,
            "checkpoint_sha256": artifact_sha,
            "projection_sha256": &release.projection_sha256,
            "observer_driver_sha256": release.observer_driver_sha256,
            "cubins": {"canonical": release.stock_sha256, "observer": release.observer_sha256},
            "gpu_uuid": release.gpu_uuid,
            "carry_band_code": band,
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
            _ => Err("usage: v4-banded-boundary-device generate-observer STOCK_CU NEW_CU | {preflight,capture} GO GO_SHA PROJECTION ARM CHECKPOINT CANONICAL_CUBIN OBSERVER_CUBIN [NEW_OUTPUT]".into()),
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    device::execute()
}
