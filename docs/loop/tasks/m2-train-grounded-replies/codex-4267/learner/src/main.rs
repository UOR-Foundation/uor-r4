//! AOT integer CUDA fit, family-excluded diagnostics and ordinary D11 replay.
mod finite;
mod fit;
mod input;
mod packet;
mod verify;

use std::{fs, path::Path, process::ExitCode, time::Instant};

use serde_json::json;
use sha2::{Digest, Sha256};
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding},
    role_action::instruction::Mode,
};

use crate::{
    input::{Row, Source},
    packet::write_new,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const CAP: usize = 48;

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn train(
    parent: &Path,
    joint: &Path,
    tokenizer: &Path,
    map: &Path,
    teacher: &Path,
    device: &Path,
    out: &Path,
) -> Result<()> {
    let start = Instant::now();
    let data = fs::read(teacher)?;
    let rows: Vec<Row> = std::str::from_utf8(&data)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let census = input::census(&rows)?;
    let source = Source::load(parent, joint, tokenizer, map)?;
    let frames = source.frames(&rows)?;
    fs::create_dir(out)?;
    let report = fit::train(&rows, &frames, &census, &source, device, out)?;
    let config = json!({
        "schema":"uor-r4.instruction-fit-config/1","seed":0,"cap":CAP,
        "preceding_joint":input::PRIOR_JOINT,"parent":input::SIGNED_PARENT,
        "prior_train_key_map":source.path_map_sha,"tokenizer":source.codec_sha,
        "train_sha256":sha(&data),"learner_binary":sha(&fs::read(std::env::current_exe()?)?),
        "device_binary":sha(&fs::read(device)?),
        "native_feature":"existing capped reverse Cl(0,6) projection on D11 integer orbit roots",
        "ranks":"sparse integer L1, cross-class equal distance abstains",
        "medoids":"one in-fold TRAIN point per class support stratum; minimize normalized within-target minus against-target L1 with exact products",
        "width_grid":{"admission":[0,1,2,3,4],"whole":[0],"phased":[1,2,3,4]},
        "width_rank":"greatest minimum in-fold per-class strict recall in 1/4096 words, greatest correct count, lowest width",
        "fold_rule":"entire excluded wording family absent from medoid origins, support, margin and width scoring",
        "anchors":source.anchors,
        "gates":{"admission":report.admission_pass,"phase":report.instruction_pass},
        "lofo_sha256":sha(&fs::read(out.join("lofo.json"))?),
        "lofo_operational_sha256":sha(&fs::read(out.join("lofo-operational.json"))?),
    });
    let config_bytes = serde_json::to_vec_pretty(&config)?;
    write_new(&out.join("fit-config.json"), &config_bytes)?;
    let binding = RoleActionBinding {
        train_sha256: sha(&data),
        fit_config_sha256: sha(&config_bytes),
        seed: 0,
    };
    let mut exported = Vec::new();
    let mut active = input::policy(&source.anchors, report.banks);
    let base = source.reader()?;
    let mut size = None;
    for (name, mode, gate) in [
        ("legacy", Mode::Legacy, false),
        ("legacy-admit", Mode::Legacy, true),
        ("whole", Mode::Whole, false),
        ("phased", Mode::Phased, false),
        ("whole-admit", Mode::Whole, true),
        ("phased-admit", Mode::Phased, true),
    ] {
        if (!report.admission_pass && gate)
            || (!report.instruction_pass && mode != Mode::Legacy)
            || (!report.admission_pass && !report.instruction_pass)
        {
            continue;
        }
        active.mode = mode;
        active.learned_admission = gate;
        let reader = base.clone().with_instruction_policy(active.clone())?;
        let encoded_reader = reader.to_bytes();
        let artifact = pack_role_action(&source.parent_bytes, &encoded_reader, &binding)?;
        match size {
            None => size = Some(artifact.len()),
            Some(earlier) if earlier != artifact.len() => {
                return Err("unequal deployed D11 artifact bytes".into())
            }
            _ => {}
        }
        let stored = IntegerDiscreteModel::from_bytes(&artifact)?;
        let loaded = stored
            .role_action()
            .ok_or("exported D11 did not load its instruction policy")?;
        if loaded.instruction_policy() != Some(&active)
            || loaded.rows() != base.rows()
            || loaded.signatures() != base.signatures()
            || loaded.to_bytes() != encoded_reader
            || stored.role_action_binding().is_none_or(|b| {
                b.train_sha256 != binding.train_sha256
                    || b.fit_config_sha256 != binding.fit_config_sha256
                    || b.seed != binding.seed
            })
            || stored.tokenizer_sha256() != Some(&source.codec_sha)
        {
            return Err(
                "D11 roundtrip altered trained geometry or the frozen joint source/action words"
                    .into(),
            );
        }
        write_new(&out.join(format!("{name}.reader")), &encoded_reader)?;
        write_new(&out.join(format!("{name}.d11")), &artifact)?;
        exported.push(
            json!({"arm":name,"sha256":sha(&artifact),"reader_sha256":sha(&encoded_reader),
            "bytes":artifact.len(),"source_rows":base.rows().len()}),
        );
    }
    let outcome = json!({"schema":"uor-r4.instruction-fit/1","binding":binding,"lofo":report.report,
        "artifacts":exported,"d11_bytes":size,"elapsed_us":start.elapsed().as_micros()});
    write_new(
        &out.join("train.json"),
        &serde_json::to_vec_pretty(&outcome)?,
    )?;
    println!(
        "{}",
        serde_json::to_string(&json!({"gates":config["gates"],"artifacts":exported,
        "elapsed_us":outcome["elapsed_us"]}))?
    );
    Ok(())
}

fn go() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    let path = Path::new;
    match args.as_slice() {
        ["train",parent,joint,tokenizer,prior_map,teacher,device,out] =>
            train(path(parent),path(joint),path(tokenizer),path(prior_map),path(teacher),path(device),path(out)),
        ["verify",artifact,tokenizer,rows,device,out] =>
            verify::ordinary(path(artifact),path(tokenizer),path(rows),path(device),path(out)),
        ["finite",device,out] => finite::run(path(device),path(out)),
        _ => Err(concat!("usage: instruction-learner train PARENT JOINT TOKENIZER PRIOR_TRAIN_KEY_MAP TRAIN_JSONL GPU_EXEC NEW_DIR\n",
            "  instruction-learner verify POLICY_D11 TOKENIZER ORDINARY_ROWS_JSONL GPU_EXEC NEW_DIR\n",
            "  instruction-learner finite GPU_EXEC NEW_DIR").into()),
    }
}

fn main() -> ExitCode {
    match go() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
