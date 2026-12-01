use crate::{
    intake::{supported_target, Intake},
    json_lines, pinned, require, sha, write_new, Result, CAP, CLI, CUBIN, EOS, TOKENIZER,
};
use serde_json::{json, Value};
use std::{collections::BTreeMap, fs, path::Path, process::Command};
use uor_r4_tokenizer::ByteBpeTokenizer;

pub(crate) fn classify(emitted: &[u16], expected: &[u16], stop: &str) -> Value {
    let mismatch = emitted
        .iter()
        .zip(expected)
        .position(|(a, b)| a != b)
        .or_else(|| (emitted.len() > expected.len()).then_some(expected.len()));
    let exact = stop == "eos" && emitted == expected && expected.last() == Some(&EOS);
    let kind = mismatch.map(|i| match (emitted.get(i), expected.get(i)) {
        (Some(&EOS), Some(_)) => "early_eos",
        (Some(_), Some(&EOS)) => "late_or_missing_eos",
        (Some(_), None) => "extra_token",
        _ => "wrong_id",
    });
    json!({"exact_through_eos":exact,"first_wrong_index":mismatch,"first_wrong_kind":kind,
        "expected_id_at_first_wrong":mismatch.and_then(|i|expected.get(i)),
        "emitted_id_at_first_wrong":mismatch.and_then(|i|emitted.get(i)),
        "censored":!exact && mismatch.is_none(),"natural_eos":stop=="eos"})
}

pub(crate) fn cold(
    input: Intake,
    [cli, tokenizer, model, pin, gpu, rows_pin, out]: [&str; 7],
) -> Result<()> {
    pinned(cli, CLI)?;
    pinned(model, pin)?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer, TOKENIZER)?)
        .ok_or("invalid pinned tokenizer")?;
    let gpu_dir = Path::new(gpu);
    let report_bytes = fs::read(gpu_dir.join("report.json"))?;
    let report: Value = serde_json::from_slice(&report_bytes)?;
    require(
        report["schema"] == "uor-matched-human-physical/1"
            && report["split"] == input.split
            && report["artifact_sha256"] == pin
            && report["cubin_sha256"] == CUBIN
            && report["rows_sha256"] == rows_pin
            && report["cap"] == CAP
            && report["count"] == input.examples.len()
            && report["gpu"] == "NVIDIA GeForce RTX 4090"
            && report["gpu_cc"] == json!([8, 9])
            && report["held_release_sha256"] == json!(input.release_sha256),
        "physical/cold identity mismatch",
    )?;
    input.check_endpoint(report["arm"].as_str().ok_or("missing physical arm")?, pin)?;
    let rows: Vec<Value> = json_lines(&pinned(gpu_dir.join("rows.jsonl"), rows_pin)?)?;
    require(
        input.examples.len() == rows.len(),
        "cold roster length mismatch",
    )?;
    let dir = Path::new(out);
    crate::private_dir(dir)?;
    let manifest = serde_json::to_vec(&json!({"schema":"uor-r4.butterfly-v3-chat/1",
        "checkpoint_sha256":pin,"tokenizer_sha256":TOKENIZER,"dialogue_protocol":2,
        "vocab_size":4096,"bos_id":0,"eos_id":EOS}))?;
    let manifest_sha = sha(&manifest);
    let manifest_path = dir.join("manifest.json");
    write_new(&manifest_path, &manifest)?;
    let mut receipts = Vec::new();
    for (example, row) in input.examples.iter().zip(&rows) {
        let id = example.tape.id;
        let prefix_bytes: Vec<_> = example
            .tape
            .prefix
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect();
        let prefix_sha = sha(&prefix_bytes);
        require(
            row["id"] == id
                && row["pair"] == example.tape.pair
                && row["side"] == example.tape.side
                && row["family_sha256"] == example.family
                && row["top_family"] == example.top_family
                && row["prefix_u16le_sha256"] == prefix_sha
                && row["gold_opening_id"] == example.tape.expected[0]
                && row["native_full_tokens_equal"] == true
                && row["blind_sham_equal"] == true
                && row["physical_diagnostics_invariant"] == true,
            format!("physical row {id} does not bind causal or original IDs"),
        )?;
        let emitted: Vec<u16> = serde_json::from_value(row["emitted"].clone())?;
        let first = emitted.first().ok_or("empty physical generation")?;
        let stop = row["stop"].as_str().ok_or("missing physical stop")?;
        require(
            row["actual_opening_id"] == *first
                && (1..=CAP).contains(&emitted.len())
                && emitted.iter().all(|id| (1..4096).contains(id))
                && match stop {
                    "eos" => {
                        emitted.last() == Some(&EOS) && !emitted[..emitted.len() - 1].contains(&EOS)
                    }
                    "cap" => emitted.len() == CAP && !emitted.contains(&EOS),
                    _ => false,
                },
            format!("physical stop or trajectory malformed: {id}"),
        )?;
        let exact_grade = classify(&emitted, &example.tape.expected, stop);
        require(
            row["grade"] == exact_grade
                && row["first_id_match"] == (*first == example.tape.expected[0]),
            format!("independent cold grader disagrees at row {id}"),
        )?;
        let messages_path = dir.join(format!("{id:04}.messages.json"));
        let trace = dir.join(format!("{id:04}.trace.json"));
        let messages = serde_json::to_vec(&example.messages)?;
        write_new(&messages_path, &messages)?;
        let result = Command::new(cli)
            .arg("--butterfly-v3")
            .arg(&manifest_path)
            .args([manifest_sha.as_str(), model, tokenizer])
            .arg(&messages_path)
            .arg(CAP.to_string())
            .arg("--trace")
            .arg(&trace)
            .output()?;
        write_new(&dir.join(format!("{id:04}.response.bytes")), &result.stdout)?;
        write_new(&dir.join(format!("{id:04}.stderr")), &result.stderr)?;
        require(
            result.status.success(),
            format!("ordinary CLI failed at row {id}"),
        )?;
        let trace_bytes = fs::read(trace)?;
        let cli_trace: Value = serde_json::from_slice(&trace_bytes)?;
        let content = &emitted[..emitted.len() - usize::from(stop == "eos")];
        let output = tok.decode_bytes(&content.iter().map(|id| u32::from(*id)).collect::<Vec<_>>());
        require(
            cli_trace["prefix"] == json!(example.tape.prefix)
                && cli_trace["prefix_u16le_sha256"] == prefix_sha
                && cli_trace["emitted"] == json!(emitted)
                && cli_trace["stop"] == stop
                && result.stdout == output,
            format!("physical/ordinary trace or bytes differ at row {id}"),
        )?;
        let original = tok.decode_bytes(
            &example.tape.expected[..example.tape.expected.len() - 1]
                .iter()
                .map(|id| u32::from(*id))
                .collect::<Vec<_>>(),
        );
        require(
            original == supported_target(example)?.as_bytes(),
            format!("original target bytes differ at row {id}"),
        )?;
        require(
            exact_grade["exact_through_eos"] != true || result.stdout == original,
            format!("exact-ID grade disagrees with original bytes at row {id}"),
        )?;
        receipts.push(json!({"id":id,"pair":row["pair"],"family_sha256":row["family_sha256"],
            "prefix_u16le_sha256":prefix_sha,"trace_sha256":sha(&trace_bytes),"stdout_sha256":sha(&result.stdout),
            "causal_messages_sha256":sha(&messages),"first_id":first,"stop":stop,"first_id_match":row["first_id_match"],
            "grade":exact_grade,"target_text_bytes_equal":result.stdout==original}));
    }
    write_new(
        &dir.join("report.json"),
        &serde_json::to_vec_pretty(&json!({
            "schema":"uor-matched-human-ordinary-cold/1","split":input.split,"arm":report["arm"],
            "cli_sha256":CLI,"checkpoint_sha256":pin,"cap":CAP,"tokenizer_sha256":TOKENIZER,
            "manifest_sha256":manifest_sha,"physical_report_sha256":sha(&report_bytes),"rows_sha256":rows_pin,
            "checked":receipts.len(),"rows":receipts,
        }))?,
    )
}

fn open_phys(dir: &str, report_pin: &str, arm: &str) -> Result<(Value, Vec<Value>)> {
    let base = Path::new(dir);
    let report: Value = serde_json::from_slice(&pinned(base.join("report.json"), report_pin)?)?;
    require(
        report["schema"] == "uor-matched-human-physical/1"
            && report["arm"] == arm
            && report["step"] == 3422
            && report["cap"] == CAP
            && report["cubin_sha256"] == CUBIN
            && report["gpu"] == "NVIDIA GeForce RTX 4090"
            && report["gpu_cc"] == json!([8, 9]),
        "invalid paired endpoint receipt",
    )?;
    let pin = report["rows_sha256"]
        .as_str()
        .ok_or("missing report rows hash")?;
    let rows: Vec<Value> = json_lines(&pinned(base.join("rows.jsonl"), pin)?)?;
    require(report["count"] == rows.len(), "physical count mismatch")?;
    Ok((report, rows))
}
#[derive(Default)]
struct Metrics {
    rows: usize,
    pairs: usize,
    first: usize,
    both_first: usize,
    exact: usize,
    both_exact: usize,
    natural_eos: usize,
    group_admitted: usize,
    paired_margin_win: usize,
    both_paired_win: usize,
    coarse_strict_win: usize,
    gold_fine_strict_win: usize,
    censored: usize,
    paired_coarse_margin_sum: i64,
    paired_fine_margin_sum: i64,
    strongest_coarse_margin_sum: i64,
}
impl Metrics {
    fn add(&mut self, pair: &[Value]) -> Result<()> {
        let count = |f: fn(&Value) -> bool| pair.iter().filter(|row| f(row)).count();
        self.rows += pair.len();
        self.pairs += 1;
        let first = count(|r| r["first_id_match"] == true);
        let exact = count(|r| r["grade"]["exact_through_eos"] == true);
        self.first += first;
        self.both_first += usize::from(first == 2);
        self.exact += exact;
        self.both_exact += usize::from(exact == 2);
        self.natural_eos += count(|r| r["grade"]["natural_eos"] == true);
        self.group_admitted += count(|r| r["gold_group_admitted"] == true);
        self.censored += count(|r| r["grade"]["censored"] == true);
        let paired = count(|r| r["gold_minus_partner_q15"].as_i64().is_some_and(|n| n > 0));
        self.paired_margin_win += paired;
        self.both_paired_win += usize::from(paired == 2);
        self.coarse_strict_win +=
            count(|r| r["coarse"]["margin_q15"].as_i64().is_some_and(|n| n > 0));
        self.gold_fine_strict_win +=
            count(|r| r["gold_fine"]["margin_q15"].as_i64().is_some_and(|n| n > 0));
        for row in pair {
            let word = row["gold_minus_partner_q15"]
                .as_i64()
                .ok_or("missing paired margin")?;
            match row["pair_stage"].as_str() {
                Some("coarse") => self.paired_coarse_margin_sum += word,
                Some("fine") => self.paired_fine_margin_sum += word,
                _ => return Err("unknown paired margin stage".into()),
            }
            self.strongest_coarse_margin_sum += row["coarse"]["margin_q15"]
                .as_i64()
                .ok_or("missing coarse rival margin")?;
        }
        Ok(())
    }
    fn value(&self) -> Value {
        json!({"rows":self.rows,"pairs":self.pairs,"first":self.first,"both_first":self.both_first,
        "exact_eos":self.exact,"both_exact_eos":self.both_exact,"natural_eos":self.natural_eos,"gold_group_admitted":self.group_admitted,
        "positive_partner_gap":self.paired_margin_win,"both_positive_partner_gap":self.both_paired_win,
        "strict_global_coarse_wins":self.coarse_strict_win,"strict_gold_fine_wins":self.gold_fine_strict_win,
        "partner_coarse_margin_q15_sum":self.paired_coarse_margin_sum,"partner_fine_margin_q15_sum":self.paired_fine_margin_sum,"global_coarse_margin_q15_sum":self.strongest_coarse_margin_sum,
        "censored":self.censored})
    }
}
pub(crate) fn compare(zero: &str, zero_pin: &str, paired: &str, paired_pin: &str) -> Result<()> {
    let (zr, z) = open_phys(zero, zero_pin, "zero")?;
    let (pr, p) = open_phys(paired, paired_pin, "paired")?;
    let split = zr["split"].as_str().ok_or("missing split")?;
    let expected = match split {
        "train" => 178,
        "held" => 52,
        _ => return Err("unexpected split".into()),
    };
    require(
        pr["split"] == split
            && z.len() == expected
            && p.len() == expected
            && zr["held_release_sha256"] == pr["held_release_sha256"],
        "unmatched endpoint split inventory",
    )?;
    let mut stats: [BTreeMap<String, Metrics>; 2] = Default::default();
    let mut discordance = [0_usize; 4];
    let mut exact_discordance = [0_usize; 4];
    for (zero, paired) in z.chunks_exact(2).zip(p.chunks_exact(2)) {
        for (a, b) in zero.iter().zip(paired) {
            for field in [
                "id",
                "pair",
                "side",
                "prefix_u16le_sha256",
                "family_sha256",
                "top_family",
                "gold_opening_id",
                "partner_opening_id",
                "gold_group",
                "partner_group",
                "expected_len",
                "pair_stage",
            ] {
                require(
                    a[field] == b[field],
                    format!("paired identity differs in {field}"),
                )?;
            }
        }
        require(
            zero[0]["side"] == "A"
                && zero[1]["side"] == "B"
                && zero[0]["pair"] == zero[1]["pair"]
                && zero[0]["top_family"] == zero[1]["top_family"]
                && zero[0]["pair_stage"] == zero[1]["pair_stage"]
                && zero[0]["family_sha256"] == zero[1]["family_sha256"],
            "invalid pair order",
        )?;
        let family = zero[0]["family_sha256"]
            .as_str()
            .ok_or("missing family key")?;
        let stratum = if zero[0]["top_family"] == true {
            "top_family"
        } else {
            "other_families"
        };
        let stage = match zero[0]["pair_stage"].as_str() {
            Some("coarse") => "cross_group",
            Some("fine") => "same_group",
            _ => return Err("invalid comparison stage".into()),
        };
        for (i, arm) in [zero, paired].into_iter().enumerate() {
            for key in ["all", stratum, stage, &format!("family:{family}")] {
                stats[i].entry(key.to_owned()).or_default().add(arm)?;
            }
        }
        let a = zero.iter().all(|r| r["first_id_match"] == true);
        let b = paired.iter().all(|r| r["first_id_match"] == true);
        discordance[usize::from(a) * 2 + usize::from(b)] += 1;
        let a = zero.iter().all(|r| r["grade"]["exact_through_eos"] == true);
        let b = paired
            .iter()
            .all(|r| r["grade"]["exact_through_eos"] == true);
        exact_discordance[usize::from(a) * 2 + usize::from(b)] += 1;
    }
    let maps = stats
        .iter()
        .map(|m| {
            m.iter()
                .map(|(k, v)| (k, v.value()))
                .collect::<BTreeMap<_, _>>()
        })
        .collect::<Vec<_>>();
    let macro_rates: Vec<_>=stats.iter().map(|arm|{
        let families:Vec<_>=arm.iter().filter_map(|(key,stats)|key.starts_with("family:").then_some(stats)).collect();
        let count=families.len() as f64;
        json!({"families":families.len(),"first_rate":families.iter().map(|m|m.first as f64/m.rows as f64).sum::<f64>()/count,
            "exact_rate":families.iter().map(|m|m.exact as f64/m.rows as f64).sum::<f64>()/count})
    }).collect();
    let gate = std::cmp::max(stats[0]["all"].both_first, stats[1]["all"].both_first);
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"schema":"uor-matched-human-comparison/1","split":split,
        "control_report_sha256":zero_pin,"treatment_report_sha256":paired_pin,
        "zero_artifact_sha256":zr["artifact_sha256"],"paired_artifact_sha256":pr["artifact_sha256"],
        "zero_family_macro":macro_rates[0],"paired_family_macro":macro_rates[1],
        "paired_both_exact_discordance":{"neither":exact_discordance[0],"paired_only":exact_discordance[1],"zero_only":exact_discordance[2],"both":exact_discordance[3]},"zero":maps[0],"paired":maps[1],
        "paired_both_first_discordance":{"neither":discordance[0],"paired_only":discordance[1],"zero_only":discordance[2],"both":discordance[3]},
        "train_first_both_correct_max":if split=="train"{Some(gate)}else{None},"train_held_gate_met":split=="train"&&gate>=1,
        "held_roster_sha256":crate::HELD_ROSTER})
        )?
    );
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_and_wrong_natural_eos() {
        let gold = [16, 17, EOS];
        assert_eq!(classify(&gold, &gold, "eos")["exact_through_eos"], true);
        assert_eq!(
            classify(&[16, EOS], &gold, "eos")["first_wrong_kind"],
            "early_eos"
        );
        assert_eq!(
            classify(&[16, 17, 18, EOS], &gold, "eos")["first_wrong_kind"],
            "late_or_missing_eos"
        );
        assert_eq!(
            classify(&[18, 17, EOS], &gold, "eos")["first_wrong_index"],
            0
        );
        assert_eq!(classify(&[16, 17], &gold, "cap")["censored"], true);
        assert_eq!(
            classify(&[16, 17], &gold, "cap")["exact_through_eos"],
            false
        );
    }
}

#[cfg(test)]
mod original_answer_controls {
    use super::*;

    #[test]
    #[ignore = "requires the registered private TRAIN tape and source role files"]
    fn real_reference_and_swapped_replies() -> Result<()> {
        let root = std::path::PathBuf::from(std::env::var("UOR_4371_TRAIN_INTAKE")?);
        let tape = root.join("train.jsonl");
        let roles = root.join("role-and-source.jsonl");
        let input = crate::intake::train(
            tape.to_str().ok_or("non-UTF8 TRAIN path")?,
            roles.to_str().ok_or("non-UTF8 roles path")?,
        )?;
        assert_eq!(input.examples.len(), 178);
        let mut lengths = Vec::new();
        for pair in input.examples.chunks_exact(2) {
            let answers = [&pair[0].tape.expected, &pair[1].tape.expected];
            assert_ne!(answers[0][0], answers[1][0]);
            for (side, own) in answers.iter().enumerate() {
                assert!((2..=CAP).contains(&own.len()));
                assert_eq!(own.last(), Some(&EOS));
                assert!(!own[..own.len() - 1].contains(&EOS));
                let positive = classify(own, own, "eos");
                assert_eq!(positive["exact_through_eos"], true);
                assert!(positive["first_wrong_index"].is_null());
                let swapped = classify(answers[1 - side], own, "eos");
                assert_eq!(swapped["exact_through_eos"], false);
                assert_eq!(swapped["first_wrong_index"], 0);
                assert_eq!(
                    classify(&[EOS], own, "eos")["first_wrong_kind"],
                    "early_eos"
                );
                lengths.push(own.len());
            }
        }
        lengths.sort_unstable();
        println!(
            "{}",
            json!({"real_reference_exact":lengths.len(),
            "swapped_reference_first_wrong_at_zero":lengths.len(),
            "immediate_eos_refused":lengths.len(),"cap":CAP,
            "shortest":lengths.first(), "upper_median":lengths[lengths.len()/2],
            "longest":lengths.last()})
        );
        Ok(())
    }
}
