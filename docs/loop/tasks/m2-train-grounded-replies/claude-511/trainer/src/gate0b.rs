//! claude-458 Gate 0b (owner directive after Gate 0): novel-fact generalization of the merged
//! `KvRead`. A generated train split (Pool A fact values) and a held-out split (Pool B fact values
//! whose tokens never occur as Pool A fact tokens, checked here before any training), minibatch
//! fine-tuning from saved `f0` with the read's `o_gain` starting at a nonzero constant, an
//! inference-only ablation (`o_gain` zeroed in a copy of the trained file), and held-out scoring
//! through the client's own operator, self-fed, greedy.

use crate::gate0::{
    check_train_matches_client, encode_prompt, encode_training, fact_positions, gpu_replay, load_tokenizer, reads_json,
    reply, Conv, Reply,
};
use crate::{flag_val, has_flag, opt_flag, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Instant;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_native_vector::butterfly_session_rows::{surprisal_table, SessionRowsConfig};
use uor_r4_tokenizer::ByteBpeTokenizer;

#[derive(serde::Deserialize)]
struct Pool {
    #[serde(rename = "A")]
    a: Vec<String>,
    #[serde(rename = "B")]
    b: Vec<String>,
}

#[derive(serde::Deserialize)]
pub(crate) struct Tpl {
    pub(crate) id: String,
    #[serde(default)]
    pub(crate) pool: String,
    pub(crate) passage: String,
    pub(crate) q1: String,
    pub(crate) a1: String,
    pub(crate) q2: String,
    pub(crate) a2: String,
}

#[derive(serde::Deserialize)]
struct Templates {
    names: Vec<String>,
    pools: BTreeMap<String, Pool>,
    templates: Vec<Tpl>,
}

/// One generated conversation (one version of one passage).
#[derive(serde::Serialize, serde::Deserialize, Clone)]
pub struct Row {
    pub id: String,
    pub split: String,
    pub version: String,
    pub template: String,
    pub value: String,
    pub user1: String,
    pub fact: String,
    pub q2: String,
    pub partner: String,
}

pub(crate) fn fill(s: &str, name: &str, value: &str) -> String {
    s.replace("{N}", name).replace("{V}", value)
}

/// Token ids of `text` (encoded with its leading space, as a reply or user content is) whose
/// bytes overlap the first occurrence of `value`.
pub(crate) fn value_tokens(tok: &ByteBpeTokenizer, text: &str, value: &str) -> Res<Vec<u32>> {
    let start = text.find(value).ok_or_else(|| format!("`{value}` not in `{text}`"))?;
    let (lo, hi) = (start + 1, start + 1 + value.len());
    let ids = tok.encode(&format!(" {text}"));
    if tok.decode_bytes(&ids) != format!(" {text}").into_bytes() {
        return Err(format!("`{text}` does not round-trip through the tokenizer"));
    }
    let mut out = Vec::new();
    let mut at = 0usize;
    for id in ids {
        let n = tok.decode_bytes(&[id]).len();
        if at < hi && at + n > lo {
            out.push(id);
        }
        at += n;
    }
    Ok(out)
}

/// `gate0b-data`: generate the train (A) and held-out (B) conversations and verify, before any
/// training, that no Pool B fact token is a Pool A fact token. Fails closed otherwise.
pub fn cmd_gate0b_data(args: &[String]) -> Res<()> {
    let tpath = PathBuf::from(flag_val(args, "--templates")?);
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let n_train: usize = opt_flag(args, "--train-per-template").and_then(|s| s.parse().ok()).unwrap_or(16);
    let n_eval: usize = opt_flag(args, "--eval-per-template").and_then(|s| s.parse().ok()).unwrap_or(2);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let t: Templates = serde_json::from_slice(&fs::read(&tpath).map_err(|e| format!("read {}: {e}", tpath.display()))?)
        .map_err(|e| format!("templates: {e}"))?;
    if has_flag(args, "--explain") {
        for (name, pool) in &t.pools {
            for (split, vals) in [("A", &pool.a), ("B", &pool.b)] {
                for v in vals {
                    let ids = value_tokens(&tok, &format!("is {v}."), v)?;
                    let pieces: Vec<String> = ids.iter().map(|&id| tok.decode(&[id])).collect();
                    println!("{name} {split} {v}: {pieces:?}");
                }
            }
        }
        return Ok(());
    }
    let rows = generate(&t, &tok, n_train, n_eval)?;
    let check = overlap_check(&tok, &rows)?;
    if check["fact_token_intersection"].as_u64() != Some(0) {
        return Err(format!("Pool A and Pool B fact tokens overlap: {check}"));
    }
    let n_a = rows.iter().filter(|r| r.split == "A").count();
    let n_b = rows.iter().filter(|r| r.split == "B").count();
    let doc = json!({
        "unit": "claude-458", "what": "gate0b-data",
        "templates_sha256": sha256_hex(&fs::read(&tpath).map_err(|e| e.to_string())?),
        "train_passages": n_a / 2, "eval_passages": n_b / 2, "overlap": check, "rows": rows,
    });
    fs::write(&out, serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!("[gate0b-data] train passages={} eval passages={} overlap={check}", n_a / 2, n_b / 2);
    Ok(())
}

fn generate(t: &Templates, tok: &ByteBpeTokenizer, n_train: usize, n_eval: usize) -> Res<Vec<Row>> {
    // Every Pool B fact token, over every template of its pool.
    let mut b_tokens = BTreeSet::new();
    for tpl in &t.templates {
        let pool = t.pools.get(&tpl.pool).ok_or_else(|| format!("{}: unknown pool {}", tpl.id, tpl.pool))?;
        for v in &pool.b {
            b_tokens.extend(value_tokens(tok, &fill(&tpl.a1, "X", v), v)?);
        }
    }
    // Pool A keeps only values none of whose tokens (in any template of the pool) is a B token.
    let mut a_kept: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for (name, pool) in &t.pools {
        let mut kept = Vec::new();
        let mut dropped: Vec<String> = Vec::new();
        for v in &pool.a {
            let mut clash = false;
            for tpl in t.templates.iter().filter(|x| &x.pool == name) {
                if value_tokens(tok, &fill(&tpl.a1, "X", v), v)?.iter().any(|id| b_tokens.contains(id)) {
                    clash = true;
                }
            }
            if pool.b.contains(v) {
                return Err(format!("{v} is in both pools of {name}"));
            }
            if !clash {
                kept.push(v.clone());
            } else {
                dropped.push(v.clone());
            }
        }
        if kept.len() < 3 {
            return Err(format!("pool {name}: only {} Pool A values survive the overlap filter; dropped {dropped:?}", kept.len()));
        }
        a_kept.insert(name.clone(), kept);
    }
    let names = &t.names;
    let mut rows = Vec::new();
    let mut within_pool: BTreeMap<String, usize> = BTreeMap::new();
    for (ti, tpl) in t.templates.iter().enumerate() {
        let k = *within_pool.entry(tpl.pool.clone()).and_modify(|c| *c += 1).or_insert(0);
        let a = &a_kept[&tpl.pool];
        let b = &t.pools[&tpl.pool].b;
        for i in 0..n_train {
            let l = a.len();
            let orig = &a[i % l];
            let edit = &a[(i + 1 + (i / l) % (l - 1)) % l];
            if orig == edit {
                return Err(format!("{}: train pair {i} does not switch", tpl.id));
            }
            let name = &names[(ti * 7 + i) % names.len()];
            push_pair(&mut rows, tpl, "A", &format!("A-{}-{i:02}", tpl.id), name, orig, edit)?;
        }
        for j in 0..n_eval {
            let (oi, ei) = (k * 2 * n_eval + 2 * j, k * 2 * n_eval + 2 * j + 1);
            if ei >= b.len() {
                return Err(format!("pool {}: too few Pool B values for {} templates", tpl.pool, k + 1));
            }
            let name = &names[(ti * 3 + j + 5) % names.len()];
            push_pair(&mut rows, tpl, "B", &format!("B-{}-{j:02}", tpl.id), name, &b[oi], &b[ei])?;
        }
    }
    Ok(rows)
}

pub(crate) fn push_pair(rows: &mut Vec<Row>, tpl: &Tpl, split: &str, id: &str, name: &str, orig: &str, edit: &str) -> Res<()> {
    for (version, v) in [("orig", orig), ("edit", edit)] {
        let passage = fill(&tpl.passage, name, v);
        let user1 = format!("{passage} {}", fill(&tpl.q1, name, v));
        let fact = fill(&tpl.a1, name, v);
        // The value's first occurrence must be its slot, in the passage and in the reply.
        let slot = |s: &str| fill(s.split("{V}").next().unwrap_or(""), name, v).len();
        if user1.find(v) != Some(slot(&tpl.passage)) || fact.find(v) != Some(slot(&tpl.a1)) {
            return Err(format!("{id} {version}: `{v}` occurs before its slot"));
        }
        rows.push(Row {
            id: id.to_owned(),
            split: split.to_owned(),
            version: version.to_owned(),
            template: tpl.id.clone(),
            value: v.to_owned(),
            user1,
            fact,
            q2: fill(&tpl.q2, name, v),
            partner: fill(&tpl.a2, name, v),
        });
    }
    Ok(())
}

/// The programmatic check on the generated rows themselves: fact-value tokens of every A reply
/// against those of every B reply; also (stronger, reported) B fact tokens anywhere in an A reply.
pub(crate) fn overlap_check(tok: &ByteBpeTokenizer, rows: &[Row]) -> Res<Value> {
    let (mut a_fact, mut b_fact, mut a_any) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for r in rows {
        let toks = value_tokens(tok, &r.fact, &r.value)?;
        if r.split == "A" {
            a_fact.extend(toks);
            a_any.extend(tok.encode(&format!(" {}", r.fact)));
            a_any.extend(tok.encode(&format!(" {}", r.partner)));
        } else {
            b_fact.extend(toks);
        }
    }
    let inter: Vec<u32> = a_fact.intersection(&b_fact).copied().collect();
    let in_any: Vec<String> = b_fact.intersection(&a_any).map(|&id| tok.decode(&[id])).collect();
    Ok(json!({
        "a_fact_tokens": a_fact.len(), "b_fact_tokens": b_fact.len(),
        "fact_token_intersection": inter.len(),
        "b_fact_tokens_in_any_a_reply": in_any.len(), "b_fact_tokens_in_any_a_reply_list": in_any,
    }))
}

/// The generated rows of one split as conversations (the true fact is what every arm is taught).
pub(crate) fn load_split(path: &Path, split: &str) -> Res<(Vec<Row>, Vec<Conv>, String)> {
    let bytes = fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let v: Value = serde_json::from_slice(&bytes).map_err(|e| format!("data: {e}"))?;
    // Gate 0b/0c files record a zero Pool A/B fact-token overlap; claude-461 held-out files
    // (`gate0d-data`) record a zero overlap by word with the Gate 0c pools.
    if v["overlap"]["fact_token_intersection"].as_u64() != Some(0)
        && v["overlap"]["held_out_word_intersection"].as_u64() != Some(0)
    {
        return Err("the data file does not record a zero held-out overlap".to_owned());
    }
    let rows: Vec<Row> = serde_json::from_value(v["rows"].clone()).map_err(|e| format!("rows: {e}"))?;
    let rows: Vec<Row> = rows.into_iter().filter(|r| r.split == split).collect();
    if rows.is_empty() || rows.len() % 2 != 0 {
        return Err(format!("split {split}: {} rows", rows.len()));
    }
    let convs = rows
        .iter()
        .map(|r| Conv {
            id: r.id.clone(),
            version: if r.version == "orig" { "orig" } else { "edit" },
            user1: r.user1.clone(),
            fact: r.fact.clone(),
            trained_fact: r.fact.clone(),
            q2: r.q2.clone(),
            partner: r.partner.clone(),
            fact_words: r.value.clone(),
        })
        .collect();
    Ok((rows, convs, sha256_hex(&bytes)))
}

/// `gate0b-ablate`: the trained `kv` file with every `o_gain` entry set to zero, nothing else changed.
/// `gate0b-freeze-check` (claude-471): compare a trained file with its read-less base, slice by
/// slice, and report per group whether any weight moved. With `--freeze-below L` it fails unless the
/// embeddings and layers `0..L` are byte-identical to the base and some other trunk-or-head slice moved.
pub fn cmd_gate0b_freeze_check(args: &[String]) -> Res<()> {
    use crate::cuda_backend::{FlatV4AdamWBuffers, V4SliceGroup};
    use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState;
    let base_bytes = fs::read(flag_val(args, "--base")?).map_err(|e| format!("read --base: {e}"))?;
    let ckpt_bytes = fs::read(flag_val(args, "--ckpt")?).map_err(|e| format!("read --ckpt: {e}"))?;
    let below: usize = flag_val(args, "--freeze-below")?.parse().map_err(|_| "--freeze-below: not a number".to_owned())?;
    let out =PathBuf::from(flag_val(args, "--out")?);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let base = ButterflyV4Model::from_bytes(&base_bytes).map_err(|e| e.to_string())?;
    let ckpt = ButterflyV4Model::from_bytes(&ckpt_bytes).map_err(|e| e.to_string())?;
    if base.kv.is_some() || base.cfg != ckpt.cfg {
        return Err("the base must be the read-less file the checkpoint was trained from".to_owned());
    }
    if below == 0 || below >= base.cfg.layers {
        return Err(format!("--freeze-below {below} must be at least 1 and below the layer count {}", base.cfg.layers));
    }
    // The token-to-slot tables and the carry band belong to the frozen embeddings and trunk: they must match.
    let tables_equal = base.vocab_perm == ckpt.vocab_perm && base.vocab_inv == ckpt.vocab_inv && base.carry_band_code == ckpt.carry_band_code;
    let fb = FlatV4AdamWBuffers::pack(&base, &ButterflyV4AdamState::zeros_for(&base));
    let fc = FlatV4AdamWBuffers::pack(&ckpt, &ButterflyV4AdamState::zeros_for(&ckpt));
    // Every non-read slice sits at the same offset in both files: the read is appended last.
    let n_trunk = fc.slices.group.iter().filter(|g| **g != V4SliceGroup::Read).count();
    if fb.slices.offsets.len() != n_trunk || fb.slices.offsets[..] != fc.slices.offsets[..n_trunk] {
        return Err("the base and checkpoint slice layouts differ outside the read".to_owned());
    }
    let mask = fc.slices.freeze_below_mask(below);
    let name = |g: V4SliceGroup| match g {
        V4SliceGroup::Embeddings => "embeddings".to_owned(),
        V4SliceGroup::Head => "head".to_owned(),
        V4SliceGroup::Layer(i) => format!("layer{i}"),
        V4SliceGroup::Read => "read".to_owned(),
    };
    let mut groups: BTreeMap<String, (usize, usize, u64, u64)> = BTreeMap::new();
    let (mut frozen_moved, mut free_moved) = (0usize, 0usize);
    for i in 0..n_trunk {
        let r = fc.slices.offsets[i] as usize..(fc.slices.offsets[i] + fc.slices.lens[i]) as usize;
        let diff = fc.weights[r.clone()].iter().zip(&fb.weights[r]).filter(|(a, b)| a != b).count() as u64;
        let e = groups.entry(name(fc.slices.group[i])).or_default();
        e.0 += 1;
        e.1 += usize::from(diff > 0);
        e.2 += fc.slices.lens[i];
        e.3 += diff;
        if mask[i] {
            frozen_moved += usize::from(diff > 0);
        } else {
            free_moved += usize::from(diff > 0);
        }
    }
    let by_group: Vec<Value> = groups
        .iter()
        .map(|(g, (n, moved, params, changed))| {
            json!({"group": g, "slices": n, "slices_moved": moved, "params": params, "params_changed": changed})
        })
        .collect();
    // Every unfrozen group outside the read (the head and layers `below..`) must have moved somewhere.
    let unfrozen_groups_still: Vec<String> = groups
        .iter()
        .filter(|(g, e)| {
            let unfrozen = g.as_str() == "head"
                || g.strip_prefix("layer").and_then(|i| i.parse::<usize>().ok()).is_some_and(|i| i >= below);
            unfrozen && e.1 == 0
        })
        .map(|(g, _)| g.clone())
        .collect();
    let pass = frozen_moved == 0 && free_moved > 0 && tables_equal && unfrozen_groups_still.is_empty();
    let report = json!({
        "what": "gate0b-freeze-check", "freeze_below": below, "base_sha256": sha256_hex(&base_bytes),
        "ckpt_sha256": sha256_hex(&ckpt_bytes), "frozen_slices": mask[..n_trunk].iter().filter(|&&f| f).count(),
        "frozen_slices_moved": frozen_moved, "unfrozen_trunk_or_head_slices_moved": free_moved,
        "vocab_and_carry_tables_equal": tables_equal, "unfrozen_groups_that_did_not_move": unfrozen_groups_still,
        "lookback_emb_equal": base.lookback_emb == ckpt.lookback_emb,
        "by_group": by_group, "pass": pass,
    });
    fs::write(&out, serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!("[gate0b-freeze-check] frozen_slices_moved={frozen_moved} unfrozen_moved={free_moved} pass={pass}");
    if pass {
        Ok(())
    } else {
        Err("frozen slices moved, or nothing else did".to_owned())
    }
}

pub fn cmd_gate0b_ablate(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    // `--target o_gain` (claude-458: the whole read off) or `copy` (claude-459: the pointer's gate
    // `w` and `b` zeroed, so `g = 0` at every step and the head is the read-fed head alone).
    let target = opt_flag(args, "--target").unwrap_or_else(|| "o_gain".to_owned());
    let bytes = fs::read(&ckpt).map_err(|e| format!("read {}: {e}", ckpt.display()))?;
    let mut model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let kv = model.kv.as_mut().ok_or("the checkpoint has no read to ablate")?;
    let before = match target.as_str() {
        "o_gain" => {
            let n = kv.o_gain_q12.iter().filter(|&&g| g != 0).count();
            kv.o_gain_q12.iter_mut().for_each(|g| *g = 0);
            n
        }
        "copy" => {
            let gate = kv.copy.as_mut().ok_or("the checkpoint has no copy pointer to ablate")?;
            let n = gate.w.iter().chain(&gate.b_q14).filter(|&&g| g != 0).count();
            gate.w.iter_mut().chain(gate.b_q14.iter_mut()).for_each(|g| *g = 0);
            // Every read head's gate (claude-474).
            let mut n = n;
            for x in &mut gate.extra {
                n += x.w.iter().chain(&x.b_q14).filter(|&&g| g != 0).count();
                x.w.iter_mut().chain(x.b_q14.iter_mut()).for_each(|g| *g = 0);
            }
            n
        }
        other => return Err(format!("--target: expected o_gain or copy, got {other}")),
    };
    let ab = model.to_bytes();
    if ab.len() != bytes.len() {
        return Err("ablation changed the file length".to_owned());
    }
    let changed = ab.iter().zip(&bytes).filter(|(x, y)| x != y).count();
    fs::write(&out, &ab).map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0b-ablate] target={target} from={} to={} nonzero before={before} bytes changed={changed}",
        sha256_hex(&bytes),
        sha256_hex(&ab)
    );
    Ok(())
}

/// `gate0b-replay`: the held-out split self-fed, greedy, through the prepared CPU path (the
/// client's operator); `--gpu` checks every choice on CUDA.
pub fn cmd_gate0b_replay(args: &[String]) -> Res<()> {
    let ckpt = PathBuf::from(flag_val(args, "--ckpt")?);
    let data = PathBuf::from(flag_val(args, "--data")?);
    let split = opt_flag(args, "--split").unwrap_or_else(|| "B".to_owned());
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let out = PathBuf::from(flag_val(args, "--out")?);
    let cap: usize = opt_flag(args, "--cap").and_then(|s| s.parse().ok()).unwrap_or(48);
    let unit = opt_flag(args, "--unit").unwrap_or_else(|| "claude-458".to_owned());
    // `--limit N`: the first N conversations of the split (whole pairs), e.g. a Pool A sample.
    let limit: Option<usize> = opt_flag(args, "--limit").and_then(|s| s.parse().ok());
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let bytes = fs::read(&ckpt).map_err(|e| format!("read {}: {e}", ckpt.display()))?;
    let ckpt_sha = sha256_hex(&bytes);
    let model = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    let prepared = ButterflyV4Prepared::from_model(&model).map_err(|e| e.to_string())?;
    let (mut rows, mut convs, data_sha) = load_split(&data, &split)?;
    if let Some(n) = limit {
        if n == 0 || n % 2 != 0 {
            return Err(format!("--limit {n}: expected a positive even count"));
        }
        rows.truncate(n);
        convs.truncate(n);
    }

    let t0 = Instant::now();
    let (mut steps, mut dec_tokens, mut dec_ns) = (0usize, 0usize, 0u128);
    let mut results = Vec::new();
    let mut seqs: Vec<Reply> = Vec::new();
    let (mut fact_hits, mut partner_hits, mut eos, mut value_copied) = (0usize, 0usize, 0usize, 0usize);
    let (mut tf_g, mut tf_mass, mut tf_hit, mut tf_n) = (0i64, 0i64, 0usize, 0i64);
    for (ci, c) in convs.iter().enumerate() {
        let (p1, u1) = encode_prompt(&tok, &[("user", c.user1.as_str())])?;
        let (doc, mask) = encode_training(&tok, c)?;
        check_train_matches_client(&tok, c, &doc, &mask)?;
        let fp1 = fact_positions(&tok, &p1, &u1, &c.user1, &c.fact_words)?;
        // FIT round 1: the teacher-forced fact step, the expected reply fed up to the first step
        // where the pair's expected replies differ, so every turn gives a gate and mass reading.
        let tf = {
            let ids = |s: &str| tok.encode(&format!(" {s}"));
            let (want, other) = (ids(&c.fact), ids(&convs[ci ^ 1].fact));
            let k = (0..want.len().min(other.len())).find(|&j| want[j] != other[j]).ok_or("expected facts do not diverge")?;
            let (g, mass, chose) = forced_fact_step(&prepared, &p1, &want[..k], &fp1)?;
            (tf_g, tf_mass, tf_n) = (tf_g + i64::from(g), tf_mass + i64::from(mass), tf_n + 1);
            tf_hit += usize::from(u32::from(chose) == want[k]);
            json!({"step": k, "g": g, "fact_mass_q15": mass, "chose": tok.decode(&[u32::from(chose)]), "expected": tok.decode(&[want[k]])})
        };
        let r1 = reply(&prepared, &tok, p1, cap)?;
        let turns2 = [("user", c.user1.as_str()), ("assistant", r1.text.as_str()), ("user", c.q2.as_str())];
        let (p2, _) = encode_prompt(&tok, &turns2)?;
        let r2 = reply(&prepared, &tok, p2, cap)?;
        steps += r1.steps + r2.steps;
        dec_tokens += r1.emitted.len() + r2.emitted.len();
        dec_ns += r1.decode_ns + r2.decode_ns;
        let h1 = r1.stop == "eos" && r1.text == c.fact;
        let h2 = r2.stop == "eos" && r2.text == c.partner;
        fact_hits += usize::from(h1);
        partner_hits += usize::from(h2);
        // claude-461 diagnostic (not the grader): the fact reply contains this version's value
        // and not the pair mate's, whatever the frame around it.
        let copied = value_copied_in(&r1.text, &c.fact_words, &convs[ci ^ 1].fact_words);
        value_copied += usize::from(copied);
        eos += usize::from(r1.stop == "eos") + usize::from(r2.stop == "eos");
        results.push(json!({
            "id": c.id, "version": c.version,
            "user1": c.user1, "fact_expected": c.fact, "fact_reply": r1.text, "fact_stop": r1.stop, "fact_hit": h1,
            "value_copied": copied,
            "q2": c.q2, "partner_expected": c.partner, "partner_reply": r2.text, "partner_stop": r2.stop, "partner_hit": h2,
            "fact_positions": fp1,
            "fact_reads": reads_json(&r1, &tok, &fp1),
            "fact_ids": r1.emitted, "partner_ids": r2.emitted, "forced_fact_step": tf,
        }));
        seqs.push(r1);
        seqs.push(r2);
    }
    // Pairs: both versions of a passage exact; the diverging step of the expected facts.
    let mut pairs_fact = 0usize;
    let mut pairs_partner = 0usize;
    let mut diverge = Vec::new();
    // claude-459: the copy gate at the fact step (the first step where the expected facts of a
    // pair differ) against every other reply step (frame steps), and the read's fact mass there.
    let (mut g_fact, mut n_fact, mut g_frame, mut n_frame) = (0i64, 0i64, 0i64, 0i64);
    let (mut mass_sum, mut mass_n) = (0i64, 0i64);
    let mut on_path_steps = 0i64;
    for (i, pair) in convs.chunks(2).enumerate() {
        let (o, e) = (&results[2 * i], &results[2 * i + 1]);
        if rows[2 * i].id != rows[2 * i + 1].id || rows[2 * i].version != "orig" {
            return Err(format!("rows are not orig/edit pairs at {}", rows[2 * i].id));
        }
        pairs_fact += usize::from(o["fact_hit"] == true && e["fact_hit"] == true);
        pairs_partner += usize::from(
            o["partner_hit"] == true && e["partner_hit"] == true && o["partner_reply"] == e["partner_reply"],
        );
        let ids = |s: &str| tok.encode(&format!(" {s}"));
        let (xo, xe) = (ids(&pair[0].fact), ids(&pair[1].fact));
        let k = (0..xo.len().min(xe.len())).find(|&j| xo[j] != xe[j]).ok_or("expected facts do not diverge")?;
        for (v, (res, want)) in [(o, &xo), (e, &xe)].into_iter().enumerate() {
            let rd = &res["fact_reads"][k];
            let r = &seqs[2 * (2 * i + v)];
            let first = r.prompt.len() - 1;
            // FIT round 1: the fact step counts only on turns that reached it on the expected
            // path (the emitted reply equals the expected one up to step k and goes past it).
            let on_path = r.emitted.len() > k && r.emitted[..k].iter().zip(&want[..k]).all(|(&a, &b)| u32::from(a) == b);
            on_path_steps += i64::from(on_path);
            for (j, &g) in r.gates.iter().enumerate().skip(first).take(r.emitted.len()) {
                if j == first + k && !on_path {
                    continue;
                }
                if j == first + k {
                    (g_fact, n_fact) = (g_fact + i64::from(g), n_fact + 1);
                } else {
                    (g_frame, n_frame) = (g_frame + i64::from(g), n_frame + 1);
                }
            }
            let r2 = &seqs[2 * (2 * i + v) + 1];
            for &g in r2.gates.iter().skip(r2.prompt.len() - 1).take(r2.emitted.len()) {
                (g_frame, n_frame) = (g_frame + i64::from(g), n_frame + 1);
            }
            if let Some(m) = rd["fact_mass_q15"].as_i64().filter(|_| on_path) {
                (mass_sum, mass_n) = (mass_sum + m, mass_n + 1);
            }
            diverge.push(json!({
                "conv": format!("{}-{}", pair[v].id, pair[v].version),
                "step": k, "expected": tok.decode(&[want[k]]),
                "chose": rd["chose"], "matches_expected": r.greedy.get(r.prompt.len() - 1 + k).map(|&g| u32::from(g) == want[k]),
                "fact_mass_q15": rd["fact_mass_q15"], "picks": rd["picks"], "on_expected_path": on_path,
            }));
        }
    }
    let secs_ms = t0.elapsed().as_millis().max(1);
    let mut canon = Vec::new();
    for r in &seqs {
        canon.push(json!([r.prompt, r.emitted, r.stop, r.greedy, r.reads]));
    }
    let digest = sha256_hex(serde_json::to_string(&canon).map_err(|e| e.to_string())?.as_bytes());
    let gpu_json = if has_flag(args, "--gpu") { gpu_replay(&model, &seqs)? } else { Value::Null };
    let o_gain = model.kv.as_ref().map(|k| {
        let nz = k.o_gain_q12.iter().filter(|&&g| g != 0).count();
        let max = k.o_gain_q12.iter().map(|&g| i32::from(g).abs()).max().unwrap_or(0);
        let mean_abs = k.o_gain_q12.iter().map(|&g| i64::from(g).abs()).sum::<i64>() / k.o_gain_q12.len().max(1) as i64;
        json!({"nonzero": nz, "max_abs_q12": max, "mean_abs_q12": mean_abs, "dim": k.o_gain_q12.len()})
    });
    let copy = model.kv.as_ref().and_then(|k| k.copy.as_ref()).map(|c| {
        let nz = c.w.iter().filter(|&&w| w != 0).count();
        let max = c.w.iter().map(|&w| i32::from(w).abs()).max().unwrap_or(0);
        json!({"w_nonzero": nz, "w_max_abs": max, "b_q14": c.b_q14, "dim": c.w.len(), "advance": c.advance, "heads": c.heads(), "extra_b_q14": c.extra.iter().map(|x| x.b_q14[0]).collect::<Vec<i16>>()})
    });
    let mean = |s: i64, n: i64| if n == 0 { Value::Null } else { json!(s / n) };
    let gates = json!({
        "fact_step_mean_g": mean(g_fact, n_fact), "fact_steps": n_fact,
        "frame_step_mean_g": mean(g_frame, n_frame), "frame_steps": n_frame,
        "fact_steps_on_expected_path": on_path_steps, "fact_turns_scored": 2 * (convs.len() / 2),
    });
    let forced = json!({
        "turns": tf_n, "mean_g": mean(tf_g, tf_n), "mean_fact_mass_q15": mean(tf_mass, tf_n), "argmax_is_expected": tf_hit,
    });
    let n = convs.len();
    let report = json!({
        "unit": unit, "what": "gate0b-replay", "split": split, "limit": limit, "data_sha256": data_sha,
        "checkpoint_sha256": ckpt_sha, "has_read": model.kv.is_some(), "o_gain": o_gain, "cap": cap,
        "copy_pointer": copy, "copy_gate": gates, "forced_fact_step": forced,
        "fact_mass_q15_mean_at_fact_step": mean(mass_sum, mass_n), "fact_mass_steps": mass_n,
        "fact_hits": fact_hits, "fact_turns": n, "value_copied": value_copied, "fact_pairs_both_exact": pairs_fact, "pairs": n / 2,
        "partner_hits": partner_hits, "partner_pairs_identical_exact": pairs_partner, "eos_count": eos,
        "cpu_steps": steps, "cpu_ms": secs_ms as u64,
        "decode_tokens": dec_tokens, "decode_ns": dec_ns as u64,
        "decode_tok_per_s_x1000": (dec_tokens as u128 * 1_000_000_000_000 / dec_ns.max(1)) as u64,
        "threads": "one: the prepared path runs on the calling thread",
        "artifact_bytes": bytes.len(), "replay_digest": digest, "gpu": gpu_json,
        "diverge_reads": diverge, "conversations": results,
    });
    fs::write(&out, serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out.display()))?;
    println!(
        "[gate0b-replay] ckpt={ckpt_sha} split={split} fact={fact_hits}/{n} copied={value_copied}/{n} pairs={pairs_fact}/{} partner={partner_hits}/{n} partner_pairs={pairs_partner}/{} eos={eos}/{} g_fact={} g_frame={} fact_mass={} digest={digest} decode_tok/s={:.1}",
        n / 2,
        n / 2,
        2 * n,
        report["copy_gate"]["fact_step_mean_g"],
        report["copy_gate"]["frame_step_mean_g"],
        report["fact_mass_q15_mean_at_fact_step"],
        dec_tokens as f64 * 1e9 / dec_ns.max(1) as f64
    );
    Ok(())
}

/// claude-461 diagnostic: `reply` contains `own` and not `mate` (unless `mate` is inside `own`).
/// `needle` occurs in `hay` as whole words: no letter or digit right before or after it.
pub(crate) fn contains_words(hay: &str, needle: &str) -> bool {
    !needle.is_empty()
        && hay.match_indices(needle).any(|(i, _)| {
            let before = hay[..i].chars().next_back().is_none_or(|c| !c.is_alphanumeric());
            let after = hay[i + needle.len()..].chars().next().is_none_or(|c| !c.is_alphanumeric());
            before && after
        })
}

pub(crate) fn value_copied_in(reply: &str, own: &str, mate: &str) -> bool {
    contains_words(reply, own) && (contains_words(own, mate) || !contains_words(reply, mate))
}

/// One teacher-forced step: the prompt, then `forced` (the expected reply before the fact step);
/// returns the gate, the read's weight on the passage's fact positions and the greedy choice there.
fn forced_fact_step(prepared: &ButterflyV4Prepared, prompt: &[u16], forced: &[u32], fact_pos: &[usize]) -> Res<(i32, i32, u16)> {
    let mut s = prepared.new_session();
    let mut next = 0u16;
    for &t in prompt.iter().chain(forced.iter().map(|&t| t as u16).collect::<Vec<u16>>().iter()) {
        next = prepared.step_greedy(t, &mut s).map_err(|e| e.to_string())?;
    }
    let (g, mass) = match s.kv_last.as_ref() {
        Some(k) => (
            k.g,
            k.picked.iter().zip(&k.p).filter(|(&e, _)| fact_pos.contains(&s.kv_mem.entry_step[e])).map(|(_, &p)| p).sum(),
        ),
        None => (0, 0),
    };
    Ok((g, mass, next))
}

/// A deterministic shuffle (xorshift64*, Fisher-Yates) for the epoch order of the minibatches.
pub(crate) fn shuffle(order: &mut [usize], seed: u64) {
    let mut s = seed | 1;
    for i in (1..order.len()).rev() {
        s ^= s >> 12;
        s ^= s << 25;
        s ^= s >> 27;
        let r = s.wrapping_mul(0x2545_F491_4F6C_DD1D);
        order.swap(i, (r % (i as u64 + 1)) as usize);
    }
}

/// claude-475: salt for the English replay draw, so it never shares a stream with the v3 order.
pub(crate) const REPLAY_SEED_SALT: u64 = 0x4E47_4C49_5348_0475;
/// claude-475: how much of D87 `TRAIN` the replay reads (the whole file's SHA-256 is still checked).
pub(crate) const REPLAY_PREFIX_TOKENS: usize = 128_000_000;

/// claude-475: every complete dialogue in a BOS-delimited (BOS = 0) token stream, as `[start, end)`
/// with `start` on a BOS and `end` on the next BOS. The tail after the last BOS is not complete and
/// is left out, as are empty dialogues (a BOS followed at once by another).
pub(crate) fn replay_dialogue_spans(toks: &[u16]) -> Vec<(usize, usize)> {
    let bos: Vec<usize> = toks.iter().enumerate().filter(|(_, &t)| t == 0).map(|(i, _)| i).collect();
    bos.windows(2).filter(|w| w[1] - w[0] >= 2).map(|w| (w[0], w[1])).collect()
}

/// claude-475: one English row: the dialogue from its BOS, cut to `stride` tokens, with every token
/// after the BOS supervised (`fa`'s pretraining rule, `all_non_bos`).
pub(crate) fn replay_row(toks: &[u16], span: (usize, usize), stride: usize) -> (Vec<u16>, Vec<u8>) {
    let end = span.1.min(span.0 + stride);
    let t = toks[span.0..end].to_vec();
    let mut m = vec![1u8; t.len()];
    m[0] = 0;
    (t, m)
}

/// claude-475: the seeded order the replay takes its dialogues in, each at most once.
pub(crate) fn replay_order(n_spans: usize, seed: u64) -> Vec<usize> {
    let mut order: Vec<usize> = (0..n_spans).collect();
    shuffle(&mut order, seed ^ REPLAY_SEED_SALT);
    order
}

/// `gate0b-train`: fine-tune saved `f0` on the train split (Pool A), minibatches of `--batch`
/// conversations in a seeded epoch order; `--arm kv` (the read, `o_gain` starting at
/// `--o-gain-init`) or `nokv` (no read); both see the same batches, steps and schedule.
/// The model `gate0b-train` starts from. Without `resume_kv` (every unit before claude-482) the base
/// must carry no read, and the arm's read, copy pointer, advancing copy and heads are added fresh,
/// exactly as before. With `resume_kv` (claude-482) the base must already be a one-head `kv-ptr-adv`
/// and nothing is added or reset: the model returned serializes to the base's own bytes.
#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
pub(crate) fn prepare_train_base(
    base_bytes: &[u8],
    arm: &str,
    resume_kv: bool,
    kv_seed: u64,
    o_gain_init: i16,
    kv_heads: usize,
) -> Res<ButterflyV4Model> {
    let mut model = ButterflyV4Model::from_bytes(base_bytes).map_err(|e| e.to_string())?;
    if resume_kv {
        if arm != "kv-ptr-adv" || kv_heads != 1 {
            return Err("--resume-kv needs --arm kv-ptr-adv with one read head".to_owned());
        }
        let gate = model
            .kv
            .as_ref()
            .and_then(|kv| kv.copy.as_ref())
            .ok_or("--resume-kv: the base carries no read with a copy pointer")?;
        if !gate.advance || !gate.extra.is_empty() {
            return Err("--resume-kv: the base's read is not a one-head advancing kv-ptr-adv".to_owned());
        }
        if model.to_bytes() != base_bytes {
            return Err("--resume-kv: the base does not re-serialize to its own bytes".to_owned());
        }
        return Ok(model);
    }
    if model.kv.is_some() {
        return Err("the base already carries a read".to_owned());
    }
    if arm != "nokv" {
        model.enable_kv_read(kv_seed).map_err(|e| e.to_string())?;
        let kv = model.kv.as_mut().ok_or("enable_kv_read left no read")?;
        kv.o_gain_q12.iter_mut().for_each(|g| *g = o_gain_init);
    }
    if arm == "kv-ptr" || arm == "kv-ptr-adv" {
        model.enable_copy_pointer().map_err(|e| e.to_string())?;
    }
    if arm == "kv-ptr-adv" {
        model.enable_advancing_copy().map_err(|e| e.to_string())?;
    }
    if kv_heads != 1 {
        if !(arm == "kv-ptr" || arm == "kv-ptr-adv") {
            return Err("--kv-heads needs an arm with the copy pointer".to_owned());
        }
        model.enable_kv_heads(kv_heads).map_err(|e| e.to_string())?;
    }
    Ok(model)
}

/// The session-row config of this tokenizer (claude-511): the census constants (`theta` 18
/// bits, 4 anchors, 8 positions each, runs up to 8), the surprisal table of the census unigram
/// file (4,096 LE u64 counts), the full stop as the only sentence end, and the role markers of
/// the literal-role dialogue format, which the encoder writes as their own token runs.
#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
pub(crate) fn session_rows_config(tok: &ByteBpeTokenizer, unigram: &[u8]) -> Res<SessionRowsConfig> {
    if unigram.len() % 8 != 0 {
        return Err(format!("the unigram file has {} bytes, not a whole number of LE u64 counts", unigram.len()));
    }
    let counts: Vec<u64> =
        unigram.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap_or([0; 8]))).collect();
    let table = surprisal_table(&counts).map_err(|e| format!("unigram counts: {e:?}"))?;
    let ids = |text: &str| -> Res<Vec<u16>> {
        tok.encode(text)
            .into_iter()
            .map(|id| u16::try_from(id).map_err(|_| format!("token id {id} of {text:?} does not fit u16")))
            .collect()
    };
    let dot = ids(".")?;
    if dot.len() != 1 {
        return Err(format!("the full stop is {} tokens in this tokenizer, not one", dot.len()));
    }
    Ok(SessionRowsConfig::new(table, dot[0], ids("User:")?, ids("Assistant:")?))
}

/// [`prepare_train_base`] with the `kv-ptr-rows` arm (claude-511): the read and its copy pointer,
/// no advancing copy, one head, and the copy read picking only from session rows `rows`. With
/// `resume_kv` the base must already be exactly that, with the same config, and is returned
/// unchanged. Every other arm takes no `rows` and goes through [`prepare_train_base`] as before.
#[cfg_attr(not(feature = "cuda"), allow(dead_code))]
pub(crate) fn prepare_train_base_rows(
    base_bytes: &[u8],
    arm: &str,
    resume_kv: bool,
    kv_seed: u64,
    o_gain_init: i16,
    kv_heads: usize,
    rows: Option<SessionRowsConfig>,
) -> Res<ButterflyV4Model> {
    if arm != "kv-ptr-rows" {
        if rows.is_some() {
            return Err("--rows-unigram needs --arm kv-ptr-rows".to_owned());
        }
        return prepare_train_base(base_bytes, arm, resume_kv, kv_seed, o_gain_init, kv_heads);
    }
    let rows = rows.ok_or("--arm kv-ptr-rows needs --rows-unigram")?;
    if kv_heads != 1 {
        return Err("--arm kv-ptr-rows has one read head".to_owned());
    }
    let mut model = ButterflyV4Model::from_bytes(base_bytes).map_err(|e| e.to_string())?;
    if resume_kv {
        let gate = model
            .kv
            .as_ref()
            .and_then(|kv| kv.copy.as_ref())
            .ok_or("--resume-kv: the base carries no read with a copy pointer")?;
        if gate.advance || !gate.extra.is_empty() {
            return Err("--resume-kv: the base's read is not a one-head kv-ptr-rows".to_owned());
        }
        if model.session_rows.as_ref() != Some(&rows) {
            return Err("--resume-kv: the base's session rows are absent or differ from this run's".to_owned());
        }
        if model.to_bytes() != base_bytes {
            return Err("--resume-kv: the base does not re-serialize to its own bytes".to_owned());
        }
        return Ok(model);
    }
    if model.kv.is_some() || model.session_rows.is_some() {
        return Err("the base already carries a read".to_owned());
    }
    model.enable_kv_read(kv_seed).map_err(|e| e.to_string())?;
    // Under session rows the read stays out of the residual, so the output gain is never used;
    // it is written as given so the file says what the run was started with.
    let kv = model.kv.as_mut().ok_or("enable_kv_read left no read")?;
    kv.o_gain_q12.iter_mut().for_each(|g| *g = o_gain_init);
    model.enable_copy_pointer().map_err(|e| e.to_string())?;
    model.enable_session_rows(rows).map_err(|e| e.to_string())?;
    Ok(model)
}

#[cfg(feature = "cuda")]
pub fn cmd_gate0b_train(args: &[String]) -> Res<()> {
    use crate::gate0::KV_SEED_SALT;
    use crate::read_and_pin;
    let base = PathBuf::from(flag_val(args, "--base")?);
    let base_pin = flag_val(args, "--base-sha256")?;
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let arm = flag_val(args, "--arm")?;
    let out_ckpt = PathBuf::from(flag_val(args, "--out-ckpt")?);
    let out_report = PathBuf::from(flag_val(args, "--out-report")?);
    let steps: u64 = opt_flag(args, "--steps").and_then(|s| s.parse().ok()).unwrap_or(1200);
    let batch: usize = opt_flag(args, "--batch").and_then(|s| s.parse().ok()).unwrap_or(32);
    let lr_q8: i32 = opt_flag(args, "--lr-q8").and_then(|s| s.parse().ok()).unwrap_or(8_192);
    let eos_shift: u32 = opt_flag(args, "--sft-eos-shift").and_then(|s| s.parse().ok()).unwrap_or(2);
    let wd_shift: u32 = opt_flag(args, "--wd-shift").and_then(|s| s.parse().ok()).unwrap_or(20);
    let eps: u64 = opt_flag(args, "--eps").and_then(|s| s.parse().ok()).unwrap_or(16);
    let seed: u64 = opt_flag(args, "--seed").and_then(|s| s.parse().ok()).unwrap_or(20_261_130);
    let o_gain_init: i16 = opt_flag(args, "--o-gain-init").and_then(|s| s.parse().ok()).unwrap_or(256);
    let unit = opt_flag(args, "--unit").unwrap_or_else(|| "claude-458".to_owned());
    // `--snapshot-at A,B` (claude-468): also save the model after steps A and B, read back from the
    // GPU without touching its state, to `<out-ckpt>.step-NNNNNN`. The final file is unchanged.
    let snapshot_at: Vec<u64> = match opt_flag(args, "--snapshot-at") {
        None => Vec::new(),
        Some(s) => s
            .split(',')
            .map(|x| x.parse::<u64>().map_err(|e| format!("--snapshot-at {x}: {e}")))
            .collect::<Result<_, _>>()?,
    };
    if snapshot_at.iter().any(|&s| s == 0 || s >= steps) || snapshot_at.windows(2).any(|w| w[0] >= w[1]) {
        return Err("--snapshot-at: steps must be ascending, above 0 and below --steps".to_owned());
    }
    // `kv-ptr` (claude-459): the read plus the integer copy pointer, its gate bias at the default.
    // `kv-ptr-adv` (claude-464): the same with the advancing copy (claude-463).
    // `kv-ptr-rows` (claude-511): `kv-ptr` whose copy read picks only from session rows; it needs
    // the census unigram file, pinned.
    if !matches!(arm.as_str(), "kv" | "kv-ptr" | "kv-ptr-adv" | "kv-ptr-rows" | "nokv") {
        return Err(format!("--arm: expected kv, kv-ptr, kv-ptr-adv, kv-ptr-rows or nokv, got {arm}"));
    }
    let rows_cfg = match opt_flag(args, "--rows-unigram") {
        None => None,
        Some(p) => {
            let pin = flag_val(args, "--rows-unigram-sha256")?;
            let bytes = read_and_pin(&PathBuf::from(p), Some(pin.as_str()), "unigram counts")?;
            Some(session_rows_config(&tok, &bytes)?)
        }
    };
    let rows_report = rows_cfg.as_ref().map(|r| {
        json!({"theta": r.theta, "k": r.k, "w": r.w, "max_run": r.max_run, "sentence_end": r.sentence_end,
               "user_marker": r.user_marker, "assistant_marker": r.assistant_marker, "bos": r.bos,
               "unigram_sha256": opt_flag(args, "--rows-unigram-sha256")})
    });
    for p in [&out_ckpt, &out_report] {
        if p.exists() {
            return Err(format!("refusing to overwrite {}", p.display()));
        }
    }
    let base_bytes = read_and_pin(&base, Some(base_pin.as_str()), "base checkpoint")?;
    // claude-474: `--kv-heads 4` gives the read four heads of 64, each with its own copy gate.
    let kv_heads: usize = match opt_flag(args, "--kv-heads") {
        None => 1,
        Some(s) => s.parse().map_err(|_| format!("--kv-heads {s} is not a head count"))?,
    };
    // claude-482: `--resume-kv` continues a base that already carries a trained `kv-ptr-adv` read,
    // keeping every weight of it (no fresh read, no output-gain reset). Without the flag nothing changes.
    let resume_kv = has_flag(args, "--resume-kv");
    if resume_kv && opt_flag(args, "--o-gain-init").is_some() {
        return Err("--resume-kv keeps the base's output gain; drop --o-gain-init".to_owned());
    }
    let mut model =
        prepare_train_base_rows(&base_bytes, &arm, resume_kv, seed ^ KV_SEED_SALT, o_gain_init, kv_heads, rows_cfg)?;
    let has_read = arm != "nokv";
    println!("[gate0b-train] kv_heads={kv_heads} resume_kv={resume_kv}");
    let mut adam = uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4AdamState::zeros_for(&model);

    // `--dialogs` (claude-466): general per-turn dialogs in place of the split-A template rows.
    let (docs, data_sha): (Vec<(Vec<u16>, Vec<u8>)>, String) = if args.iter().any(|a| a == "--dialogs") {
        if args.iter().any(|a| a == "--data") {
            return Err("--dialogs and --data are exclusive".to_owned());
        }
        let path = PathBuf::from(flag_val(args, "--dialogs")?);
        let bytes = std::fs::read(&path).map_err(|e| format!("read {}: {e}", path.display()))?;
        #[derive(serde::Deserialize)]
        struct DialogFile {
            dialogs: Vec<crate::gate0::Dialog>,
        }
        let file: DialogFile = serde_json::from_slice(&bytes).map_err(|e| format!("dialogs: {e}"))?;
        let docs = file
            .dialogs
            .iter()
            .map(|d| crate::gate0::encode_dialog_training(&tok, d))
            .collect::<Res<Vec<_>>>()?;
        (docs, crate::sha256_hex(&bytes))
    } else {
        let data = PathBuf::from(flag_val(args, "--data")?);
        let (_rows, convs, data_sha) = load_split(&data, "A")?;
        let docs: Vec<(Vec<u16>, Vec<u8>)> = convs.iter().map(|c| encode_training(&tok, c)).collect::<Res<_>>()?;
        for (c, (t, m)) in convs.iter().zip(&docs) {
            check_train_matches_client(&tok, c, t, m)?;
        }
        (docs, data_sha)
    };
    let stride = docs.iter().map(|d| d.0.len()).max().unwrap_or(2);
    let supervised: usize = docs.iter().map(|d| d.1.iter().filter(|&&x| x == 1).count()).sum();
    // claude-475: `--replay-corpus` puts `--replay-rows` whole D87 dialogues after the v3 rows of
    // every batch. Without the flag nothing below changes.
    let replay: Option<(Vec<u16>, Vec<(usize, usize)>, Vec<usize>, usize, String)> =
        match opt_flag(args, "--replay-corpus") {
            None => {
                if args.iter().any(|a| a == "--replay-rows" || a == "--replay-sha256") {
                    return Err("--replay-rows and --replay-sha256 need --replay-corpus".to_owned());
                }
                None
            }
            Some(p) => {
                let pin = flag_val(args, "--replay-sha256")?;
                let rows: usize = flag_val(args, "--replay-rows")?
                    .parse()
                    .map_err(|_| "--replay-rows is not a count".to_owned())?;
                if rows == 0 || rows >= batch {
                    return Err(format!("--replay-rows {rows} must be above 0 and below --batch {batch}"));
                }
                let rt = crate::read_and_pin_prefix_uort(
                    &PathBuf::from(&p),
                    Some(pin.as_str()),
                    REPLAY_PREFIX_TOKENS,
                    "replay corpus",
                )?;
                let spans = replay_dialogue_spans(&rt);
                let need = rows as u64 * steps;
                if (spans.len() as u64) < need {
                    return Err(format!("replay corpus: {} dialogues, {need} needed", spans.len()));
                }
                let ord = replay_order(spans.len(), seed);
                println!("[gate0b-train] replay rows={rows} prefix_tokens={} dialogues={}", rt.len(), spans.len());
                Some((rt, spans, ord, rows, pin))
            }
        };
    let replay_rows = replay.as_ref().map_or(0, |r| r.3);
    let dialog_rows = batch - replay_rows;
    if dialog_rows == 0 || dialog_rows > docs.len() {
        return Err(format!("--batch {batch} with {} documents", docs.len()));
    }
    println!(
        "[gate0b-train] arm={arm} base={base_pin} params={} docs={} batch={batch} stride={stride} supervised={supervised} steps={steps} lr_q8={lr_q8} o_gain_init={}",
        model.param_count(),
        docs.len(),
        if has_read && !resume_kv { i32::from(o_gain_init) } else { 0 }
    );
    let mut gpu = crate::cuda_backend::gpu::CudaV4ButterflyEngine::new(&model, &adam, batch, stride - 1)?;
    // claude-482: before step 1 the GPU's copy of a resumed base, read back as a snapshot is, must
    // serialize to the base file's own bytes (0 diff), or the run stops.
    let resume_parity = if resume_kv {
        let mut back = model.clone();
        let mut back_adam = adam.clone();
        gpu.download_into(&mut back, &mut back_adam)?;
        if back.to_bytes() != base_bytes {
            return Err("RESUME PARITY: the GPU copy of the base differs from the base file".to_owned());
        }
        println!("[gate0b-train] resume parity: the GPU copy of the base equals the base file byte for byte");
        Some(true)
    } else {
        None
    };
    // claude-467: the read's query and key gradient into the trunk.
    let kv_trunk_grad = has_flag(args, "--kv-trunk-grad");
    if kv_trunk_grad {
        if !has_read {
            return Err("--kv-trunk-grad needs an arm with the read".to_owned());
        }
        gpu.set_kv_trunk_grad(true)?;
    }
    println!("[gate0b-train] kv_trunk_grad={kv_trunk_grad}");
    // claude-471: `--freeze-below L` freezes the token embeddings and trunk layers `0..L` (rate 0 for
    // every step); the head, layers `L..` and the read train. Without the flag nothing changes.
    let freeze_below: Option<usize> = match opt_flag(args, "--freeze-below") {
        None => None,
        Some(s) => {
            let l: usize = s.parse().map_err(|_| format!("--freeze-below {s} is not a layer count"))?;
            if l == 0 || l >= model.cfg.layers {
                return Err(format!("--freeze-below {l} must be at least 1 and below the layer count {}", model.cfg.layers));
            }
            Some(l)
        }
    };
    let (frozen_slices, frozen_params) = match freeze_below {
        None => (0usize, 0u64),
        Some(l) => {
            let mask = gpu.slices.freeze_below_mask(l);
            let n = mask.iter().filter(|&&f| f).count();
            let p: u64 = mask.iter().zip(&gpu.slices.lens).filter(|(f, _)| **f).map(|(_, len)| *len).sum();
            gpu.set_frozen_slices(mask)?;
            (n, p)
        }
    };
    println!("[gate0b-train] freeze_below={freeze_below:?} frozen_slices={frozen_slices} frozen_params={frozen_params}");
    let mut order: Vec<usize> = (0..docs.len()).collect();
    let mut epoch = 0u64;
    let mut cursor = docs.len(); // forces a shuffle before step 1
    let mut toks = vec![0u16; batch * stride];
    let mut mask = vec![0u8; batch * stride];
    let mut lens = vec![0u32; batch];
    let mut batch_digest = Vec::new();
    let t0 = Instant::now();
    let mut curve = Vec::new();
    let mut snapshots = Vec::new();
    let (mut replay_cursor, mut replay_tokens) = (0usize, 0u64);
    for step in 1..=steps {
        toks.iter_mut().for_each(|x| *x = 0);
        mask.iter_mut().for_each(|x| *x = 0);
        for b in 0..dialog_rows {
            if cursor == docs.len() {
                order = (0..docs.len()).collect();
                shuffle(&mut order, seed ^ epoch.wrapping_mul(0xD6E8_FEB8_6659_FD93));
                epoch += 1;
                cursor = 0;
            }
            let (t, m) = &docs[order[cursor]];
            batch_digest.extend_from_slice(&(order[cursor] as u32).to_le_bytes());
            cursor += 1;
            toks[b * stride..b * stride + t.len()].copy_from_slice(t);
            mask[b * stride..b * stride + m.len()].copy_from_slice(m);
            lens[b] = t.len() as u32;
        }
        if let Some((rt, spans, ord, _, _)) = &replay {
            for b in dialog_rows..batch {
                let k = ord[replay_cursor];
                replay_cursor += 1;
                replay_tokens += (spans[k].1.min(spans[k].0 + stride) - spans[k].0) as u64;
                let (t, m) = replay_row(rt, spans[k], stride);
                batch_digest.extend_from_slice(&(0x8000_0000u32 | k as u32).to_le_bytes());
                toks[b * stride..b * stride + t.len()].copy_from_slice(&t);
                mask[b * stride..b * stride + m.len()].copy_from_slice(&m);
                lens[b] = t.len() as u32;
            }
        }
        gpu.zero_grads()?;
        gpu.reset_stream_states()?;
        let (loss, sup) = gpu.accumulate_batch(&toks, &mask, &lens, stride, true, eos_shift)?;
        let lr = crate::schedule_lr_q8_v4(true, step, steps, lr_q8);
        let step_seed = seed ^ step.wrapping_mul(0x9E37_79B9_7F4A_7C15);
        gpu.apply_adamw_step(step_seed, lr, wd_shift, eps, true, true)?;
        let mean = (loss / u128::from(sup.max(1))) as u64;
        if step == 1 || step % 50 == 0 || step == steps {
            println!("  [gate0b-train {arm} {step}/{steps}] loss_q15={mean} lr_q8={lr} s={}", t0.elapsed().as_secs());
            curve.push(json!({"step": step, "loss_q15": mean, "lr_q8": lr}));
        }
        if snapshot_at.contains(&step) {
            let mut snap = model.clone();
            let mut snap_adam = adam.clone();
            gpu.download_into(&mut snap, &mut snap_adam)?;
            snap.step += step;
            let sbytes = snap.to_bytes();
            let sback = ButterflyV4Model::from_bytes(&sbytes).map_err(|e| e.to_string())?;
            if sback.to_bytes() != sbytes {
                return Err("snapshot bytes do not round-trip".to_owned());
            }
            let spath = PathBuf::from(format!("{}.step-{step:06}", out_ckpt.display()));
            if spath.exists() {
                return Err(format!("refusing to overwrite {}", spath.display()));
            }
            fs::write(&spath, &sbytes).map_err(|e| format!("write {}: {e}", spath.display()))?;
            let ssha = sha256_hex(&sbytes);
            println!("[gate0b-train] snapshot step={step} {} sha256={ssha}", spath.display());
            snapshots.push(json!({"step": step, "path": spath.display().to_string(), "checkpoint_sha256": ssha}));
        }
    }
    gpu.download_into(&mut model, &mut adam)?;
    model.step += steps;
    let bytes = model.to_bytes();
    let back = ButterflyV4Model::from_bytes(&bytes).map_err(|e| e.to_string())?;
    if back.to_bytes() != bytes {
        return Err("saved bytes do not round-trip".to_owned());
    }
    let sha = sha256_hex(&bytes);
    fs::write(&out_ckpt, &bytes).map_err(|e| format!("write {}: {e}", out_ckpt.display()))?;
    let o_gain = model.kv.as_ref().map(|k| {
        let nz = k.o_gain_q12.iter().filter(|&&g| g != 0).count();
        let max = k.o_gain_q12.iter().map(|&g| i32::from(g).abs()).max().unwrap_or(0);
        let mean_abs = k.o_gain_q12.iter().map(|&g| i64::from(g).abs()).sum::<i64>() / k.o_gain_q12.len().max(1) as i64;
        json!({"nonzero": nz, "max_abs_q12": max, "mean_abs_q12": mean_abs})
    });
    let copy = model.kv.as_ref().and_then(|k| k.copy.as_ref()).map(|c| {
        let nz = c.w.iter().filter(|&&w| w != 0).count();
        let max = c.w.iter().map(|&w| i32::from(w).abs()).max().unwrap_or(0);
        json!({"w_nonzero": nz, "w_max_abs": max, "b_q14": c.b_q14, "dim": c.w.len(), "advance": c.advance, "heads": c.heads(), "extra_b_q14": c.extra.iter().map(|x| x.b_q14[0]).collect::<Vec<i16>>()})
    });
    let mut report = json!({
        "unit": unit, "what": "gate0b-train", "arm": arm, "data_sha256": data_sha,
        "base_sha256": base_pin, "checkpoint_sha256": sha, "artifact_bytes": bytes.len(),
        "params": model.param_count(), "steps": steps, "batch": batch, "epochs_started": epoch,
        "lr_q8_init": lr_q8, "sft_eos_shift": eos_shift, "wd_shift": wd_shift, "eps": eps, "seed": seed,
        "o_gain_init_q12": if has_read && !resume_kv { i32::from(o_gain_init) } else { 0 },
        "stride": stride, "documents": docs.len(), "supervised_tokens": supervised,
        "batch_order_sha256": sha256_hex(&batch_digest), "seconds": t0.elapsed().as_secs(),
        "curve": curve, "o_gain": o_gain, "snapshots": snapshots, "copy_pointer": copy, "kv_trunk_grad": kv_trunk_grad, "kv_heads": kv_heads,
        "freeze_below": freeze_below, "frozen_slices": frozen_slices, "frozen_params": frozen_params,
    });
    if let Some(r) = rows_report {
        report["session_rows"] = r;
    }
    if resume_kv {
        report["resume_kv"] = json!({"base_sha256": base_pin, "gpu_parity_0_diff": resume_parity, "adam_moments": "zero at step 1"});
    }
    if let Some((rt, spans, _, rows, pin)) = &replay {
        report["replay"] = json!({
            "corpus_sha256": pin, "prefix_tokens": rt.len(), "dialogues": spans.len(),
            "rows_per_step": rows, "dialog_rows_per_step": dialog_rows,
            "dialogues_used": replay_cursor, "tokens_used": replay_tokens,
        });
    }
    fs::write(&out_report, serde_json::to_vec_pretty(&report).map_err(|e| e.to_string())?)
        .map_err(|e| format!("write {}: {e}", out_report.display()))?;
    println!("[gate0b-train] saved {} sha256={sha} seconds={}", out_ckpt.display(), t0.elapsed().as_secs());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replay_spans_are_complete_nonempty_dialogues() {
        // BOS at 0, 3, 5, 6; the tail after 6 has no closing BOS.
        let toks = [0u16, 5, 6, 0, 7, 0, 0, 8, 9];
        assert_eq!(replay_dialogue_spans(&toks), vec![(0, 3), (3, 5)]);
        assert!(replay_dialogue_spans(&[4u16, 5, 6]).is_empty());
    }

    #[test]
    fn replay_row_cuts_at_stride_and_supervises_after_the_bos() {
        let toks = [0u16, 11, 12, 13, 14, 0];
        assert_eq!(replay_row(&toks, (0, 5), 8), (vec![0, 11, 12, 13, 14], vec![0, 1, 1, 1, 1]));
        assert_eq!(replay_row(&toks, (0, 5), 3), (vec![0, 11, 12], vec![0, 1, 1]));
    }

    #[test]
    fn replay_order_is_seeded_and_never_repeats() {
        let a = replay_order(500, 20_261_130);
        assert_eq!(a, replay_order(500, 20_261_130));
        let mut s = a.clone();
        s.sort_unstable();
        assert_eq!(s, (0..500).collect::<Vec<_>>());
        // `shuffle` takes `seed | 1`, so seeds differing only in bit 0 give one order.
        assert_ne!(a, replay_order(500, 20_261_132));
        // Salted: not the v3 epoch order's stream.
        let mut v3: Vec<usize> = (0..500).collect();
        shuffle(&mut v3, 20_261_130);
        assert_ne!(a, v3);
    }

    #[test]
    fn value_copied_needs_own_value_and_not_the_mate() {
        assert!(value_copied_in("The lane was called preloan.", "preloan", "tardily"));
        assert!(value_copied_in("Lane preloan, not a frame.", "preloan", "tardily"));
        assert!(!value_copied_in("The lane was called tardily.", "preloan", "tardily"));
        assert!(!value_copied_in("The lane was called preloan tardily.", "preloan", "tardily"));
        assert!(!value_copied_in("The lane was called pre.", "preloan", "tardily"));
        assert!(value_copied_in("It is cold rain.", "cold rain", "cold"));
        assert!(!value_copied_in("He scolded them.", "cold", "warm"));
        assert!(value_copied_in("It was cold.", "cold", "colder"));
        assert!(!value_copied_in("It was cold, then colder.", "cold", "colder"));
    }

    #[test]
    fn shuffle_is_a_seeded_permutation() {
        let mut a: Vec<usize> = (0..100).collect();
        let mut b = a.clone();
        shuffle(&mut a, 7);
        shuffle(&mut b, 7);
        assert_eq!(a, b);
        let mut c = a.clone();
        c.sort_unstable();
        assert_eq!(c, (0..100).collect::<Vec<_>>());
        let mut d: Vec<usize> = (0..100).collect();
        shuffle(&mut d, 8);
        assert_ne!(a, d);
    }

    // claude-482: `--resume-kv`.
    fn tiny_base() -> ButterflyV4Model {
        use uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Config;
        ButterflyV4Model::new(ButterflyV4Config {
            vocab: 256,
            dim: 64,
            layers: 2,
            reglu_branches: 2,
            pkm_heads: 4,
            pkm_sub_keys: 4,
            loss_kind: uor_r4_native_vector::LossKind::HuiBelkinRescaledSquare { pos_weight_k: 64 },
            seed: 20261204,
        })
        .unwrap()
    }

    /// A trained-looking `kv-ptr-adv`: the fresh path, then every read weight moved off its init,
    /// so a resume that re-initialized or reset anything would change the bytes.
    fn trained_kv_ptr_adv() -> Vec<u8> {
        let bare = tiny_base().to_bytes();
        let mut m = prepare_train_base(&bare, "kv-ptr-adv", false, 7, 256, 1).unwrap();
        let kv = m.kv.as_mut().unwrap();
        kv.o_gain_q12.iter_mut().enumerate().for_each(|(i, g)| *g = 300 + i as i16);
        let gate = kv.copy.as_mut().unwrap();
        gate.w.iter_mut().enumerate().for_each(|(i, w)| *w = 5 - i as i16);
        gate.b_q14[0] = 1234;
        m.to_bytes()
    }

    #[test]
    fn resume_kv_keeps_the_trained_read_byte_for_byte() {
        let base = trained_kv_ptr_adv();
        let m = prepare_train_base(&base, "kv-ptr-adv", true, 99, 256, 1).unwrap();
        assert_eq!(m.to_bytes(), base);
        let kv = m.kv.as_ref().unwrap();
        assert!(kv.o_gain_q12.iter().all(|&g| g != 256), "the output gain was reset");
        assert_eq!(kv.copy.as_ref().unwrap().b_q14[0], 1234);
    }

    #[test]
    fn resume_kv_refuses_what_it_cannot_continue() {
        let base = trained_kv_ptr_adv();
        let bare = tiny_base().to_bytes();
        // No read in the base.
        assert!(prepare_train_base(&bare, "kv-ptr-adv", true, 7, 256, 1).is_err());
        // Another arm, or four heads.
        assert!(prepare_train_base(&base, "kv-ptr", true, 7, 256, 1).is_err());
        assert!(prepare_train_base(&base, "kv-ptr-adv", true, 7, 256, 4).is_err());
        // A read without the advancing copy.
        let no_adv = prepare_train_base(&bare, "kv-ptr", false, 7, 256, 1).unwrap().to_bytes();
        assert!(prepare_train_base(&no_adv, "kv-ptr-adv", true, 7, 256, 1).is_err());
        // Without the flag a base with a read is still refused, as before claude-482.
        assert_eq!(
            prepare_train_base(&base, "kv-ptr-adv", false, 7, 256, 1).unwrap_err(),
            "the base already carries a read"
        );
    }

    fn tiny_rows() -> SessionRowsConfig {
        SessionRowsConfig::new(vec![20 << 20; 256], 16, vec![200, 201], vec![202, 203])
    }

    #[test]
    fn rows_arm_builds_a_copy_read_with_session_rows_and_resumes_it() {
        let bare = tiny_base().to_bytes();
        let m = prepare_train_base_rows(&bare, "kv-ptr-rows", false, 7, 256, 1, Some(tiny_rows())).unwrap();
        let gate = m.kv.as_ref().unwrap().copy.as_ref().unwrap();
        assert!(!gate.advance && gate.extra.is_empty());
        assert_eq!(m.session_rows, Some(tiny_rows()));
        // Without its session rows the file is the plain kv-ptr file.
        let mut plain = m.clone();
        plain.session_rows = None;
        assert_eq!(plain.to_bytes(), prepare_train_base(&bare, "kv-ptr", false, 7, 256, 1).unwrap().to_bytes());
        // Resume keeps it byte for byte, and refuses another config or a base without rows.
        let bytes = m.to_bytes();
        let again = prepare_train_base_rows(&bytes, "kv-ptr-rows", true, 99, 256, 1, Some(tiny_rows())).unwrap();
        assert_eq!(again.to_bytes(), bytes);
        let mut other = tiny_rows();
        other.theta += 1;
        assert!(prepare_train_base_rows(&bytes, "kv-ptr-rows", true, 99, 256, 1, Some(other)).is_err());
        assert!(prepare_train_base_rows(&plain.to_bytes(), "kv-ptr-rows", true, 99, 256, 1, Some(tiny_rows())).is_err());
        // The arm needs its config, one head and a base without a read; other arms take no config.
        assert!(prepare_train_base_rows(&bare, "kv-ptr-rows", false, 7, 256, 1, None).is_err());
        assert!(prepare_train_base_rows(&bare, "kv-ptr-rows", false, 7, 256, 4, Some(tiny_rows())).is_err());
        assert!(prepare_train_base_rows(&bytes, "kv-ptr-rows", false, 7, 256, 1, Some(tiny_rows())).is_err());
        assert!(prepare_train_base_rows(&bare, "kv-ptr", false, 7, 256, 1, Some(tiny_rows())).is_err());
        // Every earlier arm goes through the earlier function unchanged.
        assert_eq!(
            prepare_train_base_rows(&bare, "kv-ptr-adv", false, 7, 256, 1, None).unwrap().to_bytes(),
            prepare_train_base(&bare, "kv-ptr-adv", false, 7, 256, 1).unwrap().to_bytes()
        );
    }

    #[test]
    fn fresh_path_builds_the_same_model_as_before_claude_482() {
        // The pre-claude-482 sequence, written out: read, gain, copy pointer, advancing copy.
        let bare = tiny_base().to_bytes();
        let mut old = ButterflyV4Model::from_bytes(&bare).unwrap();
        old.enable_kv_read(7).unwrap();
        old.kv.as_mut().unwrap().o_gain_q12.iter_mut().for_each(|g| *g = 256);
        old.enable_copy_pointer().unwrap();
        old.enable_advancing_copy().unwrap();
        let new = prepare_train_base(&bare, "kv-ptr-adv", false, 7, 256, 1).unwrap();
        assert_eq!(new.to_bytes(), old.to_bytes());
        let nokv = prepare_train_base(&bare, "nokv", false, 7, 256, 1).unwrap();
        assert_eq!(nokv.to_bytes(), bare);
    }
}
