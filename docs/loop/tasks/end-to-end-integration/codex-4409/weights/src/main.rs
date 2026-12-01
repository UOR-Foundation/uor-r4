//! Byte-level freeze contract for the sealed crossed-fact experiment.
#![forbid(unsafe_code)]
mod probe;
use serde::Serialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{error::Error, fs};
use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Model as Model;

const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Serialize)]
struct Changes {
    rows: usize,
    words: usize,
}

fn diff(a: &[i16], b: &[i16], row_width: usize) -> Result<Changes> {
    if a.len() != b.len() || row_width == 0 || a.len() % row_width != 0 {
        return Err("tensor shape mismatch".into());
    }
    let mut counts = Changes { rows: 0, words: 0 };
    for (a, b) in a.chunks_exact(row_width).zip(b.chunks_exact(row_width)) {
        let changed = a.iter().zip(b).filter(|(a, b)| a != b).count();
        counts.rows += usize::from(changed > 0);
        counts.words += changed;
    }
    Ok(counts)
}

fn audit(parent: &Model, mode: &str, payload: &[u8]) -> Result<serde_json::Value> {
    let actual = Model::from_bytes(payload)?;
    let mut permitted = parent.clone();
    if actual.cfg != parent.cfg || actual.layers.len() != parent.layers.len() {
        return Err("configuration changed".into());
    }
    let last = parent.layers.len() - 1;
    let old = &parent.layers[last].pkm;
    let new = &actual.layers[last].pkm;
    let ka = diff(&old.key_a, &new.key_a, old.key_dim)?;
    let kb = diff(&old.key_b, &new.key_b, old.key_dim)?;
    let values = diff(&old.values, &new.values, old.head_dim)?;
    let coarse = diff(
        &parent.coarse_centroids,
        &actual.coarse_centroids,
        parent.cfg.dim,
    )?;
    let fine = diff(&parent.readout_emb, &actual.readout_emb, parent.cfg.dim)?;
    match mode {
        "pkm" if ka.words + kb.words > 0 && values.words > 0 => {
            let copy = &mut permitted.layers[last].pkm;
            copy.key_a.clone_from(&new.key_a);
            copy.key_b.clone_from(&new.key_b);
            copy.values.clone_from(&new.values);
        }
        "head" if coarse.words + fine.words > 0 => {
            permitted
                .coarse_centroids
                .clone_from(&actual.coarse_centroids);
            permitted.readout_emb.clone_from(&actual.readout_emb);
        }
        "frozen" => {}
        "pkm" | "head" => return Err("required trainable blocks have no effective change".into()),
        _ => return Err("unknown arm".into()),
    }
    if permitted != actual || permitted.to_bytes() != payload {
        return Err("bytes differ outside the permitted parameter arrays or their checksum".into());
    }
    Ok(
        json!({"arm":mode,"bytes":payload.len(),"sha256":format!("{:x}",Sha256::digest(payload)),
        "parent_sha256":PARENT,"last_layer":last,"key_a":ka,"key_b":kb,"values":values,
        "coarse":coarse,"fine":fine,"only_authorized_bytes_changed":true}),
    )
}

fn change(x: &mut i16) {
    *x = if *x == 32767 { 32766 } else { *x + 1 };
}

fn controls(parent: &Model) -> Result<serde_json::Value> {
    let last = parent.layers.len() - 1;
    let mut child = parent.clone();
    let mut tests = Vec::new();
    let mut check = |name, arm, m: &Model, allow| -> Result<()> {
        if audit(parent, arm, &m.to_bytes()).is_ok() != allow {
            return Err(format!("mask control failed: {name}").into());
        }
        tests.push(name);
        Ok(())
    };
    check("unchanged_frozen", "frozen", &child, true)?;
    check("unchanged_pkm", "pkm", &child, false)?;
    change(&mut child.layers[last].pkm.values[0]);
    check("only_values", "pkm", &child, false)?;
    change(&mut child.layers[last].pkm.key_b[0]);
    check("key_and_value", "pkm", &child, true)?;
    check("pkm_as_head", "head", &child, false)?;
    check("pkm_as_frozen", "frozen", &child, false)?;
    change(&mut child.layers[last - 1].pkm.values[0]);
    check("earlier_layer_leak", "pkm", &child, false)?;
    child = parent.clone();
    change(&mut child.layers[last].pkm.key_a[0]);
    check("only_keys", "pkm", &child, false)?;
    child = parent.clone();
    change(&mut child.coarse_centroids[0]);
    change(&mut child.readout_emb[0]);
    check("coarse_and_fine", "head", &child, true)?;
    change(&mut child.layers[last].pkm.key_a[0]);
    change(&mut child.layers[last].pkm.values[0]);
    check("head_leak_in_pkm", "pkm", &child, false)?;
    check("pkm_leak_in_head", "head", &child, false)?;
    let mut broken = parent.to_bytes();
    *broken.last_mut().unwrap() ^= 1;
    if audit(parent, "frozen", &broken).is_ok() {
        return Err("corrupt checksum accepted".into());
    }
    tests.push("bad_checksum");
    Ok(json!({"parent_sha256":PARENT,"tests_passed":tests,"physical_model_steps":0}))
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, parent_path, rest @ ..] = args.as_slice() else {
        return Err("usage: weight-audit controls PARENT | frozen|head|pkm PARENT CHILD".into());
    };
    let input = fs::read(parent_path)?;
    if format!("{:x}", Sha256::digest(&input)) != PARENT {
        return Err("wrong sealed parent".into());
    }
    let parent = Model::from_bytes(&input)?;
    if parent.to_bytes() != input {
        return Err("lossless parent codec required".into());
    }
    let result = match (mode.as_str(), rest) {
        ("controls", []) => controls(&parent)?,
        ("plant", [capture, pin, out]) => probe::plant(&parent, capture, pin, out)?,
        ("frozen" | "head" | "pkm", [child]) => audit(&parent, mode, &fs::read(child)?)?,
        _ => return Err("invalid arm or arguments".into()),
    };
    println!("{}", serde_json::to_string_pretty(&result)?);
    Ok(())
}
