//! Stage shared feature words and compare physical GPU replay against Rust.

use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::error::Error;
use std::fs::{self, OpenOptions};
use std::io::{BufWriter, Write};
use std::path::Path;
use uor_r4_native_vector::source_reader::{
    source_sites, SourceReader, ARTIFACT_LEN, ARTIFACT_MAGIC, MAX_RELEASE, SITE_WORDS,
};

const TRAIN_MAGIC: &[u8; 8] = b"UORQT002";
const REPLAY_MAGIC: &[u8; 8] = b"UORQV002";
const MISSING: u32 = u32::MAX;
const MAX_ROWS: usize = 32_768;
const TRACE_WORDS: usize = 4 * (MAX_RELEASE + 1);
type Result<T> = std::result::Result<T, Box<dyn Error>>;

#[derive(Deserialize)]
struct Answer {
    start: usize,
    end: usize,
}

#[derive(Deserialize)]
struct Row {
    id: u32,
    source: Vec<u32>,
    question: Vec<u32>,
    answer: Option<Answer>,
    #[serde(default)]
    skip_fit: bool,
}

fn read_rows(path: &str) -> Result<(Vec<Row>, [u8; 32])> {
    let bytes = fs::read(path)?;
    let rows = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<Vec<Row>, _>>()?;
    if !(1..=MAX_ROWS).contains(&rows.len()) {
        return Err(format!("expected 1..={MAX_ROWS} JSONL rows").into());
    }
    Ok((rows, Sha256::digest(bytes).into()))
}

fn output(path: &str) -> Result<BufWriter<fs::File>> {
    Ok(BufWriter::new(
        OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(Path::new(path))?,
    ))
}

fn word(out: &mut impl Write, value: u32) -> std::io::Result<()> {
    out.write_all(&value.to_le_bytes())
}

fn stage(path: &str, binding: &str, destination: &str, training: bool) -> Result<()> {
    let (rows, digest) = read_rows(path)?;
    let artifact = if training {
        let tokenizer: [u8; 32] = hex::decode(binding)?
            .try_into()
            .map_err(|_| "expected a 32-byte tokenizer SHA-256")?;
        let mut artifact = [0; ARTIFACT_LEN];
        artifact[..8].copy_from_slice(ARTIFACT_MAGIC);
        artifact[8..40].copy_from_slice(&tokenizer);
        artifact[40..72].copy_from_slice(&digest);
        artifact
    } else {
        SourceReader::from_bytes(&fs::read(binding)?)?.to_bytes()
    };

    let mut offsets = Vec::with_capacity(rows.len());
    let mut packet = Vec::new();
    let mut supervised = 0;
    for row in rows.iter().filter(|row| !training || !row.skip_fit) {
        offsets.push(u32::try_from(packet.len())?);
        let sites = source_sites(&row.source, &row.question);
        let (start, end) = match (training, &row.answer) {
            (true, Some(answer))
                if answer.start < answer.end
                    && answer.end <= sites.len()
                    && answer.end - answer.start <= MAX_RELEASE =>
            {
                supervised += 1;
                (answer.start as u32, answer.end as u32)
            }
            (true, Some(_)) => return Err(format!("invalid target span at row {}", row.id).into()),
            _ => (MISSING, MISSING),
        };
        packet.extend([sites.len() as u32, start, end]);
        for site in sites {
            packet.extend(site.to_words());
        }
    }
    if training && supervised == 0 {
        return Err("training corpus has no admitted source ranges".into());
    }

    let mut out = output(destination)?;
    out.write_all(if training { TRAIN_MAGIC } else { REPLAY_MAGIC })?;
    out.write_all(&artifact)?;
    word(&mut out, offsets.len() as u32)?;
    let staged_rows = offsets.len();
    for value in offsets.into_iter().chain(packet.iter().copied()) {
        word(&mut out, value)?;
    }
    out.flush()?;
    println!(
        "rows={} device_words={} site_words={} supervised_spans={} jsonl_sha256={}",
        staged_rows,
        packet.len(),
        SITE_WORDS,
        supervised,
        hex::encode(digest)
    );
    Ok(())
}

fn compare(path: &str, artifact: &str, trace: &str, row_report: Option<&str>) -> Result<()> {
    let (rows, digest) = read_rows(path)?;
    let reader = SourceReader::from_bytes(&fs::read(artifact)?)?;
    let trace = fs::read(trace)?;
    if trace.len() != rows.len() * TRACE_WORDS * 4 {
        return Err("wrong GPU trace size".into());
    }

    let mut selected = 0;
    let mut exact_entry = 0;
    let mut exact_span = 0;
    let mut false_reads = 0;
    let mut supervised = 0;
    let mut row_report = row_report.map(output).transpose()?;
    for (row, device) in rows.iter().zip(trace.chunks_exact(TRACE_WORDS * 4)) {
        let mut reference = [MISSING; TRACE_WORDS];
        let mut selected_span = None;
        supervised += usize::from(row.answer.is_some());
        if let Some(mut cursor) = reader.select(&row.source, &row.question) {
            selected += 1;
            let interval = cursor.range();
            selected_span = Some((interval.start, interval.end));
            if let Some(answer) = &row.answer {
                exact_entry += usize::from(interval.start == answer.start);
                exact_span += usize::from(interval == (answer.start..answer.end));
            } else if !row.skip_fit {
                false_reads += 1;
            }
            let mut step = 0;
            while let Some((site, id)) = cursor.next(&row.source) {
                reference[step..step + 4].copy_from_slice(&[
                    1,
                    site as u32,
                    id,
                    cursor.position() as u32,
                ]);
                step += 4;
            }
            reference[step..step + 4].copy_from_slice(&[
                2,
                cursor.position() as u32,
                MISSING,
                cursor.position() as u32,
            ]);
        } else {
            reference[0] = 0;
        }
        for (index, (&expected, actual)) in reference.iter().zip(device.chunks_exact(4)).enumerate()
        {
            if expected.to_le_bytes() != actual {
                return Err(format!(
                    "replay mismatch at row {} word {index}: expected {expected}, got {:02x?}",
                    row.id, actual
                )
                .into());
            }
        }
        if let Some(out) = &mut row_report {
            let entry = row.answer.as_ref().and_then(|answer| {
                reader.entry_diagnostics(&row.source, &row.question, answer.start)
            });
            let entry = entry.map(|diagnostic| {
                serde_json::json!({
                    "gold_margin": diagnostic.gold_margin,
                    "best_margin": diagnostic.best_margin,
                    "better_sites": diagnostic.better_sites,
                    "tied_sites": diagnostic.tied_sites,
                    "earlier_tied_sites": diagnostic.earlier_tied_sites,
                    "identical_sites": diagnostic.identical_sites,
                })
            });
            let steps: Vec<_> = reference
                .chunks_exact(4)
                .take_while(|words| words[0] != MISSING)
                .map(|words| {
                    serde_json::json!({
                        "action": words[0],
                        "address": (words[1] != MISSING).then_some(words[1]),
                        "token_id": (words[0] == 1).then_some(words[2]),
                        "cursor": (words[3] != MISSING).then_some(words[3])
                    })
                })
                .collect();
            serde_json::to_writer(
                &mut *out,
                &serde_json::json!({
                    "id": row.id,
                    "start": selected_span.map(|span| span.0),
                    "end": selected_span.map(|span| span.1),
                    "steps": steps,
                    "gold_entry": entry
                }),
            )?;
            out.write_all(b"\n")?;
        }
    }
    if let Some(mut out) = row_report {
        out.flush()?;
    }
    println!(
        "{}",
        serde_json::json!({
            "rows": rows.len(),
            "supervised_spans": supervised,
            "selected": selected,
            "exact_entry": exact_entry,
            "exact_span": exact_span,
            "reads_with_no_target_span": false_reads,
            "reference_words_equal": rows.len() * TRACE_WORDS,
            "trace_sha256": hex::encode(Sha256::digest(&trace)),
            "jsonl_sha256": hex::encode(digest),
            "training_sha256": hex::encode(reader.training_sha256())
        })
    );
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    match args.as_slice() {
        ["stage-train", jsonl, tokenizer_sha, out] => stage(jsonl, tokenizer_sha, out, true),
        ["stage-replay", jsonl, artifact, out] => stage(jsonl, artifact, out, false),
        ["compare", jsonl, artifact, trace] => compare(jsonl, artifact, trace, None),
        ["compare", jsonl, artifact, trace, report] => compare(jsonl, artifact, trace, Some(report)),
        _ => Err("usage: source_reader_fit {stage-train JSONL TOKENIZER_SHA OUT | stage-replay JSONL ARTIFACT OUT | compare JSONL ARTIFACT TRACE [ROWS_JSONL]}".into()),
    }
}
