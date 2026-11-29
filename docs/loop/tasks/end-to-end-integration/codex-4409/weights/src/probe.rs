//! Paired interventions on a value row selected at one sealed synthetic boundary.
use super::{fs, json, Digest, Model, Result, Sha256, PARENT};
use serde::Deserialize;
use std::{collections::BTreeSet, path::Path};

#[derive(Deserialize)]
struct Head {
    slots: [usize; 4],
    weights_q15: [i32; 4],
}
#[derive(Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    routes: Vec<Vec<Head>>,
}

pub fn plant(parent: &Model, capture: &str, pin: &str, out: &str) -> Result<serde_json::Value> {
    let data = fs::read(capture)?;
    if format!("{:x}", Sha256::digest(&data)) != pin {
        return Err("capture digest mismatch".into());
    }
    let c: Capture = serde_json::from_slice(&data)?;
    let synthetic: Vec<_> = [0u16, 18, 42]
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect();
    if c.id != 0
        || c.prefix_u16le_sha256 != format!("{:x}", Sha256::digest(synthetic))
        || c.routes.len() != parent.layers.len()
    {
        return Err("unexpected synthetic boundary".into());
    }
    let layer = parent.layers.len() - 1;
    let pkm = &parent.layers[layer].pkm;
    let heads = &c.routes[layer];
    if heads.len() != pkm.heads {
        return Err("capture missing native heads".into());
    }
    let head = &heads[0];
    let size = pkm.sub_keys * pkm.sub_keys;
    let selected: BTreeSet<_> = head.slots.iter().copied().collect();
    if selected.len() != 4
        || selected.iter().any(|&slot| slot >= size)
        || head.weights_q15.iter().any(|&w| !(0..=32768).contains(&w))
        || !(32765..=32768).contains(&head.weights_q15.iter().sum::<i32>())
    {
        return Err("invalid recorded slots or integer read weights".into());
    }
    let index = (0..4).max_by_key(|&i| head.weights_q15[i]).unwrap();
    let active = head.slots[index];
    let inactive = (0..size)
        .find(|s| !selected.contains(s))
        .ok_or("no unselected row")?;
    let dir = Path::new(out);
    fs::create_dir(dir)?;
    let mut files = Vec::new();
    for (label, slot) in [("selected", active), ("unselected", inactive)] {
        let mut model = parent.clone();
        let start = slot * pkm.head_dim;
        for x in &mut model.layers[layer].pkm.values[start..start + pkm.head_dim] {
            // Same absolute intervention on every coordinate without i16 saturation.
            *x = if *x > 0 { *x - 8192 } else { *x + 8192 };
        }
        let bytes = model.to_bytes();
        if Model::from_bytes(&bytes)? != model {
            return Err("planted model codec mismatch".into());
        }
        fs::write(dir.join(format!("{label}.bin")), &bytes)?;
        files.push(json!({"label":label,"slot":slot,"words":pkm.head_dim,"sha256":format!("{:x}",Sha256::digest(bytes))}));
    }
    Ok(
        json!({"parent_sha256":PARENT,"capture_sha256":pin,"layer":layer,"head":0,"synthetic_prefix":[0,18,42],
        "weights_q15":head.weights_q15,"slots":head.slots,"selected_weight_q15":head.weights_q15[index],
        "absolute_delta_per_coordinate":8192,"checkpoints":files}),
    )
}
