// The 4390 implementation supplies the shipping command's manifest and trace
// contract, tokenizer, validation and output serialization.
#![allow(dead_code)]
include!("../../../codex-4390/eval/src/main.rs");

const SUBSET_ROWS: usize = 16;
const ROSTER_SCHEMA: &str = "uor-v4-full-reply-roster-v1";
const SUBSET_SCHEMA: &str = "uor-r4.4395-cold-projection/1";

#[derive(Deserialize)]
struct Roster {
    schema: String,
    pairs: Vec<RosterPair>,
}

#[derive(Deserialize)]
struct RosterPrompt {
    id: usize,
    prefix: Vec<u16>,
}

#[derive(Deserialize)]
struct RosterPair {
    pair: usize,
    a: RosterPrompt,
    b: RosterPrompt,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Subset {
    schema: String,
    roster_sha256: String,
    original_projection_sha256: String,
    rows: Vec<SubsetRow>,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct SubsetRow {
    row: Prefix,
    messages_sha256: String,
}

fn read_subset(path: &str, projection_pin: &str, roster_pin: &str) -> Result<Subset> {
    let set: Subset = serde_json::from_slice(&pinned(path, projection_pin)?)?;
    let ids: BTreeSet<_> = set.rows.iter().map(|row| row.row.id).collect();
    require(
        set.schema == SUBSET_SCHEMA
            && set.roster_sha256 == roster_pin
            && valid_sha(roster_pin)
            && valid_sha(&set.original_projection_sha256)
            && set.rows.len() == SUBSET_ROWS
            && ids.len() == SUBSET_ROWS
            && set.rows.iter().all(|entry| {
                (1..=ROWS).contains(&entry.row.id)
                    && valid_prefix(&entry.row.prefix)
                    && valid_sha(&entry.messages_sha256)
            }),
        "invalid roster-only projection",
    )?;
    Ok(set)
}

fn released(
    go: &str,
    pin: &str,
    projection_path: &str,
    roster_pin: &str,
) -> Result<(Release, Subset)> {
    let release = release(go, pin)?;
    let set = read_subset(projection_path, &release.projection_sha256, roster_pin)?;
    Ok((release, set))
}

fn validate_messages(bytes: &[u8], row: &Prefix, tokenizer: &ByteBpeTokenizer) -> Result<()> {
    let turns: Vec<Turn> = serde_json::from_slice(bytes)?;
    require(
        turns.len() >= 5
            && turns.len() % 2 == 1
            && turns.iter().enumerate().all(|(index, turn)| {
                turn.role == if index % 2 == 0 { "user" } else { "assistant" }
            }),
        "wrong literal role history",
    )?;
    let protocol = DialogueProtocol::literal_roles_v2(tokenizer)?;
    let encoder = protocol.bind(tokenizer)?;
    let messages: Vec<_> = turns
        .iter()
        .map(|turn| Message {
            role: &turn.role,
            content: &turn.content,
        })
        .collect();
    let encoded = encoder.encode_assistant_prefix(&messages);
    require(
        encoded.emitted_turns == turns.len()
            && encoded.special_token_occurrences == 0
            && encoded
                .tokens
                .into_iter()
                .eq(row.prefix.iter().copied().map(u32::from)),
        "role history does not encode to the pinned roster prefix",
    )
}

fn project_subset(
    roster_path: &str,
    roster_pin: &str,
    historical: &str,
    historical_pin: &str,
    candidate_path: &str,
    tokenizer_path: &str,
    output: &str,
) -> Result<()> {
    let roster: Roster = serde_json::from_slice(&pinned(roster_path, roster_pin)?)?;
    require(
        roster.schema == ROSTER_SCHEMA
            && roster.pairs.len() == SUBSET_ROWS / 2
            && roster
                .pairs
                .windows(2)
                .all(|pair| pair[0].pair < pair[1].pair),
        "wrong roster schema, count or pair order",
    )?;
    let original = Path::new(historical).join("projection.json");
    let original = projection(
        original
            .to_str()
            .ok_or("non-UTF8 original projection path")?,
        historical_pin,
    )?;
    let candidates: Vec<Candidate> = rows(candidate_path, CANDIDATES)?;
    let tokenizer = tokenizer(tokenizer_path)?;
    let mut seen = BTreeSet::new();
    let mut staged = Vec::with_capacity(SUBSET_ROWS);
    for pair in roster.pairs {
        for prompt in [pair.a, pair.b] {
            let row = Prefix {
                id: prompt.id,
                prefix: prompt.prefix,
            };
            let source = original
                .rows
                .iter()
                .find(|source| source.id == row.id)
                .ok_or("roster row absent from authentic projection")?;
            require(
                seen.insert(row.id) && source.prefix == row.prefix,
                "roster row is duplicated or differs from authentic projection",
            )?;
            let messages =
                fs::read(Path::new(historical).join(format!("{}.messages.json", row.id)))?;
            let candidate = candidates
                .iter()
                .find(|candidate| candidate.id == row.id)
                .ok_or("missing original message digest")?;
            require(
                messages
                    .strip_suffix(b"\n")
                    .is_some_and(|bytes| digest(bytes) == candidate.messages_sha256)
                    && candidate.prefix_ids == row.prefix.len()
                    && candidate.prefix_u16le_sha256 == prefix_hash(&row.prefix),
                "projected messages or prefix differ from the sealed original candidate",
            )?;
            validate_messages(&messages, &row, &tokenizer)?;
            staged.push((
                SubsetRow {
                    row,
                    messages_sha256: digest(&messages),
                },
                messages,
            ));
        }
    }
    let output = Path::new(output);
    fs::create_dir(output)?;
    let mut rows = Vec::with_capacity(SUBSET_ROWS);
    for (entry, bytes) in staged {
        create(&output.join(format!("{}.messages.json", entry.row.id)))?.write_all(&bytes)?;
        rows.push(entry);
    }
    write_json(
        &output.join("projection.json"),
        &Subset {
            schema: SUBSET_SCHEMA.into(),
            roster_sha256: roster_pin.into(),
            original_projection_sha256: historical_pin.into(),
            rows,
        },
    )
}

fn message_files(
    set: &Subset,
    projected: &Path,
    tokenizer: &ByteBpeTokenizer,
) -> Result<Vec<Vec<u8>>> {
    set.rows
        .iter()
        .map(|entry| {
            let path = projected.join(format!("{}.messages.json", entry.row.id));
            let bytes = pinned(
                path.to_str().ok_or("non-UTF8 role file path")?,
                &entry.messages_sha256,
            )?;
            validate_messages(&bytes, &entry.row, tokenizer)?;
            Ok(bytes)
        })
        .collect()
}

fn capture_subset(
    release_path: &str,
    release_sha: &str,
    chat: &str,
    arm: &str,
    checkpoint: &str,
    tokenizer_path: &str,
    roster_pin: &str,
    projected: &str,
    output: &str,
) -> Result<()> {
    let projected = Path::new(projected);
    let projection_path = projected.join("projection.json");
    let (release, set) = released(
        release_path,
        release_sha,
        projection_path.to_str().ok_or("non-UTF8 projection path")?,
        roster_pin,
    )?;
    let checkpoint_sha = release
        .checkpoints
        .get(arm)
        .ok_or("unknown checkpoint arm")?;
    let tokenizer = tokenizer(tokenizer_path)?;
    let messages = message_files(&set, projected, &tokenizer)?;
    pinned(chat, &release.chat_sha256)?;
    model(checkpoint, checkpoint_sha)?;
    let dir = Path::new(output);
    fs::create_dir(dir)?;
    let manifest = dir.join("manifest.json");
    write_json(
        &manifest,
        &serde_json::json!({
            "schema": "uor-r4.butterfly-v4-chat/1", "checkpoint_sha256": checkpoint_sha,
            "tokenizer_sha256": TOKENIZER, "dialogue_protocol": 2, "vocab_size": VOCAB, "bos_id": 0, "eos_id": 1,
        }),
    )?;
    let manifest_sha = digest(&fs::read(&manifest)?);
    let mut captures = Vec::with_capacity(SUBSET_ROWS);
    for (entry, roles_bytes) in set.rows.iter().zip(messages) {
        let row = &entry.row;
        let roles = dir.join(format!("{}.messages.json", row.id));
        create(&roles)?.write_all(&roles_bytes)?;
        let trace_path = dir.join(format!("{}.trace.json", row.id));
        let result = Command::new(chat)
            .arg("--butterfly-v4")
            .arg(&manifest)
            .arg(&manifest_sha)
            .arg(checkpoint)
            .arg(tokenizer_path)
            .arg(roles)
            .arg(CAP.to_string())
            .arg("--trace")
            .arg(&trace_path)
            .output()?;
        require(result.status.success(), "ordinary client failed")?;
        let trace: ChatTrace = serde_json::from_slice(&fs::read(&trace_path)?)?;
        require(
            trace.prefix == row.prefix
                && trace.prefix_u16le_sha256 == prefix_hash(&row.prefix)
                && trace.checkpoint_sha256 == *checkpoint_sha
                && trace.manifest_sha256 == manifest_sha
                && trace.tokenizer_sha256 == TOKENIZER
                && trace.max_tokens == CAP
                && (trace.bos_id, trace.eos_id, trace.vocab_size) == (0, 1, VOCAB),
            "ordinary client trace does not bind to canonical inputs",
        )?;
        let stop_text = match trace.stop {
            Stop::Eos => b"stop=eos\n".as_slice(),
            Stop::Cap => b"stop=cap\n",
            Stop::InvalidBos => b"stop=invalid_bos\n",
        };
        require(
            result.stderr == stop_text,
            "ordinary client stop message mismatch",
        )?;
        let output = Output {
            id: row.id,
            prefix_u16le_sha256: trace.prefix_u16le_sha256,
            emitted: trace.emitted,
            stop: trace.stop,
            state_boundaries: trace.state_boundaries,
            response_bytes: result.stdout,
        };
        validate_output(row, &output, &tokenizer)?;
        captures.push(output);
    }
    write_capture(
        &dir.join("capture.json"),
        release_sha,
        checkpoint_sha,
        &release.projection_sha256,
        (ORDINARY, &release.chat_sha256),
        captures,
    )
}

#[cfg(feature = "physical")]
#[path = "selected_physical.rs"]
mod selected_physical;

pub(super) fn dispatch(args: &[String]) -> Result<()> {
    match args {
        [command, roster, roster_pin, historical, historical_pin, candidates, tokenizer, output]
            if command == "project" =>
        {
            project_subset(
                roster,
                roster_pin,
                historical,
                historical_pin,
                candidates,
                tokenizer,
                output,
            )
        }
        [command, go, pin, roster_pin, chat, arm, checkpoint, tokenizer, projected, output]
            if command == "ordinary" =>
        {
            capture_subset(
                go, pin, chat, arm, checkpoint, tokenizer, roster_pin, projected, output,
            )
        }
        #[cfg(feature = "physical")]
        [command, go, pin, roster_pin, arm, checkpoint, tokenizer, projection, cubin, output]
            if command == "physical" =>
        {
            selected_physical::replay_subset(
                go, pin, arm, checkpoint, tokenizer, projection, roster_pin, cubin, output,
            )
        }
        [command, go, pin, roster_pin, tokenizer, projected] if command == "preflight" => {
            let projected = Path::new(projected);
            let projection = projected.join("projection.json");
            let (_, set) = released(
                go,
                pin,
                projection.to_str().ok_or("non-UTF8 projection path")?,
                roster_pin,
            )?;
            message_files(&set, projected, &self::tokenizer(tokenizer)?)?;
            println!("qualified_rows={SUBSET_ROWS}");
            Ok(())
        }
        _ => Err("use project, preflight, ordinary or physical; see cold/README.md".into()),
    }
}

#[cfg(test)]
mod subset_tests {
    use super::*;

    #[test]
    fn refuses_wider_or_duplicated_projection_and_wrong_roster_pin() -> Result<()> {
        let root =
            std::env::temp_dir().join(format!("uor-r4-4395-cold-test-{}", std::process::id()));
        fs::create_dir(&root)?;
        let path = root.join("projection.json");
        let path_str = path.to_str().ok_or("non-UTF8 temp path")?;
        let roster_pin = "a".repeat(64);
        let mut projection = Subset {
            schema: SUBSET_SCHEMA.into(),
            roster_sha256: roster_pin.clone(),
            original_projection_sha256: "b".repeat(64),
            rows: (1..=SUBSET_ROWS)
                .map(|id| SubsetRow {
                    row: Prefix {
                        id,
                        prefix: vec![0, 2],
                    },
                    messages_sha256: "c".repeat(64),
                })
                .collect(),
        };
        let write = |set: &Subset| -> Result<String> {
            let bytes = serde_json::to_vec(set)?;
            fs::write(&path, &bytes)?;
            Ok(digest(&bytes))
        };
        let valid_pin = write(&projection)?;
        assert!(read_subset(path_str, &valid_pin, &roster_pin).is_ok());
        assert!(read_subset(path_str, &valid_pin, &"d".repeat(64)).is_err());
        projection.rows.push(SubsetRow {
            row: Prefix {
                id: SUBSET_ROWS + 1,
                prefix: vec![0, 2],
            },
            messages_sha256: "c".repeat(64),
        });
        assert!(read_subset(path_str, &write(&projection)?, &roster_pin).is_err());
        projection.rows.pop();
        projection.rows[SUBSET_ROWS - 1].row.id = 1;
        assert!(read_subset(path_str, &write(&projection)?, &roster_pin).is_err());
        assert!(read_subset(path_str, &valid_pin, &roster_pin).is_err());
        Ok(())
    }
}
