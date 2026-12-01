use serde::{de::DeserializeOwned, Serialize};
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, io, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const CAP: usize = 32;
const TRAIN: usize = 24;
const TRANSFER: usize = 50;
const TRUTH: &str = "uor-r4.4411-recurrent-transfer-truth/1";
const GRADE: &str = "uor-r4.4411-recurrent-transfer-grade/1";
const PROJECTION: &str = "uor-r4.4402-natural-prefixes/1";

fn need(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn ids_sha(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}

fn is_sha(value: &str) -> bool {
    value.len() == 64
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    need(
        sha(&bytes) == pin,
        &format!("digest mismatch for {}", path.display()),
    )?;
    Ok(bytes)
}

fn read<T: DeserializeOwned>(bytes: &[u8]) -> Result<T> {
    Ok(serde_json::from_slice(bytes)?)
}

fn lines<T: DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}

fn json<T: Serialize>(value: &T) -> Result<Vec<u8>> {
    let mut bytes = serde_json::to_vec_pretty(value)?;
    bytes.push(b'\n');
    Ok(bytes)
}

fn jsonl<T: Serialize>(values: &[T]) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    for value in values {
        serde_json::to_writer(&mut bytes, value)?;
        bytes.push(b'\n');
    }
    Ok(bytes)
}

fn create(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    fs::File::create_new(path)?.write_all(bytes)?;
    Ok(())
}

#[allow(dead_code)]
#[path = "../../panel/src/packet.rs"]
mod packet;

#[allow(dead_code)]
mod grade {
    include!("../../panel/src/grade.rs");

    pub(super) fn compare_groups(a: &[Value], b: &[Value]) -> Result<Value> {
        paired(a, b)
    }

    pub(super) fn compare_errors(a: &[u16], target: &[u16], b: &[u16]) -> Value {
        measure(a, target, b)
    }

    pub(super) fn check_native_decision(native: &Value, transfer: bool) -> Result<()> {
        let (cohort, size) = if transfer {
            ("transfer", TRANSFER)
        } else {
            ("train", TRAIN)
        };
        let arms = super::get_arms(native, &ARMS)?;
        need(
            native["schema"] == GRADE
                && native["cohort"] == cohort
                && native["article_groups"] == size
                && native["cap"] == CAP
                && native["parent_sha256"] == PARENT,
            "wrong native decision origin",
        )?;
        let joint = super::array(&arms[3]["groups"])?;
        let ids: std::collections::BTreeSet<_> = joint
            .iter()
            .filter_map(|r| r["group_id"].as_str())
            .collect();
        need(
            joint.len() == size && ids.len() == size,
            "incomplete native decision roster",
        )?;
        let mut qualifies = true;
        for (index, metric) in [(0, "joint_vs_frozen"), (4, "joint_vs_exchanged")] {
            let baseline = super::array(&arms[index]["groups"])?;
            need(
                baseline.len() == size
                    && joint
                        .iter()
                        .chain(baseline)
                        .all(|r| r["complete_four"].is_boolean()),
                "malformed transfer group outcome",
            )?;
            let actual = paired(joint, baseline)?;
            need(
                actual == native[metric],
                "reported paired native decision did not reproduce",
            )?;
            let gain = actual["net_complete_groups"]
                .as_i64()
                .ok_or("missing native paired gain")?;
            qualifies &= if transfer {
                gain > 0 && actual["p_at_most_0_05"] == true
            } else {
                gain >= 2
            };
        }
        if transfer {
            need(
                native["transfer_pass"] == qualifies,
                "wrong scored native transfer decision",
            )
        } else {
            need(
                qualifies && native["train_transfer_gate"] == true,
                "native TRAIN did not qualify opening transfer",
            )
        }
    }
}

use serde_json::{json as val, Value};
use std::collections::BTreeMap;

const COUNT_GRADE: &str = "uor-r4.4411-count-grade/1";
const NATIVE_ARMS: [&str; 5] = ["frozen", "write", "query", "joint", "exchanged"];
const COUNT_ARMS: [&str; 3] = ["frozen", "aligned", "exchanged"];
const COUNT_MAP: [usize; 5] = [0, 1, 1, 1, 2];
const TRAIN_MEMBERS: &str = "e0981a016038053231a5818f27d6ac5c3b354c470d0435fe0e43041f30b6a9a1";
const TRAIN_GO: &str = "81b457d0a0473b5f404fb9e017a41dc83637e41f8c805b24af7642bb817297ba";
const BASE_COUNT: &str = "5ea5a3de2b1edc49edbc2a36c3b64db62ba210bba5e136bcb98405d1d1f7dca7";
const COUNT_ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];

fn array(value: &Value) -> Result<&[Value]> {
    Ok(value.as_array().ok_or("missing grade array")?)
}

fn get_arms<'a>(value: &'a Value, names: &[&str]) -> Result<&'a [Value]> {
    let arms = array(&value["arms"])?;
    need(
        arms.iter()
            .map(|a| a["arm"].as_str())
            .eq(names.iter().copied().map(Some)),
        "missing, relabeled or misordered grade arm",
    )?;
    Ok(arms)
}

fn hash(value: &Value) -> Result<&str> {
    Ok(value
        .as_str()
        .filter(|s| is_sha(s))
        .ok_or("missing receipt digest")?)
}

fn count_deployments(count: &Value) -> Result<&[Value]> {
    hash(&count["capture_receipt_sha256"])?;
    let deployments = array(&count["deployments"])?;
    need(
        deployments
            .iter()
            .map(|d| d["arm"].as_str())
            .eq(COUNT_ARMS.map(Some)),
        "count deployment arms are missing, relabeled or misordered",
    )?;
    for d in deployments {
        hash(&d["manifest_sha256"])?;
        hash(&d["table_sha256"])?;
        hash(&d["training_manifest_sha256"])?;
        need(
            d["training_manifest_sha256"] == deployments[0]["training_manifest_sha256"]
                && d["tokenizer_sha256"] == TOKENIZER
                && d["bytes"]
                    == val!({"manifest":358,"table":21734384,"tokenizer":265393,"total":22000135}),
            "count deployment byte envelope, tokenizer or training provenance differs",
        )?;
    }
    Ok(deployments)
}

struct Row {
    emitted: Vec<u16>,
    exact: bool,
    decoded_exact: bool,
    natural_eos: bool,
}

fn joined_row(
    tok: &ByteBpeTokenizer,
    label: &packet::TruthRow,
    prompt: &packet::Prompt,
    row: &Value,
    count: bool,
) -> Result<Row> {
    let emitted: Vec<u16> = read(&serde_json::to_vec(&row["emitted"])?)?;
    let target = &label.target;
    let n = emitted.iter().take_while(|&&id| id > 1).count();
    let stop = row["stop"].as_str().ok_or("missing ordinary stop")?;
    let eos = stop == "eos";
    need(
        match stop {
            "eos" => emitted.len() == n + 1 && emitted.last() == Some(&1),
            "invalid_bos" if !count => emitted.len() == n + 1 && emitted.last() == Some(&0),
            "cap" => n == CAP && emitted.len() == CAP,
            "miss" if count => n < CAP && emitted.len() == n,
            _ => false,
        } && emitted.len() <= CAP
            && emitted.iter().all(|&id| id < 4096),
        "ordinary emitted IDs conflict with stop",
    )?;
    if count {
        let orders = array(&row["effective_orders"])?;
        let winners = array(&row["winner_counts"])?;
        need(
            orders.len() == emitted.len()
                && winners.len() == emitted.len()
                && orders.iter().enumerate().all(|(i, x)| {
                    x.as_u64().is_some_and(|x| {
                        COUNT_ORDERS.contains(&(x as usize))
                            && (x as usize) <= prompt.prefix.len() + i
                    })
                })
                && winners.iter().all(|x| x.as_u64().is_some_and(|x| x > 0)),
            "count lookup order or winner-count receipt differs",
        )?;
    }
    let bytes = tok.decode_bytes(
        &emitted[..n]
            .iter()
            .copied()
            .map(u32::from)
            .collect::<Vec<_>>(),
    );
    let exact = eos && emitted == *target;
    let decoded = bytes.strip_prefix(b" ").unwrap_or(&bytes) == label.human_answer.as_bytes();
    let decoded_exact = eos && decoded;
    need(
        row["id"] == label.id
            && row["group_id"] == label.group_id
            && row["version"] == label.version
            && row["slot"] == label.slot
            && row["edited_slot"] == label.edited_slot
            && row["target"] == val!(target)
            && prompt.id == label.id
            && ids_sha(&prompt.prefix) == label.prefix_u16le_sha256
            && row["exact_through_eos"] == exact
            && row["decoded_content_exact"] == decoded
            && row["decoded_exact_through_eos"] == decoded_exact
            && row["natural_eos"] == eos
            && (count || row["response_bytes_sha256"] == sha(&bytes)),
        "ordinary grade row differs from the sealed prompt, target or decoded reply",
    )?;
    Ok(Row {
        emitted,
        exact,
        decoded_exact,
        natural_eos: eos,
    })
}

struct Arm {
    rows: Vec<Row>,
    groups: Vec<Value>,
    decoded_groups: Vec<Value>,
}

fn full_suffix(ids: &[u16]) -> Option<&[u16]> {
    ids.len().checked_sub(64).map(|start| &ids[start..])
}

fn check_count_suffixes(prompts: &[packet::Prompt], rows: &[Value]) -> Result<()> {
    let mut seen = BTreeMap::new();
    for (p, row) in prompts.iter().zip(rows) {
        if let Some(suffix) = full_suffix(&p.prefix) {
            let output = (&row["emitted"], &row["stop"]);
            let prior = seen.entry(suffix).or_insert(output);
            need(
                *prior == output,
                "count emissions or stop disagree at identical final-64 prefixes",
            )?;
        }
    }
    Ok(())
}

fn validate_arm(
    tok: &ByteBpeTokenizer,
    prompts: &[packet::Prompt],
    truth: &[packet::TruthRow],
    arm: &Value,
    count: bool,
) -> Result<Arm> {
    let reported_rows = array(&arm["rows"])?;
    let groups = array(&arm["groups"])?;
    need(
        reported_rows.len() == truth.len() && groups.len() * 4 == truth.len(),
        "incomplete grade roster",
    )?;
    if count {
        check_count_suffixes(prompts, reported_rows)?;
    }
    let rows = truth
        .iter()
        .zip(prompts)
        .zip(reported_rows)
        .map(|((label, prompt), grade)| joined_row(tok, label, prompt, grade, count))
        .collect::<Result<Vec<_>>>()?;
    let mut decoded_groups = Vec::new();
    for ((scores, truth_group), group) in
        rows.chunks_exact(4).zip(truth.chunks_exact(4)).zip(groups)
    {
        let label = &truth_group[0];
        let edited = label.edited_slot;
        let stable = edited ^ 1;
        let complete = scores.iter().all(|r| r.exact);
        let decoded = scores.iter().all(|r| r.decoded_exact);
        need(
            edited < 2
                && group["group_id"] == label.group_id
                && group["edited_slot"] == edited
                && group["complete_four"] == complete
                && group["decoded_complete_four"] == decoded
                && group["edited_pair_exact"] == (scores[edited].exact && scores[edited + 2].exact)
                && group["unaffected_pair_exact"]
                    == (scores[stable].exact && scores[stable + 2].exact),
            "grade article does not match its four joined replies",
        )?;
        decoded_groups.push(val!({"group_id":label.group_id,"complete_four":decoded}));
    }
    Ok(Arm {
        rows,
        groups: groups.to_vec(),
        decoded_groups,
    })
}

fn cells(a: impl Iterator<Item = (bool, bool)>) -> Value {
    let mut n = [0usize; 4];
    for (native, count) in a {
        n[usize::from(native) * 2 + usize::from(count)] += 1;
    }
    val!({"neither":n[0],"count_only":n[1],"native_only":n[2],"both":n[3]})
}

fn endpoint(arm: &Arm, reported: &Value) -> Result<Value> {
    let exact = arm.rows.iter().filter(|r| r.exact).count();
    let decoded = arm.rows.iter().filter(|r| r.decoded_exact).count();
    let eos = arm.rows.iter().filter(|r| r.natural_eos).count();
    let complete = arm
        .groups
        .iter()
        .filter(|g| g["complete_four"] == true)
        .count();
    let decoded_groups = arm
        .decoded_groups
        .iter()
        .filter(|g| g["complete_four"] == true)
        .count();
    let edited = arm
        .groups
        .iter()
        .filter(|g| g["edited_pair_exact"] == true)
        .count();
    let unaffected = arm
        .groups
        .iter()
        .filter(|g| g["unaffected_pair_exact"] == true)
        .count();
    let count = |name: &str, n| reported["summary"][name] == n;
    need(
        count("rows", arm.rows.len())
            && count("article_groups", arm.groups.len())
            && count("exact_through_eos", exact)
            && count("decoded_exact_through_eos", decoded)
            && count("natural_eos", eos)
            && count("complete_four", complete)
            && count("decoded_complete_four", decoded_groups)
            && count("edited_pairs_exact", edited)
            && count("unaffected_pairs_exact", unaffected),
        "grade summary differs from joined rows",
    )?;
    let mut stops = BTreeMap::new();
    for row in array(&reported["rows"])? {
        *stops
            .entry(row["stop"].as_str().ok_or("missing stop")?)
            .or_insert(0usize) += 1;
    }
    Ok(
        val!({"exact_replies_through_eos":exact,"decoded_exact_replies_through_eos":decoded,
        "complete_four_reply_groups":complete,"decoded_complete_four_reply_groups":decoded_groups,
        "affected_pairs_exact":edited,"unaffected_pairs_exact":unaffected,"stop":stops}),
    )
}

fn compare_rows(native: &Arm, count: &Arm, truth: &[packet::TruthRow]) -> Result<Value> {
    let mut movements: [BTreeMap<String, usize>; 3] = Default::default();
    let mut first_wrong: [BTreeMap<usize, usize>; 2] = Default::default();
    for ((a, b), label) in native.rows.iter().zip(&count.rows).zip(truth) {
        let measured = grade::compare_errors(&a.emitted, &label.target, &b.emitted);
        let movement = measured["first_wrong_movement"]
            .as_str()
            .ok_or("missing measured first error movement")?;
        for i in [
            0,
            if label.slot == label.edited_slot {
                1
            } else {
                2
            },
        ] {
            *movements[i].entry(movement.to_owned()).or_insert(0) += 1;
        }
        for (hist, name) in first_wrong
            .iter_mut()
            .zip(["first_wrong", "frozen_first_wrong"])
        {
            if let Some(at) = measured[name]["index"].as_u64() {
                *hist.entry(usize::try_from(at)?).or_insert(0) += 1;
            }
        }
    }
    let [all, affected, unaffected] = movements;
    Ok(
        val!({"native_against_count_first_wrong_movement":{"all":all,"affected":affected,"unaffected":unaffected},
        "first_wrong_position":{"native":first_wrong[0],"count":first_wrong[1]},
        "reply_exact_through_eos_cells":cells(native.rows.iter().zip(&count.rows).map(|(a,b)|(a.exact,b.exact))),
        "reply_decoded_exact_through_eos_cells":cells(native.rows.iter().zip(&count.rows).map(|(a,b)|(a.decoded_exact,b.decoded_exact)))}),
    )
}

fn cross_compare(
    tok: &ByteBpeTokenizer,
    projection: &packet::Projection,
    truth: &packet::Truth,
    truth_sha: &str,
    n: &Value,
    c: &Value,
    groups: usize,
) -> Result<Value> {
    need(
        n["schema"] == GRADE
            && n["parent_sha256"] == PARENT
            && n["article_groups"] == groups
            && n["source_sha256"] == truth.source_sha256
            && c["schema"] == COUNT_GRADE
            && [n, c].iter().all(|g| {
                g["cohort"] == truth.cohort
                    && g["cap"] == CAP
                    && g["projection_sha256"] == truth.projection_sha256
                    && g["truth_sha256"] == truth_sha
            }),
        "grades differ in cohort, cap, authenticated prompt projection or targets",
    )?;
    let na = get_arms(n, &NATIVE_ARMS)?;
    let ca = get_arms(c, &COUNT_ARMS)?;
    let deployments = count_deployments(c)?;
    let mut receipts = Vec::new();
    for (i, a) in na.iter().enumerate() {
        let r = &a["receipt"];
        let checkpoint = hash(&r["checkpoint_sha256"])?;
        hash(&r["manifest_sha256"])?;
        hash(&r["capture_sha256"])?;
        need(
            i != 0 || checkpoint == PARENT,
            "wrong frozen native artifact",
        )?;
        receipts.push(r);
    }
    if let Some(gate) = &truth.train_release {
        let gate = serde_json::to_value(gate)?;
        need(
            receipts
                .iter()
                .map(|r| r["checkpoint_sha256"].as_str())
                .eq(array(&gate["checkpoint_sha256_by_arm"])?
                    .iter()
                    .map(Value::as_str))
                && is_sha(gate["train_grade_sha256"].as_str().unwrap_or("")),
            "transfer grade does not use the saved TRAIN artifacts",
        )?;
    }
    let checked_count = ca
        .iter()
        .map(|a| validate_arm(tok, &projection.rows, &truth.rows, a, true))
        .collect::<Result<Vec<_>>>()?;
    let same_suffix = projection
        .rows
        .chunks_exact(4)
        .zip(truth.rows.chunks_exact(4))
        .map(|(prompts, labels)| {
            let edited = labels[0].edited_slot;
            let before = full_suffix(&prompts[edited].prefix);
            before.is_some() && before == full_suffix(&prompts[edited + 2].prefix)
        })
        .collect::<Vec<_>>();
    let same_suffix_complete = |arm: &Arm| {
        arm.groups
            .iter()
            .zip(&same_suffix)
            .filter(|(group, same)| **same && group["edited_pair_exact"] == true)
            .count()
    };
    let mut comparisons = Vec::new();
    for (i, (native, cidx)) in na.iter().zip(COUNT_MAP).enumerate() {
        let a = validate_arm(tok, &projection.rows, &truth.rows, native, false)?;
        let b = &checked_count[cidx];
        let events = if i == 0 { 0 } else { 20928 };
        let eos = if i == 0 { 0 } else { 3072 };
        comparisons.push(val!({"native_arm":NATIVE_ARMS[i],"count_arm":COUNT_ARMS[cidx],
            "native_receipt":receipts[i],"count_deployment":deployments[cidx],
            "native_outcome":endpoint(&a,native)?,"count_outcome":endpoint(b,&ca[cidx])?,
            "reply_pairs":compare_rows(&a,b,&truth.rows)?,
            "complete_four_group_discordance_native_over_count":grade::compare_groups(&a.groups,&b.groups)?,
            "decoded_complete_four_group_discordance_native_over_count":grade::compare_groups(&a.decoded_groups,&b.decoded_groups)?,
            "edited_pairs_exact_at_identical_final_64":{"native":same_suffix_complete(&a),"count":same_suffix_complete(b)},
            "nominal_4411_supervised_events_per_endpoint":events,
            "nominal_4411_eos_events_per_endpoint":eos}));
    }
    Ok(
        val!({"schema":"uor-r4.4411-native-count-comparison/1","cohort":truth.cohort,"rows_per_endpoint":truth.rows.len(),
        "article_groups":groups,"cap":CAP,"projection_sha256":truth.projection_sha256,"truth_sha256":truth_sha,
        "edited_pairs_with_identical_final_64":same_suffix.iter().filter(|&&x|x).count(),
        "nominal_matching":{"native_train_go_sha256":TRAIN_GO,"base_count_global_sha256":BASE_COUNT,
            "count_training_manifest_sha256":deployments[0]["training_manifest_sha256"],
            "native_deployment_bytes":{"checkpoint":21734468,"tokenizer":265393,"manifest":274,"total":22000135},
            "base_supervised_target_events_per_endpoint":231237104,"crossed_4408_target_events_per_endpoint":27648,
            "crossed_4408_eos_events_per_endpoint":6144,"fitted_4411_epochs":32,"fitted_4411_targets_per_epoch":654,
            "fitted_4411_eos_per_epoch":96,"native_base_stage_3_sft_eos_loss_multiplier":4,
            "native_4411_increment_eos_loss_multiplier":1,"count_votes_per_supervised_event":1},
        "descriptive_only":true,"comparisons":comparisons}),
    )
}

fn scored_transfer_seal(grade: &Path, grade_pin: &str, seal_pin: &str) -> Result<()> {
    let run = grade.parent().ok_or("missing transfer run directory")?;
    need(
        grade.file_name().is_some_and(|name| name == "grade.json"),
        "expected the native transfer run's grade.json",
    )?;
    let seal = pinned(&run.join("SEALED"), seal_pin)?;
    let manifest_pin = std::str::from_utf8(&seal)?
        .strip_suffix("  members.sha256\n")
        .ok_or("wrong native transfer seal")?;
    let manifest = pinned(&run.join("members.sha256"), manifest_pin)?;
    let members = std::str::from_utf8(&manifest)?;
    let contains = |pin: &str, name: &str| {
        members.lines().any(|line| {
            line.split_once("  ").is_some_and(|(digest, path)| {
                digest == pin && path.strip_prefix("./").unwrap_or(path) == name
            })
        })
    };
    need(
        contains(grade_pin, "grade.json")
            && contains(&sha(b"0\n"), "exit-code")
            && pinned(&run.join("exit-code"), &sha(b"0\n"))? == b"0\n",
        "native transfer grade is not a completed sealed run member",
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [cohort, token, packet_dir, members, native, native_pin, count, count_pin, out, release @ ..] =
        args.as_slice()
    else {
        return Err(concat!(
            "usage: compare train|transfer TOKENIZER PACKET MEMBERS_SHA NATIVE_GRADE SHA ",
            "COUNT_GRADE SHA NEW_OUTPUT [NATIVE_TRAIN_GRADE SHA NATIVE_TRANSFER_SEAL_SHA]"
        )
        .into());
    };
    let (groups, origin) = match (cohort.as_str(), release) {
        ("train", []) => {
            need(members == TRAIN_MEMBERS, "unexpected TRAIN packet pin")?;
            (TRAIN, None)
        }
        ("transfer", [train, train_pin, seal_pin]) => {
            let decision: Value = read(&pinned(Path::new(train),train_pin)?)?;
            grade::check_native_decision(&decision,false)?;
            scored_transfer_seal(Path::new(native),native_pin,seal_pin)?;
            (TRANSFER, Some((train_pin, seal_pin)))
        }
        _ => return Err("TRAIN requires no transfer arguments. Transfer requires the prior native TRAIN grade and sealed native score".into()),
    };
    let n: Value = read(&pinned(Path::new(native), native_pin)?)?;
    if cohort == "transfer" {
        grade::check_native_decision(&n, true)?;
    }
    let c: Value = read(&pinned(Path::new(count), count_pin)?)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(token), TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let packet_dir = Path::new(packet_dir);
    pinned(&packet_dir.join("members.sha256"), members)?;
    let (p, t, truth_sha) = packet::load(packet_dir, cohort, groups, &tok)?;
    if let Some((train_pin, _)) = origin {
        let prior = serde_json::to_value(&t.train_release)?;
        need(
            prior["train_grade_sha256"] == *train_pin,
            "held packet was opened under a different TRAIN grade",
        )?;
    } else {
        need(
            t.rows.iter().map(|r| r.target.len()).sum::<usize>() == 654 && t.rows.len() == 96,
            "registered TRAIN target exposure differs",
        )?;
    }
    let mut out_val = cross_compare(&tok, &p, &t, &truth_sha, &n, &c, groups)?;
    out_val["inputs_sha256"] = val!({"native_grade":native_pin,"count_grade":count_pin,
        "packet_members":members,"tokenizer":TOKENIZER});
    if let Some((train_pin, seal_pin)) = origin {
        out_val["inputs_sha256"]["qualified_native_train_grade"] = val!(train_pin);
        out_val["inputs_sha256"]["native_transfer_run_seal"] = val!(seal_pin);
        out_val["native_transfer_pass"] = n["transfer_pass"].clone();
    }
    create(Path::new(out), &json(&out_val)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixtures() -> (
        ByteBpeTokenizer,
        packet::Projection,
        packet::Truth,
        Value,
        Value,
    ) {
        let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(
            br#"{
            "pre_tokenizer":{"type":"ByteLevel","add_prefix_space":false},
            "model":{"type":"BPE","vocab":{"a":0,"b":1,"c":2,"d":3,"e":4,"f":5},"merges":[]}}"#,
        )
        .unwrap();
        let prompts = (0..96)
            .map(|i| packet::Prompt {
                id: i,
                prefix: vec![0, 10 + i as u16],
                messages: [packet::Turn {
                    role: "user".into(),
                    content: format!("Synthetic prompt {i}"),
                }],
            })
            .collect::<Vec<_>>();
        let rows = prompts
            .iter()
            .map(|p| {
                let id = p.id;
                let edited_slot = id / 4 % 2;
                let slot = id % 2;
                let version = id % 4 / 2;
                let target = if version == 1 && slot == edited_slot {
                    4
                } else {
                    2 + slot as u16
                };
                packet::TruthRow {
                    id,
                    group_id: format!("article-{}", id / 4),
                    version,
                    slot,
                    edited_slot,
                    prefix_u16le_sha256: ids_sha(&p.prefix),
                    target: vec![target, 1],
                    human_answer: tok.decode(&[u32::from(target)]),
                }
            })
            .collect::<Vec<_>>();
        let projection = read(
            &serde_json::to_vec(
                &val!({"schema":PROJECTION,"tokenizer_sha256":TOKENIZER,"rows":prompts}),
            )
            .unwrap(),
        )
        .unwrap();
        let truth = packet::Truth {
            schema: TRUTH.into(),
            cohort: "train".into(),
            source_sha256: "c".repeat(64),
            projection_sha256: "a".repeat(64),
            rows,
            article_hashes: vec![],
            question_hashes: vec![],
            passage_hashes: vec![],
            train_release: None,
        };
        let arm = |arm: &str, count: bool| {
            let win = usize::from(count);
            let make_row = |t: &packet::TruthRow| {
                let exact = t.id / 4 == win;
                let (emitted, stop) = if exact {
                    (t.target.clone(), "eos")
                } else if count {
                    (vec![t.target[0]], "miss")
                } else {
                    (vec![5, 1], "eos")
                };
                let content = emitted
                    .iter()
                    .take_while(|&&i| i > 1)
                    .copied()
                    .map(u32::from)
                    .collect::<Vec<_>>();
                let bytes = tok.decode_bytes(&content);
                let n = emitted.len();
                val!({"id":t.id,"group_id":t.group_id,"version":t.version,"slot":t.slot,"edited_slot":t.edited_slot,
                    "target":t.target,"emitted":emitted,"stop":stop,"natural_eos":stop=="eos",
                    "exact_through_eos":exact,"decoded_content_exact":bytes==t.human_answer.as_bytes(),
                    "decoded_exact_through_eos":exact,"response_bytes_sha256":sha(&bytes),
                    "effective_orders":vec![0;n],"winner_counts":vec![1;n]})
            };
            let groups=truth.rows.chunks_exact(4).enumerate().map(|(i,r)|{
                let exact=i==win;
                val!({"complete_four":exact,"group_id":r[0].group_id,"edited_slot":r[0].edited_slot,
                      "decoded_complete_four":exact,"edited_pair_exact":exact,"unaffected_pair_exact":exact})
            }).collect::<Vec<_>>();
            val!({"arm":arm,"rows":truth.rows.iter().map(make_row).collect::<Vec<_>>(),"groups":groups,
                "receipt":{"checkpoint_sha256":if arm=="frozen" {PARENT.into()} else {"f".repeat(64)},
                    "capture_sha256":"e".repeat(64),"manifest_sha256":"d".repeat(64)},
                "summary":{"rows":96,"article_groups":24,"exact_through_eos":4,"decoded_exact_through_eos":4,
                    "natural_eos":if count {4} else {96},"complete_four":1,"decoded_complete_four":1,
                    "edited_pairs_exact":1,"unaffected_pairs_exact":1}})
        };
        let native = val!({"schema":GRADE,"cohort":"train","article_groups":24,"cap":32,"parent_sha256":PARENT,
            "projection_sha256":truth.projection_sha256,"source_sha256":truth.source_sha256,"truth_sha256":"b".repeat(64),
            "arms":NATIVE_ARMS.map(|name|arm(name,false))});
        let count = val!({"schema":COUNT_GRADE,"cohort":"train","cap":32,"projection_sha256":truth.projection_sha256,
            "truth_sha256":"b".repeat(64),"capture_receipt_sha256":"0".repeat(64),
            "arms":COUNT_ARMS.map(|name|arm(name,true)),
            "deployments":COUNT_ARMS.map(|name|val!({"arm":name,"manifest_sha256":"0".repeat(64),
                "table_sha256":"1".repeat(64),"tokenizer_sha256":TOKENIZER,"training_manifest_sha256":"2".repeat(64),
                "bytes":{"manifest":358,"table":21734384,"tokenizer":265393,"total":22000135}}))});
        (tok, projection, truth, native, count)
    }

    #[test]
    fn aligned_arms_share_the_count_endpoint_with_matched_discordances() {
        let (tok, p, t, n, c) = fixtures();
        let result = cross_compare(&tok, &p, &t, &"b".repeat(64), &n, &c, 24).unwrap();
        let pairs = result["comparisons"].as_array().unwrap();
        assert_eq!(
            pairs
                .iter()
                .map(|v| v["count_arm"].as_str().unwrap())
                .collect::<Vec<_>>(),
            ["frozen", "aligned", "aligned", "aligned", "exchanged"]
        );
        for pair in pairs {
            let replies = &pair["reply_pairs"];
            assert_eq!(
                replies["reply_exact_through_eos_cells"],
                val!({"native_only":4,"count_only":4,"neither":88,"both":0})
            );
            assert_eq!(
                replies["native_against_count_first_wrong_movement"]["all"],
                val!({"repaired_to_exact":4,"regressed_from_exact":4,"earlier":88})
            );
            let groups = &pair["complete_four_group_discordance_native_over_count"];
            assert_eq!(groups["positive_discordant"], 1);
            assert_eq!(groups["negative_discordant"], 1);
            assert_eq!(pair["native_outcome"]["exact_replies_through_eos"], 4);
        }
        assert_eq!(
            pairs[3]["nominal_4411_supervised_events_per_endpoint"],
            20928
        );
        assert_eq!(pairs[0]["nominal_4411_supervised_events_per_endpoint"], 0);
    }

    #[test]
    fn rejects_relabels_permutations_and_false_receipts() {
        let (tok, p, t, n, c) = fixtures();
        let compare = |n: &Value, c: &Value| cross_compare(&tok, &p, &t, &"b".repeat(64), n, c, 24);
        let mut corrupt = c.clone();
        corrupt["arms"][1]["arm"] = val!("write");
        assert!(compare(&n, &corrupt).is_err());
        let mut corrupt = n.clone();
        corrupt["arms"].as_array_mut().unwrap().swap(1, 3);
        assert!(compare(&corrupt, &c).is_err());
        let mut corrupt = c.clone();
        corrupt["arms"][0]["rows"]
            .as_array_mut()
            .unwrap()
            .swap(0, 1);
        assert!(compare(&n, &corrupt).is_err());
        let mut corrupt = c.clone();
        corrupt["arms"][0]["groups"][0]["complete_four"] = val!(true);
        assert!(compare(&n, &corrupt).is_err());
        let mut corrupt = c.clone();
        corrupt["deployments"][1]["bytes"]["total"] = val!(22000134);
        assert!(compare(&n, &corrupt).is_err());
        let mut corrupt = c.clone();
        corrupt["projection_sha256"] = val!("3".repeat(64));
        assert!(compare(&n, &corrupt).is_err());
        assert!(grade::check_native_decision(&n, true).is_err());
    }

    #[test]
    fn identical_full_suffix_rejects_different_count_reply_or_stop() {
        let (_, mut projection, _, _, _) = fixtures();
        let suffix: Vec<u16> = (100..164).collect();
        projection.rows[0].prefix = [vec![0, 2], suffix.clone()].concat();
        projection.rows[1].prefix = [vec![0, 3, 4], suffix].concat();
        let mut rows = vec![val!({"emitted":[10,1],"stop":"eos"}); 2];
        assert!(check_count_suffixes(&projection.rows[..2], &rows).is_ok());
        rows[1]["emitted"][0] = val!(11);
        assert!(check_count_suffixes(&projection.rows[..2], &rows).is_err());
        rows[1] = val!({"emitted":[10,1],"stop":"miss"});
        assert!(check_count_suffixes(&projection.rows[..2], &rows).is_err());
    }

    #[test]
    fn transfer_requires_prior_train_qualification_and_accepts_a_scored_native_negative() {
        let group = |size: usize, n: usize| {
            (0..size)
                .map(|i| val!({"group_id":format!("article-{i}"),"complete_four":i<n}))
                .collect::<Vec<_>>()
        };
        let joint = group(50, 5);
        let frozen = group(50, 0);
        let paired = grade::compare_groups(&joint, &frozen).unwrap();
        let mut release = val!({"schema":GRADE,"cohort":"transfer","article_groups":50,"cap":32,"parent_sha256":PARENT,
         "transfer_pass":true,"joint_vs_frozen":paired,"joint_vs_exchanged":paired,
         "arms":NATIVE_ARMS.map(|name|val!({"arm":name,"groups":if name=="joint"{&joint}else{&frozen}}))});
        assert!(grade::check_native_decision(&release, true).is_ok());
        release["joint_vs_exchanged"]["one_sided_exact_p"]["numerator"] = val!(0);
        assert!(grade::check_native_decision(&release, true).is_err());
        let equal = grade::compare_groups(&frozen, &frozen).unwrap();
        release["joint_vs_frozen"] = equal.clone();
        release["joint_vs_exchanged"] = equal;
        release["arms"][3]["groups"] = val!(frozen);
        release["transfer_pass"] = val!(false);
        assert!(grade::check_native_decision(&release, true).is_ok());
        let joint = group(24, 2);
        let frozen = group(24, 0);
        let lead = grade::compare_groups(&joint, &frozen).unwrap();
        let mut train = val!({"schema":GRADE,"cohort":"train","article_groups":24,"cap":32,"parent_sha256":PARENT,
         "train_transfer_gate":true,"joint_vs_frozen":lead,"joint_vs_exchanged":lead,
         "arms":NATIVE_ARMS.map(|name|val!({"arm":name,"groups":if name=="joint"{&joint}else{&frozen}}))});
        assert!(grade::check_native_decision(&train, false).is_ok());
        train["train_transfer_gate"] = val!(false);
        assert!(grade::check_native_decision(&train, false).is_err());
    }
}
