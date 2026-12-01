use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
#[cfg(feature = "cuda")]
use std::io;
use std::io::{BufWriter, Write};
use std::path::Path;
use std::time::Instant;

use serde::Serialize;
use uor_r4_native_vector::{Q31FirstPickRead, Q31ReadOutput, Q31ReadTrainStep};
use v3_occurrence_read::{Batch, Target, CARRY_ENCODING};

use crate::protocol::{
    check_pin, json_lines, pinned_bytes, sha256, Arm, Capture, GateDigests, LabelPair, Manifest,
    PassGateDigests, Result, ScoreRow, Source, CANDIDATE_POLICY, FIT_SCHEMA, MARGIN, PASSES,
    STATE_CONVENTION, STEP_SHIFT, WIDTH,
};

mod partner_finite;

trait Backend {
    fn image(&self) -> [String; 4];
    fn read(&self, batch: &Batch, read: &Q31FirstPickRead) -> Result<Q31ReadOutput>;
    fn train(
        &self,
        batch: &Batch,
        read: &Q31FirstPickRead,
        target: Target,
        rivals: Option<&[u32]>,
    ) -> Result<Q31ReadTrainStep>;
}

#[cfg(feature = "cuda")]
struct Device(uor_r4_discrete::native_vector_device::NativeVectorEngine);

#[cfg(feature = "cuda")]
impl Device {
    fn open() -> Result<Self> {
        if std::env::var("CUDA_DISABLE_PTX_JIT").as_deref() != Ok("1") {
            return Err("set CUDA_DISABLE_PTX_JIT=1 before CUDA startup".into());
        }
        Ok(Self(
            uor_r4_discrete::native_vector_device::NativeVectorEngine::new(0)?,
        ))
    }
}

#[cfg(feature = "cuda")]
impl Backend for Device {
    fn image(&self) -> [String; 4] {
        uor_r4_discrete::native_vector_device::compiled_native_vector_image()
    }

    fn read(&self, batch: &Batch, read: &Q31FirstPickRead) -> Result<Q31ReadOutput> {
        Ok(batch.read_device(&self.0, read)?)
    }

    fn train(
        &self,
        batch: &Batch,
        read: &Q31FirstPickRead,
        target: Target,
        rivals: Option<&[u32]>,
    ) -> Result<Q31ReadTrainStep> {
        match rivals {
            Some(rivals) => Ok(batch.train_device_with_rivals(
                &self.0,
                read,
                &[target],
                MARGIN,
                STEP_SHIFT,
                rivals,
            )?),
            None => Ok(batch.train_device(&self.0, read, &[target], MARGIN, STEP_SHIFT)?),
        }
    }
}

fn train_reference(
    batch: &Batch,
    read: &Q31FirstPickRead,
    target: Target,
    rivals: Option<&[u32]>,
) -> Result<Q31ReadTrainStep> {
    match rivals {
        Some(rivals) => {
            Ok(batch.train_reference_with_rivals(read, &[target], MARGIN, STEP_SHIFT, rivals)?)
        }
        None => Ok(batch.train_reference(read, &[target], MARGIN, STEP_SHIFT)?),
    }
}

fn write_row(mut writer: impl Write, row: &impl Serialize) -> Result<()> {
    serde_json::to_writer(&mut writer, row)?;
    writer.write_all(b"\n")?;
    Ok(())
}

fn fresh_file(path: &Path) -> Result<File> {
    Ok(OpenOptions::new().write(true).create_new(true).open(path)?)
}

struct FitInputs<'a> {
    captures: &'a [u8],
    labels: &'a [u8],
    model_pin: &'a str,
    tokenizer_pin: &'a str,
}

fn schedule(inputs: &FitInputs<'_>) -> Result<(Vec<LabelPair>, BTreeMap<String, Batch>)> {
    let pairs = json_lines::<LabelPair>(inputs.labels).collect::<Result<Vec<_>>>()?;
    if pairs.is_empty() {
        return Err("fit schedule is empty".into());
    }
    let mut requested = BTreeSet::new();
    let mut prior_pair = "";
    for pair in &pairs {
        if pair.pair_id.as_str() <= prior_pair
            || pair.a.case_id.is_empty()
            || pair.b.case_id.is_empty()
            || !requested.insert(pair.a.case_id.as_str())
            || !requested.insert(pair.b.case_id.as_str())
            || pair.a.source.prefix_index == pair.b.source.prefix_index
        {
            return Err(
                "fit pairs must be strictly ordered and disjoint with distinct starts".into(),
            );
        }
        prior_pair = &pair.pair_id;
    }
    let mut seen = BTreeSet::new();
    let mut selected = BTreeMap::new();
    for captured in json_lines::<Capture>(inputs.captures) {
        let captured = captured?;
        captured.checked(inputs.model_pin, inputs.tokenizer_pin)?;
        if !seen.insert(captured.case_id.clone()) {
            return Err("duplicate case ID in capture".into());
        }
        if requested.contains(captured.case_id.as_str()) {
            selected.insert(captured.case_id.clone(), captured);
        }
    }
    let mut batches = BTreeMap::new();
    for pair in &pairs {
        let a = selected
            .remove(&pair.a.case_id)
            .ok_or("fit case a missing from capture")?;
        let b = selected
            .remove(&pair.b.case_id)
            .ok_or("fit case b missing from capture")?;
        let a_window = Batch::new(vec![a.window()?])?;
        let b_window = Batch::new(vec![b.window()?])?;
        let starts = [pair.a.source, pair.b.source];
        for source in starts {
            let target = [Target::Source(source.into())];
            a_window.targets(&target)?;
            b_window.targets(&target)?;
        }
        let through = pair.a.source.prefix_index.max(pair.b.source.prefix_index);
        if !a.same_source_history(&b, through) {
            return Err(format!(
                "same-passage carry history differs for pair {}",
                pair.pair_id
            )
            .into());
        }
        batches.insert(a.case_id, a_window);
        batches.insert(b.case_id, b_window);
    }
    Ok((pairs, batches))
}

#[derive(Serialize)]
struct FitStep<'a> {
    pass: usize,
    pair_id: &'a str,
    case_id: &'a str,
    side: &'static str,
    arm: Arm,
    target: Source,
    #[serde(skip_serializing_if = "Option::is_none")]
    target_pick: Option<u32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    designated_rival: Option<Source>,
    gate_before_sha256: String,
    gate_after_sha256: String,
    accepted: bool,
    loss_before: u128,
    candidate_loss: u128,
    changed_gate_words: usize,
    rival_pick: u32,
    pick_before: u32,
    pick_after: u32,
}

#[derive(Serialize)]
struct FitTiming<'a> {
    pass: usize,
    pair_id: &'a str,
    case_id: &'a str,
    arm: Arm,
    device_update_ns: u128,
    reference_update_ns: u128,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum RivalPolicy {
    StrongestWrong,
    Partner,
}

fn fit(
    backend: &impl Backend,
    inputs: FitInputs<'_>,
    output: &Path,
    policy: RivalPolicy,
) -> Result<()> {
    let (pairs, batches) = schedule(&inputs)?;
    let initial = batches
        .values()
        .next()
        .ok_or("no matched fit batches")?
        .identity_read()?;
    let mut aligned = initial.clone();
    let mut exchanged = initial.clone();
    fs::create_dir(output)?;
    let write_gate = |filename: &str, read: &Q31FirstPickRead| -> Result<String> {
        let bytes = read.to_bytes();
        let pin = sha256(&bytes);
        let path = output.join(filename);
        fresh_file(&path)?.write_all(&bytes)?;
        let cold = pinned_bytes(&path, &pin)?;
        if Q31FirstPickRead::from_bytes(&cold)? != *read {
            return Err("cold-loaded Q31 gate words differ from fit output".into());
        }
        Ok(pin)
    };
    let frozen = write_gate(Arm::Frozen.head_file(), &initial)?;
    let trace_path = output.join("fit-steps.jsonl");
    let mut trace = BufWriter::new(fresh_file(&trace_path)?);
    let mut timings = BufWriter::new(fresh_file(&output.join("fit-timings.jsonl"))?);
    let mut passes_gates = Vec::with_capacity(PASSES);
    for pass in 1..=PASSES {
        for pair in &pairs {
            for (side, case, other) in [("a", &pair.a, &pair.b), ("b", &pair.b, &pair.a)] {
                let batch = batches
                    .get(&case.case_id)
                    .ok_or("matched fit case disappeared")?;
                for (arm, read, source, alternate) in [
                    (Arm::Aligned, &mut aligned, case.source, other.source),
                    (Arm::Exchanged, &mut exchanged, other.source, case.source),
                ] {
                    let target = Target::Source(source.into());
                    let designated_rival = (policy == RivalPolicy::Partner).then_some(alternate);
                    let target_pick = designated_rival
                        .map(|_| -> Result<u32> {
                            Ok(*batch
                                .targets(&[target])?
                                .last()
                                .ok_or("missing query target")?)
                        })
                        .transpose()?;
                    let rivals = designated_rival
                        .map(|source| batch.targets(&[Target::Source(source.into())]))
                        .transpose()?;
                    let start = Instant::now();
                    let actual = backend.train(batch, read, target, rivals.as_deref())?;
                    let device_update_ns = start.elapsed().as_nanos();
                    let start = Instant::now();
                    let reference = train_reference(batch, read, target, rivals.as_deref())?;
                    let reference_update_ns = start.elapsed().as_nanos();
                    if actual != reference
                        || rivals
                            .as_ref()
                            .is_some_and(|rivals| actual.rivals != *rivals)
                    {
                        return Err(
                            format!("physical margin update diverged at {}", case.case_id).into(),
                        );
                    }
                    let changed_gate_words = read
                        .query_gates()
                        .iter()
                        .chain(read.key_gates())
                        .flatten()
                        .zip(
                            actual
                                .read
                                .query_gates()
                                .iter()
                                .chain(actual.read.key_gates())
                                .flatten(),
                        )
                        .filter(|(before, after)| before != after)
                        .count();
                    write_row(
                        &mut trace,
                        &FitStep {
                            pass,
                            pair_id: &pair.pair_id,
                            case_id: &case.case_id,
                            side,
                            arm,
                            target: source,
                            target_pick,
                            designated_rival,
                            gate_before_sha256: sha256(&read.to_bytes()),
                            gate_after_sha256: sha256(&actual.read.to_bytes()),
                            accepted: actual.accepted,
                            loss_before: actual.loss_before,
                            candidate_loss: actual.loss_after,
                            changed_gate_words,
                            rival_pick: *actual.rivals.last().ok_or("missing query rival")?,
                            pick_before: *actual
                                .picks_before
                                .last()
                                .ok_or("missing first query pick")?,
                            pick_after: *actual
                                .picks_after
                                .last()
                                .ok_or("missing updated query pick")?,
                        },
                    )?;
                    write_row(
                        &mut timings,
                        &FitTiming {
                            pass,
                            pair_id: &pair.pair_id,
                            case_id: &case.case_id,
                            arm,
                            device_update_ns,
                            reference_update_ns,
                        },
                    )?;
                    *read = actual.read;
                }
            }
        }
        trace.flush()?;
        timings.flush()?;
        let pass_file = |arm: Arm| {
            if pass == PASSES {
                arm.head_file().to_owned()
            } else {
                arm.head_file()
                    .replace(".q31", &format!(".pass-{pass}.q31"))
            }
        };
        passes_gates.push(PassGateDigests {
            pass,
            aligned: write_gate(&pass_file(Arm::Aligned), &aligned)?,
            exchanged: write_gate(&pass_file(Arm::Exchanged), &exchanged)?,
        });
    }

    let final_pass = passes_gates.last().ok_or("missing final pass gates")?;
    let gates = GateDigests {
        frozen,
        aligned: final_pass.aligned.clone(),
        exchanged: final_pass.exchanged.clone(),
    };
    let manifest = Manifest {
        schema: FIT_SCHEMA.into(),
        model_sha256: inputs.model_pin.into(),
        tokenizer_sha256: inputs.tokenizer_pin.into(),
        capture_sha256: sha256(inputs.captures),
        label_sha256: sha256(inputs.labels),
        fit_trace_sha256: sha256(&fs::read(trace_path)?),
        candidate_policy: CANDIDATE_POLICY.into(),
        carry_encoding: CARRY_ENCODING.into(),
        state_convention: STATE_CONVENTION.into(),
        native_device_image_sha256: backend.image(),
        width: WIDTH,
        head_bytes: 9 + 24 * WIDTH,
        passes: PASSES,
        margin: MARGIN,
        step_shift: STEP_SHIFT,
        pairs: pairs.len(),
        updates_per_arm: PASSES * pairs.len() * 2,
        passes_gates,
        gates,
    };
    write_row(fresh_file(&output.join("fit.json"))?, &manifest)
}

#[derive(Serialize)]
struct ScoreTiming<'a> {
    case_id: &'a str,
    arm: Arm,
    device_read_ns: u128,
    serialized_replay_ns: u128,
}

fn score(
    backend: &impl Backend,
    captures: &[u8],
    manifest: &Manifest,
    arm: Arm,
    gates: &[u8],
    mut output: impl Write,
    mut timings: impl Write,
) -> Result<()> {
    if manifest.schema != FIT_SCHEMA
        || manifest.candidate_policy != CANDIDATE_POLICY
        || manifest.carry_encoding != CARRY_ENCODING
        || manifest.state_convention != STATE_CONVENTION
        || manifest.native_device_image_sha256 != backend.image()
        || manifest.width != WIDTH
        || manifest.passes != PASSES
        || manifest.margin != MARGIN
        || manifest.step_shift != STEP_SHIFT
        || manifest.pairs.checked_mul(2 * PASSES) != Some(manifest.updates_per_arm)
        || manifest.passes_gates.len() != PASSES
        || !manifest.passes_gates.last().is_some_and(|last| {
            last.pass == PASSES
                && last.aligned == manifest.gates.aligned
                && last.exchanged == manifest.gates.exchanged
        })
        || manifest.head_bytes != 9 + 24 * WIDTH
        || manifest.head_bytes != gates.len()
        || manifest.gates.for_arm(arm) != sha256(gates)
    {
        return Err("fit manifest or gate bytes violate the registered reader contract".into());
    }
    check_pin(&manifest.model_sha256)?;
    check_pin(&manifest.tokenizer_sha256)?;
    let read = Q31FirstPickRead::from_bytes(gates)?;
    let mut seen = BTreeSet::new();
    let mut traces = Vec::new();
    for captured in json_lines::<Capture>(captures) {
        let captured = captured?;
        captured.checked(&manifest.model_sha256, &manifest.tokenizer_sha256)?;
        if !seen.insert(captured.case_id.clone()) {
            return Err("duplicate case ID in capture".into());
        }
        let batch = Batch::new(vec![captured.window()?])?;
        let start = Instant::now();
        let actual = backend.read(&batch, &read)?;
        let physical_ns = start.elapsed().as_nanos();
        let start = Instant::now();
        let expected = batch.replay_serialized(gates)?;
        let replay_ns = start.elapsed().as_nanos();
        if actual != expected {
            return Err(format!("physical and cold replay differ at {}", captured.case_id).into());
        }
        let election = batch.elections(&actual.picks)?[0];
        write_row(
            &mut traces,
            &ScoreRow::new(
                &captured,
                arm,
                &manifest.model_sha256,
                manifest.gates.for_arm(arm),
                election,
            ),
        )?;
        write_row(
            &mut timings,
            &ScoreTiming {
                case_id: &captured.case_id,
                arm,
                device_read_ns: physical_ns,
                serialized_replay_ns: replay_ns,
            },
        )?;
    }
    output.write_all(&traces)?;
    Ok(())
}

#[cfg(feature = "cuda")]
pub fn dispatch() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [command] if command == "image" => write_row(
            io::stdout().lock(),
            &uor_r4_discrete::native_vector_device::compiled_native_vector_image(),
        ),
        [command] if command == "finite-partner" => {
            write_row(io::stdout().lock(), &partner_finite::check(&Device::open()?)?)
        }
        [command, capture, capture_pin, labels, label_pin, model_pin, tokenizer_pin, output]
            if command == "fit" || command == "fit-partner" =>
        {
            check_pin(model_pin)?;
            check_pin(tokenizer_pin)?;
            let captures = pinned_bytes(Path::new(capture), capture_pin)?;
            let labels = pinned_bytes(Path::new(labels), label_pin)?;
            let policy = if command == "fit-partner" {
                RivalPolicy::Partner
            } else {
                RivalPolicy::StrongestWrong
            };
            fit(
                &Device::open()?,
                FitInputs {
                    captures: &captures,
                    labels: &labels,
                    model_pin,
                    tokenizer_pin,
                },
                Path::new(output),
                policy,
            )
        }
        [command, capture, capture_pin, fit_manifest, manifest_pin, arm] if command == "score" => {
            let arm = Arm::parse(arm)?;
            let captures = pinned_bytes(Path::new(capture), capture_pin)?;
            let manifest_path = Path::new(fit_manifest);
            let manifest: Manifest = serde_json::from_slice(&pinned_bytes(manifest_path, manifest_pin)?)?;
            let gate_path = manifest_path.with_file_name(arm.head_file());
            let gates = pinned_bytes(&gate_path, manifest.gates.for_arm(arm))?;
            score(
                &Device::open()?,
                &captures,
                &manifest,
                arm,
                &gates,
                io::stdout().lock(),
                io::stderr().lock(),
            )
        }
        _ => Err("usage: v3-occurrence-read image | finite-partner | fit|fit-partner CAPTURE CAPTURE_SHA LABELS LABEL_SHA MODEL_SHA TOKENIZER_SHA NEW_DIR | score CAPTURE CAPTURE_SHA FIT_JSON FIT_SHA ARM".into()),
    }
}

#[cfg(test)]
mod tests;
