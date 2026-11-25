use std::{fs, path::Path};

use serde_json::json;
use uor_r4_integer::role_action::{Action, Reader, State, ABSENT};

use crate::{
    device_packet::{self, Case, DeviceReplay, DeviceRow, Frame, Tape},
    sha, verify, Result,
};

fn fixture(ids: &[u32]) -> Tape {
    Tape {
        ids: ids.to_vec(),
        frame: Frame {
            user_start: 0,
            user_end: ids.len(),
            period: 9,
            other_sentence_ends: [13, 14],
        },
        eos: 1,
    }
}

fn oracle(reader: &Reader, tape: &Tape, roots: &[u32], limit: usize) -> Result<DeviceReplay> {
    let reply = reader.reply(&tape.turn(), roots, limit, true)?;
    let trace = reply.trace.ok_or("finite Rust replay trace is absent")?;
    let mut steps = Vec::new();
    for step in trace.steps {
        let mut words = [0u32; 13];
        words[..11].copy_from_slice(&step.words);
        words[11] = step.match_distance.unwrap_or(ABSENT);
        words[12] = step.votes.unwrap_or(0);
        steps.push(words);
    }
    let outcome = if reply.tokens.last() == Some(&tape.eos) {
        1
    } else if reply.tokens.len() == limit {
        3
    } else {
        2
    };
    Ok(DeviceReplay { outcome, steps })
}

pub fn run(device: &Path, out: &Path) -> Result<serde_json::Value> {
    const VOCAB: u32 = 16;
    const CAP: usize = 8;
    let competing = fixture(&[2, 3, 6, 7, 9, 4, 5, 6, 8, 9, 10]);
    let absent = fixture(&[2, 3, 6, 7, 9, 10]);
    let no_source = fixture(&[10, 11, 10]);
    let ambiguous = fixture(&[2, 3, 6, 7, 9, 2, 3, 6, 7, 9, 4, 5, 6, 8, 9, 10]);
    let pure_question = fixture(&[2, 3, 6, 7, 13, 10]);
    let signatures = vec![[2, 3], [4, 5]];
    let roots: [u32; VOCAB as usize] = std::array::from_fn(|id| (id as u32) * 0x1111);
    let wrong = Action::copy(signatures[0]);
    let right = Action::copy(signatures[1]);
    let stop = Action::stop();
    let turn = competing.turn();
    let instruction = turn.instruction(&roots, &signatures)?;
    let teacher = turn
        .resolve(right)
        .ok_or("finite original did not resolve")?;
    let rival = turn.resolve(wrong).ok_or("finite rival did not resolve")?;
    if teacher.token != rival.token
        || teacher.source <= rival.source
        || competing.ids[teacher.source as usize + 1] == competing.ids[rival.source as usize + 1]
        || absent.turn().resolve(right).is_some()
        || ambiguous.turn().resolve(wrong).is_some()
        || pure_question.turn().resolve(wrong).is_some()
    {
        return Err("finite fixture lacks same-ID genuine rival or absence contrasts".into());
    }
    let mut state = State::default();
    let initial = state.key(instruction);
    state.apply(&turn, teacher)?;
    state
        .advance(&turn)?
        .ok_or("finite second value was omitted")?;
    state.advance(&turn)?.ok_or("finite period was omitted")?;
    let after = state.key(instruction);
    let eos = turn.resolve(stop).ok_or("finite EOS did not resolve")?;
    let mut rows = [
        DeviceRow {
            key: initial,
            action: wrong,
            votes: [0; 2],
        },
        DeviceRow {
            key: initial,
            action: right,
            votes: [0; 2],
        },
        DeviceRow {
            key: after,
            action: stop,
            votes: [0; 2],
        },
    ];
    let training = [
        Case {
            tape: &competing,
            key: initial,
            target: Some(teacher),
        },
        Case {
            tape: &competing,
            key: after,
            target: Some(eos),
        },
    ];
    let fit = device_packet::fit_request(&rows, &training, &roots, &signatures)?;
    fs::create_dir(out)?;
    let fit_path = out.join("fit.request");
    device_packet::write_new(&fit_path, &fit)?;
    let (credit_words, fit_us, fit_projection) =
        device_packet::run(device, &fit_path, &out.join("fit.words"))?;
    let credits = device_packet::fit_votes(&credit_words, rows.len(), training.len())?;
    if credits != [[1, 0], [1, 1], [1, 1]] {
        return Err(format!("finite device credits diverged: {credits:?}").into());
    }
    for (row, votes) in rows.iter_mut().zip(&credits) {
        row.votes = *votes;
    }
    let token = Reader::new(
        VOCAB,
        signatures.clone(),
        rows.iter().map(|row| row.arm(0)).collect(),
    )?;
    let joint = Reader::new(
        VOCAB,
        signatures.clone(),
        rows.iter().map(|row| row.arm(1)).collect(),
    )?;
    let fixtures = [competing, absent, no_source, ambiguous, pure_question];
    let cases = fixtures
        .iter()
        .map(|tape| {
            Ok(Case {
                tape,
                key: State::default().key(tape.turn().instruction(&roots, &signatures)?),
                target: None,
            })
        })
        .collect::<Result<Vec<_>>>()?;
    let replay = device_packet::replay_request(&rows, &cases, CAP, &roots, &signatures)?;
    let replay_path = out.join("replay.request");
    device_packet::write_new(&replay_path, &replay)?;
    let (outputs, replay_us, replay_projection) =
        device_packet::run(device, &replay_path, &out.join("replay.words"))?;
    let (cold, cold_us, cold_projection) =
        device_packet::run(device, &replay_path, &out.join("cold.words"))?;
    if outputs != cold || replay_projection != cold_projection {
        return Err("finite device cold replay changed a word".into());
    }
    let device_words = device_packet::replays(&outputs, cases.len(), CAP)?;
    for (case, (tape, words)) in fixtures.iter().zip(&device_words).enumerate() {
        for (arm, reader) in [&token, &joint].into_iter().enumerate() {
            let expected = oracle(reader, tape, &roots, CAP)?;
            verify::compare(
                &expected,
                &words[arm],
                &format!("finite case {case} arm {arm}"),
            )?;
        }
    }
    let rival_track = &device_words[0][0];
    let original_track = &device_words[0][1];
    if rival_track.outcome != 1
        || original_track.outcome != 1
        || rival_track.steps[0][4] != rival.source
        || original_track.steps[0][4] != teacher.source
        || rival_track.steps[1][3] != 7
        || original_track.steps[1][3] != 8
        || !device_words[1][1].steps.is_empty()
        || !device_words[2][0].steps.is_empty()
        || device_words[3][0].steps[0][4] != 12
        || !device_words[4][0].steps.is_empty()
    {
        return Err(
            "device did not reproduce finite source, ambiguity, period and EOS controls".into(),
        );
    }
    let mut forged = original_track.clone();
    forged.steps[0][4] = rival.source;
    if verify::compare(original_track, &forged, "forged same-ID source").is_ok() {
        return Err("finite verifier accepted a forged source word".into());
    }
    let report = json!({"schema": "uor-r4.role-action-finite/1",
        "cases": fixtures.len(), "credits": credits, "fit_request_sha256": sha(&fit),
        "fit_words_sha256": sha(&credit_words), "replay_request_sha256": sha(&replay),
        "replay_words_sha256": sha(&outputs), "same_id_varying_source": [rival.source, teacher.source],
        "fit_projected_words_sha256": fit_projection, "replay_projected_words_sha256": replay_projection,
        "same_id_token": teacher.token, "next_id": [rival_track.steps[1][3], original_track.steps[1][3]],
        "forged_same_id_source_refused": true, "fit_invocation_elapsed_us": fit_us,
        "replay_invocation_elapsed_us": replay_us, "cold_invocation_elapsed_us": cold_us});
    device_packet::write_new(
        &out.join("finite.json"),
        &serde_json::to_vec_pretty(&report)?,
    )?;
    Ok(report)
}
