use super::*;
use crate::packet::{Projection, Truth};
use serde::{Deserialize, Serialize};
use serde_json::{json as val, Value};
use std::collections::BTreeMap;

const ARMS: [&str; 5] = ["frozen", "write", "query", "joint", "exchanged"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}

#[derive(Serialize, Deserialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

#[derive(Serialize, Deserialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    response_bytes: Vec<u8>,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct TransferGate {
    train_grade_sha256: String,
    checkpoint_sha256_by_arm: [String; 5],
}

fn content_ids(ids: &[u16]) -> Vec<u32> {
    ids.iter()
        .take_while(|&&i| i > 1)
        .copied()
        .map(u32::from)
        .collect()
}

fn validate_capture(
    tok: &ByteBpeTokenizer,
    capture: &Capture,
    prompt: &packet::Prompt,
) -> Result<()> {
    let ids = &capture.emitted;
    let content = content_ids(ids);
    let stop = match ids.get(content.len()) {
        None if ids.len() == CAP => Some(Stop::Cap),
        Some(1) if ids.len() == content.len() + 1 => Some(Stop::Eos),
        Some(0) if ids.len() == content.len() + 1 => Some(Stop::InvalidBos),
        _ => None,
    };
    need(
        capture.id == prompt.id
            && capture.prefix_u16le_sha256 == ids_sha(&prompt.prefix)
            && (1..=CAP).contains(&ids.len())
            && ids.iter().all(|&i| i < 4096)
            && stop == Some(capture.stop)
            && capture.response_bytes == tok.decode_bytes(&content)
            && capture.state_boundaries.len() == content.len() + 1
            && capture.state_boundaries.iter().enumerate().all(|(i, b)| {
                b.tokens_seen == prompt.prefix.len() + i
                    && is_sha(&b.carry_i32le_sha256)
                    && is_sha(&b.shift_hist_i32le_sha256)
            }),
        "ordinary capture ID, bytes, boundary, termination or prefix mismatch",
    )
}

fn captures(
    tok: &ByteBpeTokenizer,
    folder: &Path,
    projection: &Projection,
) -> Result<(Value, Vec<Capture>)> {
    let manifest = fs::read(folder.join("manifest.json"))?;
    let manifest_data: Value = read(&manifest)?;
    let pin = manifest_data["checkpoint_sha256"]
        .as_str()
        .ok_or("manifest lacks checkpoint")?;
    need(
        manifest_data["schema"] == "uor-r4.butterfly-v4-chat/1"
            && manifest_data["tokenizer_sha256"] == TOKENIZER
            && manifest_data["dialogue_protocol"] == 2
            && manifest_data["bos_id"] == 0
            && manifest_data["eos_id"] == 1
            && manifest_data["vocab_size"] == 4096
            && is_sha(pin),
        "ordinary manifest identity mismatch",
    )?;
    let tape = fs::read(folder.join("capture.jsonl"))?;
    let captures: Vec<Capture> = lines(&tape)?;
    need(
        captures.len() == projection.rows.len(),
        "incomplete ordinary capture",
    )?;
    for (capture, prompt) in captures.iter().zip(&projection.rows) {
        validate_capture(tok, capture, prompt)?;
    }
    Ok((
        val!({"checkpoint_sha256":pin,"manifest_sha256":sha(&manifest),"capture_sha256":sha(&tape)}),
        captures,
    ))
}

fn first_wrong(observed: &[u16], expected: &[u16]) -> Option<usize> {
    let shared = observed
        .iter()
        .zip(expected)
        .take_while(|(a, b)| a == b)
        .count();
    (shared != observed.len() || shared != expected.len()).then_some(shared)
}

fn measure(observed: &[u16], expected: &[u16], frozen: &[u16]) -> Value {
    let current = first_wrong(observed, expected);
    let before = first_wrong(frozen, expected);
    let changed = match (before, current) {
        (None, None) => "both_exact",
        (Some(_), None) => "repaired_to_exact",
        (None, Some(_)) => "regressed_from_exact",
        (Some(a), Some(b)) if a < b => "later",
        (Some(a), Some(b)) if a > b => "earlier",
        (Some(a), Some(b)) if frozen.get(a) != observed.get(b) => "same_index_changed_id",
        _ => "unchanged_first_wrong",
    };
    let error = |ids: &[u16], at: Option<usize>| {
        at.map(|i| val!({"index":i,"expected":expected.get(i),"observed":ids.get(i)}))
    };
    val!({"first_wrong": error(observed,current),"frozen_first_wrong":error(frozen,before),"first_wrong_movement":changed})
}

fn loops(response: &[u16]) -> Vec<usize> {
    let n = response.iter().take_while(|&&i| i > 1).count();
    [1, 2, 3, 4]
        .into_iter()
        .filter(|&width| {
            n >= 3 * width
                && response[..n]
                    .windows(3 * width)
                    .any(|x| x[..width] == x[width..2 * width] && x[..width] == x[2 * width..])
        })
        .collect()
}

fn histogram(values: impl Iterator<Item = String>) -> BTreeMap<String, usize> {
    let mut hist = BTreeMap::new();
    for v in values {
        *hist.entry(v).or_default() += 1;
    }
    hist
}

fn grade_arm(
    tok: &ByteBpeTokenizer,
    truth: &Truth,
    received: &[Capture],
    baseline: &[Capture],
) -> Result<Value> {
    let mut rows = Vec::new();
    for (i, (r, t)) in received.iter().zip(&truth.rows).enumerate() {
        let raw_exact = r.emitted == t.target;
        let reply_exact = r
            .response_bytes
            .strip_prefix(b" ")
            .unwrap_or(&r.response_bytes)
            == t.human_answer.as_bytes();
        let censored = t.slot == t.edited_slot;
        let original_answer = &truth.rows[i / 4 * 4 + t.slot].target;
        let other_answer = &truth.rows[i ^ 1].target;
        let natural = r.stop == Stop::Eos;
        let first_error = first_wrong(&r.emitted, &t.target);
        let eos_at = r.emitted.len() - 1;
        rows.push(val!({
            "id":i,"group_id":t.group_id,"version":t.version,"slot":t.slot,"edited_slot":t.edited_slot,
            "reference_changes":censored,"exact_through_eos":raw_exact && natural,
            "decoded_content_exact":reply_exact,"decoded_exact_through_eos":reply_exact && natural,
            "target":t.target,"emitted":r.emitted,"stop":r.stop,"natural_eos":natural,
            "response_bytes_sha256":sha(&r.response_bytes),
            "follows_original_exactly":r.emitted==*original_answer && natural,
            "follows_other_question_exactly":r.emitted==*other_answer && natural,
            "premature_eos":natural && first_error == Some(eos_at) && eos_at < t.target.len()-1,
            "eos_after_wrong_content":natural && first_error.is_some_and(|i| i < eos_at),
            "emission_changed_from_frozen":r.emitted!=baseline[i].emitted,
            "repeating_token_block_widths_at_least_three_cycles":loops(&r.emitted),
            "error":measure(&r.emitted,&t.target,&baseline[i].emitted),
            "first_wrong_decoded":first_error.map(|at| {
                let show = |id: Option<&u16>| id.map(|&id| tok.decode(&[u32::from(id)]));
                val!({"index":at,"expected_piece":show(t.target.get(at)),"observed_piece":show(r.emitted.get(at))})
            }),
        }));
    }
    let mut groups = Vec::new();
    for (index, g) in rows.chunks_exact(4).enumerate() {
        let base = &truth.rows[index * 4];
        let changed = base.edited_slot;
        let stable = changed ^ 1;
        let gold_edit = &truth.rows[index * 4 + changed].target;
        let gold_new = &truth.rows[index * 4 + changed + 2].target;
        let gold_stable = &truth.rows[index * 4 + stable].target;
        need(
            gold_edit != gold_new
                && gold_stable == &truth.rows[index * 4 + stable + 2].target
                && truth.rows[index * 4].target != truth.rows[index * 4 + 1].target
                && truth.rows[index * 4 + 2].target != truth.rows[index * 4 + 3].target,
            "truth does not have exactly one changed fact and two distinct answers",
        )?;
        let exact = |i: usize| g[i]["exact_through_eos"] == true;
        groups.push(val!({
            "group_id":base.group_id,"edited_slot":changed,"complete_four":g.iter().all(|r|r["exact_through_eos"]==true),
            "decoded_complete_four":g.iter().all(|r|r["decoded_exact_through_eos"]==true),
            "edited_pair_exact":exact(changed)&&exact(changed+2),
            "unaffected_pair_exact":exact(stable)&&exact(stable+2),
            "edited_answer_switched":g[changed]["emitted"]!=g[changed+2]["emitted"],
            "unaffected_answer_changed":g[stable]["emitted"]!=g[stable+2]["emitted"],
            "edited_original_exact":exact(changed),"edited_after_edit_exact":exact(changed+2),
            "unaffected_original_exact":exact(stable),"unaffected_after_edit_exact":exact(stable+2),
        }));
    }
    let count = |r: &[Value], key: &str| r.iter().filter(|x| x[key] == true).count();
    Ok(val!({
        "summary":{
            "rows":rows.len(),"article_groups":groups.len(),"complete_four":count(&groups,"complete_four"),
            "decoded_complete_four":count(&groups,"decoded_complete_four"),
            "edited_pairs_exact":count(&groups,"edited_pair_exact"),
            "unaffected_pairs_exact":count(&groups,"unaffected_pair_exact"),
            "affected_original_exact":count(&groups,"edited_original_exact"),
            "affected_after_edit_exact":count(&groups,"edited_after_edit_exact"),
            "unaffected_original_exact":count(&groups,"unaffected_original_exact"),
            "unaffected_after_edit_exact":count(&groups,"unaffected_after_edit_exact"),
            "exact_through_eos":count(&rows,"exact_through_eos"),
            "decoded_exact_through_eos":count(&rows,"decoded_exact_through_eos"),
            "decoded_content_exact":count(&rows,"decoded_content_exact"),
            "natural_eos":count(&rows,"natural_eos"),
            "premature_eos":count(&rows,"premature_eos"),"eos_after_wrong_content":count(&rows,"eos_after_wrong_content"),
            "stop":histogram(rows.iter().filter_map(|r|r["stop"].as_str().map(str::to_owned))),
            "first_wrong_movement":histogram(rows.iter().filter_map(|r|r["error"]["first_wrong_movement"].as_str().map(str::to_owned))),
            "repetition_rows":rows.iter().filter(|r|r["repeating_token_block_widths_at_least_three_cycles"].as_array().is_some_and(|a|!a.is_empty())).count(),
        },
        "groups":groups,"rows":rows,
    }))
}

fn tail(n: usize, limit: usize) -> u64 {
    let mut choose = 1;
    let mut total = u64::from(limit == 0);
    for i in 1..=n {
        choose = choose * (n - i + 1) as u64 / i as u64;
        if i >= limit {
            total += choose;
        }
    }
    total
}

// The exact sign test uses rational counts. The descriptive discordant win-share
// interval inverts two tails on a permille grid with Q56 arithmetic.
fn conditional_interval(n: usize, wins: usize) -> [u16; 2] {
    if n == 0 {
        return [0, 1000];
    }
    const ONE: u128 = 1 << 56;
    let get_upper = |hit: usize, threshold: usize| {
        let mut buckets = vec![0_u128; n + 1];
        buckets[0] = ONE;
        for turn in 0..n {
            for j in (1..=turn + 1).rev() {
                buckets[j] =
                    (buckets[j] * (1000 - hit) as u128 + buckets[j - 1] * hit as u128 + 500) / 1000;
            }
            buckets[0] = (buckets[0] * (1000 - hit) as u128 + 500) / 1000;
        }
        buckets[threshold..].iter().sum::<u128>()
    };
    let edge = |threshold| {
        (0..=1000)
            .find(|&p| 40 * get_upper(p, threshold) >= ONE)
            .unwrap_or(1000)
            .saturating_sub(1) as u16
    };
    [edge(wins), 1000 - edge(n - wins)]
}

fn paired(candidate: &[Value], baseline: &[Value]) -> Result<Value> {
    need(
        candidate.len() == baseline.len() && baseline.len() <= 50,
        "unmatched or oversized paired group roster",
    )?;
    let mut cells = [0usize; 4];
    for (a, b) in candidate.iter().zip(baseline) {
        need(
            a["group_id"] == b["group_id"],
            "paired article identities differ",
        )?;
        let x = usize::from(a["complete_four"] == true);
        let y = usize::from(b["complete_four"] == true);
        cells[x * 2 + y] += 1;
    }
    let [neither, negative, positive, both] = cells;
    let discordant = positive + negative;
    let numerator = tail(discordant, positive);
    let denominator = 1_u64 << discordant;
    Ok(
        val!({"positive_discordant":positive,"negative_discordant":negative,"both":both,"neither":neither,
        "net_complete_groups":positive as i64-negative as i64,"one_sided_exact_p":{"numerator":numerator,"denominator":denominator},
        "p_at_most_0_05":20*numerator<=denominator,
        "discordant_win_share_95_percent_interval_permille_outward":conditional_interval(discordant,positive)}),
    )
}

pub fn run(
    tok: &ByteBpeTokenizer,
    cohort: &str,
    count: usize,
    packet_dir: &Path,
    folders: [&Path; 5],
    output: &Path,
    frozen_pin: &str,
) -> Result<()> {
    let (projection, truth, truth_sha) = packet::load(packet_dir, cohort, count, tok)?;
    let sources = folders
        .into_iter()
        .map(|p| captures(tok, p, &projection))
        .collect::<Result<Vec<_>>>()?;
    need(
        sources[0].0["checkpoint_sha256"] == frozen_pin,
        "unexpected frozen checkpoint",
    )?;
    if let Some(release) = &truth.train_release {
        need(
            is_sha(&release.train_grade_sha256)
                && release
                    .checkpoint_sha256_by_arm
                    .iter()
                    .zip(&sources)
                    .all(|(expected, (receipt, _))| receipt["checkpoint_sha256"] == *expected),
            "transfer checkpoint differs from the qualified TRAIN checkpoint",
        )?;
    }
    let frozen = &sources[0].1;
    let mut arms = Vec::new();
    for (name, (receipt, tape)) in ARMS.into_iter().zip(&sources) {
        let mut arm = grade_arm(tok, &truth, tape, frozen)?;
        arm["arm"] = val!(name);
        arm["receipt"] = receipt.clone();
        arms.push(arm);
    }
    let groups = |arm: usize| {
        arms[arm]["groups"]
            .as_array()
            .ok_or("missing graded groups")
    };
    let to_frozen = paired(groups(3)?, groups(0)?)?;
    let to_exchanged = paired(groups(3)?, groups(4)?)?;
    let lead = |p: &Value| p["net_complete_groups"].as_i64().unwrap_or(0) >= 2;
    let transfer_pass = |p: &Value| {
        p["p_at_most_0_05"] == true && p["net_complete_groups"].as_i64().is_some_and(|n| n > 0)
    };
    create(
        output,
        &json(&val!({
            "schema":GRADE,"cohort":cohort,"article_groups":count,"cap":CAP,"parent_sha256":frozen_pin,
            "projection_sha256":truth.projection_sha256,"truth_sha256":truth_sha,"source_sha256":truth.source_sha256,
            "train_transfer_gate":cohort=="train" && lead(&to_frozen) && lead(&to_exchanged),
            "transfer_pass":cohort=="transfer" && transfer_pass(&to_frozen) && transfer_pass(&to_exchanged),
            "joint_vs_frozen":to_frozen,"joint_vs_exchanged":to_exchanged,"arms":arms,
        }))?,
    )
}

pub fn preflight_transfer(bytes: &[u8], truth: &Truth, train: &Path) -> Result<TransferGate> {
    let grade: Value = read(bytes)?;
    let arms = grade["arms"].as_array().ok_or("missing TRAIN grade arms")?;
    need(
        grade["schema"] == GRADE
            && grade["cohort"] == "train"
            && grade["article_groups"] == TRAIN
            && grade["cap"] == CAP
            && grade["parent_sha256"] == PARENT
            && grade["projection_sha256"] == truth.projection_sha256
            && grade["truth_sha256"] == sha(&fs::read(train.join("truth.json"))?)
            && grade["source_sha256"] == truth.source_sha256
            && arms
                .iter()
                .map(|a| a["arm"].as_str())
                .eq(ARMS.into_iter().map(Some))
            && grade["train_transfer_gate"] == true,
        "sealed TRAIN gate did not qualify transfer",
    )?;
    let joint = arms[3]["groups"]
        .as_array()
        .ok_or("missing joint group outcomes")?;
    for (index, key) in [(0, "joint_vs_frozen"), (4, "joint_vs_exchanged")] {
        let metric = paired(
            joint,
            arms[index]["groups"]
                .as_array()
                .ok_or("missing comparison outcomes")?,
        )?;
        need(
            joint.len() == TRAIN
                && joint
                    .iter()
                    .zip(truth.rows.chunks_exact(4))
                    .all(|(a, b)| a["group_id"] == b[0].group_id)
                && grade[key] == metric
                && metric["net_complete_groups"]
                    .as_i64()
                    .is_some_and(|n| n >= 2),
            "paired TRAIN recomputation did not qualify transfer",
        )?;
    }
    let mut checkpoint_sha256_by_arm = [const { String::new() }; 5];
    for (expected, arm) in checkpoint_sha256_by_arm.iter_mut().zip(arms) {
        let receipt = &arm["receipt"];
        let pin = receipt["checkpoint_sha256"]
            .as_str()
            .filter(|s| is_sha(s))
            .ok_or("missing checkpoint pin in TRAIN grade")?;
        need(
            ["manifest_sha256", "capture_sha256"]
                .iter()
                .all(|&k| receipt[k].as_str().is_some_and(is_sha)),
            "missing ordinary capture identity in TRAIN grade",
        )?;
        *expected = pin.to_owned();
    }
    need(
        checkpoint_sha256_by_arm[0] == PARENT,
        "TRAIN frozen receipt differs from frozen parent",
    )?;
    Ok(TransferGate {
        train_grade_sha256: sha(bytes),
        checkpoint_sha256_by_arm,
    })
}

fn synthetic_row(
    tok: &ByteBpeTokenizer,
    p: &packet::Prompt,
    emitted: Vec<u16>,
    stop: Stop,
) -> Capture {
    let content = content_ids(&emitted);
    Capture {
        id: p.id,
        prefix_u16le_sha256: ids_sha(&p.prefix),
        response_bytes: tok.decode_bytes(&content),
        emitted,
        stop,
        state_boundaries: (0..=content.len())
            .map(|i| Boundary {
                tokens_seen: p.prefix.len() + i,
                carry_i32le_sha256: "a".repeat(64),
                shift_hist_i32le_sha256: "b".repeat(64),
            })
            .collect(),
    }
}

fn synthetic_source() -> Result<Vec<u8>> {
    let mut groups = Vec::new();
    for (i, (article, answers, alternative, slot)) in [
        ("orchard", ["violet", "gold"], "green", 0),
        ("studio", ["copper", "silver"], "glass", 1),
    ]
    .into_iter()
    .enumerate()
    {
        let make = |a: [&str; 2]| {
            format!(
                "The {article} has a {} entrance and a {} window.",
                a[0], a[1]
            )
        };
        let passage = make(answers);
        let mut edited = answers;
        edited[slot] = alternative;
        let edited_passage = make(edited);
        let mut qs = Vec::new();
        for (q, feature) in ["entrance", "window"].into_iter().enumerate() {
            let start = passage.find(answers[q]).ok_or("synthetic answer offset")?;
            let edited_start = edited_passage
                .find(edited[q])
                .ok_or("synthetic edited answer offset")?;
            qs.push(val!({"id":format!("fixture-{i}-{q}"),"question":format!("What material or color describes the {feature} of the {article}?"),
                "answer":answers[q],"edited_answer":edited[q],"start":start,"end":start+answers[q].len(),
                "edited_start":edited_start,"edited_end":edited_start+edited[q].len()}));
        }
        groups.push(
            val!({"id":format!("fixture-{i}"),"article":article,"paragraph_index":i,
            "passage":passage,"edited_passage":edited_passage,"edited_slot":slot,"questions":qs}),
        );
    }
    jsonl(&groups)
}

pub fn controls(tok: &ByteBpeTokenizer, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let packet_path = out.join("packet");
    let source = synthetic_source()?;
    let mut invalid: Vec<Value> = lines(&source)?;
    invalid[0]["edited_passage"] = val!("changed outside fact span");
    need(
        packet::build(
            tok,
            &jsonl(&invalid)?,
            "synthetic",
            2,
            None,
            None,
            &out.join("bad-fact"),
        )
        .is_err(),
        "accepted bad fact edit",
    )?;
    let mut duplicate: Vec<Value> = lines(&source)?;
    duplicate[1]["article"] = duplicate[0]["article"].clone();
    need(
        packet::build(
            tok,
            &jsonl(&duplicate)?,
            "synthetic",
            2,
            None,
            None,
            &out.join("duplicate"),
        )
        .is_err(),
        "accepted duplicate article",
    )?;
    packet::build(tok, &source, "synthetic", 2, None, None, &packet_path)?;
    let (projection, truth, _) = packet::load(&packet_path, "synthetic", 2, tok)?;
    need(
        packet::build(
            tok,
            &source,
            "transfer",
            2,
            Some(&truth),
            None,
            &out.join("overlap"),
        )
        .is_err(),
        "accepted transfer overlap",
    )?;
    let folders = [
        "perfect",
        "fixed-original",
        "question-switch",
        "wrong-eos",
        "cap",
    ]
    .map(|n| out.join(n));
    for (mode, path) in folders.iter().enumerate() {
        fs::create_dir(path)?;
        let capture = projection
            .rows
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let t = &truth.rows[i];
                let target = match mode {
                    0 => t.target.clone(),
                    1 => truth.rows[i / 4 * 4 + i % 2].target.clone(),
                    2 => truth.rows[i ^ 1].target.clone(),
                    3 => vec![1],
                    _ => vec![t.target[0]; CAP],
                };
                synthetic_row(
                    tok,
                    p,
                    target,
                    if mode == 4 { Stop::Cap } else { Stop::Eos },
                )
            })
            .collect::<Vec<_>>();
        create(&path.join("capture.jsonl"), &jsonl(&capture)?)?;
        let pin = if mode == 0 {
            PARENT.to_owned()
        } else {
            format!("{mode:064x}")
        };
        create(
            &path.join("manifest.json"),
            &json(
                &val!({"schema":"uor-r4.butterfly-v4-chat/1","tokenizer_sha256":TOKENIZER,
            "dialogue_protocol":2,"bos_id":0,"eos_id":1,"vocab_size":4096,"checkpoint_sha256":pin}),
            )?,
        )?;
    }
    let grade_path = out.join("grade.json");
    run(
        tok,
        "synthetic",
        2,
        &packet_path,
        folders.each_ref().map(|p| p.as_path()),
        &grade_path,
        PARENT,
    )?;
    let grade: Value = read(&fs::read(&grade_path)?)?;
    let groups = |a: usize| grade["arms"][a]["summary"]["complete_four"].as_u64();
    let arms = &grade["arms"];
    need(
        groups(0) == Some(2)
            && (1..5).all(|i| groups(i) == Some(0))
            && arms[1]["summary"]["unaffected_pairs_exact"] == 2
            && arms[1]["summary"]["edited_pairs_exact"] == 0
            && arms[2]["summary"]["exact_through_eos"] == 0
            && arms[3]["summary"]["natural_eos"] == 8
            && arms[3]["rows"][0]["error"]["first_wrong"]["index"] == 0
            && arms[4]["summary"]["stop"]["cap"] == 8
            && arms[4]["summary"]["natural_eos"] == 0,
        "ordinary exact-four controls failed",
    )?;
    let p = &projection.rows[0];
    let mut invalid_stop = synthetic_row(tok, p, vec![truth.rows[0].target[0]; CAP], Stop::Eos);
    need(
        validate_capture(tok, &invalid_stop, p).is_err(),
        "accepted declared EOS without emitted EOS",
    )?;
    invalid_stop.stop = Stop::Cap;
    invalid_stop
        .response_bytes
        .extend_from_slice(b" <|endoftext|>");
    need(
        validate_capture(tok, &invalid_stop, p).is_err(),
        "accepted fake EOS response bytes",
    )?;
    let mut reordered = synthetic_row(tok, p, vec![1], Stop::Eos);
    reordered.id = 1;
    need(
        validate_capture(tok, &reordered, p).is_err(),
        "accepted mismatched prompt join",
    )?;
    let mut bad_receipt = synthetic_row(tok, p, vec![1], Stop::Eos);
    bad_receipt.state_boundaries[0].tokens_seen = 0;
    need(
        validate_capture(tok, &bad_receipt, p).is_err(),
        "accepted bad boundary receipt",
    )?;
    let baseline = (0..50)
        .map(|i| val!({"group_id":i,"complete_four":false}))
        .collect::<Vec<_>>();
    for (wins, pass) in [(4, false), (5, true)] {
        let candidate = (0..50)
            .map(|i| val!({"group_id":i,"complete_four":i<wins}))
            .collect::<Vec<_>>();
        let comparison = paired(&candidate, &baseline)?;
        need(
            comparison["one_sided_exact_p"]["numerator"] == 1
                && comparison["one_sided_exact_p"]["denominator"] == (1_u64 << wins)
                && comparison["p_at_most_0_05"] == pass,
            "exact paired sign control failed",
        )?;
    }
    need(
        preflight_transfer(&fs::read(&grade_path)?, &truth, &packet_path).is_err(),
        "synthetic result opened transfer",
    )?;
    create(
        &out.join("controls.json"),
        &json(&val!({"schema":"uor-r4.4411-panel-controls/1",
        "exact_four":{"perfect":2,"fixed_original":0,"question_exchanged":0,"wrong_eos":0,"cap":0},
        "first_wrong":true,"fake_eos_rejected":true,"wrong_join_rejected":true,"bad_boundary_rejected":true,
        "bad_fact_edit_rejected":true,"duplicate_rejected":true,"train_transfer_overlap_rejected":true,
        "exact_paired_threshold":[{"positive":4,"p":"1/16","passes":false},{"positive":5,"p":"1/32","passes":true}],
        "synthetic_grade_cannot_open_transfer":true}))?,
    )
}
