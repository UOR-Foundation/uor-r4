//! Detached 2 × 2 source-writer comparison. Its inputs are already committed.
use super::*;
use std::fmt;

#[allow(dead_code)]
mod physical;

const P4_STATE: &str = "368033364f68ec16523735adf71b036b56902c5a9e9a816e6146a85a2874e778";
const BLIND: &str = "a5b3ec8bcec9f62da535902d5c8ee4a3b39d7914f70ec43feffac422b35245d6";
const PHYSICAL_DIAGONAL: &str = "uor-r4.4418-source-writer-cold/1";
const PHYSICAL_CROSSED: &str = "uor-r4.4419-source-writer-cross-cold/1";
const PAYLOAD_END: usize = BUNDLE_BYTES - 32;
const MODE_OFFSET: usize = 72;
const WEIGHTS_START: usize = 80;
const WRITER_START: usize = WEIGHTS_START + 32_768 * 2;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialOrd, Ord, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
enum Side {
    Masked,
    Exposed,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Masked => "masked",
            Self::Exposed => "exposed",
        })
    }
}

impl Side {
    fn code(self) -> u8 {
        u8::from(self == Self::Exposed)
    }
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialOrd, Ord, PartialEq, Eq)]
struct Cell {
    seed: u64,
    train_arm: Side,
    serve_mode: Side,
}

impl Cell {
    fn is_diagonal(self) -> bool {
        self.train_arm == self.serve_mode
    }
}

fn cells() -> impl Iterator<Item = Cell> {
    SEEDS.into_iter().flat_map(|seed| {
        [Side::Masked, Side::Exposed]
            .into_iter()
            .flat_map(move |train_arm| {
                [Side::Masked, Side::Exposed]
                    .into_iter()
                    .map(move |serve_mode| Cell {
                        seed,
                        train_arm,
                        serve_mode,
                    })
            })
    })
}

#[derive(Clone, Debug, Serialize)]
struct BundleIdentity {
    path: PathBuf,
    parent_bundle_sha256: String,
    bundle_sha256: String,
    weights_sha256: String,
}

fn check_bundle(bytes: &[u8], mode: Side) -> Result<()> {
    require(
        bytes.len() == BUNDLE_BYTES
            && &bytes[..8] == b"UORPW001"
            && hex::encode(&bytes[8..40]) == P4_STATE
            && hex::encode(&bytes[40..72]) == TOKENIZER_SHA256
            && bytes[MODE_OFFSET] == mode.code()
            && bytes[73..WEIGHTS_START] == [0; 7]
            && Sha256::digest(&bytes[..PAYLOAD_END])[..] == bytes[PAYLOAD_END..],
        "bundle state, tokenizer, header mode, or structural digest disagrees",
    )
}

fn check_bundle_pair(parent: &[u8], bytes: &[u8], cell: Cell) -> Result<()> {
    check_bundle(parent, cell.train_arm)?;
    check_bundle(bytes, cell.serve_mode)?;
    require(
        bytes[..MODE_OFFSET] == parent[..MODE_OFFSET]
            && bytes[MODE_OFFSET + 1..PAYLOAD_END] == parent[MODE_OFFSET + 1..PAYLOAD_END],
        "crossed attachment changed bytes outside runtime mode and digest",
    )
}

fn checked_bundles(fit: &Path, crossed: &Path) -> Result<BTreeMap<Cell, BundleIdentity>> {
    let mut bundles = BTreeMap::new();
    let mut distinct = BTreeSet::new();
    let mut readers = BTreeMap::new();
    for cell in cells() {
        let parent_path = fit.join(format!("{}-{}.uorpw", cell.seed, cell.train_arm));
        let parent = fs::read(&parent_path)?;
        let path = if cell.is_diagonal() {
            parent_path
        } else {
            crossed.join(format!(
                "bundles/{}-train-{}-serve-{}.uorpw",
                cell.seed, cell.train_arm, cell.serve_mode
            ))
        };
        let bytes = fs::read(&path)?;
        check_bundle_pair(&parent, &bytes, cell).map_err(|e| format!("{cell:?}: {e}"))?;
        let reader = &bytes[WEIGHTS_START..WRITER_START];
        require(
            readers.entry(cell.seed).or_insert_with(|| reader.to_vec()) == reader,
            "reader words differ between trained banks at a fixed seed",
        )?;
        let bundle_sha256 = digest(&bytes);
        require(
            distinct.insert(bundle_sha256.clone()),
            "bundle identity repeated across cells",
        )?;
        bundles.insert(
            cell,
            BundleIdentity {
                path,
                parent_bundle_sha256: digest(&parent),
                bundle_sha256,
                weights_sha256: digest(&bytes[WEIGHTS_START..PAYLOAD_END]),
            },
        );
    }
    Ok(bundles)
}

fn index_tape(path: &Path, crossed: bool) -> Result<BTreeMap<(Cell, String), Value>> {
    let mut rows = BTreeMap::new();
    let mut frozen = BTreeSet::new();
    for row in read_jsonl::<Value>(path)? {
        let id = row["id"].as_str().ok_or("missing capture ID")?.to_owned();
        let cell = if crossed {
            serde_json::from_value::<Cell>(row.clone())?
        } else {
            let arm = row["arm"].as_str().ok_or("missing legacy arm")?;
            let seed = row["seed"].as_u64().ok_or("missing legacy seed")?;
            if arm == "frozen" {
                require(
                    seed == FROZEN_SEED && frozen.insert(id),
                    "invalid legacy frozen row",
                )?;
                continue;
            }
            let side = serde_json::from_value(row["arm"].clone())?;
            Cell {
                seed,
                train_arm: side,
                serve_mode: side,
            }
        };
        require(
            cell.is_diagonal() != crossed,
            "crossed assignment has the wrong runtime mode",
        )?;
        require(
            rows.insert((cell, id), row).is_none(),
            "duplicate seed, bank, mode and prompt",
        )?;
    }
    require(
        rows.len() == 64 && frozen.len() == if crossed { 0 } else { 16 },
        "wrong receipt size",
    )?;
    Ok(rows)
}

fn checked_observation(
    cell: Cell,
    identity: &BundleIdentity,
    d: &Value,
    o: &Value,
    input: &Input,
    tok: &ByteBpeTokenizer,
) -> Result<(Capture, usize)> {
    let obs = &o["ordinary"];
    require(
        d["schema"]
            == if cell.is_diagonal() {
                PHYSICAL_DIAGONAL
            } else {
                PHYSICAL_CROSSED
            }
            && d["user_bounds"] == json!(input.user_bounds)
            && d["bundle_sha256"] == identity.bundle_sha256
            && obs["p4_source_writer"]["sha256"] == identity.bundle_sha256,
        "physical schema, registered bounds, or bundle assignment differs",
    )?;
    if !cell.is_diagonal() {
        require(
            d["parent_bundle_sha256"] == identity.parent_bundle_sha256
                && o["parent_bundle_sha256"] == identity.parent_bundle_sha256
                && o["bundle_sha256"] == identity.bundle_sha256
                && o["weights_sha256"] == identity.weights_sha256,
            "crossed row parent, weight identity, or attachment differs",
        )?;
    }
    let n = physical::compare_crossed(d, o)?;
    let run = RunIdentity {
        seed: cell.seed,
        arm: match cell.serve_mode {
            Side::Masked => Arm::Masked,
            Side::Exposed => Arm::Exposed,
        },
        p4_state_sha256: P4_STATE.to_owned(),
        writer_sha256: identity.bundle_sha256.clone(),
        mode: match cell.serve_mode {
            Side::Masked => Mode::Masked,
            Side::Exposed => Mode::Exposed,
        },
    };
    let envelope: CaptureEnvelope = serde_json::from_value(json!({
        "id":input.id,"seed":cell.seed,"arm":run.arm,"messages":o["messages"],"ordinary":obs
    }))?;
    let row = envelope.checked(&run)?;
    check_trace(&row, input)?;
    check_reply_text(&row, tok)?;
    Ok((row, n))
}

fn outcome(answer: &Truth, row: &Capture) -> Value {
    let first_wrong = first_difference(&answer.target_ids, &row.generated_ids);
    json!({
        "emitted_ids":row.generated_ids,
        "first_wrong":first_wrong,
        "stop":row.stop,
        "exact_through_eos":first_wrong.is_none() && row.stop == Stop::Eos,
    })
}

fn decision_contrast(masked: &Value, exposed: &Value, runtime_intervention: bool) -> Result<Value> {
    require(
        masked["route"] == exposed["route"] && masked["election"] == exposed["election"],
        "fixed seed reader changed its route or election",
    )?;
    let route = &masked["route"];
    let source = route["kind"] == "source";
    let a = masked["steps"].as_array().ok_or("missing masked steps")?;
    let b = exposed["steps"].as_array().ok_or("missing exposed steps")?;
    let mut common_history_decisions = 0;
    let mut first_effective_carry_change = None;
    let mut first_winner_slots_change = None;
    let mut first_same_winner_slots_change = None;
    let mut first_winner_change = None;
    for (offset, (a, b)) in a.iter().zip(b).enumerate() {
        common_history_decisions += 1;
        require(
            a["prefix_sha256"] == b["prefix_sha256"]
                && a["current_carry"] == b["current_carry"]
                && a["prior"] == b["prior"],
            "causal prefixes, unconditioned carry or prior differ before output divergence",
        )?;
        if runtime_intervention && !source {
            require(a == b, "no-address runtime intervention changed a decision")?;
        }
        if runtime_intervention && a["effective_carry"] == b["effective_carry"] {
            require(
                a["writer"] == b["writer"],
                "fixed bank and effective carry elected different results",
            )?;
        }
        let winner_changed = a["writer"]["token"] != b["writer"]["token"];
        if a["effective_carry"] != b["effective_carry"] {
            require(
                runtime_intervention && source,
                "effective carry changed without source intervention",
            )?;
            first_effective_carry_change.get_or_insert(json!({
                "offset":offset,"masked":a["effective_carry"],"exposed":b["effective_carry"]
            }));
        }
        if a["writer"]["addresses"] != b["writer"]["addresses"] {
            let change = json!({
                "offset":offset,"masked":a["writer"]["addresses"],"exposed":b["writer"]["addresses"]
            });
            first_winner_slots_change.get_or_insert(change.clone());
            if !winner_changed {
                first_same_winner_slots_change.get_or_insert(change);
            }
        }
        if winner_changed {
            first_winner_change = Some(json!({
                "offset":offset,"masked":a["writer"],"exposed":b["writer"]
            }));
            break;
        }
    }
    let stream_changed =
        masked["emitted"] != exposed["emitted"] || masked["stop"] != exposed["stop"];
    require(
        stream_changed == first_winner_change.is_some(),
        "stream changed without an observed common-history winner divergence",
    )?;
    if runtime_intervention {
        require(
            !stream_changed || (source && first_effective_carry_change.is_some()),
            "runtime changed emission without changing the effective source-conditioned carry",
        )?;
    }
    Ok(json!({
        "common_history_decisions":common_history_decisions,
        "first_effective_carry_change":first_effective_carry_change,
        "first_winner_slots_change":first_winner_slots_change,
        "first_same_winner_slots_change":first_same_winner_slots_change,
        "first_winner_change":first_winner_change,
        "stream_changed":stream_changed,
    }))
}

struct Observation {
    row: Capture,
    device: Value,
}

fn compare_pair(answer: &Truth, a: &Observation, b: &Observation, runtime: bool) -> Result<Value> {
    let decisions = decision_contrast(&a.device, &b.device, runtime)?;
    let a_outcome = outcome(answer, &a.row);
    let b_outcome = outcome(answer, &b.row);
    let offset = |result: &Value| {
        result["first_wrong"]["offset"]
            .as_u64()
            .unwrap_or(answer.target_ids.len() as u64)
    };
    Ok(json!({
        "route":a.row.route,
        "decisions":decisions,
        "masked":a_outcome,
        "exposed":b_outcome,
        "first_wrong_offset_shift":offset(&b_outcome) as i64 - offset(&a_outcome) as i64,
        "opening_correct_masked":a.row.generated_ids.first() == answer.target_ids.first(),
        "opening_correct_exposed":b.row.generated_ids.first() == answer.target_ids.first(),
        "became_exact": a_outcome["exact_through_eos"] == false && b_outcome["exact_through_eos"] == true,
        "lost_exact": a_outcome["exact_through_eos"] == true && b_outcome["exact_through_eos"] == false,
        "gained_eos":a.row.stop == Stop::Cap && b.row.stop == Stop::Eos,
        "lost_eos":a.row.stop == Stop::Eos && b.row.stop == Stop::Cap,
    }))
}

fn contrast_summary<'a>(rows: impl Iterator<Item = &'a Value>) -> Value {
    let rows: Vec<_> = rows.collect();
    let count = |key: &str| rows.iter().filter(|row| row[key] == true).count();
    let decision = |key: &str| {
        rows.iter()
            .filter(|row| !row["decisions"][key].is_null())
            .count()
    };
    let (mut later, mut earlier) = (0, 0);
    for row in &rows {
        match row["first_wrong_offset_shift"].as_i64() {
            Some(n) if n > 0 => later += 1,
            Some(n) if n < 0 => earlier += 1,
            _ => (),
        }
    }
    json!({
        "pairs":rows.len(),
        "changed_replies":decision("first_winner_change"),
        "changed_carry_before_or_at_divergence":decision("first_effective_carry_change"),
        "changed_winner_slots_before_or_at_divergence":decision("first_winner_slots_change"),
        "changed_slots_with_same_winner":decision("first_same_winner_slots_change"),
        "first_wrong_later":later,"first_wrong_earlier":earlier,"first_wrong_unchanged":rows.len()-later-earlier,
        "opening_gained":rows.iter().filter(|r| r["opening_correct_masked"] == false && r["opening_correct_exposed"] == true).count(),
        "opening_lost":rows.iter().filter(|r| r["opening_correct_masked"] == true && r["opening_correct_exposed"] == false).count(),
        "became_exact":count("became_exact"),"lost_exact":count("lost_exact"),
        "gained_eos":count("gained_eos"),"lost_eos":count("lost_eos"),
    })
}

fn summarize_cell(
    cohort: &Cohort,
    cell: Cell,
    observations: &BTreeMap<(Cell, String), Observation>,
    articles: &BTreeSet<usize>,
) -> Result<Value> {
    let rows = cohort
        .truth
        .iter()
        .map(|label| {
            let row = &observations[&(cell, label.id.clone())].row;
            let difference = first_difference(&label.target_ids, &row.generated_ids);
            RowGrade {
                seed: cell.seed,
                arm: row.arm,
                id: &label.id,
                case_id: &label.case_id,
                pair: label.pair,
                split: cohort.split,
                variant: label.variant,
                supported: label.supported,
                stop: row.stop,
                emitted_ids: &row.generated_ids,
                route: row.route,
                source_carry_code: row.source_carry_code,
                transport_changed_steps: row
                    .steps
                    .iter()
                    .filter(|s| s.effective_carry_code != s.current_carry_code)
                    .count(),
                exact_through_eos: difference.is_none() && row.stop == Stop::Eos,
                first_difference: difference,
                blind_ticket: String::new(),
            }
        })
        .collect::<Vec<_>>();
    let by_pair = indexed(&rows, |row| (row.pair, row.supported, row.variant))?;
    let pairs = articles
        .iter()
        .map(|&pair| {
            pair_grade(
                pair,
                by_pair[&(pair, true, Variant::Original)],
                by_pair[&(pair, true, Variant::ConstructedEdit)],
                by_pair[&(pair, false, Variant::Original)],
                by_pair[&(pair, false, Variant::ConstructedEdit)],
            )
        })
        .collect::<Vec<_>>();
    Ok(json!({"cell":cell,"split":cohort.split,"summary":summarize(&rows, &pairs)}))
}

fn comparisons(
    cohorts: &[Cohort],
    observations: &BTreeMap<(Cell, String), Observation>,
) -> Result<(Vec<Value>, Vec<Value>, Vec<Value>)> {
    let mut compact = Vec::new();
    let mut rows = Vec::new();
    let mut regressions = Vec::new();
    for cohort in cohorts {
        for seed in SEEDS {
            for answer in &cohort.truth {
                let get = |train_arm, serve_mode| {
                    &observations[&(
                        Cell {
                            seed,
                            train_arm,
                            serve_mode,
                        },
                        answer.id.clone(),
                    )]
                };
                use Side::{Exposed as E, Masked as M};
                let (mm, me, em, ee) = (get(M, M), get(M, E), get(E, M), get(E, E));
                let keys = [
                    ("runtime_at_masked_weights", mm, me, true),
                    ("runtime_at_exposed_weights", em, ee, true),
                    ("weights_at_masked_runtime", mm, em, false),
                    ("weights_at_exposed_runtime", me, ee, false),
                ];
                let mut effects = serde_json::Map::new();
                for (kind, a, b, runtime) in keys {
                    let comparison = compare_pair(answer, a, b, runtime).map_err(|e| {
                        format!("seed {seed}, prompt {} and {kind}: {e}", answer.id)
                    })?;
                    effects.insert(kind.to_owned(), comparison);
                }
                let regression = !answer.supported
                    && matches!(
                        (cohort.split, answer.pair, answer.variant),
                        (Split::Fit, 2, Variant::ConstructedEdit)
                            | (Split::Internal, 15, Variant::Original)
                    );
                if regression {
                    let opening = |o: &Observation| o.row.generated_ids[0];
                    let values = [opening(mm), opening(me), opening(em), opening(ee)];
                    let target = answer.target_ids[0];
                    require(
                        values[0] == target && values[3] != target,
                        "previous reported opening regression did not reproduce",
                    )?;
                    let effect = match (values[1] == target, values[2] == target) {
                        (true, false) => "trained_weights_alone",
                        (false, true) => "runtime_source_alone",
                        (false, false) => "both_individually_sufficient",
                        (true, true) => "requires_combination",
                    };
                    regressions.push(json!({
                        "seed":seed,"split":cohort.split,"pair":answer.pair,"variant":answer.variant,
                        "expected_opening_id":target,
                        "outcomes_in_masked_masked__masked_exposed__exposed_masked__exposed_exposed_order":values,
                        "opening_correctness_classification":effect,"route":mm.row.route,
                        "masked_masked":outcome(answer,&mm.row),"masked_exposed":outcome(answer,&me.row),
                        "exposed_masked":outcome(answer,&em.row),"exposed_exposed":outcome(answer,&ee.row),
                    }));
                }
                rows.push(json!({
                    "seed":seed,"split":cohort.split,"id":answer.id,"pair":answer.pair,
                    "variant":answer.variant,"supported":answer.supported,"effects":effects,
                }));
            }
            for kind in [
                "runtime_at_masked_weights",
                "runtime_at_exposed_weights",
                "weights_at_masked_runtime",
                "weights_at_exposed_runtime",
            ] {
                for route in ["source", "no_source", "inconclusive"] {
                    let subset = rows.iter().filter_map(|r| {
                        let effect = &r["effects"][kind];
                        (r["seed"] == seed
                            && r["split"] == json!(cohort.split)
                            && effect["route"]["kind"] == route)
                            .then_some(effect)
                    });
                    compact.push(json!({"seed":seed,"split":cohort.split,"contrast":kind,"route":route,"summary":contrast_summary(subset)}));
                }
            }
        }
    }
    require(
        regressions.len() == 4,
        "missing crossed attribution of past opening regressions",
    )?;
    Ok((rows, compact, regressions))
}

pub(super) fn run() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let [tokenizer, fit, bundles, blind, packet, old_device, old_ordinary, new_device, new_ordinary, output] =
        args.as_slice()
    else {
        return Err("expected TOKENIZER SEALED_FIT SEALED_BUNDLES BLIND PACKET SEALED_4418_GPU SEALED_4418_ORDINARY SEALED_4419_GPU SEALED_4419_ORDINARY NEW_OUTPUT".into());
    };
    let bytes = fs::read(tokenizer)?;
    require(
        bytes.len() == TOKENIZER_BYTES && digest(&bytes) == TOKENIZER_SHA256,
        "unexpected pinned tokenizer bytes",
    )?;
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("invalid tokenizer")?;
    require(
        tok.vocab_size() == usize::from(VOCAB),
        "unexpected vocabulary size",
    )?;
    let all_bundles = checked_bundles(fit, bundles)?;
    check_inventory(bundles, &all_bundles)?;
    let diagonal_only = new_device == Path::new("-") && new_ordinary == Path::new("-");
    let selected_cells = || cells().filter(|cell| !diagonal_only || cell.is_diagonal());
    let cohorts = [
        selected_fit(
            read_jsonl(&packet.join("fit.input.jsonl"))?,
            read_jsonl(&packet.join("fit.truth.jsonl"))?,
        )?,
        Cohort {
            split: Split::Internal,
            inputs: read_jsonl(&packet.join("internal.input.jsonl"))?,
            truth: read_jsonl(&packet.join("internal.truth.jsonl"))?,
        },
    ];
    require(
        digest(&fs::read(blind)?) == BLIND,
        "literal users differ from original capture packet",
    )?;
    let blind = read_jsonl::<Value>(blind)?;
    let blind_inputs = indexed(&blind, |row| row["id"].as_str().unwrap_or("").to_owned())?;
    let mut paths = BTreeSet::new();
    let mut observations = BTreeMap::new();
    let mut per_cell = Vec::new();
    let mut matched_steps = [0usize; 2];
    let mut devices = index_tape(&old_device.join("gpu-generations.jsonl"), false)?;
    let mut ordinary = index_tape(&old_ordinary.join("captures.jsonl"), false)?;
    if !diagonal_only {
        devices.extend(index_tape(&new_device.join("gpu-generations.jsonl"), true)?);
        ordinary.extend(index_tape(&new_ordinary.join("captures.jsonl"), true)?);
    }
    for cohort in &cohorts {
        let articles = truth_shape(&cohort.truth)?;
        let input_rows = indexed(&cohort.inputs, |row| row.id.clone())?;
        let label_rows = indexed(&cohort.truth, |row| row.id.clone())?;
        require(
            input_rows.keys().eq(label_rows.keys()),
            "released input and truth IDs differ",
        )?;
        for (id, input) in input_rows {
            require(
                paths.insert(id.clone())
                    && blind_inputs
                        .get(&id)
                        .is_some_and(|r| r["messages"] == json!(input.messages)),
                "blind prompt identity or messages differ across observations",
            )?;
            check_input(input, &tok)?;
            for cell in selected_cells() {
                let key = (cell, id.to_owned());
                let device = devices
                    .remove(&key)
                    .ok_or("missing registered device observation")?;
                let ordinary = ordinary
                    .remove(&key)
                    .ok_or("missing registered ordinary observation")?;
                let (row, steps) =
                    checked_observation(cell, &all_bundles[&cell], &device, &ordinary, input, &tok)
                        .map_err(|e| format!("{cell:?}, case {id}: {e}"))?;
                matched_steps[usize::from(!cell.is_diagonal())] += steps;
                observations.insert(key, Observation { row, device });
            }
        }
        for cell in selected_cells() {
            per_cell.push(summarize_cell(cohort, cell, &observations, &articles)?);
        }
    }
    require(
        devices.is_empty() && ordinary.is_empty() && paths.len() == 16 && blind_inputs.len() == 16,
        "input, device, or ordinary receipts contain unmatched rows",
    )?;
    let (pairs, summary, regressions) = if diagonal_only {
        (Vec::new(), Vec::new(), Vec::new())
    } else {
        comparisons(&cohorts, &observations)?
    };
    let identities: Vec<_> = all_bundles
        .iter()
        .map(|(cell, identity)| json!({"cell":cell,"identity":identity}))
        .collect();
    let summary = json!({
        "schema":"uor-r4.4419-detached-grade/1",
        "parity":{"diagonal_turns":64,"diagonal_steps":matched_steps[0],"crossed_turns":if diagonal_only { 0 } else { 64 },"crossed_steps":matched_steps[1]},
        "bundle_identities":identities,"cells":per_cell,"contrasts_by_split_seed_and_route":summary,
        "prior_opening_regressions":regressions
    });
    fs::create_dir(output)?;
    write_jsonl(&output.join("case-contrasts.private.jsonl"), &pairs)?;
    fs::write(
        output.join("summary.json"),
        serde_json::to_vec_pretty(&summary)?,
    )?;
    Ok(())
}

fn check_inventory(directory: &Path, actual: &BTreeMap<Cell, BundleIdentity>) -> Result<()> {
    let inventory: Value =
        serde_json::from_reader(fs::File::open(directory.join("bundles.json"))?)?;
    let rows = inventory["bundles"]
        .as_array()
        .ok_or("missing sealed bundle inventory")?;
    require(
        inventory["schema"] == "uor-r4.4419-crossed-bundles/1" && rows.len() == 4,
        "bad crossed inventory schema or size",
    )?;
    let mut seen = BTreeSet::new();
    for row in rows {
        let cell: Cell = serde_json::from_value(row.clone())?;
        let identity = actual
            .get(&cell)
            .ok_or("unknown seed, train arm and runtime mode in bundle inventory")?;
        require(
            !cell.is_diagonal()
                && seen.insert(cell)
                && row["sha256"] == identity.bundle_sha256
                && row["parent_bundle_sha256"] == identity.parent_bundle_sha256
                && row["weights_sha256"] == identity.weights_sha256,
            "sealed inventory disagrees with independently checked bundle identities",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests;
