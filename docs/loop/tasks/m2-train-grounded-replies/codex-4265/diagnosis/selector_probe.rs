use serde_json::{json, Value};
use std::{env, fs, path::Path};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{key_distance, Action, Key, Reader, Selection, State, Turn, ABSENT},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn read(path: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn recorded_phase(
    state: &State,
    before: &Value,
    recorded_key: &Value,
    instruction: [i16; 32],
) -> Result<Key> {
    let key = state.key(instruction);
    if *before != json!(state)
        || *recorded_key != json!(key)
        || state.completed != 3
        || state.recent != [ABSENT; 2]
        || state.cursor != ABSENT
        || state.period != ABSENT
    {
        return Err("incoming state does not match the authenticated third release".into());
    }
    Ok(key)
}

fn exact_train_key(
    keys: &Value,
    query: Key,
    reader: &Reader,
    wording: &str,
    horizon: u32,
    action: Action,
) -> Result<Key> {
    let entry = keys["map"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| {
            entry["wording"] == wording
                && entry["first_role"] == "job"
                && entry["horizon"] == horizon
        })
        .ok_or("TRAIN instruction variant absent")?;
    assert_eq!(
        entry["third_action"],
        json!([action.kind, action.a, action.b])
    );
    let key = Key {
        instruction: serde_json::from_value(entry["key"].clone())?,
        ..query
    };
    assert!(reader
        .rows()
        .iter()
        .any(|row| row.key == key && row.action == action && row.votes > 0));
    Ok(key)
}

fn selection(
    reader: &Reader,
    turn: &Turn<'_>,
    key: &Key,
    state: State,
    action: Action,
) -> Result<Selection> {
    let selected = reader
        .select(turn, key)
        .ok_or("selector returned no candidate")?;
    assert_eq!(selected.candidate.action, action);
    assert_eq!(turn.resolve(action), Some(selected.candidate));
    let mut fixed_state = state;
    fixed_state.apply(turn, selected.candidate)?;
    Ok(selected)
}

fn main() -> Result<()> {
    let arguments: Vec<String> = env::args().skip(1).collect();
    let [artifact, fixture, map]: &[String; 3] = arguments.as_slice().try_into()?;
    let fixture = read(fixture)?;
    let keys = read(map)?;
    let capture = &fixture["capture"];
    let reference = &fixture["reference"];
    let record = &capture["record"];
    let earlier = &record["turns"][0];
    let later = &record["turns"][1];
    let trace = &later["role_action_trace"];
    assert_eq!(capture["exit"], 0);
    assert_eq!(capture["id"], reference["id"]);
    assert_eq!(reference["wording"], "proceedings");
    assert_eq!(reference["horizon"], 4);
    assert_eq!(reference["requested_order"], "job-home");
    assert_eq!(trace["fallback"], false);
    assert_eq!(trace["retries"], 0);

    let model = IntegerDiscreteModel::load(Path::new(artifact))?;
    assert_eq!(record["artifact_sha256"], model.artifact_sha256());
    assert_eq!(
        record["tokenizer_sha256"].as_str(),
        model.tokenizer_sha256()
    );
    assert_eq!(
        keys["teacher_sha256"],
        model
            .role_action_binding()
            .ok_or("missing fit binding")?
            .train_sha256
    );
    let reader = model
        .role_action()
        .ok_or("artifact has no learned reader")?;
    let prompt: Vec<u32> = serde_json::from_value(later["prompt_ids"].clone())?;
    let mut history: Vec<u32> = serde_json::from_value(earlier["prompt_ids"].clone())?;
    history.extend(serde_json::from_value::<Vec<u32>>(
        earlier["reply_ids"].clone(),
    )?);
    let base = history.len();
    let suffix: Vec<u32> = serde_json::from_value(reference["second_suffix"].clone())?;
    history.extend_from_slice(&suffix);
    assert_eq!(prompt, history);
    assert_eq!(later["user"], reference["turns"][1]);
    let start: usize = serde_json::from_value(trace["user_start"].clone())?;
    let end: usize = serde_json::from_value(trace["user_end"].clone())?;
    let frame = &fixture["train_frame"];
    let turn = Turn {
        prompt: &prompt,
        user_content: start..end,
        period: serde_json::from_value(frame["period"].clone())?,
        other_sentence_ends: serde_json::from_value(frame["other_sentence_ends"].clone())?,
        eos: 1,
    };
    assert_eq!((start, end), (base + 4, prompt.len() - 6));
    let observed: [i16; 32] = serde_json::from_value(trace["instruction"].clone())?;
    assert_eq!(
        observed,
        turn.instruction(&model.packed_codebook_roots(), reader.signatures())?
    );

    let at: usize = serde_json::from_value(reference["decision_offset"].clone())?;
    let steps = trace["steps"].as_array().ok_or("missing trace steps")?;
    let ids: Vec<u32> = serde_json::from_value(later["reply_ids"].clone())?;
    let expected: Vec<u32> = serde_json::from_value(reference["expected"].clone())?;
    assert_eq!(&ids[..at], &expected[..at]);
    let mut state = State::default();
    for (index, step) in steps[..at].iter().enumerate() {
        let words: [u32; 11] = serde_json::from_value(step["words"].clone())?;
        assert_eq!(step["before"], json!(state));
        assert_eq!(step["key"], json!(state.key(observed)));
        let replay = match state.advance(&turn)? {
            Some(replay) => replay,
            None => state.apply(
                &turn,
                turn.resolve(Action {
                    kind: words[0],
                    a: words[1],
                    b: words[2],
                })
                .ok_or("captured action does not resolve on original tape")?,
            )?,
        };
        assert_eq!(replay.words(), words);
        assert_eq!(step["state"], json!(state));
        assert_eq!(step["candidate"], json!(replay.candidate));
        assert_eq!(replay.candidate.token, ids[index]);
    }
    for unit in &reference["units"].as_array().unwrap()[..3] {
        let output: usize = serde_json::from_value(unit["output_start"].clone())?;
        let opener: Vec<u32> = serde_json::from_value(unit["opener"].clone())?;
        let body: Vec<u32> = serde_json::from_value(unit["body"].clone())?;
        let source: usize = serde_json::from_value(unit["source_start"].clone())?;
        for (offset, token) in body.into_iter().enumerate() {
            let captured = &steps[output + opener.len() + offset]["candidate"];
            assert_eq!(captured["token"], token);
            assert_eq!(captured["source"], base + source + offset);
        }
    }

    let third = &steps[at - 1];
    let saved = &steps[at];
    assert_eq!(third["candidate"]["action"], json!(Action::advance()));
    assert_eq!(third["candidate"]["token"], turn.period);
    assert_eq!(third["candidate"]["period"], third["candidate"]["source"]);
    let observed_key = recorded_phase(&state, &saved["before"], &saved["key"], observed)?;
    let mut altered = state;
    altered.completed = 2;
    assert!(recorded_phase(&altered, &saved["before"], &saved["key"], observed).is_err());
    assert_eq!(key_distance(&altered.key(observed), &observed_key), None);
    altered = state;
    altered.recent = [2097, 315];
    assert!(recorded_phase(&altered, &saved["before"], &saved["key"], observed).is_err());
    assert_eq!(key_distance(&altered.key(observed), &observed_key), None);

    let strip_address = |candidate: u32| (candidate != ABSENT).then_some(candidate);
    let render = |selected: Selection| {
        json!({
            "action": selected.candidate.action, "token_id": selected.candidate.token,
            "source": strip_address(selected.candidate.source), "period": strip_address(selected.candidate.period),
            "match_distance": selected.distance, "votes": selected.votes
        })
    };
    let original = selection(reader, &turn, &observed_key, state, Action::stop())?;
    assert_eq!(saved["match_distance"], original.distance);
    assert_eq!(saved["votes"], original.votes);
    assert_eq!(saved["candidate"], json!(original.candidate));
    assert_eq!(ids.get(at), Some(&original.candidate.token));
    let mut original_state = state;
    let step = original_state.apply(&turn, original.candidate)?;
    assert_eq!(saved["words"], json!(step.words()));
    assert_eq!(saved["state"], json!(step.state));
    let stop = exact_train_key(
        &keys,
        observed_key,
        reader,
        "announcement",
        3,
        Action::stop(),
    )?;
    let home = exact_train_key(
        &keys,
        observed_key,
        reader,
        "bulletin",
        4,
        Action::literal(617),
    )?;
    let home_candidate = turn
        .resolve(Action::copy([2097, 315]))
        .ok_or("canonical home declaration absent")?;
    assert_eq!(expected[at], 617);
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "case_id": capture["id"], "artifact_sha256": model.artifact_sha256(),
            "reader_sha256": model.role_action_sha256(),
            "prompt_words": prompt.len(), "user_start": start, "user_end": end, "capture_release_offset": at - 1,
            "capture_next_offset": at, "capture_release": third["candidate"], "fixed_incoming_state": state,
            "observed_key": render(original),
            "announcement_job_3": render(selection(reader, &turn, &stop, state, Action::stop())?),
            "bulletin_job_4": render(selection(reader, &turn, &home, state, Action::literal(617))?),
            "observed_to_train_l1": [key_distance(&observed_key, &stop), key_distance(&observed_key, &home)],
            "altered_completed_rejected": true, "altered_recent_rejected": true,
            "home_declaration_resolution_only": home_candidate
        }))?
    );
    Ok(())
}
