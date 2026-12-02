//! Losslessly replace two admission points in an existing ordinary D11.
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, fs, path::Path, process::ExitCode};
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding, MAGIC},
    role_action::{
        instruction::Feature,
        window_pair::{candidates, Bank, GAP},
        window_policy::Entry,
    },
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const FULL: usize = 8;
const SIGNED_PARENT: &str = "2e16a8ea27b316cce01dac5744c6b02da38e0ee6c0abc3fcb610e381b1c85302";
const SIGNED_TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const EXTENSION_BYTES: usize = 552;
const ADMISSION_COORDINATE_STARTS: [usize; 2] = [8, 144];
const POINT_BYTES: usize = 128;

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn take<const N: usize>(input: &mut &[u8]) -> Result<[u8; N]> {
    let (bytes, remaining) = input.split_at_checked(N).ok_or("truncated native words")?;
    *input = remaining;
    Ok(bytes.try_into()?)
}

fn word(input: &mut &[u8]) -> Result<u32> {
    Ok(u32::from_le_bytes(take(input)?))
}

struct Projected<'a> {
    family: usize,
    target: usize,
    bytes: &'a [u8],
    windows: Vec<Feature>,
}

fn projected(bytes: &[u8]) -> Result<Vec<Projected<'_>>> {
    let mut data = bytes;
    let count = word(&mut data)? as usize;
    if count != 4096 {
        return Err("expected the frozen matched TRAIN prefix without sentinels".into());
    }
    let mut rows = Vec::with_capacity(count);
    for _ in 0..count {
        let start = data;
        let family = word(&mut data)? as usize;
        let target = word(&mut data)? as usize;
        word(&mut data)?;
        let n = word(&mut data)? as usize;
        if family >= FULL || target >= 2 || n > 512 {
            return Err("invalid TRAIN row envelope".into());
        }
        let mut windows = Vec::with_capacity(n);
        for _ in 0..n {
            let mut feature: Feature = [0; 32];
            for value in &mut feature {
                *value = i16::from_le_bytes(take(&mut data)?);
            }
            windows.push(feature);
        }
        rows.push(Projected {
            family,
            target,
            windows,
            bytes: &start[..start.len() - data.len()],
        });
    }
    if !data.is_empty()
        || (0..FULL).any(|family| rows.iter().filter(|r| r.family == family).count() != 512)
    {
        return Err("unexpected frozen TRAIN census".into());
    }
    Ok(rows)
}

fn index_origins(path: &Path) -> Result<BTreeMap<(usize, usize), (usize, usize)>> {
    let mut origins = BTreeMap::new();
    for line in fs::read_to_string(path)?.lines() {
        let cells = line
            .split('\t')
            .map(str::parse)
            .collect::<std::result::Result<Vec<usize>, _>>()?;
        let [fold, 0, target, row, start] = *cells.as_slice() else {
            return Err("unexpected admission origin row".into());
        };
        if fold > FULL || target > 1 || origins.insert((fold, target), (row, start)).is_some() {
            return Err("duplicate or out-of-range admission origin".into());
        }
    }
    if origins.len() != 18 {
        return Err("missing admission origin".into());
    }
    Ok(origins)
}

fn train_sha(rows: &[Projected<'_>], fold: usize) -> String {
    let mut digest = Sha256::new();
    let rows: Vec<_> = rows.iter().filter(|row| row.family != fold).collect();
    digest.update((rows.len() as u32).to_le_bytes());
    for row in rows {
        digest.update(row.bytes);
    }
    hex::encode(digest.finalize())
}

fn model_parts(file: &[u8]) -> Result<(&[u8], &[u8])> {
    let mut remainder = file;
    if &take::<8>(&mut remainder)? != MAGIC {
        return Err("not a discrete D11".into());
    }
    let header_bytes = usize::try_from(u64::from_le_bytes(take(&mut remainder)?))?;
    let (header, remainder) = remainder
        .split_at_checked(header_bytes)
        .ok_or("truncated D11 header")?;
    let header: serde_json::Value = serde_json::from_slice(header)?;
    let size = usize::try_from(
        header["reader_bytes"]
            .as_u64()
            .ok_or("missing D11 reader length")?,
    )?;
    Ok(remainder
        .split_at_checked(size)
        .ok_or("truncated D11 reader")?)
}

fn masked(reader: &[u8]) -> Result<Vec<u8>> {
    let mut words = reader;
    if &take::<8>(&mut words)? != b"UORACT03" {
        return Err("unexpected ordered window reader carrier".into());
    }
    let preceding = word(&mut words)? as usize + 12;
    if reader.len().checked_sub(preceding) != Some(EXTENSION_BYTES) {
        return Err("unexpected ordered window extension width".into());
    }
    let mut result = reader.to_vec();
    for start in ADMISSION_COORDINATE_STARTS {
        result[preceding + start..preceding + start + POINT_BYTES].fill(0);
    }
    Ok(result)
}

#[derive(Serialize)]
struct Origin {
    target: usize,
    row: usize,
    family: usize,
    windows: [usize; 2],
}

fn pack(previous: &Path, fit: &Path, method: &str, projection: &Path, out: &Path) -> Result<()> {
    let projected_bytes = fs::read(projection)?;
    let rows = projected(&projected_bytes)?;
    let fit = fit.join(method);
    let origins = index_origins(&fit.join("origins.tsv"))?;
    fs::create_dir(out)?;
    for fold in 0..=FULL {
        let name = format!("fold-{fold}");
        let prototype_path = fit.join(if fold == FULL {
            "admission.json".to_owned()
        } else {
            format!("{name}-admission.json")
        });
        let trained: Bank = serde_json::from_slice(&fs::read(prototype_path)?)?;
        if !trained.validate([0, 1]) {
            return Err(format!("invalid training bank in {name}").into());
        }
        let mut witnessed = Vec::new();
        for (target, point) in trained.points.iter().enumerate() {
            let &(row, start) = origins
                .get(&(fold, target))
                .ok_or("missing selected origin")?;
            let origin = rows
                .get(row)
                .ok_or("selected origin outside matched TRAIN")?;
            if origin.family == fold
                || origin.target != target
                || !candidates(&origin.windows)
                    .any(|(slot, pair)| slot == start && pair == point.pair)
            {
                return Err(format!(
                    "selected point failed TRAIN origin reconstruction in {name} label {target}"
                )
                .into());
            }
            witnessed.push(Origin {
                target,
                row,
                family: origin.family,
                windows: [start, start + GAP],
            });
        }
        let prior = fs::read(previous.join(&name).join("ordered-all.d11"))?;
        let prior_model = IntegerDiscreteModel::from_bytes(&prior)?;
        let (prior_words, parent) = model_parts(&prior)?;
        let old = prior_model.role_action().ok_or("missing prior reader")?;
        let mut window = old
            .window_policy()
            .ok_or("missing prior window reader")?
            .clone();
        if window.entry != Entry::Ordered
            || old.rows().len() != 376
            || sha(parent) != SIGNED_PARENT
            || prior_model.tokenizer_sha256() != Some(SIGNED_TOKENIZER)
            || old.to_bytes() != prior_words
        {
            return Err("previous joint D11 bindings differ".into());
        }
        for (old_point, new_point) in window.admission.points.iter_mut().zip(trained.points) {
            if old_point.target != new_point.target || old_point.votes != new_point.votes {
                return Err("trained admission vote or target metadata differs from prior".into());
            }
            old_point.pair = new_point.pair;
        }
        let reader = old.clone().with_window_policy(window.clone())?;
        let words = reader.to_bytes();
        let invariant = masked(prior_words)?;
        if masked(&words)? != invariant
            || reader.rows() != old.rows()
            || reader.signatures() != old.signatures()
            || reader.instruction_policy() != old.instruction_policy()
        {
            return Err(
                "admission substitution changed physical writer, signature or other reader words"
                    .into(),
            );
        }
        let training = train_sha(&rows, fold);
        let config = serde_json::to_vec_pretty(&json!({
            "method":method,"fold":fold,"projected_training_digest":training,"training_rows":if fold==FULL {4096}else{3584},
            "trained_coordinate_digest":sha(&serde_json::to_vec(&window.admission.points.map(|point| point.pair))?),
            "origins":witnessed,"prior_joint_artifact":sha(&prior),"signed_parent":SIGNED_PARENT,"tokenizer":SIGNED_TOKENIZER,
            "prior_metadata_preserved":true,"reader_except_admission_coordinates":sha(&invariant),"max_tokens":48,
        }))?;
        let binding = RoleActionBinding {
            seed: 0,
            train_sha256: training,
            fit_config_sha256: sha(&config),
        };
        let artifact = pack_role_action(parent, &words, &binding)?;
        let loaded = IntegerDiscreteModel::from_bytes(&artifact)?;
        let after = loaded.role_action().ok_or("missing replacement reader")?;
        let (after_words, after_parent) = model_parts(&artifact)?;
        if after_words != words
            || after_parent != parent
            || artifact.len() != prior.len()
            || after.to_bytes() != words
            || after.rows() != old.rows()
            || after.signatures() != old.signatures()
            || after.instruction_policy() != old.instruction_policy()
            || after.window_policy() != Some(&window)
            || loaded.tokenizer_sha256() != Some(SIGNED_TOKENIZER)
            || !loaded.role_action_binding().is_some_and(|b| {
                b.train_sha256 == binding.train_sha256
                    && b.fit_config_sha256 == binding.fit_config_sha256
            })
        {
            return Err("replacement D11 failed exact round trip".into());
        }
        let directory = out.join(&name);
        fs::create_dir(&directory)?;
        fs::write(directory.join("config.json"), config)?;
        fs::write(directory.join("ordered-all.reader"), words)?;
        fs::write(directory.join("ordered-all.d11"), &artifact)?;
        fs::write(
            directory.join("manifest.json"),
            serde_json::to_vec_pretty(&json!({
                "method":method,"fold":fold,"bytes":artifact.len(),"sha256":sha(&artifact),"reader_sha256":sha(after_words),
                "writer_rows_verified":old.rows().len(),"signature_pairs_verified":old.signatures().len(),
                "all_other_reader_bytes_sha256":sha(&invariant),"signed_parent":SIGNED_PARENT,"tokenizer":SIGNED_TOKENIZER,
                "d11_binding":binding,"lossless_roundtrip":true,
            }))?,
        )?;
    }
    Ok(())
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [previous, fit, method, projection, out] = args.as_slice() else {
        return Err(
            "usage: quartet-admission-pack PREVIOUS_JOINT FIT METHOD PROJECTED_TRAIN NEW_OUTPUT"
                .into(),
        );
    };
    if !matches!(method.as_str(), "capped" | "uncapped") {
        return Err("expected a training-only quartet fit arm".into());
    }
    pack(
        Path::new(previous),
        Path::new(fit),
        method,
        Path::new(projection),
        Path::new(out),
    )
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}
