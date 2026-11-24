#[path = "../factbind/serving.rs"]
mod serving;

use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use serving::{Result, Sources};
use std::{collections::BTreeMap, env, fs};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;
use uor_r4_reader_runtime::conjunction::{Pending, ReleaseRoute, StoredReleaseKey};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Packet<T> {
    rows: Vec<T>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Input {
    id: String,
    prompt: Vec<u32>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpanRow {
    id: String,
    job: Option<[usize; 2]>,
    home: Option<[usize; 2]>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PendingRow {
    id: String,
    pending: Pending,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Donors {
    stop: Option<StoredReleaseKey>,
    job: Option<StoredReleaseKey>,
    home: Option<StoredReleaseKey>,
}

fn read<T: DeserializeOwned>(path: &str) -> Result<T> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn index<T>(rows: impl Iterator<Item = (String, T)>) -> Result<BTreeMap<String, T>> {
    let mut indexed = BTreeMap::new();
    for (id, value) in rows {
        if id.is_empty() || indexed.insert(id, value).is_some() {
            return Err("empty or duplicate case id".into());
        }
    }
    Ok(indexed)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().collect();
    let [_, d11, mode, rest @ ..] = args.as_slice() else {
        return Err("statement-release D11 native BLIND SPANS | selected BLIND SPANS PENDING | donor BLIND SPANS PENDING KEYS | inventory".into());
    };
    let model = IntegerDiscreteModel::from_bytes(&fs::read(d11)?)?;
    serving::validate(&model)?;
    let (blind_path, spans_path, pending_path, donors) = match (mode.as_str(), rest) {
        ("native", [b, s]) => (b, s, None, None),
        ("selected", [b, s, p]) => (b, s, Some(p), None),
        ("donor", [b, s, p, d]) => (b, s, Some(p), Some(read::<Donors>(d)?)),
        ("inventory", []) => {
            let held = model.question_reader().ok_or("missing D11 reader")?;
            println!(
                "{}",
                serde_json::to_string(&held.asked.saved_release_literals())?
            );
            return Ok(());
        }
        _ => return Err("wrong statement-release mode or sidecar count".into()),
    };
    let inputs = read::<Packet<Input>>(blind_path)?.rows;
    let ids = index(inputs.iter().map(|row| (row.id.clone(), ())))?;
    let spans = index(
        read::<Packet<SpanRow>>(spans_path)?
            .rows
            .into_iter()
            .map(|row| {
                (
                    row.id,
                    Sources {
                        job: row.job,
                        home: row.home,
                    },
                )
            }),
    )?;
    if !ids.keys().eq(spans.keys()) {
        return Err("span sidecar case ids differ from blind packet".into());
    }
    let pending = pending_path
        .map(|path| {
            index(
                read::<Packet<PendingRow>>(path)?
                    .rows
                    .into_iter()
                    .map(|row| (row.id, row.pending)),
            )
        })
        .transpose()?;
    if pending
        .as_ref()
        .is_some_and(|rows| !rows.keys().eq(ids.keys()))
    {
        return Err("pending sidecar case ids differ from blind packet".into());
    }
    let mut outputs = Vec::with_capacity(inputs.len());
    for row in inputs {
        let span = &spans[&row.id];
        let binding = match pending.as_ref().map(|map| map[&row.id]) {
            None => serving::serve(&model, &row.prompt, 48, None, Some(span))?,
            Some(pending) => {
                let route = match donors.as_ref() {
                    None => ReleaseRoute::Live,
                    Some(donors) => ReleaseRoute::Donor(
                        match pending {
                            Pending::Stop => donors.stop,
                            Pending::Job => donors.job,
                            Pending::Home => donors.home,
                        }
                        .ok_or("donor key absent for offered pending action")?,
                    ),
                };
                serving::serve_release(
                    &model,
                    &row.prompt,
                    48,
                    None,
                    Some(span),
                    Some((pending, route)),
                )?
            }
        };
        let mut result = serde_json::to_value(binding)?;
        result["id"] = Value::String(row.id);
        outputs.push(result);
    }
    println!("{}", serde_json::to_string(&json!({"rows":outputs}))?);
    Ok(())
}
