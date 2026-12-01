#[derive(Deserialize)]
struct Truth {
    id: usize,
    pair: usize,
    split: String,
    domain: String,
    expected: Vec<u16>,
    identity: serde_json::Value,
}
#[derive(Default, Serialize)]
struct Counts {
    rows: usize,
    correct_opening: usize,
    exact: usize,
    both_opening: usize,
    both_exact: usize,
    both_exchanged_opening: usize,
    both_exchanged_exact: usize,
    exchanged_opening: usize,
    exchanged_exact: usize,
    natural_eos: usize,
    cap: usize,
    invalid_bos: usize,
    same_opening: usize,
    same_stream: usize,
    last_color_matches_opening: usize,
    last_color_oracle_correct: usize,
    first_wrong_offsets: BTreeMap<usize, usize>,
}
fn first_error(expected: &[u16], got: &[u16]) -> Option<usize> {
    (0..expected.len().max(got.len())).find(|&i| expected.get(i) != got.get(i))
}
fn exact(expected: &[u16], row: &Output) -> bool {
    row.stop == Stop::Eos && row.emitted == expected
}

fn score_paired(
    inputs: &Inputs,
    pin: &str,
    truth_path: &str,
    truth_pin: &str,
    ordinary: &str,
    physical: &str,
    output: &str,
) -> Result<()> {
    let bytes = pinned(truth_path, truth_pin)?;
    let truth = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str::<Truth>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    require(
        truth.len() == 64
            && truth.iter().enumerate().all(|(i, t)| {
                t.id == i
                    && t.pair == i / 2
                    && t.domain
                        == if (i / 2) % 2 == 0 {
                            "synthetic"
                        } else {
                            "squad_train"
                        }
                    && t.split == if i < 32 { "fit" } else { "development" }
                    && (2..=CAP).contains(&t.expected.len())
                    && t.expected.last() == Some(&1)
                    && t.expected[..t.expected.len() - 1]
                        .iter()
                        .all(|&v| v > 1 && usize::from(v) < VOCAB)
            }),
        "invalid split, group or expected original IDs",
    )?;
    let mut summaries = BTreeMap::new();
    let mut details = BTreeMap::new();
    for arm in ARMS {
        let read = |root, backend, hash: &str| -> Result<Captures> {
            let c: Captures =
                serde_json::from_slice(&fs::read(arm_file(root, arm, "capture.json"))?)?;
            require(
                c.schema == "uor-r4.4390-reply-captures/1"
                    && c.backend == backend
                    && c.backend_sha256 == hash
                    && c.release_sha256 == pin
                    && c.checkpoint_sha256 == inputs.checkpoint(arm)?
                    && c.projection_sha256 == inputs.release.projection_sha256
                    && c.rows.len() == CASES,
                "capture identity mismatch",
            )?;
            for (q, r) in inputs.cases.iter().zip(&c.rows) {
                inputs.validate(q, r)?;
            }
            Ok(c)
        };
        let a = read(ordinary, ORDINARY, &inputs.release.chat_sha256)?;
        let b = read(physical, PHYSICAL, &inputs.release.client_sha256)?;
        require(a.rows == b.rows, "ordinary/physical mismatch")?;
        let mut groups: BTreeMap<String, Counts> = BTreeMap::new();
        let mut tape = Vec::new();
        for i in (0..CASES).step_by(2) {
            let left = &a.rows[i];
            let right = &a.rows[i + 1];
            let a_id = truth[i].expected[0];
            let b_id = truth[i + 1].expected[0];
            require(a_id != b_id, "pair does not switch first tokens")?;
            let g = groups
                .entry(format!("{}-{}", truth[i].split, truth[i].domain))
                .or_default();
            g.both_opening += usize::from(left.emitted[0] == a_id && right.emitted[0] == b_id);
            g.both_exact += usize::from(
                exact(&truth[i].expected, left) && exact(&truth[i + 1].expected, right),
            );
            g.both_exchanged_opening +=
                usize::from(left.emitted[0] == b_id && right.emitted[0] == a_id);
            g.both_exchanged_exact += usize::from(
                exact(&truth[i + 1].expected, left) && exact(&truth[i].expected, right),
            );
            g.same_opening += usize::from(left.emitted[0] == right.emitted[0]);
            g.same_stream += usize::from(left.emitted == right.emitted);
            for j in [i, i + 1] {
                let t = &truth[j];
                let other = &truth[j ^ 1];
                let got = &a.rows[j];
                g.rows += 1;
                g.correct_opening += usize::from(got.emitted[0] == t.expected[0]);
                g.exact += usize::from(exact(&t.expected, got));
                g.exchanged_opening += usize::from(got.emitted[0] == other.expected[0]);
                g.exchanged_exact += usize::from(exact(&other.expected, got));
                match got.stop {
                    Stop::Eos => g.natural_eos += 1,
                    Stop::Cap => g.cap += 1,
                    Stop::InvalidBos => g.invalid_bos += 1,
                }
                let last = if t.domain == "synthetic" {
                    let reverse = t.identity["reverse_fact_order"]
                        .as_bool()
                        .ok_or("no fact order")?;
                    let color = if reverse { a_id } else { b_id };
                    g.last_color_matches_opening += usize::from(color == got.emitted[0]);
                    g.last_color_oracle_correct += usize::from(color == t.expected[0]);
                    Some(color)
                } else {
                    None
                };
                let err = first_error(&t.expected, &got.emitted);
                if let Some(offset) = err {
                    *g.first_wrong_offsets.entry(offset).or_default() += 1;
                }
                tape.push(serde_json::json!({"id":j,"target":t.expected,"emitted":got.emitted,"stop":got.stop,"last_color":last,
                    "wrong":err.map(|k|serde_json::json!({"offset":k,"expected":t.expected.get(k),"got":got.emitted.get(k)}))}));
            }
        }
        summaries.insert(arm, groups);
        details.insert(arm, tape);
    }
    write_json(
        Path::new(output),
        &serde_json::json!({"go_sha256":pin,"truth_sha256":truth_pin,"summary":summaries,"rows":details}),
    )
}
#[cfg(test)]
mod score_controls {
    use super::*;
    #[test]
    fn reference_errors_include_eos_and_missing_tokens() {
        assert_eq!(first_error(&[677, 1], &[677, 1]), None);
        assert_eq!(first_error(&[677, 1], &[924, 1]), Some(0));
        assert_eq!(first_error(&[677, 1], &[677, 923, 1]), Some(1));
        assert_eq!(first_error(&[677, 1], &[677]), Some(1));
    }
}

#[cfg(test)]
mod panel_controls {
    use super::*;
    #[test]
    #[ignore = "requires the released public projection, private grade roster and tokenizer"]
    fn planted_complete_pairs_and_swapped_pairs() -> Result<()> {
        let dir = PathBuf::from(std::env::var("UOR_TEST_4398_PANEL")?);
        let out = PathBuf::from(std::env::var("UOR_TEST_4398_NEW_OUTPUT")?);
        fs::create_dir(&out)?;
        let truth_path = dir.join("truth.jsonl");
        let truth_bytes = pinned(
            truth_path.to_str().unwrap(),
            "31668f0d00cde23891d0344d1202e34525c1a44bb9ac07cf74187fc200c11741",
        )?;
        let truth = std::str::from_utf8(&truth_bytes)?
            .lines()
            .map(serde_json::from_str::<Truth>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let projection = dir.join("client/projection.jsonl");
        let go_path = out.join("planted-go.json");
        let cases_pin = "f52b53a9ab6223bb2b9442d1a8987af3379b28f5c69b0cc2a36ebfa29ae6aca4";
        let go = serde_json::json!({"schema":"uor-r4.4398-eval/1","checkpoints":{"frozen":FROZEN,"true":digest(b"planted true"),"exchanged":digest(b"planted exchanged")},"client_sha256":digest(b"fixture"),"chat_sha256":CHAT,"cubin_sha256":CANONICAL_CUBIN,"projection_sha256":cases_pin,"gpu_uuid":"GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"});
        write_json(&go_path, &go)?;
        let pin = digest(&fs::read(&go_path)?);
        let inputs = load_paired(
            go_path.to_str().unwrap(),
            &pin,
            projection.to_str().unwrap(),
            &std::env::var("UOR_TEST_4398_TOKENIZER")?,
        )?;
        role_files(&inputs, projection.to_str().unwrap())?;
        for (backend, hash) in [
            (ORDINARY, CHAT),
            (PHYSICAL, inputs.release.client_sha256.as_str()),
        ] {
            for arm in ARMS {
                let loc = out.join(backend).join(arm);
                fs::create_dir_all(&loc)?;
                let mut rows = Vec::new();
                for (i, c) in inputs.cases.iter().enumerate() {
                    let (ids, stop) = match arm {
                        "true" => (truth[i].expected.clone(), Stop::Eos),
                        "exchanged" => (truth[i ^ 1].expected.clone(), Stop::Eos),
                        _ => (vec![truth[i].expected[0]; CAP], Stop::Cap),
                    };
                    let content = content_ids(&ids, stop);
                    let response_bytes = inputs.decode(content);
                    let state_boundaries = (0..=content.len())
                        .map(|k| Boundary {
                            tokens_seen: c.prefix.len() + k,
                            carry_i32le_sha256: digest(b"planted carry"),
                            shift_hist_i32le_sha256: digest(b"planted shift"),
                        })
                        .collect();
                    rows.push(Output {
                        id: i,
                        prefix_u16le_sha256: prefix_hash(&c.prefix),
                        emitted: ids,
                        stop,
                        response_bytes,
                        state_boundaries,
                    });
                }
                write_capture(
                    &loc.join("capture.json"),
                    &pin,
                    inputs.checkpoint(arm)?,
                    cases_pin,
                    (backend, hash),
                    rows,
                )?;
            }
        }
        let grade = out.join("grade.json");
        score_paired(
            &inputs,
            &pin,
            truth_path.to_str().unwrap(),
            &digest(&truth_bytes),
            out.join(ORDINARY).to_str().unwrap(),
            out.join(PHYSICAL).to_str().unwrap(),
            grade.to_str().unwrap(),
        )?;
        let results: serde_json::Value = serde_json::from_slice(&fs::read(grade)?)?;
        for key in [
            "fit-synthetic",
            "fit-squad_train",
            "development-synthetic",
            "development-squad_train",
        ] {
            let result = |arm: &str| &results["summary"][arm][key];
            assert_eq!(result("true")["both_exact"], 8);
            assert_eq!(result("exchanged")["both_exact"], 0);
            assert_eq!(result("exchanged")["both_exchanged_exact"], 8);
            assert_eq!(result("frozen")["both_opening"], 8);
            assert_eq!(result("frozen")["exact"], 0);
            assert_eq!(result("frozen")["cap"], 16);
        }
        Ok(())
    }
}
