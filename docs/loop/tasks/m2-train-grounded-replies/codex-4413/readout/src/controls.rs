fn make_manifest(dir: &Path, names: &BTreeSet<String>, repeated: bool) -> Result<String> {
    let mut lines = String::new();
    for name in names {
        let line = format!("{}  {name}\n", sha(&ordinary_file(dir, name)?));
        lines.push_str(&line);
        if repeated && name == "1.trace.json" {
            lines.push_str(&line);
        }
    }
    create(&dir.join("members.sha256"), lines.as_bytes())?;
    Ok(sha(lines.as_bytes()))
}

fn synthetic_capture(
    tok: &ByteBpeTokenizer,
    rows: &[History],
    proj: &[u8],
    dir: &Path,
    checkpoint: &Path,
    client: &Path,
    kind: &str,
) -> Result<String> {
    fs::create_dir(dir)?;
    let cap = if kind == "exact_looking_cap" { 5 } else { CAP };
    let manifest = Manifest {
        schema: MODEL_MANIFEST.into(),
        checkpoint_sha256: sha(&fs::read(checkpoint)?),
        tokenizer_sha256: TOKENIZER.into(),
        dialogue_protocol: 2,
        bos_id: 0,
        eos_id: 1,
        vocab_size: 4096,
    };
    let manifest_bytes = json(&manifest)?;
    create(&dir.join("manifest.json"), &manifest_bytes)?;
    let meta = Meta {
        schema: CAPTURE.into(),
        capture_origin: "planted_only".into(),
        packet_sha256: PACKET.into(),
        projection_sha256: sha(proj),
        tokenizer_sha256: TOKENIZER.into(),
        client_sha256: sha(&fs::read(client)?),
        checkpoint_sha256: manifest.checkpoint_sha256.clone(),
        manifest_sha256: sha(&manifest_bytes),
        cap,
    };
    create(&dir.join("capture.meta.json"), &json(&meta)?)?;
    for (i, row) in rows.iter().enumerate() {
        let original = row.same_question_edition_row_ids[0];
        let target = match kind {
            "rival" => row.question_swap_row_id,
            "prior" => blind_best(rows, i, true),
            "ignore_question" => blind_best(rows, i, false),
            "one_local_flip" if i != 2 => original,
            "one_article" if i >= 6 => original,
            _ => i,
        };
        let mut emitted = rows[target].target_ids.clone();
        if kind == "wrong_valid_id" && i == 0 {
            emitted[4] ^= 1;
        }
        let stop = if kind == "exact_looking_cap" {
            emitted.pop();
            Stop::Cap
        } else {
            Stop::Eos
        };
        let content = content_ids(&emitted);
        let mut stdout = tok.decode_bytes(&content);
        let trace_row = if kind == "duplicate_trace" && i == 1 {
            &rows[0]
        } else {
            row
        };
        let prefix = trace_row.prompt.prefix.clone();
        let mut trace = Trace {
            prefix_u16le_sha256: ids_sha(&prefix),
            emitted,
            stop,
            max_tokens: cap,
            vocab_size: 4096,
            bos_id: 0,
            eos_id: 1,
            checkpoint_sha256: meta.checkpoint_sha256.clone(),
            manifest_sha256: meta.manifest_sha256.clone(),
            tokenizer_sha256: TOKENIZER.into(),
            state_boundaries: (0..=content.len())
                .map(|step| Boundary {
                    tokens_seen: prefix.len() + step,
                    carry_i32le_sha256: sha(format!("planted-carry-{i}-{step}").as_bytes()),
                    shift_hist_i32le_sha256: sha(format!("planted-shift-{i}-{step}").as_bytes()),
                })
                .collect(),
            prefix,
        };
        let mut messages = serde_json::to_value(&row.prompt.messages)?;
        if i == 0 {
            match kind {
                "wrong_stdout" => stdout.push(b'!'),
                "wrong_tokenizer" => trace.tokenizer_sha256 = "0".repeat(64),
                "wrong_checkpoint" => trace.checkpoint_sha256 = "0".repeat(64),
                "wrong_trace_manifest" => trace.manifest_sha256 = "0".repeat(64),
                "wrong_prefix" => trace.prefix[1] ^= 1,
                "wrong_message" => messages[0]["role"] = json!("assistant"),
                "wrong_boundary" => trace.state_boundaries[0].tokens_seen += 1,
                "illegal_id" => trace.emitted[0] = 4096,
                "fake_eos" => {
                    trace.emitted.pop();
                }
                _ => {}
            }
        }
        create(&dir.join(format!("{i}.messages.json")), &json(&messages)?)?;
        create(&dir.join(format!("{i}.trace.json")), &json(&trace)?)?;
        create(&dir.join(format!("{i}.stdout")), &stdout)?;
    }
    let mut names = expected_capture_files();
    if kind == "missing_row" {
        // The capture manifest simply omits a required row member.
        names.remove("11.trace.json");
    }
    let pin = make_manifest(dir, &names, kind == "duplicate_member")?;
    if kind == "extra_row" {
        create(&dir.join("12.trace.json"), b"{}")?;
    }
    Ok(pin)
}

fn decoding_control(tok: &ByteBpeTokenizer, rows: &[History]) -> Result<Value> {
    let prompt = &rows[0].prompt;
    // Find a vocabulary piece with the same bytes as a sequence of ordinary
    // one-byte pieces. The independent case remains synthetic.
    let all: Vec<_> = (2..4096).map(|id| (id, tok.decode_bytes(&[id]))).collect();
    let singles: BTreeMap<_, _> = all
        .iter()
        .filter(|(_, p)| p.len() == 1)
        .map(|(id, p)| (p[0], *id))
        .collect();
    let alternatives = rows
        .iter()
        .filter(|row| {
            let bytes = tok.decode_bytes(&content_ids(&row.target_ids));
            let mut paths = vec![0u8; bytes.len() + 1];
            paths[bytes.len()] = 1;
            for i in (0..bytes.len()).rev() {
                paths[i] = all
                    .iter()
                    .filter(|(_, p)| !p.is_empty() && bytes[i..].starts_with(p))
                    .map(|(_, p)| paths[i + p.len()])
                    .fold(0u8, |n, x| (n + x).min(2));
            }
            paths[0] > 1
        })
        .count();
    let (token, bytes) = all
        .iter()
        .find(|(_, p)| p.len() > 1 && p.len() <= 8 && p.iter().all(|b| singles.contains_key(b)))
        .ok_or("no finite alternative segmentation in pinned vocabulary")?;
    let expected = vec![*token as u16, 1];
    let mut emitted: Vec<_> = bytes.iter().map(|b| singles[b] as u16).collect();
    emitted.push(1);
    let cap = Capture {
        id: prompt.id,
        prefix_u16le_sha256: ids_sha(&prompt.prefix),
        response_bytes: bytes.clone(),
        state_boundaries: (0..emitted.len())
            .map(|step| Boundary {
                tokens_seen: prompt.prefix.len() + step,
                carry_i32le_sha256: "0".repeat(64),
                shift_hist_i32le_sha256: "1".repeat(64),
            })
            .collect(),
        emitted,
        stop: Stop::Eos,
    };
    validate_capture(tok, &cap, prompt, CAP)?;
    need(
        first_wrong(&cap.emitted, &expected) == Some(0)
            && cap.response_bytes == tok.decode_bytes(&content_ids(&expected)),
        "alternative decoded bytes lost or merged with strict exact IDs",
    )?;
    Ok(
        json!({"valid_decoder_bytes":true,"natural_eos":true,"strict_ids_exact":false,
        "first_wrong_at":0,"history_independent":true,"reference_rows_with_alternate_encoding":alternatives}),
    )
}

fn controls(tok: &ByteBpeTokenizer, rows: &[History], proj: &[u8], out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let client = out.join("planted-client.bytes");
    let checkpoint = out.join("planted-checkpoint.bytes");
    create(
        &client,
        b"PLANTED synthetic executable identity, never executed\n",
    )?;
    create(
        &checkpoint,
        b"PLANTED synthetic model identity, never loaded\n",
    )?;
    let mut scored = BTreeMap::new();
    let edit_ceiling = blind_ceiling(rows, true);
    let question_ceiling = blind_ceiling(rows, false);
    need(
        edit_ceiling == (8, 68) && question_ceiling == (6, 66),
        "field-blind ceilings differ",
    )?;
    for a in rows {
        for b in rows {
            let suffix = |r: &History| r.prompt.prefix.len() - 64;
            need(
                (a.prompt.prefix[suffix(a)..] == b.prompt.prefix[suffix(b)..])
                    == (blind_group(a, true) == blind_group(b, true)),
                "last-64 partition differs",
            )?;
        }
    }
    for (kind, exact, articles, rivals, flips, unchanged, prior, capped) in [
        ("exact", 12, 2, 0, 4, 4, 0, 0),
        ("rival", 0, 0, 12, 0, 0, 0, 0),
        ("prior", 8, 0, 0, 0, 4, 4, 0),
        ("ignore_question", 6, 0, 6, 2, 2, 0, 0),
        ("one_local_flip", 9, 0, 0, 1, 4, 3, 0),
        ("one_article", 10, 1, 0, 2, 4, 2, 0),
        ("wrong_valid_id", 11, 1, 0, 3, 3, 0, 0),
        ("exact_looking_cap", 0, 0, 0, 0, 0, 0, 12),
    ] {
        let folder = out.join(kind);
        let pin = synthetic_capture(tok, rows, proj, &folder, &checkpoint, &client, kind)?;
        let (_, records) = captures(
            tok,
            rows,
            proj,
            &folder,
            &pin,
            &client,
            &checkpoint,
            "planted_only",
        )?;
        let g = grade(tok, rows, &records);
        let by = g["by_article"].as_array().ok_or("no per-article grades")?;
        let dirs: Vec<_> = by
            .iter()
            .flat_map(|a| a["edit_directions"].as_array().unwrap())
            .collect();
        let all = by.iter().filter(|a| a["all_six_exact"] == true).count();
        let count = |key: &str| dirs.iter().filter(|d| d[key] == true).count();
        need(
            g["strict_exact_through_eos"] == exact
                && all == articles
                && g["same_edition_rival_exact_through_eos"] == rivals
                && count("exact_edit_flip") == flips
                && count("exact_unaffected_invariance") == unchanged
                && count("repeated_prior_reference") == prior
                && g["cap_exact_looking_bytes"] == capped,
            &format!("unexpected planted grade: {kind}"),
        )?;
        if kind == "rival" {
            need(
                by.iter().all(|a| a["symmetric_wrong_source_editions"] == 3)
                    && count("raw_edit_changed") == 0
                    && count("raw_unaffected_invariance") == 0,
                "rival control did not distinguish raw vs correct edit response",
            )?;
        }
        if kind == "wrong_valid_id" {
            need(
                g["first_wrong"].as_array().unwrap().len() == 1
                    && g["first_wrong"][0]["offset"] == 4
                    && g["first_wrong"][0]["expected_original_id"]
                        != g["first_wrong"][0]["emitted_original_id"],
                "valid wrong ID did not fail at the intended election",
            )?;
        }
        if kind == "exact_looking_cap" {
            need(
                g["first_wrong_histogram"]["5"] == 12
                    && g["first_wrong"].as_array().unwrap().iter().all(|r| {
                        r["expected_original_id"] == 1 && r["emitted_original_id"].is_null()
                    }),
                "capped text was mistaken for natural EOS",
            )?;
        }
        create(&out.join(format!("{kind}.score.json")), &json(&g)?)?;
        scored.insert(kind,json!({"strict":exact,"articles_6_of_6":articles,"rivals":rivals,"strict_edit_flips":flips,
                        "strict_unaffected_invariance":unchanged,"prior_answers":prior,"capped_exact_looking":capped,"exact_by_reference_role":g["exact_by_reference_role"]}));
    }
    let mut rejected = BTreeMap::new();
    for (kind, reason) in [
        ("wrong_stdout", "boundary, termination"),
        ("wrong_tokenizer", "trace identity"),
        ("wrong_checkpoint", "trace identity"),
        ("wrong_trace_manifest", "trace identity"),
        ("wrong_prefix", "trace identity"),
        ("wrong_message", "trace identity"),
        ("wrong_boundary", "boundary, termination"),
        ("illegal_id", "boundary, termination"),
        ("fake_eos", "boundary, termination"),
        ("duplicate_trace", "trace identity"),
        ("duplicate_member", "duplicate manifest member"),
        ("missing_row", "missing required member"),
        ("extra_row", "unlisted or missing"),
    ] {
        let folder = out.join(kind);
        let pin = synthetic_capture(tok, rows, proj, &folder, &checkpoint, &client, kind)?;
        let error = captures(
            tok,
            rows,
            proj,
            &folder,
            &pin,
            &client,
            &checkpoint,
            "planted_only",
        )
        .err()
        .ok_or("invalid planted bundle was accepted")?;
        need(
            error.to_string().contains(reason),
            &format!("wrong rejection for {kind}: {error}"),
        )?;
        rejected.insert(kind, true);
    }
    let folder = out.join("wrong_pin");
    let pin = synthetic_capture(tok, rows, proj, &folder, &checkpoint, &client, "exact")?;
    need(
        captures(
            tok,
            rows,
            proj,
            &folder,
            &"0".repeat(64),
            &client,
            &checkpoint,
            "planted_only",
        )
        .is_err()
            && captures(
                tok,
                rows,
                proj,
                &folder,
                &pin,
                &client,
                &checkpoint,
                "ordinary_client",
            )
            .is_err(),
        "wrong trusted pin or planted/live identity accepted",
    )?;
    need(
        captures(
            tok,
            rows,
            proj,
            &folder,
            &pin,
            &checkpoint,
            &checkpoint,
            "planted_only",
        )
        .is_err()
            && captures(
                tok,
                rows,
                proj,
                &folder,
                &pin,
                &client,
                &client,
                "planted_only",
            )
            .is_err(),
        "wrong executable or checkpoint artifact bytes accepted",
    )?;
    rejected.insert("wrong_executable_artifact", true);
    rejected.insert("wrong_checkpoint_artifact", true);
    rejected.insert("incorrect_trusted_members_digest", true);
    rejected.insert("planted_bundle_presented_as_ordinary", true);
    let report = json!({"schema":"uor-r4.4411-natural-credit-ordinary-controls/1", "origin":"planted_only",
        "packet_sha256":PACKET,"projection_sha256":sha(proj),
        "field_blind_maxima":{"reference_rows":12,"teacher_forced_targets":72,"ignore_edit_or_last64":edit_ceiling,"ignore_question":question_ceiling,"ties":"first_reference_in_packet"},"scores":scored,"rejected":rejected,
        "independent_valid_decoding":decoding_control(tok,rows)?, "model_calls":0});
    create(&out.join("aggregate.json"), &json(&report)?)?;
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}

fn blind_group(row: &History, ignore_edit: bool) -> (usize, usize) {
    (
        row.id / 6,
        if ignore_edit {
            row.question_slot
        } else {
            row.edition
        },
    )
}

fn blind_best(rows: &[History], i: usize, ignore_edit: bool) -> usize {
    let group = blind_group(&rows[i], ignore_edit);
    let candidates: Vec<_> = rows
        .iter()
        .filter(|r| blind_group(r, ignore_edit) == group)
        .collect();
    candidates
        .iter()
        .max_by_key(|r| {
            (
                candidates
                    .iter()
                    .filter(|other| other.target_ids == r.target_ids)
                    .count(),
                std::cmp::Reverse(r.id),
            )
        })
        .expect("group includes its own row")
        .id
}

fn blind_ceiling(rows: &[History], ignore_edit: bool) -> (usize, usize) {
    let whole = rows
        .iter()
        .filter(|r| r.target_ids == rows[blind_best(rows, r.id, ignore_edit)].target_ids)
        .count();
    let mut next = BTreeMap::new();
    for row in rows {
        for (t, &answer) in row.target_ids.iter().enumerate() {
            let histogram = next
                .entry((blind_group(row, ignore_edit), row.target_ids[..t].to_vec()))
                .or_insert_with(BTreeMap::new);
            *histogram.entry(answer).or_insert(0usize) += 1;
        }
    }
    let teacher = next
        .values()
        .map(|counts| counts.values().copied().max().unwrap())
        .sum();
    (whole, teacher)
}
