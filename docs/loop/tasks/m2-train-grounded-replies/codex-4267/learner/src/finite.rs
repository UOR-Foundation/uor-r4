use std::{fs, path::Path};

use serde_json::json;
use uor_r4_integer::role_action::{
    instruction::{Bank, Feature, Mode, Prototype},
    Action, Key, Reader, Row, ABSENT,
};

use crate::{
    fit, input,
    packet::{self, Frame, Replay, Request},
    verify, Result, CAP,
};

fn frame(suffix: &[u32], facts: bool) -> Frame {
    let mut tokens = if facts {
        vec![2, 3, 6, 7, 9, 4, 5, 6, 8, 9]
    } else {
        Vec::new()
    };
    tokens.extend(suffix);
    let end = tokens.len();
    Frame {
        tokens,
        start: 0,
        end,
        period: 9,
        question: 13,
        bang: 14,
        eos: 1,
    }
}

fn bank(width: u32, points: &[(u32, Feature)]) -> Bank {
    Bank {
        width,
        prototypes: points
            .iter()
            .map(|&(target, feature)| Prototype {
                target,
                feature,
                votes: 1,
            })
            .collect(),
    }
}

pub fn run(device: &Path, out: &Path) -> Result<()> {
    const VOCAB: u32 = 24;
    let roots: [u32; VOCAB as usize] =
        std::array::from_fn(|i| ((i as u32 * 34243) ^ 0x1317) & 65535);
    let signatures = [[2, 3], [4, 5]];
    let origins = [Action::copy(signatures[1]), Action::copy(signatures[0])];
    let keys: [Feature; 4] = std::array::from_fn(|i| [20 + 4 * i as i16; 32]);
    let mut rows = Vec::new();
    for (route, key) in keys.iter().enumerate() {
        let horizon = 3 + route % 2;
        for completed in 0..=horizon {
            let action = if completed == horizon {
                Action::stop()
            } else {
                origins[(route / 2 + completed) % 2]
            };
            rows.push(Row {
                key: Key {
                    instruction: *key,
                    completed: completed as u32,
                    recent: [ABSENT; 2],
                },
                action,
                votes: 1,
            });
        }
    }
    let reader = Reader::new(VOCAB, signatures.to_vec(), rows)?;
    let anchors: [_; 4] = keys
        .into_iter()
        .map(|key| input::anchor_for(&reader, key))
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "finite anchors were lost")?;
    let frames = [
        frame(&[10, 11, 12, 13], true),
        frame(&[20, 21, 22, 23], true),
        frame(&[12, 11], false),
    ];
    let projections = fit::geometry(&frames, &roots, &reader)?;
    let a = projections[0].0.whole;
    let b = projections[1].0.whole;
    let distant = [256; 32];
    let (desired, rival) = (
        frames[0].turn().resolve(origins[0]),
        frames[0].turn().resolve(origins[1]),
    );
    let (desired, rival) = (
        desired.ok_or("finite desired source missing")?,
        rival.ok_or("finite rival source missing")?,
    );
    if a == b
        || desired.token != rival.token
        || desired.source <= rival.source
        || frames[0].tokens[desired.source as usize + 1]
            == frames[0].tokens[rival.source as usize + 1]
    {
        return Err("finite rests on no genuine distinct same-ID physical source".into());
    }
    let requests: Vec<_> = frames.iter().map(Request::replay).collect();
    fs::create_dir(out)?;
    let mut receipts = Vec::new();
    for (name, mode, cross, admission) in [
        ("same-role-tie", Mode::Whole, false, false),
        ("cross-role-tie", Mode::Whole, true, false),
        ("phased-release-and-admission", Mode::Phased, false, true),
    ] {
        let banks = [
            bank(0, &[(0, b), (1, a)]),
            bank(
                0,
                &[
                    (0, a),
                    (1, a),
                    (2, if cross { a } else { distant }),
                    (3, distant),
                ],
            ),
            bank(1, &[(0, projections[0].0.windows(1)[0]), (2, [-2; 32])]),
            bank(1, &[(0, [-2; 32]), (1, projections[0].0.windows(1)[1])]),
            bank(1, &[(2, [-2; 32]), (3, [2; 32])]),
        ];
        let mut policy = input::policy(&anchors, banks);
        policy.mode = mode;
        policy.learned_admission = admission;
        let fixture = reader.clone().with_instruction_policy(policy.clone())?;
        let (paths, receipt) = fit::replay(
            device,
            &out.join(name),
            &requests,
            &projections,
            &roots,
            Replay {
                reader: &fixture,
                policy: &policy,
                anchors: &anchors,
                teacher: false,
            },
        )?;
        for (index, path) in paths.iter().enumerate() {
            let frame = &frames[index];
            let reply = fixture.reply(&frame.turn(), &roots, CAP, true)?;
            let trace = reply
                .trace
                .ok_or("finite fixture lost actual served trace")?;
            let trace = verify::finite_trace(&trace)?;
            verify::compare(
                &trace,
                path,
                frame,
                projections[index].0.whole,
                mode,
                admission,
                &reply.tokens,
                false,
            )?;
            if index == 0 && name == "same-role-tie" {
                let mut forged = path.clone();
                let wrong_copy = forged.steps.first_mut().ok_or("finite copy absent")?;
                wrong_copy[4] = rival.source;
                wrong_copy[5] = rival.period;
                if verify::compare(
                    &trace,
                    &forged,
                    frame,
                    projections[index].0.whole,
                    mode,
                    admission,
                    &reply.tokens,
                    false,
                )
                .is_ok()
                {
                    return Err("finite readback accepted a forged equal-ID physical origin".into());
                }
            }
        }
        let first = &paths[0];
        if name == "phased-release-and-admission" {
            let reached = fixture.reply(&frames[0].turn(), &roots, 1, true)?;
            let stopped = reached.tokens.last() == Some(&frames[0].eos);
            if reached.tokens.len() != 1
                || stopped
                || verify::verify_turn_accounting(2, 0, &[stopped])? != 1
                || verify::verify_turn_accounting(2, 1, &[true]).is_ok()
                || verify::verify_turn_accounting(2, 1, &[false, true]).is_ok()
            {
                return Err("finite unterminated reached turn was not distinguished from its unreached successor".into());
            }
        }
        match name {
            "same-role-tie"
                if first.opening_route == 0
                    && first.release_reached
                    && first.release_route == ABSENT
                    && first
                        .verified_first
                        .as_ref()
                        .is_some_and(|x| x.source == desired.source)
                    && first.steps.len() == 10
                    && first.outcome == 1 => {}
            "cross-role-tie" if first.opening_route == ABSENT && !first.release_reached => {}
            "phased-release-and-admission"
                if first.opening_route == 0
                    && first.release_route == 1
                    && first.release_reached
                    && first.steps.len() == 13
                    && first
                        .verified_first
                        .as_ref()
                        .is_some_and(|x| x.source == desired.source)
                    && !paths[1].admitted
                    && paths[1].steps.is_empty() => {}
            _ => {
                return Err(
                    format!("{name} did not exercise its prospective decision fence").into(),
                )
            }
        }
        receipts.push(json!({"control":name,"receipt":receipt,
            "opens":first.opening_route,"releases":first.release_route,"steps":first.steps.len(),
            "physical_source":first.verified_first}));
    }
    let result = json!({"schema":"uor-r4.instruction-finite/1","cases":3,"decision_variants":3,
        "same_id":desired.token,"selected_source":desired.source,"rival_source":rival.source,"receipts":receipts});
    packet::write_new(
        &out.join("finite.json"),
        &serde_json::to_vec_pretty(&result)?,
    )?;
    println!("{result}");
    Ok(())
}
