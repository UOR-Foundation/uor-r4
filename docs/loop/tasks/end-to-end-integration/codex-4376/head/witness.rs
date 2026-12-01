use std::collections::HashSet;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;
use uor_r4_native_vector::release_action::{
    ReleaseHead, RELEASE_CARRY_CLAMP, RELEASE_HEAD_BYTES, RELEASE_WIDTH,
};

fn digest(hex: &str) -> Result<[u8; 32], Box<dyn Error>> {
    if hex.len() != 64 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err("expected a 64-digit SHA-256 pin".into());
    }
    let mut pin = [0; 32];
    for (index, byte) in pin.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&hex[2 * index..2 * index + 2], 16)?;
    }
    Ok(pin)
}

fn fixture(root: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir(root)?;
    let limit = RELEASE_CARRY_CLAMP;
    let mut train = String::new();
    for (id, action, first, remaining) in [
        (2, 0, -4, -limit),
        (8, 0, -3, -limit),
        (3, 1, 4, limit),
        (9, 1, 3, limit),
    ] {
        write!(train, "{id}\t{action}\t{first}")?;
        for _ in 1..RELEASE_WIDTH {
            write!(train, "\t{remaining}")?;
        }
        train.push('\n');
    }
    let mut eval = String::new();
    for (id, first, remaining) in [(21, -3, -limit), (22, 3, limit), (23, 0, 0)] {
        write!(eval, "{id}\t{first}")?;
        for _ in 1..RELEASE_WIDTH {
            write!(eval, "\t{remaining}")?;
        }
        eval.push('\n');
    }
    // 511 lanes differ by 2^23, one lane differs by 6.
    let far = (511 << 23) + 6_u64;
    let near = far / 2;
    let expected = format!("21\t0\t{far}\t0\n22\t{far}\t0\t1\n23\t{near}\t{near}\t2\n");
    fs::write(root.join("train.tsv"), train)?;
    fs::write(root.join("eval.tsv"), eval)?;
    fs::write(root.join("expected.tsv"), expected)?;
    Ok(())
}

fn verify_fixture(model: [u8; 32], train_pin: [u8; 32], path: &str) -> Result<(), Box<dyn Error>> {
    let mut expected = Vec::with_capacity(RELEASE_HEAD_BYTES);
    expected.extend_from_slice(b"UORREL01");
    for value in [1_u32, 512, 3422] {
        expected.extend_from_slice(&value.to_le_bytes());
    }
    expected.extend_from_slice(&model);
    expected.extend_from_slice(&train_pin);
    for _ in 0..2 {
        expected.extend_from_slice(&2_u32.to_le_bytes());
    }
    for sign in [-1, 1] {
        expected.extend_from_slice(&(3_i32 * sign).to_le_bytes());
        for _ in 1..RELEASE_WIDTH {
            expected.extend_from_slice(&(RELEASE_CARRY_CLAMP * sign).to_le_bytes());
        }
    }
    let actual = fs::read(path)?;
    if actual != expected {
        return Err("finite artifact bytes differ from hand-derived fixture".into());
    }
    let head = ReleaseHead::from_bytes(&actual, model)?;
    if head.training_sha256() != train_pin || head.training_counts() != [2, 2] {
        return Err("portable training metadata differs from finite fixture".into());
    }
    Ok(())
}

fn parity(model: [u8; 32], artifact: &str, eval: &str, cuda: &str) -> Result<(), Box<dyn Error>> {
    let head = ReleaseHead::from_bytes(&fs::read(artifact)?, model)?;
    let input = fs::read_to_string(eval)?;
    let device_scores = fs::read_to_string(cuda)?;
    let mut device_lines = device_scores.lines();
    let mut seen = HashSet::new();
    for line in input.lines() {
        let mut fields = line.split_ascii_whitespace();
        let id = fields.next().ok_or("missing row ID")?.parse::<u64>()?;
        if !seen.insert(id) {
            return Err(format!("duplicate row {id}").into());
        }
        let mut carry = [0; RELEASE_WIDTH];
        for value in &mut carry {
            *value = fields.next().ok_or("missing coordinate")?.parse()?;
            if !(-RELEASE_CARRY_CLAMP..=RELEASE_CARRY_CLAMP).contains(value) {
                return Err(format!("coordinate out of range in row {id}").into());
            }
        }
        if fields.next().is_some() {
            return Err(format!("extra field in row {id}").into());
        }
        let score = head.score(&carry);
        let served = format!(
            "{id}\t{}\t{}\t{}",
            score.eos_distance, score.advance_distance, score.action as u8
        );
        if device_lines.next() != Some(served.as_str()) {
            return Err(format!("CUDA/Rust score mismatch at row {id}").into());
        }
    }
    if seen.is_empty() || device_lines.next().is_some() {
        return Err("CUDA/Rust row counts differ, or panel is empty".into());
    }
    println!(
        "{} rows match both distances and action exactly",
        seen.len()
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command, path] if command == "fixture" => fixture(Path::new(path)),
        [command, model, train_sha, head] if command == "verify-fixture" => {
            verify_fixture(digest(model)?, digest(train_sha)?, head)
        }
        [command, model, head, eval, cuda] if command == "parity" => {
            parity(digest(model)?, head, eval, cuda)
        }
        _ => Err("usage: witness fixture NEW_DIR | verify-fixture MODEL_SHA TRAIN_SHA HEAD | parity MODEL_SHA HEAD EVAL_TSV CUDA_SCORES_TSV".into()),
    }
}
