use crate::{
    check,
    device::{Candidate, Event, SourceEntryGpu, ELECTION_WORDS, FIT_WORDS, INACTIVE, WEIGHT_WORDS},
    digest,
    fixture::{candidates, encode_i32},
    gate::{manifest_index, Approval, Pin},
    packet::{
        parse_hash, read_fit_truth, read_input, DigestWords, Input, InputRow, RangeWords, Target,
    },
    write, Result,
};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet},
    io::Write,
    path::Path,
};
use uor_r4_integer::{
    discrete_d11::count_deployment::{
        load_client_artifact, ClientArtifactFile, DiscreteCountModel,
    },
    p4_source_entry::{Deck, Head},
};

const REFERENCE_ARTIFACT: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/20261126-antigravity-p4-qual-r2/artifacts/p4.d11";
const REFERENCE_TOKENIZER: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/20261128-codex-lexical-transfer/portable/inputs/tokenizer.json";
const D11_SHA: &str = "e0ffbba19deb34df085d002c1062dd43e88adf98a2aac6aa81d469ab98507776";
const STATE_SHA: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const TOKENIZER_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const PACKET_REGISTRY: &str =
    "/mnt/plexpool/uor-r4-corpus/runs/private-4416-p4-source-entry-packet.eYbbtkkn/PACKET.sha256";
const PACKET_SHA: &str = "2fc58feab3d192816626eebb83131c715e7c699e8d0b4ecc4721631cee7befd0";
const FIT_FILE: &str = "packet/fit.input.jsonl";
const TRUTH_FILE: &str = "packet/fit.truth.jsonl";
const INTERNAL_FILE: &str = "packet/internal-eval.input.jsonl";
const CONTROLS_FILE: &str = "packet/protected-controls.input.jsonl";
const SEEDS: [u32; 2] = [441600, 441601];
const EPOCHS: u32 = 8;

pub const FIT_INPUTS: &[&str] = &[
    "artifact",
    "tokenizer",
    "packet_members",
    "fit_blind",
    "fit_truth",
];
pub const COLD_INPUTS: &[&str] = &[
    "artifact",
    "tokenizer",
    "packet_members",
    "fit_blind",
    "internal_blind",
    "controls_blind",
    "fit_members",
];

type Code = [u16; 4];

pub struct Base {
    pub state: DigestWords,
    pub tokenizer: DigestWords,
    pub codes: Vec<Code>,
}

pub fn bind_base(approval: &Approval) -> Result<Base> {
    let artifact = &approval.inputs["artifact"];
    let tokenizer = &approval.inputs["tokenizer"];
    check(
        artifact.path == Path::new(REFERENCE_ARTIFACT)
            && artifact.sha256 == D11_SHA
            && tokenizer.path == Path::new(REFERENCE_TOKENIZER)
            && tokenizer.sha256 == TOKENIZER_SHA,
        "release does not use the frozen common P4 artifact and tokenizer",
    )?;
    let ClientArtifactFile::Embedded {
        model,
        state_bytes,
        expected_state_sha256,
        identity,
    } = load_client_artifact(&artifact.path, false)?
    else {
        return Err("frozen base is not an embedded P4 artifact".into());
    };
    check(
        expected_state_sha256 == STATE_SHA,
        "frozen P4 state identity differs",
    )?;
    let deployment =
        DiscreteCountModel::bind_embedded(model, &state_bytes, &expected_state_sha256, identity)?;
    let p4 = deployment.p4.ok_or("frozen base lacks P4")?;
    Ok(Base {
        state: parse_hash(STATE_SHA)?,
        tokenizer: parse_hash(TOKENIZER_SHA)?,
        codes: p4.inner.codes,
    })
}

pub fn packet_member<'a>(approval: &'a Approval, name: &str, file: &str) -> Result<&'a Pin> {
    let manifest = packet_index(&approval.inputs["packet_members"])?;
    let pin = &approval.inputs[name];
    check(
        pin == &manifest[file],
        "release pin differs from source-only packet",
    )?;
    Ok(pin)
}

fn packet_index(pin: &Pin) -> Result<BTreeMap<String, Pin>> {
    check(
        pin.path == Path::new(PACKET_REGISTRY) && pin.sha256 == PACKET_SHA,
        "release does not identify the sealed opened source-only packet",
    )?;
    manifest_index(pin, &[FIT_FILE, TRUTH_FILE, INTERNAL_FILE, CONTROLS_FILE])
}

fn blind(
    base: &Base,
    pin: &Pin,
    count: usize,
    controls: bool,
) -> Result<(Input, Vec<Vec<Candidate>>)> {
    let tape = read_input(&pin.read()?, count, controls)?;
    let mut gpu_rows = Vec::with_capacity(tape.rows.len());
    for row in &tape.rows {
        let deck = Deck::new(&row.prefix, row.user.clone(), &base.codes)?;
        let candidates = candidates(&deck);
        check(
            candidates.len() == row.addresses.len() + 1
                && candidates[..row.addresses.len()]
                    .iter()
                    .map(|candidate| candidate.address)
                    .eq(row.addresses.iter().copied()),
            "shared native Deck and target-blind input disagree on original occurrences",
        )?;
        gpu_rows.push(candidates);
    }
    Ok((tape, gpu_rows))
}

fn site_index(row: &InputRow, site: Option<RangeWords>) -> Result<usize> {
    let Some(site) = site else {
        return Ok(row.addresses.len());
    };
    let start = usize::from(site.address[0]);
    let end = usize::from(site.end);
    check(
        row.user.contains(&start)
            && end > start
            && end <= row.user.end
            && row.addresses[start - row.user.start] == site.address,
        "fit target interval is outside original current-user addresses",
    )?;
    Ok(start - row.user.start)
}

fn prepare_labels(
    rows: &[InputRow],
    truth: &BTreeMap<DigestWords, Target>,
) -> Result<(Vec<usize>, Vec<usize>)> {
    check(
        rows.len() == truth.len(),
        "fit input and detached truth counts differ",
    )?;
    let mut groups = BTreeMap::<DigestWords, Vec<usize>>::new();
    for (index, row) in rows.iter().enumerate() {
        let detached = truth.get(&row.case_id).ok_or("fit case missing truth")?;
        check(
            detached.group_id == row.group_id && Some(detached.partner_id) == row.partner_id,
            "detached fit pair identity differs",
        )?;
        groups.entry(row.group_id).or_default().push(index);
    }
    let mut aligned = vec![0; rows.len()];
    let mut exchanged = vec![0; rows.len()];
    for pair in groups.values() {
        let &[left, right] = pair.as_slice() else {
            return Err("fit pair is not reciprocal".into());
        };
        for (own_index, mate_index) in [(left, right), (right, left)] {
            let row = &rows[own_index];
            let mate = &rows[mate_index];
            let own = truth[&row.case_id].site;
            let partner = truth[&mate.case_id].site;
            aligned[own_index] = site_index(row, own)?;
            exchanged[own_index] = site_index(row, partner)?;
            check(
                row.partner_id == Some(mate.case_id) && aligned[own_index] != exchanged[own_index],
                "exchange does not change a reciprocal supervision address",
            )?;
            if let Some(site) = partner {
                let offset = site_index(mate, partner)?;
                let mapped = exchanged[own_index];
                let span = usize::from(site.end - site.address[0]);
                check(
                    row.addresses[mapped..mapped + span] == mate.addresses[offset..offset + span],
                    "exchanged supervision does not name the same original occurrence interval",
                )?;
            }
        }
    }
    Ok((aligned, exchanged))
}

fn schedule(rows: &[InputRow], seed: u32) -> Vec<usize> {
    let mut order = Vec::with_capacity(rows.len() * EPOCHS as usize);
    for epoch in 0..EPOCHS {
        let mut rows_for_epoch: Vec<_> = (0..rows.len()).collect();
        rows_for_epoch.sort_unstable_by_key(|&row| {
            let mut h = Sha256::new();
            h.update(b"uor-r4:p4-source-entry:4416:schedule:v1");
            h.update(seed.to_le_bytes());
            h.update(epoch.to_le_bytes());
            h.update(rows[row].case_id);
            (<[u8; 32]>::from(h.finalize()), rows[row].case_id)
        });
        order.extend(rows_for_epoch);
    }
    order
}

pub fn packet_host_check() -> Result<Value> {
    let packet = packet_index(&Pin {
        path: PACKET_REGISTRY.into(),
        sha256: PACKET_SHA.into(),
    })?;
    let fit = read_input(&packet[FIT_FILE].read()?, 236, false)?;
    let truth = read_fit_truth(&packet[TRUTH_FILE].read()?, &fit)?;
    let (aligned, exchanged) = prepare_labels(&fit.rows, &truth)?;
    let internal = read_input(&packet[INTERNAL_FILE].read()?, 58, false)?;
    let controls = read_input(&packet[CONTROLS_FILE].read()?, 4, true)?;
    let fits: BTreeSet<_> = fit.rows.iter().map(|row| row.group_id).collect();
    let evals: BTreeSet<_> = internal.rows.iter().map(|row| row.group_id).collect();
    check(
        fits.len() == 118 && evals.len() == 29 && fits.is_disjoint(&evals),
        "group split differs",
    )?;
    let orders: Vec<_> = SEEDS
        .iter()
        .map(|&seed| {
            let order = schedule(&fit.rows, seed);
            let cases: Vec<_> = order
                .iter()
                .flat_map(|&index| fit.rows[index].case_id)
                .collect();
            json!({"seed": seed, "cases_sha256": digest(&cases), "events_per_arm": order.len()})
        })
        .collect();
    Ok(json!({
        "physical_gpu": false, "model_loaded": false,
        "fit_rows": fit.rows.len(), "internal_rows": internal.rows.len(), "historical_control_rows": controls.rows.len(),
        "fit_original_source_rows": aligned.iter().zip(&fit.rows).filter(|(label, row)| **label < row.addresses.len()).count(),
        "exchanged_changed_supervision": aligned.iter().zip(&exchanged).filter(|(a,b)| a != b).count(),
        "fit_schedule": orders,
        "packet_sha256": PACKET_SHA,
    }))
}

fn write_attachment(path: &Path, head: &Head, base: &Base) -> Result<()> {
    let bytes = head.encode_bound(&base.state, &base.tokenizer);
    check(
        Head::decode_bound(&bytes, &base.state, &base.tokenizer)? == *head,
        "serialized native source head does not round-trip",
    )?;
    write(path, &bytes)
}

pub struct PreparedFit {
    pub base: Base,
    input: Input,
    rows: Vec<Vec<Candidate>>,
    aligned: Vec<usize>,
    exchanged: Vec<usize>,
}

pub fn prepare_fit(approval: &Approval) -> Result<PreparedFit> {
    let base = bind_base(approval)?;
    let fit_input = packet_member(approval, "fit_blind", FIT_FILE)?;
    let fit_truth = packet_member(approval, "fit_truth", TRUTH_FILE)?;
    let (input, rows) = blind(&base, fit_input, 236, false)?;
    let truth = read_fit_truth(&fit_truth.read()?, &input)?;
    let (aligned, exchanged) = prepare_labels(&input.rows, &truth)?;
    Ok(PreparedFit {
        base,
        input,
        rows,
        aligned,
        exchanged,
    })
}

pub fn run_fit(stage: &PreparedFit, backend: &SourceEntryGpu, output: &Path) -> Result<Value> {
    let zero = Head::zero();
    write_attachment(&output.join("zero.uorps"), &zero, &stage.base)?;
    let mut readings = Vec::with_capacity(SEEDS.len() * 2);
    for seed in SEEDS {
        let order = schedule(&stage.input.rows, seed);
        let mut ordered_cases = Vec::with_capacity(order.len() * 32);
        for &row in &order {
            ordered_cases.extend(stage.input.rows[row].case_id);
        }
        let order_hash = digest(&ordered_cases);
        write(
            &output.join(format!("schedule-{seed}.cases")),
            &ordered_cases,
        )?;
        for (kind, labels) in [("aligned", &stage.aligned), ("exchanged", &stage.exchanged)] {
            let arm = format!("{kind}-{seed}");
            let events: Vec<_> = order
                .iter()
                .map(|&row| Event {
                    row,
                    gold: labels[row],
                })
                .collect();
            let fit = backend.fit(zero.words(), &stage.rows, &events)?;
            let fit_scores = encode_i32(&fit.scores);
            let fit_trace = encode_i32(&fit.trace);
            let label_bytes: Vec<_> = events
                .iter()
                .flat_map(|event| (event.gold as u16).to_le_bytes())
                .collect();
            write(&output.join(format!("{arm}.labels.u16le")), &label_bytes)?;
            write(&output.join(format!("{arm}.scores.i32le")), &fit_scores)?;
            write(&output.join(format!("{arm}.trace.i32le")), &fit_trace)?;
            let weights: Box<[i16; WEIGHT_WORDS]> = fit
                .weights
                .into_boxed_slice()
                .try_into()
                .map_err(|_| "physical final source weight extent")?;
            let nonzero_weight_words = weights.iter().filter(|&&word| word != 0).count();
            write_attachment(
                &output.join(format!("{arm}.uorps")),
                &Head::from_words(weights),
                &stage.base,
            )?;
            let mut update_counts = [0usize; 3];
            for transition in fit.trace.chunks_exact(FIT_WORDS) {
                let mode = usize::try_from(transition[ELECTION_WORDS + 4])?;
                let count = update_counts
                    .get_mut(mode)
                    .ok_or("device reported unknown fit action")?;
                *count += 1;
            }
            check(
                fit.trace.len() == events.len() * FIT_WORDS,
                "physical fit trace extent differs",
            )?;
            readings.push(json!({
                "arm": arm,
                "events": events.len(),
                "source_events": events.iter().filter(|e| e.gold + 1 < stage.rows[e.row].len()).count(),
                "no_source_events": events.iter().filter(|e| e.gold + 1 == stage.rows[e.row].len()).count(),
                "known_candidate_scores": fit.scores.len(),
                "margin_satisfied": update_counts[0],
                "paired_rival_updates": update_counts[1],
                "positive_floor_updates": update_counts[2],
                "nonzero_weight_words": nonzero_weight_words,
                "order_case_sha256": order_hash,
                "scores_sha256": digest(&fit_scores),
                "trace_sha256": digest(&fit_trace),
            }));
        }
    }
    Ok(json!({
        "schema": "uor-r4.4416-source-entry-train-result/1",
        "scope": "opened-4338-article-disjoint-train-only",
        "physical_gpu": true,
        "fit_rows": stage.rows.len(),
        "epochs": EPOCHS,
        "seeds": SEEDS,
        "fit_trace_words_per_event": FIT_WORDS,
        "artifact_sha256": D11_SHA,
        "state_sha256": hex::encode(stage.base.state),
        "tokenizer_sha256": hex::encode(stage.base.tokenizer),
        "arms": readings,
    }))
}

const ARMS: [&str; 5] = [
    "zero",
    "aligned-441600",
    "exchanged-441600",
    "aligned-441601",
    "exchanged-441601",
];

pub struct PreparedCold {
    base: Base,
    splits: Vec<(&'static str, Input, Vec<Vec<Candidate>>)>,
    heads: Vec<(&'static str, Head)>,
}

fn fit_outputs(approval: &Approval, base: &Base) -> Result<Vec<(&'static str, Head)>> {
    let pin = &approval.inputs["fit_members"];
    let dir = pin.path.parent().ok_or("fit output has no directory")?;
    check(
        dir.parent() == Some(Path::new("/mnt/plexpool/uor-r4-corpus/runs"))
            && dir.file_name().is_some_and(|name| {
                name.to_string_lossy()
                    .starts_with("codex-4416-source-entry-train-run-")
            }),
        "fit output is outside the native source entry fit root",
    )?;
    let members = manifest_index(pin, &["result.json", "GO.json", "FIT.json"])?;
    let report: Value = serde_json::from_slice(&members["result.json"].read()?)?;
    let fit_go: Value = serde_json::from_slice(&members["GO.json"].read()?)?;
    for key in ["artifact", "tokenizer", "packet_members", "fit_blind"] {
        let current = &approval.inputs[key];
        check(
            fit_go["inputs"][key]["path"] == current.path.to_str().ok_or("non-UTF8 path")?
                && fit_go["inputs"][key]["sha256"] == current.sha256,
            "cold and fit stage differ on a common pinned input",
        )?;
    }
    let finite = approval.finite_pass.as_ref().ok_or("missing finite pass")?;
    check(
        report["schema"] == "uor-r4.4416-source-entry-train-result/1"
            && report["scope"] == "opened-4338-article-disjoint-train-only"
            && report["physical_gpu"] == true
            && report["disposition"] == "PASS"
            && report["stage_members_sha256"] == approval.stage_members_sha256
            && report["cubin_sha256"] == crate::device::CUBIN_SHA
            && report["finite_members_sha256"] == finite.sha256,
        "fitted weights were not sealed under the approved live physical stage",
    )?;
    ARMS.iter()
        .map(|&arm| {
            let member = members
                .get(&format!("{arm}.uorps"))
                .ok_or("fit lacks required source attachment")?;
            let head = Head::decode_bound(&member.read()?, &base.state, &base.tokenizer)?;
            Ok((arm, head))
        })
        .collect()
}

pub fn prepare_cold(approval: &Approval) -> Result<PreparedCold> {
    let base = bind_base(approval)?;
    let heads = fit_outputs(approval, &base)?;
    let mut splits = Vec::new();
    let mut seen_case = BTreeSet::new();
    let mut seen_group = BTreeSet::new();
    for (split, input_name, input_file, count, controls) in [
        ("fit", "fit_blind", FIT_FILE, 236, false),
        ("internal", "internal_blind", INTERNAL_FILE, 58, false),
        ("controls", "controls_blind", CONTROLS_FILE, 4, true),
    ] {
        let pin = packet_member(approval, input_name, input_file)?;
        let (tape, candidates) = blind(&base, pin, count, controls)?;
        let groups: BTreeSet<_> = tape.rows.iter().map(|row| row.group_id).collect();
        check(
            tape.rows.iter().all(|row| seen_case.insert(row.case_id))
                && seen_group.is_disjoint(&groups),
            "cold splits share cases or reciprocal groups",
        )?;
        seen_group.extend(groups);
        splits.push((split, tape, candidates));
    }
    check(
        splits[0].1.rows.len() + splits[1].1.rows.len() == 294 && splits[2].1.rows.len() == 4,
        "cold does not cover the complete registered input population",
    )?;
    Ok(PreparedCold {
        base,
        splits,
        heads,
    })
}

pub fn run_cold(prepared: &PreparedCold, backend: &SourceEntryGpu, output: &Path) -> Result<Value> {
    let mut readout = Vec::new();
    for (arm, head) in &prepared.heads {
        for (split, tape, candidates) in &prepared.splits {
            let read = backend.evaluate(head.words(), candidates)?;
            let mut case_rows = Vec::new();
            let mut by_candidate = read.scores.iter().copied();
            let mut decisions = read.elections.chunks_exact(ELECTION_WORDS);
            for (row, candidates) in tape.rows.iter().zip(candidates) {
                let trace = decisions.next().ok_or("physical election missing")?;
                let best = usize::try_from(trace[2])?;
                let address = candidates
                    .get(best)
                    .ok_or("physical election index out of bounds")?
                    .address;
                check(
                    trace[4..7] == address.map(i32::from),
                    "physical winner original address differs from input",
                )?;
                let label = match trace[3] {
                    0 => "prior",
                    1 => "source",
                    2 => "no_source",
                    _ => return Err("physical output contains unknown decision".into()),
                };
                let candidates = candidates
                    .iter()
                    .map(|candidate| {
                        let address =
                            (candidate.address != [INACTIVE; 3]).then_some(candidate.address);
                        let score = by_candidate
                            .next()
                            .ok_or("physical candidate score missing")?;
                        Ok(json!({"address": address, "score": score}))
                    })
                    .collect::<Result<Vec<_>>>()?;
                let record = json!({
                    "schema": "uor-r4.4416-source-entry-cold-row/1",
                    "arm": arm, "split": split,
                    "case_id": hex::encode(row.case_id), "group_id": hex::encode(row.group_id),
                    "prefix_sha256": hex::encode(row.prefix_digest),
                    "decision": label,
                    "best_index": best, "best_score": trace[0], "top_ties": trace[1],
                    "best_address": (address != [INACTIVE; 3]).then_some(address),
                    "candidates": candidates,
                });
                serde_json::to_writer(&mut case_rows, &record)?;
                writeln!(case_rows)?;
            }
            check(
                by_candidate.next().is_none() && decisions.next().is_none(),
                "unexpected physical output beyond the complete candidates and rows",
            )?;
            write(
                &output.join(format!("cold-{arm}-{split}.jsonl")),
                &case_rows,
            )?;
            readout.push(json!({"arm": arm, "split": split, "rows": tape.rows.len(), "sha256": digest(&case_rows)}));
        }
    }
    Ok(json!({
        "schema": "uor-r4.4416-source-entry-cold-result/1",
        "scope": "opened-4338-and-historical-controls-source-cold-read-only",
        "physical_gpu": true,
        "artifact_sha256": D11_SHA,
        "state_sha256": hex::encode(prepared.base.state),
        "tokenizer_sha256": hex::encode(prepared.base.tokenizer),
        "readout": readout,
    }))
}

#[test]
fn packet_refuses_corrupt_original_addresses_and_detached_identity() -> Result<()> {
    let manifest = packet_index(&Pin {
        path: PACKET_REGISTRY.into(),
        sha256: PACKET_SHA.into(),
    })?;
    fn decode(bytes: &[u8]) -> Result<Vec<Value>> {
        std::str::from_utf8(bytes)?
            .lines()
            .map(|line| Ok(serde_json::from_str(line)?))
            .collect()
    }
    fn lines(rows: &[Value]) -> Result<Vec<u8>> {
        let mut bytes = Vec::new();
        for row in rows {
            serde_json::to_writer(&mut bytes, row)?;
            writeln!(bytes)?;
        }
        Ok(bytes)
    }

    let all = decode(&manifest[FIT_FILE].read()?)?;
    let labels = decode(&manifest[TRUTH_FILE].read()?)?;
    let first = &all[0];
    let partner = all
        .iter()
        .find(|row| row["case_id"] == first["partner_id"])
        .ok_or("missing known reciprocal test row")?;
    let pair = vec![first.clone(), partner.clone()];
    let input = read_input(&lines(&pair)?, 2, false)?;
    let truth: Vec<_> = labels
        .into_iter()
        .filter(|row| row["case_id"] == first["case_id"] || row["case_id"] == partner["case_id"])
        .collect();
    read_fit_truth(&lines(&truth)?, &input)?;
    assert!(read_input(&lines(&pair[..1])?, 2, false).is_err());
    assert!(read_input(&lines(&[first.clone(), first.clone()])?, 2, false).is_err());
    assert!(read_fit_truth(&lines(&truth[..1])?, &input).is_err());

    let mut mutations = Vec::new();
    for key in ["answer", "role"] {
        let mut corrupt = pair.clone();
        corrupt[0][key] = "injected".into();
        mutations.push(corrupt);
    }
    let mut corrupt = pair.clone();
    corrupt[0]["prefix_ids"][0] = 4095.into();
    mutations.push(corrupt);
    let mut corrupt = pair.clone();
    corrupt[0]["partner_id"] = first["case_id"].clone();
    mutations.push(corrupt);
    for key in ["position", "token_id", "same_id_ordinal"] {
        let mut corrupt = pair.clone();
        corrupt[0]["candidates"][0]["address"][key] = 65535.into();
        mutations.push(corrupt);
    }
    for (key, value) in [("byte_end", json!(0)), ("admission", json!("answer"))] {
        let mut corrupt = pair.clone();
        corrupt[0]["candidates"][0][key] = value;
        mutations.push(corrupt);
    }
    for corrupt in mutations {
        assert!(read_input(&lines(&corrupt)?, 2, false).is_err());
    }
    for field in ["case_id", "group_id", "partner_id", "prefix_sha256"] {
        let mut corrupt = truth.clone();
        corrupt[0][field] = "f".repeat(64).into();
        assert!(read_fit_truth(&lines(&corrupt)?, &input).is_err());
    }
    let mut corrupt = truth;
    corrupt[0]["user_bounds"][0] = 0.into();
    assert!(read_fit_truth(&lines(&corrupt)?, &input).is_err());
    Ok(())
}
