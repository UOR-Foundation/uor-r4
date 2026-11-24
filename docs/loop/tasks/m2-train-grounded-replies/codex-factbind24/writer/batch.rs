mod serving;
use serde::{de::DeserializeOwned, Deserialize};
use serde_json::{json, Value};
use serving::{Result, Sources};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
};
use uor_r4_integer::discrete_d11::IntegerDiscreteModel;
use uor_r4_reader_runtime::conjunction::FactRole;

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
struct RoleRow {
    id: String,
    role: FactRole,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SpanRow {
    id: String,
    job: Option<[usize; 2]>,
    home: Option<[usize; 2]>,
}

fn load<T: DeserializeOwned>(path: &str) -> Result<Vec<T>> {
    Ok(serde_json::from_slice::<Packet<T>>(&fs::read(path)?)?.rows)
}

fn sidecar<T>(
    rows: impl Iterator<Item = (String, T)>,
    expected: &BTreeSet<String>,
) -> Result<BTreeMap<String, T>> {
    let mut out = BTreeMap::new();
    for (id, item) in rows {
        if !expected.contains(&id) || out.insert(id, item).is_some() {
            return Err("unknown or duplicated sidecar id".into());
        }
    }
    if out.len() != expected.len() {
        return Err("incomplete sidecar".into());
    }
    Ok(out)
}

fn main() -> Result<()> {
    let a: Vec<_> = env::args().collect();
    if a.len() < 4 {
        return Err("factbind-batch D11 ss|si|is|ii BLIND [ROLES] [SPANS]".into());
    }
    let (srole, sspan) = match a[2].as_str() {
        "ss" => (true, true),
        "si" => (true, false),
        "is" => (false, true),
        "ii" => (false, false),
        _ => return Err("unknown arm".into()),
    };
    if a.len() != 4 + usize::from(srole) + usize::from(sspan) {
        return Err("wrong sidecar count".into());
    }
    let inputs = load::<Input>(&a[3])?;
    let ids: BTreeSet<_> = inputs.iter().map(|r| r.id.clone()).collect();
    if ids.len() != inputs.len() || ids.contains("") {
        return Err("duplicate/empty input id".into());
    }
    let roles = if srole {
        Some(sidecar(
            load::<RoleRow>(&a[4])?.into_iter().map(|r| (r.id, r.role)),
            &ids,
        )?)
    } else {
        None
    };
    let spans = if sspan {
        Some(sidecar(
            load::<SpanRow>(&a[4 + usize::from(srole)])?
                .into_iter()
                .map(|r| {
                    (
                        r.id,
                        Sources {
                            job: r.job,
                            home: r.home,
                        },
                    )
                }),
            &ids,
        )?)
    } else {
        None
    };
    let model = IntegerDiscreteModel::from_bytes(&fs::read(&a[1])?)?;
    let mut out = Vec::with_capacity(inputs.len());
    for r in inputs {
        let binding = serving::serve(
            &model,
            &r.prompt,
            48,
            roles.as_ref().map(|m| m[&r.id]),
            spans.as_ref().map(|m| &m[&r.id]),
        )?;
        let mut row = serde_json::to_value(binding)?;
        row["id"] = Value::String(r.id);
        out.push(row);
    }
    println!("{}", serde_json::to_string(&json!({"rows":out}))?);
    Ok(())
}
