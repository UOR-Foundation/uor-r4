use serde::Deserialize;
use std::{fs, path::Path};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{instruction::Features, ABSENT},
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

use crate::{fit, input, packet, slots, Result};

#[derive(Deserialize)]
struct Record {
    id: String,
    exit: u32,
    record: Option<Client>,
}
#[derive(Deserialize)]
struct Client {
    turns: Vec<Turn>,
}
#[derive(Deserialize)]
struct Turn {
    prompt_ids: Vec<u32>,
    user: String,
    reply_ids: Vec<u32>,
    role_action_trace: Option<Trace>,
}
#[derive(Deserialize)]
struct Trace {
    routing: Option<Route>,
}
#[derive(Deserialize, Default)]
struct Route {
    admission_slot: Option<u32>,
    opening_slot: Option<u32>,
}

struct Item {
    id: String,
    turn: usize,
    frame: packet::Frame,
    slots: [Option<u32>; 2],
}
fn frames(codec: &Path, capture: &Path) -> Result<Vec<Item>> {
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(codec)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_version(&codec, 2)?;
    let encoder = protocol.bind(&codec)?;
    let punct = input::Delimiters::new(&codec, &protocol)?;
    let mut items = Vec::new();
    for line in fs::read_to_string(capture)?.lines() {
        let record: Record = serde_json::from_str(line)?;
        let client = record
            .record
            .filter(|_| record.exit == 0)
            .ok_or("failed ordinary process")?;
        let mut history = vec![protocol.bos_id];
        for (step, turn) in client.turns.into_iter().enumerate() {
            let (suffix, bounds) = encoder.encode_user_prefix_with_range(&turn.user, step > 0);
            let bounds = bounds.ok_or("missing current user range")?;
            let start = history.len() + bounds.start;
            let end = history.len() + bounds.end;
            history.extend(suffix.tokens);
            if history != turn.prompt_ids {
                return Err("ordinary capture history mismatch".into());
            }
            history.extend(&turn.reply_ids);
            let route = turn
                .role_action_trace
                .and_then(|t| t.routing)
                .unwrap_or_default();
            items.push(Item {
                id: record.id.clone(),
                turn: step,
                frame: punct.frame(turn.prompt_ids, start, end),
                slots: [route.admission_slot, route.opening_slot],
            });
        }
    }
    Ok(items)
}

pub(super) fn check(
    model: &IntegerDiscreteModel,
    codec: &Path,
    capture: &Path,
    out: &Path,
) -> Result<()> {
    let reader = model.role_action().ok_or("missing reader")?;
    let policy = reader.instruction_policy().ok_or("missing route policy")?;
    let windows = reader.window_policy().ok_or("missing window policy")?;
    let anchors = policy
        .routes
        .iter()
        .map(|r| input::anchor_for(reader, r.key))
        .collect::<Result<Vec<_>>>()?
        .try_into()
        .map_err(|_| "invalid anchors")?;
    let roots = model.packed_codebook_roots();
    let items = frames(codec, capture)?;
    for (index, group) in items.chunks(512).enumerate() {
        let batch = out.join(format!("batch-{index}"));
        let physical = slots::read(&batch, group.len())?;
        let raw = fs::read(batch.join("device.words"))?;
        let mut words = packet::Words::new(&raw);
        for (case, device_slots) in group.iter().zip(physical) {
            let trace = packet::Trajectory::read(&mut words)?;
            let features = case
                .frame
                .turn()
                .instruction_features(&roots, reader.signatures())?;
            slots::compare(
                device_slots,
                case.slots,
                &trace,
                &features,
                policy,
                windows,
                &anchors,
            )
            .map_err(|e| format!("{} turn {}: {e}", case.id, case.turn))?;
        }
        words.finish()?;
    }
    packet::write_new(
        &out.join("slot-parity.json"),
        &serde_json::to_vec(
            &serde_json::json!({"turns":items.len(),"widths":[1,3],"slot_and_distance_bit_exact":true}),
        )?,
    )
}

// Construct label-blind inputs from an ordinary capture, after the main framing replay
// has independently verified the same splits and coordinates on the physical device.
pub(super) fn masked(
    model: &IntegerDiscreteModel,
    codec: &Path,
    capture: &Path,
    out: &Path,
) -> Result<()> {
    let reader = model
        .role_action()
        .ok_or("missing native source signatures")?;
    let roots = model.packed_codebook_roots();
    let rows: Vec<_> = frames(codec, capture)?
        .into_iter()
        .filter(|r| r.turn == 1)
        .collect();
    let inputs: Vec<_> = rows.iter().map(|r| r.frame.clone()).collect();
    let geom = fit::geometry(&inputs, &roots, reader)?;
    let emit = |data: &mut Vec<u8>, parts: &Features, width: u32| {
        let ws = parts.windows(width);
        packet::put_u32(
            data,
            [
                ABSENT,
                ABSENT,
                if width == 1 { ABSENT } else { 0 },
                ws.len() as u32,
            ],
        );
        for w in ws {
            for x in w {
                data.extend_from_slice(&x.to_le_bytes());
            }
        }
    };
    fs::create_dir(out)?;
    let mut pairs = Vec::new();
    let mut endings = Vec::new();
    for b in [&mut pairs, &mut endings] {
        packet::put_u32(b, [rows.len() as u32]);
    }
    for (f, _) in &geom {
        emit(&mut pairs, f, 1);
        emit(&mut endings, f, 3);
    }
    packet::write_new(&out.join("pair.bin"), &pairs)?;
    packet::write_new(&out.join("ending.bin"), &endings)?;
    packet::write_new(
        &out.join("ids.json"),
        &serde_json::to_vec(&rows.iter().map(|r| &r.id).collect::<Vec<_>>())?,
    )
}
