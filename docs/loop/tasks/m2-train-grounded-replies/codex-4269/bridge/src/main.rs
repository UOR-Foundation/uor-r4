//! Bind the existing signed source and native projections to the two experimental readers.
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{fs, path::Path, process::ExitCode};
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding},
    role_action::{
        instruction::{ending_locator::Locator, Bank},
        window_pair,
        window_policy::{Entry, WindowPolicy},
        ABSENT,
    },
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
mod captured;
mod slots;
const CAP: usize = 48;
fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

#[allow(dead_code)]
mod input {
    include!("../../../codex-4267/learner/src/input.rs");
}
#[allow(dead_code)]
mod packet {
    include!("../../../codex-4267/learner/src/packet.rs");
}
#[allow(dead_code)]
mod fit {
    include!("../../../codex-4267/learner/src/fit.rs");
    pub(super) use train_anchors_for_windows as witnessed;
    pub(super) fn train_anchors_for_windows(
        device: &Path,
        out: &Path,
        rows: &[Row],
        frames: &[Frame],
        source: &Source,
        projection: &[(Features, usize)],
    ) -> Result<(Vec<bool>, Value)> {
        train_anchors(device, out, rows, frames, source, projection)
    }
}
#[allow(dead_code)]
mod verify {
    include!("../../../codex-4267/learner/src/verify.rs");
}

const SIGNED_BASELINE: &str = "b3c1f532feb39f7eacd6dd34c970ec81a4d5cc86be39e92b30dc6608a42f753b";
fn baseline(path: &Path) -> Result<IntegerDiscreteModel> {
    let data = fs::read(path)?;
    if sha(&data) != SIGNED_BASELINE {
        return Err("incorrect signed admission baseline".into());
    }
    Ok(IntegerDiscreteModel::from_bytes(&data)?)
}

fn packets(src: &input::Source, teacher: &Path, device: &Path, out: &Path) -> Result<()> {
    let raw = fs::read(teacher)?;
    let rows: Vec<input::Row> = std::str::from_utf8(&raw)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let census = input::census(&rows)?;
    let frames = src.frames(&rows)?;
    let projection = fit::geometry(&frames, &src.roots, src.reader()?)?;
    fs::create_dir(out)?;
    let (witness, anchor) = fit::witnessed(
        device,
        &out.join("anchor"),
        &rows,
        &frames,
        src,
        &projection,
    )?;
    // This all-row device pass validates even the projection on ineligible or unresolved inputs.
    let requests: Vec<_> = frames.iter().map(packet::Request::replay).collect();
    let empty = std::array::from_fn(|_| Bank {
        width: 0,
        prototypes: Vec::new(),
    });
    let native = input::policy(&src.anchors, empty);
    // The sealed teacher device accepts at most 4,096 independent requests per launch.
    let mut batches = Vec::new();
    for (i, (requests, projected)) in requests
        .chunks(4096)
        .zip(projection.chunks(4096))
        .enumerate()
    {
        let directory = if i == 0 {
            out.join("all")
        } else {
            out.join(format!("all-{i}"))
        };
        let (_, receipt) = fit::replay(
            device,
            &directory,
            requests,
            projected,
            &src.roots,
            packet::Replay {
                reader: src.reader()?,
                policy: &native,
                anchors: &src.anchors,
                teacher: false,
            },
        )?;
        batches.push(receipt);
    }
    let device_receipt = if batches.len() == 1 {
        batches.remove(0)
    } else {
        json!({"rows": rows.len(), "batches": batches})
    };
    let mut pairs = Vec::new();
    let mut endings = Vec::new();
    for data in [&mut pairs, &mut endings] {
        packet::put_u32(data, [rows.len() as u32]);
    }
    let mut order = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let family = census.family_ids[i];
        let role = if row.is_take() {
            row.category() & !1
        } else {
            ABSENT
        };
        for (width, data, metadata) in [
            (1, &mut pairs, [family, u32::from(row.is_take()), role]),
            (
                3,
                &mut endings,
                [family, row.category(), u32::from(witness[i])],
            ),
        ] {
            let windows = projection[i].0.windows(width);
            packet::put_u32(data, metadata);
            packet::put_u32(data, [windows.len() as u32]);
            for window in windows {
                for word in window {
                    data.extend_from_slice(&word.to_le_bytes());
                }
            }
        }
        order.push(json!({"id":row.id,"family":family,"witness":witness[i]}));
    }
    packet::write_new(&out.join("pair.bin"), &pairs)?;
    packet::write_new(&out.join("ending.bin"), &endings)?;
    packet::write_new(&out.join("order.json"), &serde_json::to_vec(&order)?)?;
    let receipt = json!({"teacher":sha(&raw),"rows":rows.len(),"families":census.families,"pair":sha(&pairs),"ending":sha(&endings),
        "all_cuda_projection_and_replay":device_receipt,"original_three_periods":anchor});
    packet::write_new(
        &out.join("frames.json"),
        &serde_json::to_vec_pretty(&receipt)?,
    )?;
    println!("{}", receipt);
    Ok(())
}

#[derive(Deserialize)]
struct PairedBanks {
    admission: window_pair::Bank,
    role: window_pair::Bank,
}
#[derive(Deserialize)]
struct EndingFold {
    fold: u32,
    banks: [Bank; 2],
}

fn pack(
    src: &input::Source,
    old: &Path,
    teacher: &Path,
    pair: &Path,
    ending: &Path,
    config_path: &Path,
    out: &Path,
    selected_fold: Option<usize>,
) -> Result<()> {
    let base = baseline(old)?;
    let old_reader = base.role_action().ok_or("missing baseline reader")?;
    let source = src.reader()?;
    if old_reader.rows() != source.rows()
        || old_reader.signatures() != source.signatures()
        || source.rows().len() != 376
    {
        return Err("inconsistent original source/action rows".into());
    }
    let mut policy = old_reader
        .instruction_policy()
        .ok_or("missing prior policy")?
        .clone();
    let pair_bytes = fs::read(pair)?;
    let ending_bytes = fs::read(ending)?;
    let trained: PairedBanks = serde_json::from_slice(&pair_bytes)?;
    let folds: Vec<EndingFold> = serde_json::from_slice(&ending_bytes)?;
    if folds.len() != 9 || folds.iter().enumerate().any(|(i, f)| f.fold as usize != i) {
        return Err("expected excluded-family folds 0 through 7 followed by the full fit".into());
    }
    let fold = folds
        .get(selected_fold.unwrap_or(8))
        .ok_or("invalid ending fold")?;
    for (phase, bank) in policy.released.iter_mut().zip(&fold.banks) {
        phase.bank = bank.clone();
    }
    let data_sha = sha(&fs::read(teacher)?);
    let mut config = json!({"procedure":serde_json::from_slice::<serde_json::Value>(&fs::read(config_path)?)?,
        "train_sha256":data_sha,"pair_points_sha256":sha(&pair_bytes),"ending_points_sha256":sha(&ending_bytes),
        "signed_parent":input::SIGNED_PARENT,"input_joint":input::PRIOR_JOINT,"baseline":SIGNED_BASELINE,"tokenizer":src.codec_sha,
        "route_map":src.path_map_sha,"budget":48});
    if selected_fold.is_some() {
        config["selected_fold"] = json!(fold.fold);
    }
    let config = serde_json::to_vec_pretty(&config)?;
    let binding = RoleActionBinding {
        seed: 0,
        train_sha256: data_sha,
        fit_config_sha256: sha(&config),
    };
    fs::create_dir(out)?;
    packet::write_new(&out.join("config.json"), &config)?;
    let mut manifest = Vec::new();
    let mut artifact_length = None;
    let mut shared_words = None;
    for (name, entry, ending) in [
        ("native-all", Entry::Native, Locator::Unrestricted),
        ("native-left", Entry::Native, Locator::Start),
        ("native-right", Entry::Native, Locator::End),
        ("ordered-all", Entry::Ordered, Locator::Unrestricted),
        ("permuted-all", Entry::Permuted, Locator::Unrestricted),
        ("ordered-right", Entry::Ordered, Locator::End),
        ("ordered-left", Entry::Ordered, Locator::Start),
    ] {
        if selected_fold.is_some() && name != "ordered-all" {
            continue;
        }
        let windows = WindowPolicy {
            entry,
            ending,
            admission: trained.admission.clone(),
            role: trained.role.clone(),
        };
        let reader = source
            .clone()
            .with_instruction_policy(policy.clone())?
            .with_window_policy(windows.clone())?;
        let words = reader.to_bytes();
        let extra = extension(&words)?;
        let switches = words.len() - extra.len();
        let mut invariant = words.clone();
        invariant[switches..switches + 8].fill(0);
        let fixed = sha(&invariant);
        if shared_words.get_or_insert_with(|| fixed.clone()) != &fixed {
            return Err("reader arms differ outside arm words".into());
        }
        let artifact = pack_role_action(&src.parent_bytes, &words, &binding)?;
        if *artifact_length.get_or_insert(artifact.len()) != artifact.len() {
            return Err("unequal deployed bytes".into());
        }
        let loaded = IntegerDiscreteModel::from_bytes(&artifact)?;
        let checked = loaded.role_action().ok_or("missing round-trip reader")?;
        if checked.to_bytes() != words
            || checked.window_policy() != Some(&windows)
            || checked.instruction_policy() != Some(&policy)
            || checked.signatures() != source.signatures()
            || checked.rows() != source.rows()
            || loaded.tokenizer_sha256() != Some(&src.codec_sha)
            || loaded.role_action_binding().is_none_or(|b| {
                b.train_sha256 != binding.train_sha256
                    || b.fit_config_sha256 != binding.fit_config_sha256
            })
        {
            return Err("lossless state or original source/writer verification failed".into());
        }
        packet::write_new(&out.join(format!("{name}.d11")), &artifact)?;
        packet::write_new(&out.join(format!("{name}.reader")), &words)?;
        manifest.push(json!({"arm":name,"sha256":sha(&artifact),"bytes":artifact.len(),"reader":sha(&words),"masked_reader":fixed}));
    }
    packet::write_new(
        &out.join("manifest.json"),
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    Ok(())
}

fn extension(bytes: &[u8]) -> Result<&[u8]> {
    if bytes.get(..8) != Some(b"UORACT03") {
        return Err("missing experimental carrier".into());
    }
    let size =
        u32::from_le_bytes(bytes.get(8..12).ok_or("truncated carrier")?.try_into()?) as usize;
    Ok(bytes
        .get(12 + size..)
        .filter(|v| v.len() == 552)
        .ok_or("damaged packed window read")?)
}

fn run() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let a: Vec<_> = args.iter().map(String::as_str).collect();
    let p = Path::new;
    match a.as_slice() {
        ["frames", parent, joint, codec, map, teacher, device, out] => packets(
            &input::Source::load(p(parent), p(joint), p(codec), p(map))?,
            p(teacher),
            p(device),
            p(out),
        ),
        ["pack", parent, joint, codec, map, old, teacher, pair, ending, config, out] => pack(
            &input::Source::load(p(parent), p(joint), p(codec), p(map))?,
            p(old),
            p(teacher),
            p(pair),
            p(ending),
            p(config),
            p(out),
            None,
        ),
        ["pack-fold", index, parent, joint, codec, map, old, teacher, pair, ending, config, out] => {
            pack(
                &input::Source::load(p(parent), p(joint), p(codec), p(map))?,
                p(old),
                p(teacher),
                p(pair),
                p(ending),
                p(config),
                p(out),
                Some(index.parse()?),
            )
        }
        ["verify", artifact, codec, capture, device, out] => {
            let model = IntegerDiscreteModel::from_bytes(&fs::read(artifact)?)?;
            let bytes = model.role_action().ok_or("no reader")?.to_bytes();
            let words = extension(&bytes)?;
            let sidecar = p(out).with_extension("window-words");
            packet::write_new(&sidecar, words)?;
            std::env::set_var("UOR_WINDOW_WORDS", sidecar);
            verify::ordinary(p(artifact), p(codec), p(capture), p(device), p(out))?;
            captured::check(&model, p(codec), p(capture), p(out))
        }
        ["masked", artifact, codec, capture, out] => captured::masked(
            &IntegerDiscreteModel::from_bytes(&fs::read(artifact)?)?,
            p(codec),
            p(capture),
            p(out),
        ),
        _ => Err("expected frames, pack, pack-fold, verify or masked; see run recipe".into()),
    }
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e}");
            ExitCode::FAILURE
        }
    }
}
