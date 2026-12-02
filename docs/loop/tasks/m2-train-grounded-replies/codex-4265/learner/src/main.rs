//! Train and compare the token-only and token-plus-source/action D11 readers.
//! All learned votes and independent closed-loop predictions come from AOT CUDA.
mod device_packet;
mod finite;
mod teacher;
mod verify;

use std::{fs, path::Path, process::ExitCode, time::Instant};

use serde_json::json;
use sha2::{Digest, Sha256};
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding},
    role_action::Reader,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const EOS: u32 = 1;
const CAP: usize = 48;

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn train(parent: &Path, prep: &Path, device: &Path, out: &Path) -> Result<()> {
    let start = Instant::now();
    let parent = fs::read(parent)?;
    let request_path = prep.join("fit.request");
    let packet = fs::read(&request_path)?;
    let prepared_bytes = fs::read(prep.join("prefit.json"))?;
    let prepared: teacher::Prepared = serde_json::from_slice(&prepared_bytes)?;
    let (mut rows, cases) = device_packet::load_fit_rows(&packet)?;
    if prepared.schema != "uor-r4.role-action-prefit/1"
        || prepared.parent_sha256 != sha(&parent)
        || prepared.fit_request_sha256 != sha(&packet)
        || prepared.rows != rows.len()
        || prepared.cases != cases
        || prepared.turns == 0
    {
        return Err("fit request disagrees with frozen prefit identities and dimensions".into());
    }
    Reader::new(
        prepared.vocabulary,
        prepared.signatures.clone(),
        rows.iter().map(|row| row.arm(0)).collect(),
    )?;
    let fit_config = json!({"schema": "uor-r4.role-action-fit-config/1", "seed": 0,
        "iterations": 1, "initial_votes": 0, "protocol": 2, "max_tokens": CAP,
        "credit_token": "candidate emitted ID equals target emitted ID",
        "credit_joint": "emitted ID, action words, physical source and inclusive period equal target",
        "optimizer": "one unit integer vote per exact projected key and matching target",
        "ranking": "distance ascending, votes descending, address ascending, canonical action ascending",
        "device_sha256": sha(&fs::read(device)?), "fit_request_sha256": prepared.fit_request_sha256,
        "prefit_sha256": sha(&prepared_bytes) });
    let config_bytes = serde_json::to_vec_pretty(&fit_config)?;
    let binding = RoleActionBinding {
        train_sha256: prepared.teacher_sha256,
        fit_config_sha256: sha(&config_bytes),
        seed: 0,
    };
    fs::create_dir(out)?;
    device_packet::write_new(&out.join("fit-config.json"), &config_bytes)?;
    let finite = finite::run(device, &out.join("finite"))?;
    let (output, device_us, projection) =
        device_packet::run(device, &request_path, &out.join("fit.words"))?;
    let credits = device_packet::fit_votes(&output, rows.len(), cases)?;
    let mut updates = [0u64; 2];
    let mut nonzero_rows = [0usize; 2];
    for (row, votes) in rows.iter_mut().zip(&credits) {
        row.votes = *votes;
        for (arm, &count) in votes.iter().enumerate() {
            updates[arm] += u64::from(count);
            nonzero_rows[arm] += usize::from(count > 0);
        }
    }
    if updates[1] != cases as u64 {
        return Err(format!(
            "incomplete joint updates: {} credits for {cases} authenticated targets",
            updates[1]
        )
        .into());
    }
    let learned = |arm| {
        Reader::new(
            prepared.vocabulary,
            prepared.signatures.clone(),
            rows.iter().map(|row| row.arm(arm)).collect(),
        )
    };
    let token = learned(0)?;
    let joint = learned(1)?;
    verify::shared_rows(&token, &joint)?;
    let arms = [token.to_bytes(), joint.to_bytes()];
    if arms[0].len() != arms[1].len() || arms[0] == arms[1] {
        return Err("reader packing changed size or erased learned credit differences".into());
    }
    let mut artifacts = Vec::new();
    let mut size = 0;
    for (arm, bytes) in ["token", "joint"].into_iter().zip(&arms) {
        let artifact = pack_role_action(&parent, bytes, &binding)?;
        if size == 0 {
            size = artifact.len();
        } else if size != artifact.len() {
            return Err("D11 arms have unequal bytes".into());
        }
        let model = IntegerDiscreteModel::from_bytes(&artifact)?;
        let table = model
            .role_action()
            .ok_or("packed artifact lost its role/action section")?;
        if table.to_bytes() != *bytes || model.role_action_sha256() != Some(&sha(bytes)) {
            return Err("D11 readback changed trained integer state".into());
        }
        device_packet::write_new(&out.join(format!("{arm}.reader")), bytes)?;
        device_packet::write_new(&out.join(format!("{arm}.d11")), &artifact)?;
        artifacts.push(json!({"arm": arm, "sha256": sha(&artifact), "reader_sha256": sha(bytes)}));
    }
    let report = json!({"schema": "uor-r4.role-action-training/1", "binding": binding,
        "parent_sha256": prepared.parent_sha256, "fit_request_sha256": prepared.fit_request_sha256,
        "fit_words_sha256": sha(&output), "fit_projected_words_sha256": projection, "reader_bytes_per_arm": arms[0].len(),
        "d11_bytes_per_arm": size, "fit_cases": cases, "row_count": rows.len(),
        "updates": updates, "positive_rows": nonzero_rows,
        "distinct_credit_rows": credits.iter().filter(|[token, joint]| token != joint).count(),
        "artifacts": artifacts, "finite": finite,
        "device_fit_invocation_elapsed_us": device_us, "elapsed_us": start.elapsed().as_micros()});
    device_packet::write_new(
        &out.join("train.json"),
        &serde_json::to_vec_pretty(&report)?,
    )?;
    println!("{report}");
    Ok(())
}

fn go() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let words: Vec<&str> = args.iter().map(String::as_str).collect();
    let path = Path::new;
    match words.as_slice() {
        ["prepare", parent, teacher, out] => teacher::prepare(path(parent), path(teacher), path(out)),
        ["train", parent, prep, device, out] => train(path(parent), path(prep), path(device), path(out)),
        ["finite", device, out] => {
            println!("{}", finite::run(path(device), path(out))?);
            Ok(())
        }
        ["verify", token, joint, tokenizer, token_rows, joint_rows, device, out] => verify::verify(
            path(token), path(joint), path(tokenizer), path(token_rows), path(joint_rows), path(device), path(out)),
        _ => Err(concat!("usage: role-action-learner prepare PARENT TEACHER NEW_PREP_DIR\n",
            "  role-action-learner finite GPU_EXEC NEW_DIR\n",
            "  role-action-learner train PARENT PREP_DIR GPU_EXEC NEW_TRAIN_DIR\n",
            "  role-action-learner verify TOKEN_D11 JOINT_D11 TOKENIZER TOKEN_ROWS_JSONL JOINT_ROWS_JSONL GPU_EXEC NEW_DIR").into()),
    }
}

fn main() -> ExitCode {
    match go() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
