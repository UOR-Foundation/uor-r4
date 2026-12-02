//! Replay from the three source witnesses and two carried fields. The CUDA request
//! receives neither the actual writer steps nor the ground-truth reply.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, path::Path, process::Command};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{Reader, ABSENT, COPY},
};
use uor_r4_tokenizer::dialogue::DialogueProtocol;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CAP: usize = 48;
fn digest(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}
fn number(v: &Value) -> Result<u32> {
    Ok(v.as_u64().ok_or("expected integer")?.try_into()?)
}
fn numbers(v: &Value) -> Result<Vec<u32>> {
    v.as_array()
        .ok_or("expected integer array")?
        .iter()
        .map(number)
        .collect()
}
fn append(out: &mut Vec<u8>, input: impl IntoIterator<Item = u32>) {
    for n in input {
        out.extend(n.to_le_bytes());
    }
}
fn tables(reader: &Reader) -> Result<(Vec<u8>, Vec<[i16; 32]>)> {
    let p = reader.instruction_policy().ok_or("missing policy")?;
    if p.routes.len() != 4 || reader.rows().len() != 376 {
        return Err("unexpected signed table dimensions".into());
    }
    let mut data = Vec::new();
    let mut keys = Vec::new();
    for r in &p.routes {
        let mut sources = reader
            .rows()
            .iter()
            .filter(|v| {
                v.votes > 0
                    && v.key.completed == 0
                    && v.key.instruction == r.key
                    && v.action.kind == COPY
            })
            .map(|v| v.action);
        let a = sources.next().ok_or("missing route source")?;
        if sources.any(|s| s != a) {
            return Err("ambiguous source in signed route".into());
        }
        keys.push(r.key);
        append(&mut data, r.key.map(|i| i as i32 as u32));
        append(&mut data, [a.kind, a.a, a.b]);
    }
    for row in reader.rows() {
        append(&mut data, row.key.instruction.map(|i| i as i32 as u32));
        append(
            &mut data,
            [
                row.key.completed,
                row.key.recent[0],
                row.key.recent[1],
                row.action.kind,
                row.action.a,
                row.action.b,
                row.votes,
                row.votes,
            ],
        );
    }
    Ok((data, keys))
}
struct Observation {
    id: String,
    trace: Value,
    tokens: Vec<u32>,
    eos: u32,
}
fn status_choice(v: &Value, a: &str, b: &str) -> Result<u32> {
    match v.as_str() {
        Some(s) if s == a => Ok(0),
        Some(s) if s == b => Ok(1),
        None if v.is_null() => Ok(ABSENT),
        _ => Err(format!("unknown bound field {v}").into()),
    }
}
fn range(v: &Value) -> Result<[u32; 2]> {
    Ok([number(&v["start"])?, number(&v["end"])?])
}

fn replay(args: &[String]) -> Result<()> {
    let [artifact, codec_path, capture, device, output] = args else {
        return Err("usage: bound-writer-readback MODEL CODEC ROWS_JSONL DEVICE NEW_OUT".into());
    };
    let out = Path::new(output);
    fs::create_dir(out)?;
    let mbytes = fs::read(artifact)?;
    let model = IntegerDiscreteModel::from_bytes(&mbytes)?;
    let model_sha = digest(&mbytes);
    let codec_bytes = fs::read(codec_path)?;
    let codec_sha = digest(&codec_bytes);
    let bound_codec = model.bind_text_tokenizer(&codec_bytes)?;
    let codec = bound_codec.codec();
    let protocol = DialogueProtocol::literal_roles_version(codec, 2)?;
    let encoder = protocol.bind(codec)?;
    let atomic = |s: &str| -> Result<u32> {
        let ids = codec.encode(s);
        match ids.as_slice() {
            [t] if codec.decode_bytes(&ids) == s.as_bytes() => Ok(*t),
            _ => Err("non-atomic delimiter".into()),
        }
    };
    let (period, question, bang) = (atomic(".")?, atomic("?")?, atomic("!")?);
    let reader = model.role_action().ok_or("missing role action")?;
    let (table, keys) = tables(reader)?;
    let source = fs::read(capture)?;
    let mut ids = BTreeSet::new();
    let mut turns = 0usize;
    let mut history_fallback = 0;
    let mut unsupported = 0;
    let mut native = 0;
    let (mut frames, mut tape, mut bytes) = (Vec::new(), Vec::<u32>::new(), Vec::<u8>::new());
    let mut observations = Vec::new();
    for line in std::str::from_utf8(&source)?.lines() {
        let row: Value = serde_json::from_str(line)?;
        let id = row["id"].as_str().ok_or("missing case id")?.to_owned();
        let r = &row["record"];
        if !ids.insert(id.clone())
            || row["exit"] != 0
            || r["artifact_sha256"] != model_sha
            || r["tokenizer_sha256"] != codec_sha
            || r["role_action_sha256"]
                != model.role_action_sha256().ok_or("missing reader digest")?
        {
            return Err(format!("{id}: capture identity mismatch").into());
        }
        let mut history = vec![protocol.bos_id];
        let actual = r["turns"].as_array().ok_or("missing reached turns")?;
        if actual.is_empty() || actual.len() > 2 || r["requested_turns"] != 2 {
            return Err(format!("{id}: inconsistent two-turn enrollment").into());
        }
        let mut completed = 0usize;
        for (index, t) in actual.iter().enumerate() {
            turns += 1;
            let user = t["user"].as_str().ok_or("missing user")?;
            let (suffix, segment) = encoder.encode_user_prefix_with_range(user, index != 0);
            let segment = segment.ok_or("missing current user")?;
            let (start, end) = (history.len() + segment.start, history.len() + segment.end);
            history.extend(suffix.tokens);
            let prompt = numbers(&t["prompt_ids"])?;
            if history != prompt {
                return Err(format!("{id}: literal history diverged").into());
            }
            let reply = numbers(&t["reply_ids"])?;
            history.extend(&reply);
            let eos = reply.last() == Some(&protocol.eos_id);
            completed += usize::from(eos);
            if index == 0 && eos != (actual.len() == 2) {
                return Err("issued turns disagree with the actual first stop".into());
            }
            let trace = &t["role_action_trace"];
            if trace["user_start"] != start || trace["user_end"] != end {
                return Err("incorrect current-user range".into());
            }
            let state = &trace["bound_instruction"];
            if state.is_null() || state["status"] == "native_fallback" {
                native += 1;
                continue;
            }
            let status = state["status"].as_str().ok_or("missing field status")?;
            if !(matches!(status, "take" | "defer")
                || (matches!(status, "unresolved_fields" | "source_unavailable")
                    && !state["binding"].is_null()))
            {
                if !trace["steps"].as_array().is_some_and(Vec::is_empty)
                    || trace["fallback"] != true
                {
                    return Err(format!("{id}: unsupported binding emitted").into());
                }
                unsupported += 1;
                continue;
            }
            let fields = if state.get("first_role").is_some() {
                state
            } else {
                &state["fields"]
            };
            let binding = &state["binding"];
            let text = codec.decode_bytes(&prompt[start..end]);
            let mut f = vec![
                tape.len().try_into()?,
                prompt.len().try_into()?,
                start.try_into()?,
                end.try_into()?,
                period,
                question,
                bang,
                protocol.eos_id,
                bytes.len().try_into()?,
                text.len().try_into()?,
            ];
            for term in ["affirmed", "excluded", "referenced"] {
                let [a, b] = range(&binding[term]["bytes"])?;
                let [begin, finish] = range(&binding[term]["tokens"])?;
                if (begin as usize) < start
                    || (finish as usize) > end
                    || begin >= finish
                    || (b as usize) > text.len()
                    || a >= b
                {
                    return Err(format!("{id}: witness out of range").into());
                }
                let prefix_len = |p: u32| codec.decode_bytes(&prompt[start..p as usize]).len();
                let (left, right) = (prefix_len(begin), prefix_len(finish));
                if left > a as usize
                    || right < b as usize
                    || prefix_len(begin + 1) <= a as usize
                    || prefix_len(finish - 1) >= b as usize
                {
                    return Err(format!("{id}: byte witness disagrees with physical tokens").into());
                }
                f.extend([a, b]);
            }
            let role = status_choice(&fields["first_role"], "home", "job")?;
            let pending = status_choice(&fields["pending"], "stop", "continue")?;
            f.extend([role, pending]);
            frames.extend(f);
            tape.extend(prompt);
            bytes.extend(text);
            history_fallback += usize::from(trace["fallback"] == true);
            observations.push(Observation {
                id: id.clone(),
                trace: trace.clone(),
                tokens: reply,
                eos: protocol.eos_id,
            });
        }
        if r["completed_turns"] != completed {
            return Err(format!("{id}: wrong completed-turn count").into());
        }
    }
    if ids.is_empty() {
        return Err("no enrolled ordinary conversations".into());
    }
    let mut exact_steps = 0;
    let mut releases = 0;
    if !observations.is_empty() {
        let mut packet = Vec::new();
        append(
            &mut packet,
            [
                0x31444e42,
                observations.len().try_into()?,
                tape.len().try_into()?,
                bytes.len().try_into()?,
            ],
        );
        packet.extend(&table);
        append(&mut packet, frames);
        append(&mut packet, tape);
        packet.extend(bytes);
        let request = out.join("request.bin");
        let output = out.join("device.bin");
        fs::write(&request, packet)?;
        let run = Command::new(device).arg(request).arg(&output).output()?;
        if !run.status.success() {
            return Err(String::from_utf8_lossy(&run.stderr).to_string().into());
        }
        let bytes = fs::read(output)?;
        const RECORD: usize = (5 + 13 * CAP) * 4;
        if bytes.len() != observations.len() * RECORD {
            return Err("device result length mismatch".into());
        }
        for (o, record) in observations.iter().zip(bytes.chunks_exact(RECORD)) {
            let words: Vec<u32> = record
                .chunks_exact(4)
                .map(|w| u32::from_le_bytes([w[0], w[1], w[2], w[3]]))
                .collect();
            let (polarity, entry, release, offset, count) =
                (words[0], words[1], words[2], words[3], words[4] as usize);
            let state = &o.trace["bound_instruction"];
            let actual = o.trace["steps"].as_array().ok_or("missing trace steps")?;
            let opt = |v: &Value| if v.is_null() { Ok(ABSENT) } else { number(v) };
            if polarity != u32::from(state["binding"]["polarity"] == "affirmed")
                || count != actual.len()
                || count > CAP
                || opt(&state["initial_route"])? != entry
                || opt(&state["released_route"])? != release
                || (offset != ABSENT) != (state["release_reached"] == true)
                || (count == 0) != (o.trace["fallback"] == true)
            {
                return Err(format!("{}: CUDA polarity, route, release, fallback or count differs: {polarity} {entry} {release} {count}",o.id).into());
            }
            if count != 0
                && (count != o.tokens.len()
                    || (o.trace["stop"] == "eos") != (o.tokens.last() == Some(&o.eos)))
            {
                return Err("wrong returned length or EOS".into());
            }
            for (j, s) in actual.iter().enumerate() {
                let mut expected = numbers(&s["words"])?;
                expected.push(opt(&s["match_distance"])?);
                expected.push(if s["votes"].is_null() {
                    0
                } else {
                    number(&s["votes"])?
                });
                let values = &words[5 + j * 13..5 + (j + 1) * 13];
                let route = if j as u32 > offset { release } else { entry };
                if expected != values
                    || values[3] != o.tokens[j]
                    || s["key"]["instruction"] != json!(keys[route as usize])
                {
                    return Err(format!(
                        "{}: CUDA writer diverged at emitted token {}",
                        o.id,
                        j + 1
                    )
                    .into());
                }
            }
            exact_steps += count;
            releases += usize::from(offset != ABSENT);
        }
    }
    let result = json!({"cases":ids.len(),"turns":turns,"unissued":2*ids.len()-turns,"native_turns":native,"unsupported_zero_emission":unsupported,
        "source_bound_device_turns":observations.len(),"bound_fallbacks":history_fallback,"learned_writer_steps":exact_steps,
        "verified_releases":releases,"signed_routes_and_rows_sha256":digest(&table),"artifact_sha256":model_sha,
        "capture_sha256":digest(&source),"device_sha256":digest(&fs::read(device)?),"tokenizer_sha256":codec_sha});
    fs::write(
        out.join("receipt.json"),
        serde_json::to_vec_pretty(&result)?,
    )?;
    println!("{result}");
    Ok(())
}
fn main() -> std::process::ExitCode {
    match replay(&std::env::args().skip(1).collect::<Vec<_>>()) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            std::process::ExitCode::FAILURE
        }
    }
}
