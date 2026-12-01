use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{error::Error, fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const CHECKPOINT: &str = "7d364328d18fe79adb4ca0644ad848116eb8156a0851d6818aa3899cf6ee8cb8";
const MANIFEST: &str = "6318212581f3fe18f187662088454b75d7b366f4fb43685b893a24408640baaa";
const CUBIN: &str = "1fe03bac04c8b3b07e506c4e212a6cc70534a7ec1f5f619eeabcec14fac49df5";
const VOCAB: usize = 4096;
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize)]
struct Message {
    role: &'static str,
    content: &'static str,
}

fn fixtures(tokenizer: &ByteBpeTokenizer, dir: &Path) -> Result<()> {
    for (name, rows) in [
        ("single", &[("user", "What is a lamp for?")][..]),
        (
            "history",
            &[
                ("user", "My lamp is green."),
                ("assistant", "You said the lamp is green."),
                ("user", "What color is my lamp?"),
            ][..],
        ),
    ] {
        let messages: Vec<_> = rows
            .iter()
            .map(|&(role, content)| Message { role, content })
            .collect();
        let mut prefix = vec![0];
        // Encode each V2 boundary separately; concatenating first could merge
        // across marker or turn boundaries in a byte BPE tokenizer.
        for (i, message) in messages.iter().enumerate() {
            if i > 0 {
                prefix.extend(tokenizer.encode("\n"));
            }
            let marker = if message.role == "user" {
                "User:"
            } else {
                "Assistant:"
            };
            prefix.extend(tokenizer.encode(marker));
            prefix.extend(tokenizer.encode(&format!(" {}", message.content)));
            if message.role == "assistant" {
                prefix.push(1);
            }
        }
        prefix.extend(tokenizer.encode("\n"));
        prefix.extend(tokenizer.encode("Assistant:"));
        fs::write(
            dir.join(format!("{name}.messages.json")),
            serde_json::to_vec(&messages)?,
        )?;
        fs::write(
            dir.join(format!("{name}.prefix.json")),
            serde_json::to_vec(&prefix)?,
        )?;
    }
    Ok(())
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
struct Trace {
    prefix: Vec<u16>,
    emitted: Vec<u32>,
    stop: String,
    state_boundaries: Vec<Boundary>,
}

#[derive(Deserialize)]
struct Client {
    #[serde(flatten)]
    trace: Trace,
    prefix_u16le_sha256: String,
    max_tokens: usize,
    vocab_size: usize,
    bos_id: u16,
    eos_id: u16,
    checkpoint_sha256: String,
    manifest_sha256: String,
    tokenizer_sha256: String,
}

#[derive(Deserialize)]
struct Replay {
    #[serde(flatten)]
    trace: Trace,
    artifact_sha256: String,
    cubin_sha256: String,
}

fn hash_shape(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn check_equal<T: std::fmt::Debug + PartialEq>(field: &str, expected: T, actual: T) -> Result<()> {
    if expected != actual {
        return Err(format!("{field}: expected {expected:?}, actual {actual:?}").into());
    }
    Ok(())
}

fn check_sequence<T: std::fmt::Debug + PartialEq>(
    field: &str,
    expected: &[T],
    actual: &[T],
) -> Result<()> {
    for index in 0..expected.len().max(actual.len()) {
        if expected.get(index) != actual.get(index) {
            return check_equal(
                &format!("{field}[{index}]"),
                expected.get(index),
                actual.get(index),
            );
        }
    }
    Ok(())
}

fn check_surfaces<'a>(
    prefix: &[u16],
    cap: usize,
    client: &'a Trace,
    replay: &Trace,
) -> Result<&'a [u32]> {
    check_sequence("client prefix", prefix, &client.prefix)?;
    check_sequence("physical prefix", prefix, &replay.prefix)?;
    let count = replay
        .state_boundaries
        .len()
        .max(client.state_boundaries.len())
        .max(replay.emitted.len())
        .max(client.emitted.len());
    for index in 0..count {
        let label = format!("state_boundaries[{index}]");
        let physical = replay.state_boundaries.get(index);
        let ordinary = client.state_boundaries.get(index);
        if let (Some(physical), Some(ordinary)) = (physical, ordinary) {
            check_equal(
                &format!("{label}.tokens_seen"),
                physical.tokens_seen,
                ordinary.tokens_seen,
            )?;
            check_equal(
                &format!("{label}.carry_i32le_sha256"),
                &physical.carry_i32le_sha256,
                &ordinary.carry_i32le_sha256,
            )?;
            check_equal(
                &format!("{label}.shift_hist_i32le_sha256"),
                &physical.shift_hist_i32le_sha256,
                &ordinary.shift_hist_i32le_sha256,
            )?;
        } else {
            check_equal(&label, physical, ordinary)?;
        }
        check_equal(
            &format!("emitted ID[{index}]"),
            replay.emitted.get(index),
            client.emitted.get(index),
        )?;
    }
    check_equal("stop", &replay.stop, &client.stop)?;
    let content = match client.stop.as_str() {
        "eos" if client.emitted.last() == Some(&1) && client.emitted.len() <= cap => {
            &client.emitted[..client.emitted.len() - 1]
        }
        "cap" if client.emitted.len() == cap => &client.emitted,
        _ => return Err("invalid EOS/cap surface".into()),
    };
    if content.iter().any(|&id| id < 2 || id as usize >= VOCAB)
        || client.state_boundaries.len() != content.len() + 1
        || client
            .state_boundaries
            .iter()
            .enumerate()
            .any(|(i, state)| {
                state.tokens_seen != prefix.len() + i
                    || !hash_shape(&state.carry_i32le_sha256)
                    || !hash_shape(&state.shift_hist_i32le_sha256)
            })
    {
        return Err("invalid emitted IDs or committed boundaries".into());
    }
    Ok(content)
}

fn check_bytes(expected: &[u8], actual: &[u8]) -> Result<()> {
    check_sequence("stdout byte offset", expected, actual)
}

fn read_json<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn compare(tokenizer: &ByteBpeTokenizer, paths: &[String], cap: usize) -> Result<()> {
    let [prefix_path, client_path, replay_path, stdout_path] = paths else {
        return Err("expected PREFIX CLIENT PHYSICAL STDOUT".into());
    };
    let prefix: Vec<u16> = read_json(Path::new(prefix_path))?;
    let client: Client = read_json(Path::new(client_path))?;
    let replay: Replay = read_json(Path::new(replay_path))?;
    let expected_hash = format!(
        "{:x}",
        Sha256::digest(
            prefix
                .iter()
                .flat_map(|id| id.to_le_bytes())
                .collect::<Vec<_>>()
        )
    );
    if client.prefix_u16le_sha256 != expected_hash
        || client.max_tokens != cap
        || client.vocab_size != VOCAB
        || client.bos_id != 0
        || client.eos_id != 1
        || client.checkpoint_sha256 != CHECKPOINT
        || client.manifest_sha256 != MANIFEST
        || client.tokenizer_sha256 != TOKENIZER
        || replay.artifact_sha256 != CHECKPOINT
        || replay.cubin_sha256 != CUBIN
    {
        return Err("trace identity mismatch".into());
    }
    let content = check_surfaces(&prefix, cap, &client.trace, &replay.trace)?;
    check_bytes(&tokenizer.decode_bytes(content), &fs::read(stdout_path)?)
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [tokenizer, command, rest @ ..] = args.as_slice() else {
        return Err("usage: v4-engineering-verify TOKENIZER fixtures OUT | compare CAP PREFIX CLIENT PHYSICAL STDOUT".into());
    };
    let bytes = fs::read(tokenizer)?;
    if format!("{:x}", Sha256::digest(&bytes)) != TOKENIZER {
        return Err("tokenizer identity mismatch".into());
    }
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    match (command.as_str(), rest) {
        ("fixtures", [out]) => fixtures(&tokenizer, Path::new(out)),
        ("compare", [cap, paths @ ..]) => {
            let cap = cap.parse()?;
            if cap != 1 && cap != 8 {
                return Err("unregistered fixture cap".into());
            }
            compare(&tokenizer, paths, cap)
        }
        _ => Err("invalid verifier command".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_tampered_prefix_token_stop_boundary_and_bytes() -> Result<()> {
        let boundary = |tokens_seen| Boundary {
            tokens_seen,
            carry_i32le_sha256: "a".repeat(64),
            shift_hist_i32le_sha256: "b".repeat(64),
        };
        let trace = Trace {
            prefix: vec![0, 3],
            emitted: vec![5, 1],
            stop: "eos".into(),
            state_boundaries: vec![boundary(2), boundary(3)],
        };
        assert_eq!(check_surfaces(&[0, 3], 8, &trace, &trace)?, [5]);
        assert!(check_surfaces(&[0, 4], 8, &trace, &trace).is_err());
        let mut wrong = trace.clone();
        wrong.emitted[0] = 6;
        assert!(check_surfaces(&[0, 3], 8, &trace, &wrong).is_err());
        wrong = trace.clone();
        wrong.stop = "cap".into();
        assert!(check_surfaces(&[0, 3], 8, &wrong, &wrong).is_err());
        wrong = trace.clone();
        wrong.state_boundaries[1].shift_hist_i32le_sha256 = "c".repeat(64);
        wrong.emitted[1] = 6;
        let first = check_surfaces(&[0, 3], 8, &trace, &wrong)
            .expect_err("two different surfaces must be refused");
        assert!(first
            .to_string()
            .contains("state_boundaries[1].shift_hist_i32le_sha256"));
        wrong.state_boundaries[1].tokens_seen = 2;
        assert!(check_surfaces(&[0, 3], 8, &wrong, &wrong).is_err());
        assert!(check_bytes(b"lamp", b"Lamp").is_err());
        Ok(())
    }
}
