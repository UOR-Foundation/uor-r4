//! Detached check of real ordinary and physical self-fed traces. Uses exact JSON
//! integers, including Q48 masses, and hashes each ordinary u16 causal history.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::{BufRead, BufReader},
};
type R<T> = Result<T, Box<dyn std::error::Error>>;
const BLIND: &str = "a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6";
type Key = (String, u64, String);
fn need(ok: bool, reason: &str) -> R<()> {
    if ok {
        Ok(())
    } else {
        Err(reason.into())
    }
}
fn field<'a>(v: &'a Value, name: &str) -> R<&'a Value> {
    v.get(name).ok_or_else(|| format!("missing {name}").into())
}
fn number(v: &Value) -> R<u16> {
    Ok(u16::try_from(
        v.as_u64().ok_or("expected original token ID")?,
    )?)
}
fn lines(path: &str) -> R<Vec<Value>> {
    BufReader::new(fs::File::open(path)?)
        .lines()
        .map(|s| Ok(serde_json::from_str(&s?)?))
        .collect()
}
fn keyed(rows: Vec<Value>) -> R<BTreeMap<Key, Value>> {
    let mut map = BTreeMap::new();
    for r in rows {
        let k = (
            r["id"].as_str().ok_or("missing id")?.into(),
            r["seed"].as_u64().ok_or("missing seed")?,
            r["arm"].as_str().ok_or("missing arm")?.into(),
        );
        need(map.insert(k, r).is_none(), "duplicated case and arm")?;
    }
    Ok(map)
}
fn same(a: &Value, an: &str, b: &Value, bn: &str) -> R<()> {
    need(
        field(a, an)? == field(b, bn)?,
        &format!("{an} disagrees with {bn}"),
    )
}
fn compare(device: &Value, envelope: &Value) -> R<usize> {
    let obs = field(envelope, "ordinary")?;
    let meta = field(obs, "p4_source_writer")?;
    need(
        device["schema"] == "uor-r4.4418-source-writer-cold/1",
        "wrong physical schema",
    )?;
    same(device, "bundle_sha256", meta, "sha256")?;
    same(device, "prefix_ids", obs, "prompt_ids")?;
    same(device, "emitted", obs, "generated_ids")?;
    same(device, "route", meta, "route")?;
    for k in ["best_score", "best_index", "top_ties"] {
        same(&device["election"], k, &meta["election"], k)?;
    }
    let ordinary = field(obs, "p4_steps")?
        .as_array()
        .ok_or("bad ordinary steps")?;
    let physical = field(device, "steps")?
        .as_array()
        .ok_or("bad physical steps")?;
    let emitted = device["emitted"].as_array().ok_or("missing emission")?;
    need(
        !emitted.is_empty()
            && emitted.len() <= 32
            && physical.len() == emitted.len()
            && ordinary.len() == emitted.len(),
        "step count differs",
    )?;
    let mut history: Vec<u16> = obs["prompt_ids"]
        .as_array()
        .ok_or("missing prefix")?
        .iter()
        .map(number)
        .collect::<R<_>>()?;
    let bounds = device["user_bounds"]
        .as_array()
        .ok_or("missing user bounds")?;
    need(
        bounds.len() == 2
            && number(&bounds[0])? < number(&bounds[1])?
            && usize::from(number(&bounds[1])?) <= history.len(),
        "invalid source interval",
    )?;
    let route = &device["route"];
    if route["kind"] == "source" {
        let p = usize::from(number(&route["address"]["position"])?);
        let start = usize::from(number(&bounds[0])?);
        let end = usize::from(number(&bounds[1])?);
        let id = number(&route["address"]["token_id"])?;
        need(
            (start..end).contains(&p)
                && history[p] == id
                && history[start..p].iter().filter(|&&t| t == id).count()
                    == usize::from(number(&route["address"]["same_id_ordinal"])?),
            "incorrect original source address",
        )?;
    }
    for (i, (d, o)) in physical.iter().zip(ordinary).enumerate() {
        let verify = || -> R<()> {
            let sw = field(o, "source_writer")?;
            let w = field(d, "writer")?;
            let lex = field(o, "lexical")?;
            let last = *history.last().ok_or("empty causal history")?;
            let mut sha = Sha256::new();
            for id in &history {
                sha.update(id.to_le_bytes());
            }
            need(
                d["offset"] == i
                    && d["prefix_sha256"] == hex::encode(sha.finalize())
                    && d["predecessor_id"] == last
                    && sw["input_tail_token_id"] == last
                    && sw["input_token_count"] == history.len(),
                "causal history differs",
            )?;
            same(d, "prefix_sha256", o, "prefix_sha256")?;
            same(d, "current_carry", sw, "current_carry_code")?;
            same(d, "effective_carry", sw, "effective_carry_code")?;
            same(device, "route", sw, "route")?;
            for key in ["token", "mass_q48", "top_ties"] {
                same(&d["prior"], key, &o["prior_winner"], key)?;
            }
            for key in ["token", "score_q48", "prior_q48", "top_ties", "addresses"] {
                same(w, key, lex, key)?;
            }
            same(w, "addresses", sw, "lexical_addresses")?;
            same(w, "token", o, "token")?;
            same(w, "score_q48", sw, "score_q48")?;
            need(
                w["token"] == emitted[i] && w["addresses"].as_array().is_some_and(|v| v.len() == 4),
                "emission or slots differ",
            )?;
            Ok(())
        };
        verify().map_err(|e| format!("offset {i}: {e}"))?;
        let token = number(&emitted[i])?;
        need(
            (1..4096).contains(&token) && (token != 1 || i + 1 == emitted.len()),
            "invalid committed token",
        )?;
        history.push(token);
    }
    let eos = history.last() == Some(&1);
    need(
        (eos && device["stop"] == "eos" && obs["stop"] == "eos")
            || (!eos
                && emitted.len() == 32
                && device["stop"] == "cap"
                && obs["stop"] == "max_tokens"),
        "stop condition differs",
    )?;
    Ok(emitted.len())
}
fn main() -> R<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [blind_path, gpu_path, ordinary_path] = args.as_slice() else {
        return Err("expected BLIND GPU ORDINARY".into());
    };
    need(
        hex::encode(Sha256::digest(fs::read(blind_path)?)) == BLIND,
        "wrong literal packet",
    )?;
    let blind: BTreeMap<_, _> = lines(blind_path)?
        .into_iter()
        .map(|v| {
            Ok((
                v["id"].as_str().ok_or("missing blind ID")?.to_owned(),
                v["messages"].clone(),
            ))
        })
        .collect::<R<_>>()?;
    need(blind.len() == 16, "bad sample size")?;
    let d = keyed(lines(gpu_path)?)?;
    let o = keyed(lines(ordinary_path)?)?;
    let mut expected = BTreeSet::new();
    for id in blind.keys() {
        for (seed, arm) in [
            (441600, "frozen"),
            (441600, "masked"),
            (441600, "exposed"),
            (441601, "masked"),
            (441601, "exposed"),
        ] {
            expected.insert((id.clone(), seed, arm.to_owned()));
        }
    }
    need(
        d.keys().eq(expected.iter()) && o.keys().eq(expected.iter()),
        "scope differs from all 80 observations",
    )?;
    let mut steps = 0;
    for (key, row) in &o {
        need(
            row["messages"] == blind[&key.0],
            "ordinary messages differ from registered sample",
        )?;
        steps += compare(&d[key], row).map_err(|e| format!("{key:?}: {e}"))?;
    }
    println!(
        "{}",
        json!({"schema":"uor-r4.4418-ordinary-physical-parity/1","turns":80,
        "matched_steps":steps,"same_original_ids_and_stop":true,"source_routes_and_carries":true,
        "lexical_slots_and_q48_scores":true})
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example() -> (Value, Value) {
        let prefix = [0u16, 7, 7, 8];
        let route = json!({"kind":"source","address":{"position":2,"token_id":7,"same_id_ordinal":1},"source_carry_code":34});
        let election = json!({"best_score":2,"best_index":0,"top_ties":1});
        let prior = json!({"token":88,"mass_q48":60,"top_ties":1});
        let mut history = prefix.to_vec();
        let mut physical = Vec::new();
        let mut ordinary = Vec::new();
        for (offset, token) in [79, 1].into_iter().enumerate() {
            let hash = hex::encode(Sha256::digest(
                history
                    .iter()
                    .flat_map(|id| id.to_le_bytes())
                    .collect::<Vec<_>>(),
            ));
            let writer = json!({"token":token,"score_q48":2_000_000_000_000_001i64,"prior_q48":2,"top_ties":1,"addresses":[1,68,138,255]});
            physical.push(
                json!({"offset":offset,"prefix_sha256":hash,"predecessor_id":history.last(),
                "current_carry":2,"effective_carry":6,"prior":prior,"writer":writer}),
            );
            ordinary.push(json!({"token":token,"prefix_sha256":hash,"prior_winner":prior,"lexical":writer,
                "source_writer":{"input_tail_token_id":history.last(),"input_token_count":history.len(),
                "current_carry_code":2,"effective_carry_code":6,"score_q48":2_000_000_000_000_001i64,
                "route":route,"lexical_addresses":[1,68,138,255]}}));
            history.push(token);
        }
        let gpu = json!({"schema":"uor-r4.4418-source-writer-cold/1","prefix_ids":prefix,"emitted":[79,1],
            "user_bounds":[1,3],"route":route,"election":election,"steps":physical,"stop":"eos","bundle_sha256":"b"});
        let client = json!({"ordinary":{"prompt_ids":prefix,"generated_ids":[79,1],"stop":"eos","p4_steps":ordinary,
            "p4_source_writer":{"route":route,"sha256":"b","election":election}}});
        (gpu, client)
    }
    #[test]
    fn matches_through_eos_and_verifies_each_self_fed_prefix() {
        let (gpu, client) = example();
        assert_eq!(compare(&gpu, &client).unwrap(), 2);
        for field in [
            "predecessor_id",
            "current_carry",
            "effective_carry",
            "prefix_sha256",
        ] {
            let mut wrong = gpu.clone();
            wrong["steps"][1][field] = json!(0);
            assert!(compare(&wrong, &client).is_err(), "{field}");
        }
    }
    #[test]
    fn rejects_wrong_source_occurrence_and_one_score_unit() {
        let (gpu, client) = example();
        let mut wrong = gpu.clone();
        wrong["route"]["address"]["same_id_ordinal"] = json!(0);
        assert!(compare(&wrong, &client).is_err());
        wrong = gpu;
        wrong["steps"][0]["writer"]["score_q48"] = json!(2_000_000_000_000_000i64);
        assert!(compare(&wrong, &client).is_err());
    }
    #[test]
    fn rejects_false_early_cap_and_short_device_tape() {
        let (mut gpu, client) = example();
        gpu["stop"] = json!("cap");
        assert!(compare(&gpu, &client).is_err());
        gpu["stop"] = json!("eos");
        gpu["steps"].as_array_mut().unwrap().pop();
        assert!(compare(&gpu, &client).is_err());
    }
}
