use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, error::Error, fs, io, path::Path};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const D: usize = 1024;
const ADJ: usize = 10;
const WIDTH: usize = 6144;
const BANKS: usize = 3;
const N: usize = BANKS * WIDTH;
const CLAMP: i64 = 1 << 22;
const Q15: i64 = 1 << 15;
const PARENT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const AXES: [&str; ADJ] = [
    "future_carry_in",
    "carry_from_same_token_read",
    "bound_adj",
    "key_out_adj",
    "value_out_adj",
    "query_out_adj",
    "carry_to_previous",
    "write_gate_q15_repeated_per_quaternion",
    "rotation_adj",
    "carry_to_previous_before_bos_reset",
];
const SLICES: [&str; 6] = [
    "key_diag_q12",
    "key_shears_q15",
    "value_diag_q12",
    "value_shears_q15",
    "query_diag_q12",
    "query_shears_q15",
];

fn need(ok: bool, message: &str) -> Result<()> {
    if !ok {
        return Err(io::Error::new(io::ErrorKind::InvalidData, message).into());
    }
    Ok(())
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Deserialize)]
struct Probe {
    pair_id: String,
    condition: String,
    requested_slot: String,
    input_ids: Vec<u16>,
    source_indices_a: Vec<usize>,
    source_indices_b: Vec<usize>,
    loss_index: usize,
    target_id: u16,
    rival_id: u16,
}

fn finite_masked(index: usize, probe: &Probe) -> Result<bool> {
    let adjacent = [0, 19, 319, 73];
    let delayed = [0, 19, 319, 73, 177, 3000, 12, 705, 1555, 22, 256, 73];
    let (name, input_ids) = match index {
        0 => ("adjacent", adjacent.as_slice()),
        1 => ("delayed", delayed.as_slice()),
        2 => ("zero", delayed.as_slice()),
        _ => return Err("unexpected finite control index".into()),
    };
    need(
        probe.pair_id == name
            && probe.condition == "original"
            && probe.requested_slot == "b"
            && probe.input_ids == input_ids
            && probe.source_indices_a == [1]
            && probe.source_indices_b == [2]
            && probe.loss_index == input_ids.len() - 1
            && probe.target_id == 418
            && probe.rival_id == 888,
        "finite control identity differs from the declared fixture",
    )?;
    Ok(index == 2)
}

fn verify_supervision(
    mask: &[usize],
    positions: usize,
    count: &Value,
    expected: usize,
) -> Result<()> {
    need(
        mask.split_last().is_some_and(|(&last, prefix)| {
            last == expected && prefix.len() == positions && prefix.iter().all(|&flag| flag == 0)
        }) && count == expected,
        "invalid supervision mask or count",
    )
}

#[derive(Deserialize, Serialize)]
struct Update {
    gradient_nonzero: [usize; BANKS],
    isolated_update: [usize; 6],
    omission_changes_full_update: [usize; 6],
}

#[derive(Deserialize)]
struct Outcome {
    full_update: [usize; 6],
    a: Update,
    b: Update,
}

impl Outcome {
    fn ordered(&self) -> [&Update; 2] {
        [&self.a, &self.b]
    }
}

fn verify_finite_outcome(masked: bool, loss: &Value, outcome: &Outcome) -> Result<()> {
    need(
        loss.as_u64().is_some_and(|value| (value == 0) == masked),
        "invalid finite loss for the supervision mask",
    )?;
    need(
        outcome
            .full_update
            .iter()
            .enumerate()
            .all(|(i, &count)| count <= [D, WIDTH - D][i % 2]),
        "finite full-update count exceeds the stock slice width",
    )?;
    if masked {
        need(
            outcome.full_update == [0; 6]
                && outcome.ordered().iter().all(|update| {
                    update.gradient_nonzero == [0; BANKS]
                        && update.isolated_update == [0; 6]
                        && update.omission_changes_full_update == [0; 6]
                }),
            "masked finite control contains nonzero optimizer effects",
        )
    } else {
        let both_writes = |counts: [usize; 6]| {
            counts[..2].iter().any(|&count| count > 0)
                && counts[2..4].iter().any(|&count| count > 0)
        };
        need(
            both_writes(outcome.full_update)
                && both_writes(outcome.b.isolated_update)
                && both_writes(outcome.b.omission_changes_full_update),
            "finite positive has no effective key or value update",
        )
    }
}

#[derive(Clone, Copy, Default, Serialize)]
struct Signed {
    positive: usize,
    negative: usize,
    l1: u128,
}

impl Signed {
    fn words<T: Copy + Into<i64>>(words: &[T]) -> Self {
        words.iter().fold(Self::default(), |mut stats, &word| {
            let word = word.into();
            stats.positive += usize::from(word > 0);
            stats.negative += usize::from(word < 0);
            stats.l1 += u128::from(word.unsigned_abs());
            stats
        })
    }

    fn add(&mut self, other: Self) {
        self.positive += other.positive;
        self.negative += other.negative;
        self.l1 += other.l1;
    }

    fn nonzero(&self) -> usize {
        self.positive + self.negative
    }
}

#[derive(Default, Serialize)]
struct Arithmetic {
    components: usize,
    saturated_merges: usize,
    nonzero_inputs_cancelled: usize,
    nonzero_merge_zero_write: usize,
    nonzero_merge_zero_keep: usize,
    zero_gate_components_with_credit: usize,
    positive_gate_components_rounded_to_zero: usize,
    reset_components_discarded: usize,
}

fn clamp(x: i64) -> i32 {
    x.clamp(-CLAMP, CLAMP) as i32
}

fn gate_mul(part: i64, x: i32) -> i32 {
    clamp((part * i64::from(x) + Q15 / 2) >> 15)
}

fn verify_position(
    axes: [&[i32]; ADJ],
    later_outgoing: Option<&[i32]>,
    reset: bool,
    totals: &mut Arithmetic,
) -> Result<()> {
    let [incoming, local, bound, key, value, query, outgoing, gate, rotation, pre_reset] = axes;
    need(
        later_outgoing.map_or_else(
            || incoming.iter().all(|&x| x == 0),
            |later| later == incoming,
        ),
        "cross-token carry link or terminal-zero mismatch",
    )?;
    for block in (0..D).step_by(4) {
        let q = block..block + 4;
        need(
            (0..=32264).contains(&gate[block]) && gate[q.clone()].iter().all(|&g| g == gate[block]),
            "write gate not a bounded quaternion scalar",
        )?;
        need(
            key[block] == 0 && query[block] == 0,
            "nonzero scalar tangent output",
        )?;
        if bound[q.clone()].iter().all(|&x| x == 0) {
            need(
                key[q.clone()]
                    .iter()
                    .chain(&value[q.clone()])
                    .all(|&x| x == 0),
                "zero bound credit generated key or value adjoint",
            )?;
        }
        if rotation[q.clone()].iter().all(|&x| x == 0) {
            need(
                pre_reset[q.clone()].iter().all(|&x| x == 0),
                "zero rotation generated previous carry",
            )?;
        }
        for i in q {
            let sum = i64::from(incoming[i]) + i64::from(local[i]);
            let merged = clamp(sum);
            let g = i64::from(gate[i]);
            need(
                gate_mul(g, merged) == bound[i]
                    && gate_mul(Q15 - g, merged) == rotation[i]
                    && outgoing[i] == if reset { 0 } else { pre_reset[i] },
                "saturated merge, gated write/keep, or reset invariant failed",
            )?;
            totals.components += 1;
            totals.saturated_merges += usize::from(i64::from(merged) != sum);
            totals.nonzero_inputs_cancelled +=
                usize::from(merged == 0 && (incoming[i] != 0 || local[i] != 0));
            totals.nonzero_merge_zero_write += usize::from(merged != 0 && bound[i] == 0);
            totals.nonzero_merge_zero_keep += usize::from(merged != 0 && rotation[i] == 0);
            totals.zero_gate_components_with_credit += usize::from(merged != 0 && g == 0);
            totals.positive_gate_components_rounded_to_zero +=
                usize::from(merged != 0 && g > 0 && bound[i] == 0);
            totals.reset_components_discarded += usize::from(reset && pre_reset[i] != 0);
        }
    }
    Ok(())
}

struct Profile {
    adjoints: [Signed; ADJ],
    parameters: [Signed; BANKS],
}

struct RowResult {
    probe: Probe,
    report: Value,
    spans: [Vec<i64>; 2],
    pass: [[bool; BANKS]; 2],
}

fn add_words(sums: &mut [i64], words: &[i64]) -> Result<()> {
    for (sum, &word) in sums.iter_mut().zip(words) {
        *sum = sum
            .checked_add(word)
            .ok_or("signed gradient aggregate overflow")?;
    }
    Ok(())
}

fn bank_stats(words: &[i64]) -> [Signed; BANKS] {
    std::array::from_fn(|i| Signed::words(&words[i * WIDTH..(i + 1) * WIDTH]))
}

fn row(
    dir: &Path,
    index: usize,
    record: &Value,
    omission: &Value,
    arithmetic: &mut Arithmetic,
    finite: bool,
) -> Result<RowResult> {
    let probe: Probe = serde_json::from_value(record["probe"].clone())?;
    let positions = probe.input_ids.len();
    let spans = [&probe.source_indices_a, &probe.source_indices_b];
    let zero = if finite {
        finite_masked(index, &probe)?
    } else {
        false
    };
    let supervised = usize::from(!zero);
    let adj_name = format!("probe-{index:04}.adj.i32le");
    let param_name = format!("probe-{index:04}.params.i64le");
    let mask: Vec<usize> = serde_json::from_value(record["mask"].clone())?;
    verify_supervision(&mask, positions, &record["supervised"], supervised)?;
    need(
        matches!(probe.requested_slot.as_str(), "a" | "b")
            && probe.loss_index.checked_add(1) == Some(positions)
            && probe.input_ids.first() == Some(&0)
            && probe.input_ids[1..].iter().all(|&x| x > 0 && x < 4096)
            && (2..4096).contains(&probe.target_id)
            && (2..4096).contains(&probe.rival_id)
            && probe.target_id != probe.rival_id
            && spans.iter().all(|s| {
                !s.is_empty()
                    && s.windows(2).all(|pair| pair[0] + 1 == pair[1])
                    && s.iter().all(|&p| p > 0 && p < probe.loss_index)
            })
            && spans[0].last() < spans[1].first()
            && record["observer_matches_stock"] == true
            && record["token_gradient_conservation"] == true
            && (!finite || record["rust_full_gradient_diff_words"] == 0)
            && record["row"] == index
            && record["adjoint_file"] == adj_name
            && record["parameter_file"] == param_name
            && omission["row"] == index
            && omission["pair"] == probe.pair_id
            && omission["condition"] == probe.condition
            && omission["requested"] == probe.requested_slot,
        "invalid source coordinates or device/optimizer row join",
    )?;
    let adj = fs::read(dir.join(adj_name))?;
    let params = fs::read(dir.join(param_name))?;
    need(
        adj.len() == positions * ADJ * D * 4
            && params.len() == positions * N * 8
            && omission["params_sha256"] == sha(&params),
        "binary length or parameter digest mismatch",
    )?;
    let adj: Vec<i32> = adj
        .chunks_exact(4)
        .map(|x| i32::from_le_bytes([x[0], x[1], x[2], x[3]]))
        .collect();
    let mut summed = [vec![0_i64; N], vec![0_i64; N]];
    let mut profiles = Vec::with_capacity(positions);
    for (t, (a, p)) in adj
        .chunks_exact(D * ADJ)
        .zip(params.chunks_exact(N * 8))
        .enumerate()
    {
        let axes: [&[i32]; ADJ] = std::array::from_fn(|i| &a[i * D..(i + 1) * D]);
        let following = ((t + 1) * ADJ + 6) * D;
        verify_position(
            axes,
            adj.get(following..following + D),
            probe.input_ids[t] == 0,
            arithmetic,
        )?;
        let words: Vec<i64> = p
            .chunks_exact(8)
            .map(|x| i64::from_le_bytes([x[0], x[1], x[2], x[3], x[4], x[5], x[6], x[7]]))
            .collect();
        let adjoints = axes.map(Signed::words);
        let parameters = bank_stats(&words);
        need(
            parameters
                .iter()
                .enumerate()
                .all(|(i, s)| s.nonzero() == 0 || adjoints[3 + i].nonzero() > 0),
            "zero projection output adjoint generated nonzero parameter words",
        )?;
        if zero {
            need(
                adjoints
                    .iter()
                    .enumerate()
                    .all(|(i, s)| i == 7 || s.nonzero() == 0)
                    && parameters.iter().all(|s| s.nonzero() == 0),
                "masked finite control contains nonzero credit",
            )?;
        }
        for (fact, span) in spans.iter().enumerate() {
            if span.contains(&t) {
                add_words(&mut summed[fact], &words)?;
            }
        }
        profiles.push(Profile {
            adjoints,
            parameters,
        });
    }

    let outcome: Outcome = serde_json::from_value(omission["outcome"].clone())?;
    if finite {
        verify_finite_outcome(zero, &record["loss"], &outcome)?;
    }
    let mut pass = [[false; BANKS]; 2];
    let mut facts = Vec::new();
    for (fact, update) in outcome.ordered().into_iter().enumerate() {
        let signed = bank_stats(&summed[fact]);
        need(
            signed.map(|s| s.nonzero()) == update.gradient_nonzero
                && [update.isolated_update, update.omission_changes_full_update]
                    .into_iter()
                    .all(|words| {
                        words.iter().enumerate().all(|(i, &count)| {
                            count <= [D, WIDTH - D][i % 2]
                                && (count == 0 || update.gradient_nonzero[i / 2] > 0)
                        })
                    }),
            "raw signed span differs from the stock optimizer receipt",
        )?;
        let mut adjoint = [Signed::default(); ADJ];
        let mut token_params = [Signed::default(); BANKS];
        let mut token_report = Vec::new();
        for &t in spans[fact] {
            let p = &profiles[t];
            for (total, words) in adjoint.iter_mut().zip(p.adjoints) {
                total.add(words);
            }
            for (total, words) in token_params.iter_mut().zip(p.parameters) {
                total.add(words);
            }
            token_report.push(json!({
                "position":t,"distance":probe.loss_index-t,
                "adjoint_nonzero":p.adjoints.map(|s| s.nonzero()),"parameter_nonzero":p.parameters.map(|s| s.nonzero()),
            }));
        }
        pass[fact] = std::array::from_fn(|i| {
            update.gradient_nonzero[i] > 0
                && update.omission_changes_full_update[i * 2..i * 2 + 2]
                    .iter()
                    .any(|&n| n > 0)
        });
        if finite && !zero && fact == 1 {
            need(
                pass[fact].iter().all(|&v| v) && adjoint[0].nonzero() > 0,
                "finite positive fails source-B reachability",
            )?;
        }
        facts.push(json!({
            "tokens":token_report, "adjoint_span":adjoint, "parameter_token_words":token_params,
            "summed_signed_parameter_words":signed, "update":update, "reachability":pass[fact],
        }));
    }
    let earliest = |axis: usize| profiles.iter().position(|p| p.adjoints[axis].nonzero() > 0);
    let first_backward_gap = |axis: usize| {
        profiles
            .iter()
            .rposition(|p| p.adjoints[axis].nonzero() == 0)
    };
    let report = json!({
        "pair":probe.pair_id,"condition":probe.condition,"requested":probe.requested_slot,
        "loss":record["loss"],"boundary":probe.loss_index,"target":probe.target_id,"rival":probe.rival_id,
        "facts_a_b":facts,"full_update":outcome.full_update,
        "position_earliest_nonzero_adjoint":std::array::from_fn::<_,ADJ,_>(earliest),
        "position_first_zero_walking_back_from_boundary":std::array::from_fn::<_,ADJ,_>(first_backward_gap),
        "position_earliest_nonzero_parameter":std::array::from_fn::<_,BANKS,_>(|i|
            profiles.iter().position(|p| p.parameters[i].nonzero() > 0)),
        "position_words_nonzero_from_bos":profiles.iter().map(|p| {
            let mut counts = [0; ADJ + BANKS];
            for (n, s) in counts.iter_mut().zip(p.adjoints.iter().chain(&p.parameters)) { *n=s.nonzero(); }
            counts
        }).collect::<Vec<_>>(),
    });
    Ok(RowResult {
        probe,
        report,
        spans: summed,
        pass,
    })
}

#[derive(Default, Serialize)]
struct Stratum {
    lanes: usize,
    lanes_requested_or_rival_credit: [[usize; BANKS]; 2],
    lanes_requested_or_rival_omission: [[usize; BANKS]; 2],
    lanes_requested_any_write_omission: usize,
    lanes_requested_both_writes_omission: usize,
}

fn cohort(rows: &[RowResult], fixed: bool) -> Value {
    let mut strata: BTreeMap<String, Stratum> = BTreeMap::new();
    let mut wording: BTreeMap<String, Stratum> = BTreeMap::new();
    let mut paired: BTreeMap<(&str, &str), [Option<&RowResult>; 2]> = BTreeMap::new();
    for r in rows {
        let p = &r.probe;
        let slot = usize::from(p.requested_slot == "b");
        let passage = p.pair_id.split('/').next().unwrap_or(&p.pair_id);
        let stats = [
            strata
                .entry(format!("{passage}/{}", p.requested_slot))
                .or_default(),
            wording
                .entry(format!("{}/{}", p.pair_id, p.requested_slot))
                .or_default(),
        ];
        for s in stats {
            s.lanes += 1;
            s.lanes_requested_any_write_omission += usize::from(r.pass[slot][0] || r.pass[slot][1]);
            s.lanes_requested_both_writes_omission +=
                usize::from(r.pass[slot][0] && r.pass[slot][1]);
            for (role, span) in [slot, slot ^ 1].into_iter().enumerate() {
                for (bank, stats) in bank_stats(&r.spans[span]).into_iter().enumerate() {
                    s.lanes_requested_or_rival_credit[role][bank] +=
                        usize::from(stats.nonzero() > 0);
                    s.lanes_requested_or_rival_omission[role][bank] +=
                        usize::from(r.pass[span][bank]);
                }
            }
        }
        paired.entry((&p.pair_id, &p.condition)).or_default()[slot] = Some(r);
    }
    let changes = |a: &[i64], b: &[i64]| {
        std::array::from_fn::<_, BANKS, _>(|i| {
            let span = i * WIDTH..(i + 1) * WIDTH;
            a[span.clone()]
                .iter()
                .zip(&b[span])
                .filter(|(x, y)| x != y)
                .count()
        })
    };
    let comparisons: Vec<_> = paired.into_iter().filter_map(|((pair, condition), [a,b])| {
        let (a,b) = (a?,b?);
        Some(json!({
            "pair":pair,"condition":condition,"token_boundary_shift_b_minus_a":b.probe.loss_index as i32-a.probe.loss_index as i32,
            "target_and_rival_identical":a.probe.target_id==b.probe.target_id && a.probe.rival_id==b.probe.rival_id,
            "same_fact_signed_gradient_words_changed_by_question":[changes(&a.spans[0],&b.spans[0]),changes(&a.spans[1],&b.spans[1])],
            "question_a_own_rival_l1":[bank_stats(&a.spans[0]).map(|s|s.l1),bank_stats(&a.spans[1]).map(|s|s.l1)],
            "question_b_own_rival_l1":[bank_stats(&b.spans[1]).map(|s|s.l1),bank_stats(&b.spans[0]).map(|s|s.l1)],
            "question_a_own_rival_omission":[a.pass[0],a.pass[1]],"question_b_own_rival_omission":[b.pass[1],b.pass[0]],
        }))
    }).collect();
    let mut edit_comparisons = Vec::new();
    for original in rows.iter().filter(|r| r.probe.condition == "original") {
        for edit in rows.iter().filter(|r| {
            r.probe.pair_id == original.probe.pair_id
                && r.probe.requested_slot == original.probe.requested_slot
                && r.probe.condition != "original"
        }) {
            edit_comparisons.push(json!({
                "pair":edit.probe.pair_id,"requested":edit.probe.requested_slot,"condition":edit.probe.condition,
                "target_identical":original.probe.target_id==edit.probe.target_id,
                "rival_identical":original.probe.rival_id==edit.probe.rival_id,
                "same_fact_signed_gradient_words_changed":[changes(&original.spans[0],&edit.spans[0]),changes(&original.spans[1],&edit.spans[1])],
            }));
        }
    }
    json!({
        "pass_all_four_true_strata":(!fixed).then(|| strata.len()==4 && strata.values().all(|s|s.lanes_requested_any_write_omission > 0)),
        "by_stratum":strata,"by_wording":wording,
        "question_comparisons":comparisons,"fact_edit_comparisons":edit_comparisons,
    })
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [mode, raw, optimizer, report_path] = args.as_slice() else {
        return Err("usage: v4-fact-credit-reading finite|train|fixed TRACE_DIR OMISSION_JSON NEW_ROW_PROFILES".into());
    };
    let finite = mode == "finite";
    let expected = match mode.as_str() {
        "finite" => 3,
        "train" => 36,
        "fixed" => 12,
        _ => return Err("invalid cohort".into()),
    };
    let raw = Path::new(raw);
    let summary_bytes = fs::read(raw.join("summary.json"))?;
    let summary: Value = serde_json::from_slice(&summary_bytes)?;
    let optimizer_bytes = fs::read(optimizer)?;
    let omission: Value = serde_json::from_slice(&optimizer_bytes)?;
    let records: Vec<Value> = fs::read_to_string(raw.join("rows.jsonl"))?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let receipts = omission["rows"]
        .as_array()
        .ok_or("missing optimizer rows")?;
    need(
        summary["schema"] == "uor-r4.4410-fact-credit-device/1"
            && summary["mode"] == if finite { "finite" } else { "observe" }
            && summary["checkpoint_sha256"] == PARENT
            && omission["parent_sha256"] == PARENT
            && summary["device_uuid"] == "GPU-7c813ad0-2151-bb1d-5efb-a3340b9a6a41"
            && summary["layer_zero_based"] == 4
            && summary["dimension"] == D
            && summary["parameter_flat_start"] == 10088704
            && summary["shears_per_bank"] == WIDTH - D
            && summary["adjoint_axes"] == json!(AXES)
            && summary["parameter_axes"] == json!(["key_out", "value_out", "query_out"])
            && summary["stock_weights_and_optimizer_moments_unchanged"] == true
            && omission["schema"] == "4410-native-source-omission/1"
            && omission["slice_order"] == json!(SLICES)
            && (finite || summary["probe_input_sha256"] == omission["probes_sha256"])
            && summary["rows"].as_array() == Some(&records)
            && records.len() == expected
            && receipts.len() == expected,
        "wrong device, checkpoint, dimensions, roster, or optimizer receipt",
    )?;
    if finite {
        let mut probe_tape = Vec::new();
        for record in &records {
            serde_json::to_writer(&mut probe_tape, &record["probe"])?;
            probe_tape.push(b'\n');
        }
        need(
            omission["probes_sha256"] == sha(&probe_tape),
            "finite observer and optimizer probe tape identities differ",
        )?;
    }
    let mut arithmetic = Arithmetic::default();
    let rows = records
        .iter()
        .zip(receipts)
        .enumerate()
        .map(|(i, (item, receipt))| {
            row(raw, i, item, receipt, &mut arithmetic, finite)
                .map_err(|e| format!("{mode} row {i}: {e}"))
        })
        .collect::<std::result::Result<Vec<_>, _>>()?;
    let mut combined = [vec![0_i64; N], vec![0_i64; N]];
    for row in &rows {
        let slot = usize::from(row.probe.requested_slot == "b");
        add_words(&mut combined[0], &row.spans[slot])?;
        add_words(&mut combined[1], &row.spans[slot ^ 1])?;
    }
    let batch: Outcome = serde_json::from_value(omission["batch_a_requested_b_rival"].clone())?;
    for (words, update) in combined.iter().zip(batch.ordered()) {
        need(
            bank_stats(words).map(|s| s.nonzero()) == update.gradient_nonzero,
            "batch span gradient mismatch",
        )?;
    }
    let mut detail = Vec::new();
    for row in &rows {
        serde_json::to_writer(&mut detail, &row.report)?;
        detail.push(b'\n');
    }
    use std::io::Write;
    fs::File::create_new(report_path)?.write_all(&detail)?;
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema":"uor-r4.4410-fact-credit-reading/1","cohort":mode,"lanes":rows.len(),
            "device_summary_sha256":sha(&summary_bytes),"optimizer_report_sha256":sha(&optimizer_bytes),
            "row_profiles_sha256":sha(&detail),"arithmetic":arithmetic,"adjoint_axes":AXES,"parameter_slices":SLICES,
            "batch_requested_rival_updates":omission["batch_a_requested_b_rival"],
            "cohort_result":if finite {json!({"qualified":true,"controls":rows.iter().map(|r| json!({
                "pair":r.probe.pair_id,"source_b":r.report["facts_a_b"][1],"loss":r.report["loss"],
            })).collect::<Vec<_>>()})} else {cohort(&rows,mode=="fixed")},
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finite_controls_bind_identity_and_supervision() -> Result<()> {
        let mut probe: Probe = serde_json::from_value(json!({
            "pair_id": "zero", "condition": "original", "requested_slot": "b",
            "input_ids": [0, 19, 319, 73, 177, 3000, 12, 705, 1555, 22, 256, 73],
            "source_indices_a": [1], "source_indices_b": [2], "loss_index": 11,
            "target_id": 418, "rival_id": 888
        }))?;
        assert!(finite_masked(2, &probe)?);
        assert!(finite_masked(0, &probe).is_err());
        probe.target_id += 1;
        assert!(finite_masked(2, &probe).is_err());

        verify_supervision(&[0, 0, 0], 2, &json!(0), 0)?;
        verify_supervision(&[0, 0, 1], 2, &json!(1), 1)?;
        assert!(verify_supervision(&[0, 0, 0], 2, &json!(1), 0).is_err());
        assert!(verify_supervision(&[0, 0, 1], 2, &json!(0), 1).is_err());
        assert!(verify_supervision(&[0, 0, 1], 2, &json!(1), 0).is_err());
        assert!(verify_supervision(&[0, 1, 1], 2, &json!(1), 1).is_err());
        Ok(())
    }

    fn finite_outcome_for_test(masked: bool) -> Outcome {
        let active = usize::from(!masked);
        let update = || Update {
            gradient_nonzero: [active; BANKS],
            isolated_update: [active; 6],
            omission_changes_full_update: [active; 6],
        };
        Outcome {
            full_update: [active; 6],
            a: update(),
            b: update(),
        }
    }

    #[test]
    fn masked_finite_control_rejects_nonzero_loss_and_optimizer_effects() -> Result<()> {
        let mut outcome = finite_outcome_for_test(true);
        verify_finite_outcome(true, &json!(0), &outcome)?;
        assert!(verify_finite_outcome(true, &json!(7), &outcome).is_err());
        outcome.full_update[0] = 1;
        assert!(verify_finite_outcome(true, &json!(0), &outcome).is_err());
        outcome.full_update[0] = 0;
        outcome.a.isolated_update[0] = 1;
        assert!(verify_finite_outcome(true, &json!(0), &outcome).is_err());
        outcome.a.isolated_update[0] = 0;
        outcome.b.omission_changes_full_update[2] = 1;
        assert!(verify_finite_outcome(true, &json!(0), &outcome).is_err());
        outcome.b.omission_changes_full_update[2] = 0;
        outcome.b.gradient_nonzero[1] = 1;
        assert!(verify_finite_outcome(true, &json!(0), &outcome).is_err());
        Ok(())
    }

    #[test]
    fn finite_positive_requires_loss_and_both_effective_writes() -> Result<()> {
        let mut outcome = finite_outcome_for_test(false);
        verify_finite_outcome(false, &json!(7), &outcome)?;
        assert!(verify_finite_outcome(false, &json!(0), &outcome).is_err());
        assert!(verify_finite_outcome(false, &json!(-7), &outcome).is_err());
        outcome.full_update[..2].fill(0);
        assert!(verify_finite_outcome(false, &json!(7), &outcome).is_err());
        outcome.full_update[..2].fill(1);
        outcome.b.isolated_update[2..4].fill(0);
        assert!(verify_finite_outcome(false, &json!(7), &outcome).is_err());
        outcome.b.isolated_update[2..4].fill(1);
        outcome.b.omission_changes_full_update[..2].fill(0);
        assert!(verify_finite_outcome(false, &json!(7), &outcome).is_err());
        Ok(())
    }

    #[test]
    fn saturated_merge_and_write_quantization_detect_mutation() -> Result<()> {
        let mut axes = [[0_i32; D]; ADJ];
        axes[0][0] = CLAMP as i32;
        axes[1][0] = CLAMP as i32;
        axes[1][1] = 1;
        axes[7][0..4].fill(8192);
        axes[2][0] = (CLAMP / 4) as i32;
        axes[8][0] = (CLAMP * 3 / 4) as i32;
        axes[8][1] = 1;
        axes[9][0] = axes[8][0];
        axes[9][1] = axes[8][1];
        let mut counts = Arithmetic::default();
        verify_position(
            axes.each_ref().map(|a| a.as_slice()),
            Some(&axes[0]),
            true,
            &mut counts,
        )?;
        assert_eq!(counts.saturated_merges, 1);
        assert_eq!(counts.positive_gate_components_rounded_to_zero, 1);
        assert_eq!(counts.reset_components_discarded, 2);
        axes[2][0] += 1;
        assert!(verify_position(
            axes.each_ref().map(|a| a.as_slice()),
            Some(&axes[0]),
            true,
            &mut Arithmetic::default()
        )
        .is_err());
        Ok(())
    }
}
