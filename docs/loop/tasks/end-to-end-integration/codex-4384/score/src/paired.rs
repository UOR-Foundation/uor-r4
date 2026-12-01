use super::*;
use serde_json::{json, Value};

const HISTORICAL_RANKS: &str = "58ad0d2df35fc45e0885ac510bfd7b639409d80882d2e178c862b821ba7fce5a";
const FIT: &str = "fit.json";
const STEPS: &str = "fit-steps.jsonl";
const FIT_SCHEDULE: &str = "schedule.jsonl";
const RANKS: &str = "ranks.jsonl";
const PICKS: &str = "predictions.jsonl";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Step {
    pass: usize,
    pair_id: String,
    case_id: String,
    side: String,
    arm: Arm,
    target: ScheduleSource,
    target_pick: usize,
    designated_rival: ScheduleSource,
    gate_before_sha256: String,
    gate_after_sha256: String,
    accepted: bool,
    loss_before: u64,
    candidate_loss: u64,
    changed_gate_words: usize,
    rival_pick: usize,
    pick_before: usize,
    pick_after: usize,
}

fn map_site(input: &Input, ordinal: usize, source: &ScheduleSource) -> bool {
    ordinal
        .checked_sub(1)
        .and_then(|index| input.candidates.get(index))
        .is_some_and(|site| {
            site.absolute == source.prefix_index
                && site.id == source.token_id
                && site.role == "user"
                && site.absolute < input.prefix.len().saturating_sub(1)
                && input.prefix.get(site.absolute) == Some(&site.id)
        })
}

fn verify_step(
    step: &Step,
    pass: usize,
    pair: &Schedule,
    side: &str,
    arm: Arm,
    input: &Input,
    before: &str,
) -> Result<()> {
    let (own, other) = if side == "a" {
        (&pair.a, &pair.b)
    } else {
        (&pair.b, &pair.a)
    };
    let (target, rival) = if arm == Arm::Aligned {
        (&own.source, &other.source)
    } else {
        (&other.source, &own.source)
    };
    let n = input.candidates.len();
    require(
        step.pass == pass
            && step.pair_id == pair.pair_id
            && step.case_id == own.case_id
            && step.side == side
            && step.arm == arm
            && step.target == *target
            && step.designated_rival == *rival
            && step.target_pick != step.rival_pick
            && map_site(input, step.target_pick, target)
            && map_site(input, step.rival_pick, rival)
            && (1..=n).contains(&step.pick_before)
            && (1..=n).contains(&step.pick_after)
            && step.gate_before_sha256 == before
            && digest(&step.gate_after_sha256)
            && step.changed_gate_words <= 6 * 512
            && step.accepted == (step.candidate_loss < step.loss_before)
            && step.accepted == (step.changed_gate_words > 0)
            && step.accepted == (step.gate_before_sha256 != step.gate_after_sha256)
            && (step.accepted || step.pick_before == step.pick_after),
        format!(
            "physical fit step mismatch at pass {pass}, {}, {side}, {arm:?}",
            pair.pair_id
        ),
    )
}

fn verify_fit(
    original: &[u8],
    physical: &[u8],
    steps: &[u8],
    schedule: &[Schedule],
    inputs: &[Input],
) -> Result<(FitManifest, Value)> {
    let stock: Value = serde_json::from_slice(original)?;
    let manifest: Value = serde_json::from_slice(physical)?;
    let fit: FitManifest = serde_json::from_slice(physical)?;
    for key in [
        "schema",
        "model_sha256",
        "tokenizer_sha256",
        "capture_sha256",
        "label_sha256",
        "candidate_policy",
        "carry_encoding",
        "state_convention",
        "width",
        "head_bytes",
        "passes",
        "margin",
        "step_shift",
        "pairs",
        "updates_per_arm",
    ] {
        require(
            stock.get(key).is_some() && stock[key] == manifest[key],
            format!("physical fit drift in {key}"),
        )?;
    }
    let images = manifest["native_device_image_sha256"]
        .as_array()
        .ok_or("missing physical image pins")?;
    require(
        images.len() == 4
            && images
                .iter()
                .all(|value| value.as_str().is_some_and(digest))
            && manifest["fit_trace_sha256"] == sha(steps)
            && fit.gates.len() == 3
            && fit.gates.values().all(|pin| digest(pin))
            && manifest["gates"]["frozen"] == stock["gates"]["frozen"],
        "physical fit manifest does not bind its fit trace, physical images or initial read",
    )?;
    let indexed = inputs
        .iter()
        .map(|row| (&row.case_id, row))
        .collect::<BTreeMap<_, _>>();
    let mut rows = lines::<Step>(steps)?.into_iter();
    let mut before = [
        fit.gates[&Arm::Frozen].clone(),
        fit.gates[&Arm::Frozen].clone(),
    ];
    let mut accepted = [0; 2];
    let mut changed_words = [0; 2];
    let boundaries = manifest["passes_gates"]
        .as_array()
        .ok_or("missing pass gate pins")?;
    require(boundaries.len() == 2, "expected two fit pass receipts")?;
    for (pass_index, boundary) in boundaries.iter().enumerate() {
        let pass = pass_index + 1;
        for pair in schedule {
            for (side, case) in [("a", &pair.a), ("b", &pair.b)] {
                let input = indexed
                    .get(&case.case_id)
                    .ok_or("scheduled input missing")?;
                for (index, arm) in [Arm::Aligned, Arm::Exchanged].into_iter().enumerate() {
                    let step = rows.next().ok_or("incomplete physical fit trace")?;
                    verify_step(&step, pass, pair, side, arm, input, &before[index])?;
                    accepted[index] += usize::from(step.accepted);
                    changed_words[index] += step.changed_gate_words;
                    before[index] = step.gate_after_sha256;
                }
            }
        }
        require(
            *boundary == json!({"pass": pass, "aligned": before[0], "exchanged": before[1]}),
            format!("pass {pass} head differs from physical trace"),
        )?;
    }
    require(
        rows.next().is_none()
            && fit.gates.get(&Arm::Aligned) == Some(&before[0])
            && fit.gates.get(&Arm::Exchanged) == Some(&before[1]),
        "final heads or physical fit trace length disagree",
    )?;
    Ok((
        fit,
        json!({
            "attempts_per_arm": 2 * schedule.len() * 2,
            "designated_rivals_verified": 2 * schedule.len() * 2 * 2,
            "accepted": {"partner_aligned": accepted[0], "partner_exchanged": accepted[1]},
            "changed_gate_words": {"partner_aligned": changed_words[0], "partner_exchanged": changed_words[1]},
            "native_device_image_sha256": images,
            "fit_trace_sha256": manifest["fit_trace_sha256"],
        }),
    ))
}

fn partner_arm(arm: Arm) -> Result<Arm> {
    match arm {
        Arm::Aligned => Ok(Arm::PartnerAligned),
        Arm::Exchanged => Ok(Arm::PartnerExchanged),
        _ => Err("new fit tape must contain the aligned and exchanged learned arms".into()),
    }
}

/// Grade the five frozen endpoints after the device evidence and independent stock picks are sealed.
pub fn grade_paired(
    original_packet: &Path,
    original_ranks: &Path,
    new_packet: &Path,
    new_packet_pin: &str,
    output: &Path,
) -> Result<()> {
    let (files, original_members, mut fit) = custody(original_packet)?;
    let member_bytes = pinned(&new_packet.join("packet.sha256"), new_packet_pin)?;
    let members = digest_manifest(&member_bytes)?;
    let read = |name: &str| {
        let pin = members
            .get(name)
            .ok_or_else(|| format!("missing new fit member {name}"))?;
        pinned(&new_packet.join(name), pin)
    };
    let new_schedule = read(FIT_SCHEDULE)?;
    require(
        new_schedule == files[SCHEDULE],
        "designated fit uses a different schedule",
    )?;
    let inputs = lines(&files[INPUTS])?;
    let schedule = lines(&new_schedule)?;
    let (physical, credit) = verify_fit(
        &files[HEADS],
        &read(FIT)?,
        &read(STEPS)?,
        &schedule,
        &inputs,
    )?;
    for arm in [Arm::Aligned, Arm::Exchanged] {
        fit.gates
            .insert(partner_arm(arm)?, physical.gates[&arm].clone());
    }
    let mut predictions = lines(&files[PREDICTIONS])?;
    let mut ranks = lines(&pinned(original_ranks, HISTORICAL_RANKS)?)?;
    for mut row in lines::<Prediction>(&read(PICKS)?)? {
        row.arm = partner_arm(row.arm)?;
        predictions.push(row);
    }
    for mut row in lines::<RankRow>(&read(RANKS)?)? {
        row.arm = partner_arm(row.arm)?;
        ranks.push(row);
    }
    let (summary, rows) = grade::run(
        grade::Inputs {
            inputs,
            truth: lines(&files[TRUTH])?,
            pairs: lines(&files[PAIRS])?,
            schedule,
            predictions,
            ranks,
        },
        &fit,
        Denominators {
            prior_top_choices: EXPECTED.questions * 5,
            ranked_candidates: EXPECTED.original_candidates * 5,
            ..EXPECTED
        },
    )?;
    fs::create_dir(output)?;
    let pair_pin = write_pairs(output, &rows)?;
    let transition_path = output.join("pair-transitions.jsonl");
    grade::paired_transitions(&rows, BufWriter::new(File::create_new(&transition_path)?))?;
    let transition_pin = sha(&fs::read(transition_path)?);
    write_json(
        &output.join("summary.json"),
        &json!({
            "schema": "codex-4385-paired-source-credit-grade/v1",
            "custody_members_sha256": MEMBERS_SHA256,
            "historical_members_sha256": original_members,
            "historical_ranks_sha256": HISTORICAL_RANKS,
            "new_packet_sha256": new_packet_pin,
            "new_members_sha256": members,
            "pair_ranks_sha256": pair_pin,
            "pair_transitions_sha256": transition_pin,
            "designated_credit": credit,
            "arm_mapping": {
                "frozen": "stock_frozen", "aligned": "stock_aligned", "exchanged": "stock_exchanged",
                "partner_aligned": "designated_aligned", "partner_exchanged": "designated_exchanged",
            },
            "grade": summary,
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn designated_log_refuses_wrong_same_id_ordinal_and_gate_chain() -> Result<()> {
        let input: Input = serde_json::from_value(json!({
            "case_id": "q-a", "partition": "fit", "component": "c", "passage_sha256": "p",
            "passage_bytes": {"start": 0, "end": 3}, "prefix_u16le_sha256": "",
            "prefix": [0, 7, 7, 7, 8], "candidates": ([1, 2, 3]).map(|absolute| json!({
                "absolute": absolute, "id": 7, "role": "user", "turn": 0,
                "original_bytes": {"start": absolute - 1, "end": absolute}, "touches_passage": true,
            })),
        }))?;
        let pair: Schedule = serde_json::from_value(json!({
            "pair_id": "pair", "a": {"case_id":"q-a","source":{"prefix_index":1,"token_id":7}},
            "b": {"case_id":"q-b","source":{"prefix_index":3,"token_id":7}},
        }))?;
        let from = "a".repeat(64);
        let to = "b".repeat(64);
        let mut step: Step = serde_json::from_value(json!({
            "pass": 1, "pair_id": "pair", "case_id": "q-a", "side": "a", "arm":"aligned",
            "target": {"prefix_index":1,"token_id":7}, "target_pick": 1,
            "designated_rival": {"prefix_index":3,"token_id":7}, "rival_pick": 3,
            "gate_before_sha256":from, "gate_after_sha256":to, "accepted": true,
            "loss_before": 256, "candidate_loss": 90, "changed_gate_words": 4,
            "pick_before": 2, "pick_after": 2,
        }))?;
        let check = |step: &Step, arm| verify_step(step, 1, &pair, "a", arm, &input, &from);
        check(&step, Arm::Aligned)?;
        step.rival_pick = 2;
        assert!(check(&step, Arm::Aligned).is_err());
        step.rival_pick = 4;
        assert!(check(&step, Arm::Aligned).is_err());
        step.rival_pick = 3;
        step.designated_rival.token_id = 8;
        assert!(check(&step, Arm::Aligned).is_err());
        step.designated_rival.token_id = 7;
        step.gate_before_sha256.clone_from(&to);
        assert!(check(&step, Arm::Aligned).is_err());
        step.gate_before_sha256.clone_from(&from);
        step.candidate_loss = 256;
        assert!(check(&step, Arm::Aligned).is_err());
        step.candidate_loss = 90;
        step.arm = Arm::Exchanged;
        assert!(check(&step, Arm::Exchanged).is_err());
        std::mem::swap(&mut step.target, &mut step.designated_rival);
        std::mem::swap(&mut step.target_pick, &mut step.rival_pick);
        check(&step, Arm::Exchanged)?;
        Ok(())
    }
}
