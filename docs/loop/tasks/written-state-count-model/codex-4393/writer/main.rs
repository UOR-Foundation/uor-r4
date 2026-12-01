#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, error::Error, fs, path::Path};
use uor_r4_integer::discrete_d11::{ExactCopyState, ROLE_COPY_STOPS};
use uor_r4_tokenizer::{
    ByteBpeTokenizer,
    dialogue::{DialogueProtocol, Message},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const BLIND: &str = "d4ba4771faa2ae269b669b2700fd4aed59f1e262fcb1871e0115660fe7d6cea4";
const GRADE: &str = "4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8";
const EOS: u32 = 1;
const ORDINARY: u32 = 901;

#[derive(Deserialize)]
struct BlindRow {
    messages: [BlindMessage; 1],
}

#[derive(Deserialize)]
struct BlindMessage {
    role: String,
    content: String,
}

#[derive(Deserialize)]
struct GradeRow {
    prefix: Vec<u32>,
    eligible_sources: Vec<Source>,
}

#[derive(Deserialize)]
struct Source {
    value: String,
    tokens: [u32; 2],
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Difference {
    offset: usize,
    expected: Option<u32>,
    observed: Option<u32>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
struct Release {
    offset: usize,
    reason: u32,
    completed_span: bool,
}

#[derive(Serialize)]
struct Trace {
    case: &'static str,
    original_prompt_tokens: usize,
    original_value_span: [u32; 2],
    supplied_start: Option<u32>,
    ordinary_prediction: u32,
    expected_ids: Vec<u32>,
    observed_ids: Vec<u32>,
    expected_addresses: Vec<Option<u32>>,
    observed_addresses: Vec<Option<u32>>,
    first_wrong_id: Option<Difference>,
    first_wrong_address: Option<Difference>,
    observed_eos_offset: Option<usize>,
    release: Option<Release>,
    writer_words: Vec<[u32; 8]>,
}

fn pinned(path: &Path, digest: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != digest {
        return Err(format!("SHA-256 mismatch for {}", path.display()).into());
    }
    Ok(bytes)
}

fn first_difference(expected: &[Option<u32>], observed: &[Option<u32>]) -> Option<Difference> {
    // Keep tape length significant even when the final step has no source address.
    (0..expected.len().max(observed.len())).find_map(|offset| {
        let left = expected.get(offset);
        let right = observed.get(offset);
        (left != right).then_some(Difference {
            offset,
            expected: left.copied().flatten(),
            observed: right.copied().flatten(),
        })
    })
}

fn replay(
    case: &'static str,
    prompt: &[u32],
    original_value_span: [u32; 2],
    supplied_start: Option<u32>,
    ordinary_prediction: u32,
) -> Result<Trace> {
    let [start, end] = original_value_span;
    let value = prompt
        .get(start as usize..end as usize)
        .filter(|ids| !ids.is_empty() && ids.iter().all(|id| !ROLE_COPY_STOPS.contains(id)))
        .ok_or("fixture source is empty, invalid or interrupted by a delimiter")?;
    let expected_ids = value.iter().copied().chain([EOS]).collect::<Vec<_>>();
    let expected_addresses = (start..end).map(Some).chain([None]).collect::<Vec<_>>();
    let mut cursor = ExactCopyState::new(supplied_start, u32::try_from(prompt.len())?);
    let mut observed_ids = Vec::new();
    let mut observed_addresses = Vec::new();
    let mut writer_words = Vec::new();
    let mut release = None;
    let mut observed_eos_offset = None;
    // A finite output budget equal to the expected source length plus one EOS.
    for offset in 0..expected_ids.len() {
        let address = cursor.cursor;
        // Same call pair as the shipping uor-chat role-carrier branch.
        let step = cursor
            .write(prompt, ordinary_prediction, ROLE_COPY_STOPS)?
            .finish_with_eos(true, EOS);
        cursor = step.state;
        observed_ids.push(step.emitted);
        observed_addresses.push((step.copied != 0).then_some(address));
        writer_words.push(step.words());
        if step.release != 0 {
            release = Some(Release {
                offset,
                reason: step.release,
                completed_span: step.completed_span(),
            });
        }
        if step.emitted == EOS {
            observed_eos_offset = Some(offset);
            break;
        }
    }
    let first_wrong_id = first_difference(
        &expected_ids.iter().copied().map(Some).collect::<Vec<_>>(),
        &observed_ids.iter().copied().map(Some).collect::<Vec<_>>(),
    );
    let first_wrong_address = first_difference(&expected_addresses, &observed_addresses);
    Ok(Trace {
        case,
        original_prompt_tokens: prompt.len(),
        original_value_span,
        supplied_start,
        ordinary_prediction,
        expected_ids,
        observed_ids,
        expected_addresses,
        observed_addresses,
        first_wrong_id,
        first_wrong_address,
        observed_eos_offset,
        release,
        writer_words,
    })
}

fn licensed_example(tokenizer_path: &Path, fixture: &Path) -> Result<Trace> {
    let tokenizer =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(tokenizer_path, TOKENIZER)?)
            .ok_or("invalid ordinary V4 tokenizer")?;
    let blind: Vec<BlindRow> =
        serde_json::from_slice(&pinned(&fixture.join("blind.json"), BLIND)?)?;
    let grade: Vec<GradeRow> =
        serde_json::from_slice(&pinned(&fixture.join("grade.json"), GRADE)?)?;
    let row = grade.first().ok_or("missing 4392 grade row zero")?;
    let [source] = row.eligible_sources.as_slice() else {
        return Err("expected exactly one 4392 eligible source on row zero".into());
    };
    let [message] = &blind.first().ok_or("missing 4392 blind row zero")?.messages;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    assert_eq!(protocol.eos_id, EOS);
    let encoder = protocol.bind(&tokenizer)?;
    let opening = encoder
        .encode_single_user_opening(&message.content)
        .ok_or("failed to encode actual 4392 user opening")?;
    assert_eq!(message.role, "user");
    assert_eq!(opening.tokens(), row.prefix);
    assert_eq!(source.tokens, [13, 15]);
    assert_eq!(source.value, "blue cups");
    let trace = replay(
        "4392-row-zero-original",
        opening.tokens(),
        source.tokens,
        Some(source.tokens[0]),
        ORDINARY,
    )?;
    let reference = encoder.encode_document(&[
        Message {
            role: &message.role,
            content: &message.content,
        },
        Message {
            role: "assistant",
            content: &source.value,
        },
    ]);
    let reply_ids = reference
        .tokens
        .strip_prefix(opening.tokens())
        .ok_or("assistant reply does not extend the original ordinary prefix")?;
    assert_eq!(trace.observed_ids, reply_ids);
    Ok(trace)
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [tokenizer_path, fixture] = args.as_slice() else {
        return Err("usage: audit-exact-copy-release TOKENIZER 4392_FIXTURE_DIR".into());
    };
    let same_value_twice = [
        50, 301, 302, 303, 304, 305, 306, 307, 16, 301, 302, 303, 304, 305, 306, 307, 16,
    ];
    let eight = [50, 301, 302, 303, 304, 305, 306, 307, 308, 16];
    let nine = [50, 301, 302, 303, 304, 305, 306, 307, 308, 309, 16];
    let traces = [
        replay(
            "seven-delimited",
            &same_value_twice,
            [1, 8],
            Some(1),
            ORDINARY,
        )?,
        replay("eight-delimited", &eight, [1, 9], Some(1), ORDINARY)?,
        replay("nine-delimited", &nine, [1, 10], Some(1), ORDINARY)?,
        replay(
            "seven-at-prompt-fence",
            &same_value_twice[..8],
            [1, 8],
            Some(1),
            ORDINARY,
        )?,
        replay(
            "seven-same-ids-wrong-address",
            &same_value_twice,
            [1, 8],
            Some(9),
            ORDINARY,
        )?,
        replay("seven-no-source", &same_value_twice, [1, 8], None, ORDINARY)?,
        replay("eight-with-ordinary-eos", &eight, [1, 9], Some(1), EOS)?,
        licensed_example(Path::new(tokenizer_path), Path::new(fixture))?,
    ];
    let difference = |offset, expected, observed| {
        Some(Difference {
            offset,
            expected,
            observed,
        })
    };
    let expected = [
        (None, None, Some(7), Some((7, 1, true))),
        (
            difference(8, Some(EOS), Some(ORDINARY)),
            None,
            None,
            Some((8, 3, false)),
        ),
        (
            difference(8, Some(309), Some(ORDINARY)),
            difference(8, Some(9), None),
            None,
            Some((8, 3, false)),
        ),
        (
            difference(7, Some(EOS), Some(ORDINARY)),
            None,
            None,
            Some((7, 2, false)),
        ),
        (
            None,
            difference(0, Some(1), Some(9)),
            Some(7),
            Some((7, 1, true)),
        ),
        (
            difference(0, Some(301), Some(ORDINARY)),
            difference(0, Some(1), None),
            None,
            None,
        ),
        (None, None, Some(8), Some((8, 3, false))),
        (None, None, Some(2), Some((2, 1, true))),
    ];
    for (trace, (id, address, eos, release)) in traces.iter().zip(expected) {
        assert_eq!(trace.first_wrong_id, id, "{} ID tape", trace.case);
        assert_eq!(
            trace.first_wrong_address, address,
            "{} address tape",
            trace.case
        );
        assert_eq!(
            trace.observed_eos_offset, eos,
            "{} EOS position",
            trace.case
        );
        assert_eq!(
            trace
                .release
                .as_ref()
                .map(|r| (r.offset, r.reason, r.completed_span)),
            release,
            "{} release state",
            trace.case
        );
    }
    println!(
        "{}",
        json!({
            "schema": "uor-r4.4393-finite-d11-copy-release/1",
            "input_sha256": {"tokenizer": TOKENIZER, "4392_blind": BLIND, "4392_grade": GRADE},
            "status": "PASS",
            "traces": traces,
        })
    );
    Ok(())
}
