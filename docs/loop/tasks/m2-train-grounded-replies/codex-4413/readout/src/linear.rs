use super::*;

const ARMS: [&str; 5] = [
    "frozen",
    "stock-unmasked",
    "zero-redirection",
    "omit-asked",
    "omit-rival",
];
const STOCK: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const OBSERVER: &str = "5563858dbc7502572fc2bfa9ae8961fdb8a78bba8ca10d5f816ff5363dac0e74";
const FROZEN: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const WICK: &str = "/mnt/plexpool/uor-r4-corpus/runs";
const READOUT_STAGE: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/private-kv-linear-five-arm-v2.oXAmoa8Z";
const READOUT_MEMBERS: &str = "1dae1e78e482f0eaeff52e0d962711f6d71ab3391d63addbed9f44adbc71fdef";

fn exact(path: &Path, digest: &str) -> Result<Vec<u8>> {
    need(
        path.is_absolute() && path.canonicalize()? == path && path.symlink_metadata()?.is_file(),
        "noncanonical or nonregular release input",
    )?;
    let bytes = fs::read(path)?;
    need(is_sha(digest) && sha(&bytes) == digest, "file seal differs")?;
    Ok(bytes)
}

struct Sealed<'a> {
    dir: &'a Path,
    items: BTreeMap<String, String>,
}
impl<'a> Sealed<'a> {
    fn load(dir: &'a Path, manifest_sha: &str) -> Result<Self> {
        let bytes = exact(&dir.join("members.sha256"), manifest_sha)?;
        let mut items = BTreeMap::new();
        for line in std::str::from_utf8(&bytes)?.lines() {
            let (digest, path) = line.split_once("  ").ok_or("invalid file manifest")?;
            let name = path.strip_prefix("./").unwrap_or(path);
            need(
                is_sha(digest)
                    && !name.is_empty()
                    && Path::new(name)
                        .components()
                        .all(|c| matches!(c, std::path::Component::Normal(_)))
                    && items.insert(name.into(), digest.into()).is_none(),
                "unsafe or duplicate sealed member",
            )?;
        }
        Ok(Self { dir, items })
    }
    fn get(&self, name: &str) -> Result<Vec<u8>> {
        exact(
            &self.dir.join(name),
            self.items
                .get(name)
                .ok_or("required file is absent from seal")?,
        )
    }
}

fn str_member<'a>(value: &'a Value, key: &str) -> Result<&'a str> {
    value[key]
        .as_str()
        .ok_or_else(|| format!("missing field {key}").into())
}
fn check_capture_join(
    tok: &ByteBpeTokenizer,
    expected: &[History],
    capture: &[u8],
    manifest: &[u8],
    traces: &[(Value, Value)],
    cp: &str,
) -> Result<Vec<Capture>> {
    let manifest_data: Manifest = read(manifest)?;
    need(
        manifest_data.schema == MODEL_MANIFEST
            && manifest_data.checkpoint_sha256 == cp
            && manifest_data.tokenizer_sha256 == TOKENIZER
            && (
                manifest_data.dialogue_protocol,
                manifest_data.bos_id,
                manifest_data.eos_id,
                manifest_data.vocab_size,
            ) == (2, 0, 1, 4096),
        "ordinary manifest or native model identity differs",
    )?;
    let m_pin = sha(manifest);
    let rows: Vec<Capture> = lines(capture)?;
    need(
        rows.len() == N && expected.len() == N && traces.len() == N,
        "ordinary roster incomplete",
    )?;
    for (i, (row, (messages, trace))) in rows.iter().zip(traces).enumerate() {
        let p = &expected[i].prompt;
        need(
            *messages == serde_json::to_value(&p.messages)?
                && trace["prefix"] == json!(p.prefix)
                && trace["prefix_u16le_sha256"] == row.prefix_u16le_sha256
                && trace["checkpoint_sha256"] == cp
                && trace["manifest_sha256"] == m_pin
                && trace["tokenizer_sha256"] == TOKENIZER
                && trace["max_tokens"] == CAP
                && trace["learned_source"].is_null()
                && trace["emitted"] == json!(row.emitted)
                && trace["stop"] == json!(&row.stop)
                && trace["state_boundaries"] == json!(&row.state_boundaries)
                && row.id == i,
            "raw role, trace, captured stdout, order or checkpoint join differs",
        )?;
        validate_capture(tok, row, p, CAP)?;
    }
    Ok(rows)
}

fn decision(instrument: bool, effective: bool, counts: [usize; 5]) -> Result<&'static str> {
    need(
        counts.iter().all(|&n| n <= 2),
        "each endpoint can complete at most two articles",
    )?;
    if !instrument || counts[1] != counts[2] {
        return Ok("instrument_failed_or_incomplete");
    }
    if counts[1] == 2 {
        return Ok("stock_suffices_on_train");
    }
    if !effective {
        return Ok("descriptive_only_ineffective_or_aliased_treatment");
    }
    if counts[4] == 2 && counts[4] > counts[0] && counts[4] > counts[1] && counts[4] > counts[3] {
        return Ok("eligible_to_propose_new_train_repeat");
    }
    Ok("descriptive_only")
}

pub fn run(
    tok: &ByteBpeTokenizer,
    histories: &[History],
    projected: &[u8],
    args: &[String],
) -> Result<Value> {
    let [run, run_sha, go, gs, fit, fs, stage, stage_sha] = args else {
        return Err("expected linear-grade TOKENIZER RUN MEMBERS_SHA READOUT_GO GO_SHA READOUT_FIT FIT_SHA READOUT_STAGE STAGE_SHA".into());
    };
    let path = Path::new(run);
    need(
        stage == READOUT_STAGE && stage_sha == READOUT_MEMBERS,
        "unexpected linear readout authority",
    )?;
    need(
        path.parent() == Some(Path::new(WICK))
            && Path::new(stage).parent() == Some(Path::new(WICK)),
        "only canonical private Wick output and stage",
    )?;
    let custody = Sealed::load(path, run_sha)?;
    let build = Sealed::load(Path::new(stage), stage_sha)?;
    build.get("run-after-release.sh")?;
    let pins = build.get("native-pins.json")?;
    let go_bytes = exact(Path::new(go), gs)?;
    let fit_bytes = exact(Path::new(fit), fs)?;
    let g: Value = read(&go_bytes)?;
    let fit_doc: Value = read(&fit_bytes)?;
    let reviewer = str_member(&fit_doc, "reviewer")?.trim();
    let observed_projection = custody.get("projection.json")?;
    need(
        g["schema"] == "uor-r4.kv-linear-ordinary-go/1"
            && g["scope"] == "two-article-natural-train-only"
            && g["decision"] == "GO"
            && g["out"] == *run
            && g["cap"] == CAP
            && g["members_sha256"] == *stage_sha
            && g["native_pins_sha256"] == sha(&pins)
            && fit_doc["schema"] == "uor-r4.kv-linear-ordinary-fit/1"
            && fit_doc["scope"] == "two-article-natural-train-only"
            && fit_doc["disposition"] == "PASS"
            && fit_doc["members_sha256"] == *stage_sha
            && fit_doc["go"] == json!({"path":go,"sha256":gs})
            && !reviewer.is_empty()
            && !reviewer.eq_ignore_ascii_case(str_member(&g, "issued_by")?.trim())
            && !reviewer.eq_ignore_ascii_case(str_member(&g, "author")?.trim())
            && custody.get("authorization.go.json")? == go_bytes
            && custody.get("authorization.fit.json")? == fit_bytes
            && custody.get("exit-code")? == b"0\n"
            && read::<Value>(&observed_projection)? == read::<Value>(projected)?,
        "ordinary readout failed or detached release, projection or custody differs",
    )?;
    let binary_path = Path::new(str_member(&g["binary"], "path")?);
    need(binary_path.starts_with(stage), "wrong readout binary scope")?;
    let binary_hash = str_member(&g["binary"], "sha256")?;
    let bin = build.get(
        binary_path
            .strip_prefix(stage)?
            .to_str()
            .ok_or("bad binary path")?,
    )?;
    need(
        sha(&bin) == binary_hash,
        "reviewed readout executable differs",
    )?;
    let native: Value = read(&pins)?;
    for key in ["chat", "client", "stock"] {
        exact(
            Path::new(str_member(&native[key], "path")?),
            str_member(&native[key], "sha256")?,
        )?;
    }
    need(native["stock"]["sha256"] == STOCK, "stock pin differs")?;
    let fit_compare: Value = read(&custody.get("fit-compare.json")?)?;
    let effective = fit_compare["attributable_two_arm_weight_contrast"]
        .as_bool()
        .ok_or("missing fit classification")?;
    need(
        fit_compare["schema"] == "uor-r4.kv-cross-arm-verifier/1"
            && fit_compare["stock_null_exact"] == true,
        "failed fitted baseline or absent checks",
    )?;
    let summary: Value = read(&custody.get("replay.json")?)?;
    let fit_scope: Value = read(&custody.get("fit-readout-scope.json")?)?;
    let summary_arms = summary["arms"].as_array().ok_or("missing replay summary")?;
    need(
        summary["schema"] == "uor-r4.kv-linear-five-arm-ordinary/1"
            && summary["fit_scope"] == fit_scope
            && fit_scope["stock_null_exact"] == true
            && fit_scope["directional_weight_contrast_eligible"] == effective
            && fit_scope["ordinary_weight_contrast_scope"]
                == (if effective {
                    "eligible_for_directional_grading"
                } else {
                    "descriptive_only"
                })
            && summary_arms.len() == ARMS.len(),
        "missing appointed linear readout arms",
    )?;
    let projection_pin = sha(&observed_projection);
    let mut reports = Vec::new();
    let mut captures = Vec::new();
    let mut counts = [0usize; 5];
    let mut checkpoints = Vec::new();
    for (i, arm) in ARMS.iter().enumerate() {
        let pin = &g["checkpoints"][arm];
        let cp = str_member(pin, "sha256")?;
        let checkpoint = exact(Path::new(str_member(pin, "path")?), cp)?;
        need(
            checkpoint.len() == 21734468
                && checkpoint.starts_with(b"UORBFY04")
                && (i != 0 || cp == FROZEN),
            "ordinary checkpoint native artifact or frozen identity differs",
        )?;
        checkpoints.push(cp);
        let replay: Value = read(&custody.get(&format!("{arm}/replay.json"))?)?;
        let stock: Value = read(&custody.get(&format!("{arm}/free-parity.json"))?)?;
        let capture = custody.get(&format!("{arm}/ordinary/capture.jsonl"))?;
        let capture_sha = sha(&capture);
        let m = custody.get(&format!("{arm}/ordinary/manifest.json"))?;
        let raw = (0..N)
            .map(|j| {
                Ok((
                    read::<Value>(&custody.get(&format!("{arm}/ordinary/{j}.messages.json"))?)?,
                    read::<Value>(&custody.get(&format!("{arm}/ordinary/{j}.trace.json"))?)?,
                ))
            })
            .collect::<Result<Vec<_>>>()?;
        let rows = check_capture_join(tok, histories, &capture, &m, &raw, cp)?;
        let rr = replay["rows"]
            .as_array()
            .ok_or("missing row replay receipts")?;
        need(
            summary_arms[i] == replay
                && replay["arm"] == *arm
                && replay["schema"] == "uor-r4.kv-linear-ordinary-arm/1"
                && replay["checkpoint_sha256"] == cp
                && replay["projection_sha256"] == projection_pin
                && replay["ordinary_capture_sha256"] == capture_sha
                && replay["go_sha256"] == *gs
                && replay["stock_sha256"] == STOCK
                && replay["observer_sha256"] == OBSERVER
                && replay["ordinary_boundary_and_trace_match"] == true
                && rr.len() == N
                && stock["rows"] == N
                && stock["checkpoint_sha256"] == cp
                && stock["projection_sha256"] == projection_pin
                && stock["ordinary_capture_sha256"] == capture_sha
                && stock["stock_cubin_sha256"] == STOCK
                && stock["stock_self_fed_cuda_matches"] == true
                && stock["state_boundaries"]
                    == rows.iter().map(|r| r.state_boundaries.len()).sum::<usize>(),
            "parity did not authenticate the actual grade capture",
        )?;
        for (j, (replayed, row)) in rr.iter().zip(&rows).enumerate() {
            let mut history = histories[j].prompt.prefix.clone();
            history.extend(row.emitted.iter().copied().take_while(|&x| x > 1));
            need(
                replayed["row"] == j
                    && replayed["consumed"] == history.len()
                    && replayed["history_u16le_sha256"] == ids_sha(&history)
                    && replayed["stop"] == json!(&row.stop)
                    && replayed["ordinary_boundaries"] == row.state_boundaries.len(),
                "replayed history/stop/boundary join differs",
            )?;
        }
        let score = grade(tok, histories, &rows);
        counts[i] = score["by_article"]
            .as_array()
            .ok_or("missing per-article grade")?
            .iter()
            .filter(|r| r["all_six_exact"] == true)
            .count();
        reports.push(
            json!({"arm":arm,"checkpoint_sha256":cp,"capture_sha256":capture_sha,
            "replay_sha256":sha(&custody.get(&format!("{arm}/replay.json"))?),
            "stock_self_feed_sha256":sha(&custody.get(&format!("{arm}/free-parity.json"))?),
            "complete_articles":counts[i],"result":score}),
        );
        captures.push(capture);
    }
    need(
        captures[1] == captures[2] && checkpoints[1] == checkpoints[2],
        "stock/null ordinary artifacts differ",
    )?;
    for i in 0..ARMS.len() {
        for j in 0..i {
            if checkpoints[i] == checkpoints[j] {
                need(
                    captures[i] == captures[j],
                    "same checkpoint produced different capture",
                )?;
            }
        }
    }
    let mut aliases = Vec::new();
    for i in 0..ARMS.len() {
        for j in 0..i {
            if checkpoints[i] == checkpoints[j] {
                aliases.push([ARMS[j], ARMS[i]]);
            }
        }
    }
    need(
        !effective
            || (checkpoints[3] != checkpoints[4]
                && checkpoints[3] != checkpoints[1]
                && checkpoints[4] != checkpoints[1]),
        "directional eligibility contradicts actual weight aliases",
    )?;
    Ok(
        json!({"schema":"uor-r4.73-single-source-linear-ordinary-grade/1","cohort":"train",
        "arms":reports,"decision":decision(true,effective,counts)?,"checkpoint_aliases":aliases,
        "attributable_two_arm_weight_contrast":effective,"stock_null_exact":true,
        "histories_per_arm":N,"total_grade_observations":60,"cap":CAP,
        "physical_replay_members_sha256":run_sha,"readout_go_sha256":gs,"readout_fit_sha256":fs,
        "readout_stage_members_sha256":stage_sha,"projection_sha256":projection_pin,"packet_members_sha256":PACKET,
        "full_native_parity_qualified":false,"held_opened":false}),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn decisions_keep_inert_counts_and_reject_null_mismatch() {
        assert_eq!(
            decision(true, true, [0, 1, 1, 1, 2]).unwrap(),
            "eligible_to_propose_new_train_repeat"
        );
        assert_eq!(
            decision(true, false, [0, 1, 1, 1, 2]).unwrap(),
            "descriptive_only_ineffective_or_aliased_treatment"
        );
        assert_eq!(
            decision(true, false, [0, 2, 2, 1, 2]).unwrap(),
            "stock_suffices_on_train"
        );
        assert_eq!(
            decision(true, true, [0, 1, 0, 1, 2]).unwrap(),
            "instrument_failed_or_incomplete"
        );
        assert_eq!(
            decision(true, true, [0, 1, 1, 2, 2]).unwrap(),
            "descriptive_only"
        );
    }

    #[test]
    fn ordinary_join_rejects_wrong_trace_bytes_or_row() -> Result<()> {
        let path="/mnt/plexpool/uor-r4-corpus/runs/codex-4395-full-reply.BU5MmM4b/dispatch/inputs/tokenizer.json";
        let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(path), TOKENIZER)?)
            .ok_or("test requires existing pinned tokenizer")?;
        let prompt = |id| {
            serde_json::from_value::<Prompt>(
                json!({"id":id,"messages":[{"role":"user","content":"synthetic test"}],"prefix":[0,23,25]}),
            )
        };
        let rows = (0..N)
            .map(|i| {
                Ok(History {
                    id: i,
                    prompt: prompt(i)?,
                    prefix_u16le_sha256: ids_sha(&[0, 23, 25]),
                    pair_id: "planted".into(),
                    edition: i % 6 / 2,
                    question_slot: i % 2,
                    input_ids: vec![],
                    target_ids: vec![34, 1],
                    response_mask: vec![],
                    question_swap_row_id: i ^ 1,
                    same_question_edition_row_ids: [0, 2, 4],
                })
            })
            .collect::<Result<Vec<_>>>()?;
        let cp = "planted";
        let manifest = serde_json::to_vec(
            &json!({"schema":MODEL_MANIFEST,"checkpoint_sha256":cp,"tokenizer_sha256":TOKENIZER,
            "dialogue_protocol":2,"bos_id":0,"eos_id":1,"vocab_size":4096}),
        )?;
        let mut captured=(0..N).map(|i| json!({"id":i,"prefix_u16le_sha256":ids_sha(&[0,23,25]),
            "response_bytes":tok.decode_bytes(&[34]),"emitted":[34,1],"stop":"eos",
            "state_boundaries":[{"tokens_seen":3,"carry_i32le_sha256":sha(b"c"),"shift_hist_i32le_sha256":sha(b"s")},
                                {"tokens_seen":4,"carry_i32le_sha256":sha(b"C"),"shift_hist_i32le_sha256":sha(b"S")}]
        })).collect::<Vec<_>>();
        let mut raw = captured
            .iter()
            .zip(&rows)
            .map(|(v, h)| {
                let mut t = v.clone();
                t["prefix"] = json!([0, 23, 25]);
                t["checkpoint_sha256"] = json!(cp);
                t["manifest_sha256"] = json!(sha(&manifest));
                t["tokenizer_sha256"] = json!(TOKENIZER);
                t["max_tokens"] = json!(CAP);
                (json!(&h.prompt.messages), t)
            })
            .collect::<Vec<_>>();
        let encode = |v: &[Value]| {
            v.iter()
                .map(Value::to_string)
                .collect::<Vec<_>>()
                .join("\n")
                .into_bytes()
        };
        assert_eq!(
            check_capture_join(&tok, &rows, &encode(&captured), &manifest, &raw, cp)?.len(),
            12
        );
        assert_eq!(
            grade(
                &tok,
                &rows,
                &check_capture_join(&tok, &rows, &encode(&captured), &manifest, &raw, cp)?
            )["strict_exact_through_eos"],
            12
        );
        captured[0]["response_bytes"] = json!([0]);
        assert!(check_capture_join(&tok, &rows, &encode(&captured), &manifest, &raw, cp).is_err());
        captured[0]["response_bytes"] = json!(tok.decode_bytes(&[34]));
        assert!(
            check_capture_join(&tok, &rows, &encode(&captured[..11]), &manifest, &raw, cp).is_err()
        );
        raw[0].1["stop"] = json!("cap");
        assert!(check_capture_join(&tok, &rows, &encode(&captured), &manifest, &raw, cp).is_err());
        raw[0].1["stop"] = json!("eos");
        captured[0]["id"] = json!(7);
        assert!(check_capture_join(&tok, &rows, &encode(&captured), &manifest, &raw, cp).is_err());
        Ok(())
    }
}
