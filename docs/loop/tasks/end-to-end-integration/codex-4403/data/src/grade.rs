use super::*;

const CAP: usize = 32;

#[derive(Deserialize)]
struct GradeTruth {
    id: u32,
    pair: u32,
    partner_id: u32,
    cohort: String,
    domain: String,
    original: Vec<u32>,
    exchanged: Vec<u32>,
    prefix_u16le_sha256: String,
    source_absolute: Option<Range<usize>>,
    question_absolute: Option<Range<usize>>,
    aligned: GoldSpan,
    swapped: GoldSpan,
}

#[derive(Deserialize)]
struct GoldSpan {
    absolute_tokens: Option<Range<usize>>,
    opening_id_matches: bool,
}

#[derive(Deserialize)]
struct Capture {
    id: u32,
    arm: String,
    response_bytes: Vec<u8>,
    trace: Trace,
}

#[derive(Deserialize)]
struct Trace {
    prefix: Vec<u32>,
    prefix_u16le_sha256: String,
    emitted: Vec<u32>,
    stop: String,
    max_tokens: usize,
    checkpoint_sha256: String,
    tokenizer_sha256: String,
    learned_source: Option<ReaderTrace>,
}

#[derive(Deserialize)]
struct ReaderTrace {
    artifact_sha256: String,
    training_sha256: String,
    source_range: Option<[usize; 2]>,
    question_range: Option<[usize; 2]>,
    events: Vec<Event>,
}

#[derive(Deserialize)]
struct Event {
    action: String,
    address: Option<usize>,
    cursor: Option<usize>,
    original_id: Option<u32>,
    writer_id: u32,
    emitted_id: u32,
}

#[derive(Serialize)]
struct Error {
    offset: usize,
    expected: Option<u32>,
    actual: Option<u32>,
}

#[derive(Serialize)]
struct Observation {
    id: u32,
    pair: u32,
    squad: bool,
    original_opening: bool,
    exchanged_opening: bool,
    original_exact_eos: bool,
    exchanged_exact_eos: bool,
    first_original_error: Option<Error>,
    first_exchanged_error: Option<Error>,
    terminal: String,
    entered: bool,
    any_changed_proposal: bool,
    layout_eligible: bool,
    opening_representable: bool,
    own_source: bool,
    partner_source: bool,
    source_address: Option<usize>,
    opening_present_in_prompt: bool,
    stock_opening_changed: Option<bool>,
    stock_reply_changed: Option<bool>,
}

fn compare(actual: &[u32], expected: &[u32]) -> Option<Error> {
    (0..actual.len().max(expected.len())).find_map(|offset| {
        let target = expected.get(offset).copied();
        let emitted = actual.get(offset).copied();
        (emitted != target).then_some(Error {
            offset,
            expected: target,
            actual: emitted,
        })
    })
}

fn first(span: &GoldSpan) -> Option<usize> {
    span.absolute_tokens.as_ref().map(|r| r.start)
}

fn bounds(range: &Option<Range<usize>>) -> Option<[usize; 2]> {
    range.as_ref().map(|r| [r.start, r.end])
}

fn validate(
    capture: &Capture,
    gold: &GradeTruth,
    tokenizer: &ByteBpeTokenizer,
) -> Result<Option<ReaderTraceResult>> {
    let trace = &capture.trace;
    require(
        trace.max_tokens == CAP
            && trace.tokenizer_sha256 == TOKENIZER_SHA
            && trace.prefix_u16le_sha256 == gold.prefix_u16le_sha256
            && ids_sha(&trace.prefix) == gold.prefix_u16le_sha256
            && trace
                .prefix
                .iter()
                .chain(&trace.emitted)
                .all(|id| *id < 4096)
            && !trace.emitted.is_empty()
            && trace.emitted.len() <= CAP,
        format!(
            "capture provenance mismatch for {} {}",
            capture.arm, gold.id
        ),
    )?;
    let content = match trace.stop.as_str() {
        "eos" => trace.emitted.strip_suffix(&[EOS]),
        "invalid_bos" => trace.emitted.strip_suffix(&[0]),
        "cap" if trace.emitted.len() == CAP => Some(trace.emitted.as_slice()),
        _ => None,
    };
    let content = content.ok_or("terminal token disagrees with stop")?;
    require(
        content.iter().all(|id| *id > EOS)
            && tokenizer.decode_bytes(content) == capture.response_bytes,
        "response byte or special-token mismatch",
    )?;
    let Some(reader) = &trace.learned_source else {
        require(capture.arm == "stock", "missing learned trace")?;
        return Ok(None);
    };
    require(
        capture.arm != "stock"
            && reader.events.len() == trace.emitted.len()
            && reader.source_range == bounds(&gold.source_absolute)
            && reader.question_range == bounds(&gold.question_absolute),
        "learned trace disagrees with prospective prompt layout",
    )?;
    let mut result = ReaderTraceResult::default();
    let mut next_address = None;
    for (offset, (event, emitted)) in reader.events.iter().zip(&trace.emitted).enumerate() {
        require(
            event.emitted_id == *emitted && event.writer_id < 4096,
            "learned proposal trace mismatch",
        )?;
        result.changed |= event.emitted_id != event.writer_id;
        match event.action.as_str() {
            "enter" | "continue" => {
                let [source_start, source_end] =
                    reader.source_range.ok_or("copy outside source layout")?;
                let address = event.address.ok_or("copy lacks address")?;
                require(
                    (source_start..source_end).contains(&address)
                        && trace.prefix.get(address) == Some(emitted)
                        && event.original_id == Some(*emitted)
                        && event.cursor == Some(address - source_start + 1),
                    "emission does not bind to the original host source address",
                )?;
                if event.action == "enter" {
                    require(
                        offset == 0 && result.entered.is_none(),
                        "reader entered after opening",
                    )?;
                    result.entered = Some(address);
                } else {
                    require(next_address == Some(address), "source continuation jumped")?;
                }
                next_address = Some(address + 1);
            }
            "release_eos" => {
                require(
                    next_address.is_some() && *emitted == EOS && trace.stop == "eos",
                    "invalid learned EOS release",
                )?;
                next_address = None;
            }
            "release" | "stock" | "abstain" => {
                require(
                    *emitted == event.writer_id,
                    "stock proposal changed without a learned copy",
                )?;
                next_address = None;
            }
            _ => return Err("unknown learned trace action".into()),
        }
    }
    Ok(Some(result))
}

#[derive(Default)]
struct ReaderTraceResult {
    entered: Option<usize>,
    changed: bool,
}

pub(super) fn grade(data: &Path, tokenizer: &Path, cohort: &str, capture: &Path) -> Result<()> {
    let split = match cohort {
        "fit" => "fit",
        "development" => "held",
        _ => return Err("expected fit or development".into()),
    };
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer, TOKENIZER_SHA)?)
        .ok_or("invalid tokenizer")?;
    let manifest: Value = serde_json::from_slice(&fs::read(data.join("manifest.json"))?)?;
    require(
        manifest["schema"] == "uor-r4.4403-source-reader-data/1",
        "wrong data manifest schema",
    )?;
    let truth_path = data.join("truth.jsonl");
    pinned(
        &truth_path,
        manifest["members"]["truth.jsonl"]
            .as_str()
            .ok_or("missing truth pin")?,
    )?;
    let gold: BTreeMap<_, _> = read_lines::<GradeTruth>(&truth_path)?
        .into_iter()
        .filter(|row| row.cohort == split)
        .map(|row| (row.id, row))
        .collect();
    require(gold.len() == 64, "wrong grade denominator")?;
    let mut arms: BTreeMap<String, BTreeMap<u32, Capture>> = BTreeMap::new();
    for row in read_lines::<Capture>(capture)? {
        require(
            matches!(
                row.arm.as_str(),
                "stock" | "matched" | "matched_eos" | "exchanged" | "exchanged_eos"
            ),
            "unexpected arm",
        )?;
        require(
            arms.entry(row.arm.clone())
                .or_default()
                .insert(row.id, row)
                .is_none(),
            "duplicate capture row",
        )?;
    }
    require(!arms.is_empty(), "no capture arms")?;
    let stock = arms.get("stock");
    let checkpoint = arms
        .values()
        .next()
        .and_then(|rows| rows.values().next())
        .map(|row| row.trace.checkpoint_sha256.as_str())
        .ok_or("missing checkpoint")?;
    let mut summaries = BTreeMap::new();
    for (name, rows) in &arms {
        require(rows.len() == gold.len(), "capture arm denominator mismatch")?;
        let artifact = rows
            .values()
            .next()
            .and_then(|row| row.trace.learned_source.as_ref())
            .map(|trace| (&trace.artifact_sha256, &trace.training_sha256));
        let mut observations = BTreeMap::new();
        for (id, row) in rows {
            let truth = gold.get(id).ok_or("unknown cohort capture row")?;
            require(
                row.trace.checkpoint_sha256 == checkpoint
                    && row
                        .trace
                        .learned_source
                        .as_ref()
                        .map(|trace| (&trace.artifact_sha256, &trace.training_sha256))
                        == artifact,
                "checkpoint or learned artifact changed inside capture",
            )?;
            let result = validate(row, truth, &tokenizer)?.unwrap_or_default();
            let emitted = &row.trace.emitted;
            let original = compare(emitted, &truth.original);
            let exchanged = compare(emitted, &truth.exchanged);
            let terminal = match original.as_ref() {
                None => "correct_eos",
                Some(err) if err.actual == Some(EOS) && err.expected != Some(EOS) => {
                    "early_eos_after_correct_prefix"
                }
                Some(err) if err.expected == Some(EOS) => "wrong_or_missing_at_gold_eos",
                Some(_) if row.trace.stop == "eos" => "eos_after_content_error",
                Some(_) => "no_eos_after_content_error",
            };
            let address = result.entered;
            let stock = stock.and_then(|rows| rows.get(id));
            observations.insert(
                *id,
                Observation {
                    id: *id,
                    pair: truth.pair,
                    squad: truth.domain == "squad",
                    original_opening: emitted.first() == truth.original.first(),
                    exchanged_opening: emitted.first() == truth.exchanged.first(),
                    original_exact_eos: original.is_none(),
                    exchanged_exact_eos: exchanged.is_none(),
                    first_original_error: original,
                    first_exchanged_error: exchanged,
                    terminal: terminal.into(),
                    entered: address.is_some(),
                    any_changed_proposal: result.changed,
                    layout_eligible: truth.source_absolute.is_some(),
                    opening_representable: truth.aligned.opening_id_matches,
                    own_source: address.is_some() && address == first(&truth.aligned),
                    partner_source: address.is_some() && address == first(&truth.swapped),
                    source_address: address,
                    opening_present_in_prompt: row.trace.prefix.contains(&truth.original[0]),
                    stock_opening_changed: stock
                        .map(|baseline| baseline.trace.emitted.first() != emitted.first()),
                    stock_reply_changed: stock.map(|baseline| baseline.trace.emitted != *emitted),
                },
            );
        }
        summaries.insert(name, summarize(&observations, &gold));
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "schema": "uor-r4.4403-ordinary-grade/1",
            "cohort": cohort, "checkpoint_sha256": checkpoint, "arms": summaries,
        }))?
    );
    Ok(())
}

fn summarize(rows: &BTreeMap<u32, Observation>, gold: &BTreeMap<u32, GradeTruth>) -> Value {
    let squad = |rule: &dyn Fn(&Observation) -> bool| {
        rows.values().filter(|obs| obs.squad && rule(obs)).count()
    };
    let donor = |rule: &dyn Fn(&Observation) -> bool| {
        rows.values().filter(|obs| !obs.squad && rule(obs)).count()
    };
    let pair = |rule: &dyn Fn(&Observation) -> bool| {
        rows.values()
            .filter(|obs| {
                let partner = gold[&obs.id].partner_id;
                obs.squad && obs.id < partner && rule(obs) && rule(&rows[&partner])
            })
            .count()
    };
    json!({
        "squad": {
            "rows": squad(&|_| true),
            "pairs": pair(&|_| true),
            "layout": squad(&|r| r.layout_eligible),
            "entered": squad(&|r| r.entered),
            "opening_representable_at_gold_occurrence": squad(&|r| r.opening_representable),
            "original_openings": squad(&|r| r.original_opening),
            "exchanged_openings": squad(&|r| r.exchanged_opening),
            "original_exact_eos": squad(&|r| r.original_exact_eos),
            "exchanged_exact_eos": squad(&|r| r.exchanged_exact_eos),
            "own_source_sites": squad(&|r| r.own_source),
            "partner_source_sites": squad(&|r| r.partner_source),
            "paired_own_source_wins": pair(&|r| r.own_source && !r.partner_source),
            "paired_partner_source_wins": pair(&|r| r.partner_source && !r.own_source),
            "paired_original_openings": pair(&|r| r.original_opening && !r.exchanged_opening),
            "paired_exchanged_openings": pair(&|r| r.exchanged_opening && !r.original_opening),
            "paired_original_exact_eos": pair(&|r| r.original_exact_eos),
            "paired_exchanged_exact_eos": pair(&|r| r.exchanged_exact_eos),
        },
        "d87": {
            "rows": donor(&|_| true),
            "layout": donor(&|r| r.layout_eligible),
            "false_source_enters": donor(&|r| r.entered),
            "changed_writer_proposals": donor(&|r| r.any_changed_proposal),
            "stock_opening_changes": donor(&|r| r.stock_opening_changed == Some(true)),
            "stock_reply_changes": donor(&|r| r.stock_reply_changed == Some(true)),
            "donor_reference_openings": donor(&|r| r.original_opening),
            "donor_reference_openings_absent_from_prompt": donor(&|r| r.original_opening && !r.opening_present_in_prompt),
            "donor_reference_exact_eos": donor(&|r| r.original_exact_eos),
        },
        "rows": rows.values().collect::<Vec<_>>(),
    })
}
