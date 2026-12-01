//! Static TRAIN data check for a future authenticated contiguous-copy control.
use super::*;
use serde_json::{json, Value};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

#[test]
#[ignore = "requires the private TRAIN inputs and pinned tokenizer"]
fn annotated_source_token_coverage() -> Result<()> {
    let root = std::path::PathBuf::from(std::env::var("UOR_4371_TRAIN_INTAKE")?);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(
        std::env::var("UOR_4371_TOKENIZER")?,
        TOKENIZER,
    )?)
    .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
    let encoder = protocol.bind(&tokenizer)?;
    let roles = root.join("role-and-source.jsonl");
    let tape = root.join("train.jsonl");
    let examples = intake::train(
        tape.to_str().ok_or("tape path")?,
        roles.to_str().ok_or("roles path")?,
    )?;
    let supports: Vec<Value> = json_lines(&pinned(roles, TRAIN_ROLES)?)?;
    let mut rows = Vec::new();
    let mut alternate_next = 0;
    let mut alternate_later = 0;
    let mut missing = std::collections::BTreeMap::<&str, usize>::new();

    for (example, support) in examples.examples.iter().zip(supports) {
        let first = &example.messages[0].content;
        require(!first.contains('\r'), "source offset requires canonical LF")?;
        let answer = &example.target;
        let offset = usize::try_from(support["support_bytes"]["start"].as_u64().ok_or("start")?)?;
        let end = usize::try_from(support["support_bytes"]["end"].as_u64().ok_or("end")?)?;
        let scalar = usize::try_from(support["support_scalar_start"].as_u64().ok_or("scalar")?)?;
        let starts: Vec<_> = first
            .match_indices("\n\n")
            .filter_map(|(pos, _)| {
                let body = &first[pos + 2..];
                (body.get(offset..end) == Some(answer.as_str())
                    && body.get(..offset)?.chars().count() == scalar)
                    .then_some(pos + 2 + offset)
            })
            .collect();
        require(starts.len() == 1, "ambiguous annotated passage address")?;
        let tokenized = encoder
            .encode_single_user_opening(first)
            .ok_or("first user refused")?;
        let user = tokenized.user_range();
        require(
            example.tape.prefix[..user.end]
                .iter()
                .map(|id| u32::from(*id))
                .eq(tokenized.tokens()[..user.end].iter().copied()),
            "first-user source IDs differ",
        )?;
        let ids = &tokenized.tokens()[user];
        let first_text = format!(" {}", first.trim());
        require(
            tokenizer.decode_bytes(ids) == first_text.as_bytes(),
            "first-user bytes differ",
        )?;
        let start = (starts[0] + (answer.len() - answer.trim_start().len()))
            .checked_sub(first.len() - first.trim_start().len())
            .ok_or("source before canonical start")?;
        // There is one added space before the user text and one before the
        // reference reply. Their contributions to the desired start cancel.
        let gold: Vec<_> = example
            .tape
            .expected
            .iter()
            .copied()
            .take(example.tape.expected.len() - 1)
            .map(u32::from)
            .collect();
        require(
            tokenizer.decode_bytes(&gold) == intake::supported_target(example)?.as_bytes(),
            "reference bytes differ",
        )?;
        let mut byte = 0;
        let mut aligned = None;
        for (i, &id) in ids.iter().enumerate() {
            if byte == start {
                aligned = Some(i);
            }
            byte += tokenizer.decode_bytes(&[id]).len();
        }
        let found = aligned
            .map(|i| {
                ids[i..]
                    .iter()
                    .zip(&gold)
                    .take_while(|(a, b)| a == b)
                    .count()
            })
            .unwrap_or(0);
        if found != gold.len() {
            let wanted = tokenizer.decode_bytes(&gold);
            let why = if first_text.as_bytes().get(start..start + wanted.len())
                != Some(wanted.as_slice())
            {
                "source_context_bytes_differ_from_standalone_reply"
            } else if aligned.is_none() {
                "matching_bytes_start_inside_source_token"
            } else if found == 0 {
                "matching_bytes_different_first_source_id"
            } else {
                "matching_start_different_later_source_id"
            };
            *missing.entry(why).or_default() += 1;
        }
        if found == gold.len() {
            let mut wrong_next = false;
            let mut wrong_later = false;
            for rival in ids.windows(gold.len()).filter(|r| r[0] == gold[0]) {
                if let Some(at) = rival.iter().zip(&gold).position(|(x, y)| x != y) {
                    wrong_next |= at == 1;
                    wrong_later |= at > 1;
                }
            }
            alternate_next += usize::from(wrong_next);
            alternate_later += usize::from(wrong_later);
        }
        let any = ids.windows(gold.len()).any(|window| window == gold);
        rows.push((found > 0, found == gold.len(), any));
    }
    require(rows.len() == 178, "incomplete TRAIN source census")?;
    println!(
        "{}",
        json!({"schema":"uor-matched-human-static-source-coverage/1","rows":rows.len(),
        "copyable_rows_with_same_first_wrong_second_source":alternate_next,
        "copyable_rows_with_same_first_two_later_wrong_source":alternate_later,
        "unavailable_full_content_by_reason":missing,"pairs":rows.len()/2,"first_id_at_annotated_start":rows.iter().filter(|r|r.0).count(),
        "all_reply_content_ids_at_annotated_start":rows.iter().filter(|r|r.1).count(),
        "both_sides_first_at_annotated_start":rows.chunks_exact(2).filter(|p|p.iter().all(|r|r.0)).count(),
        "both_sides_full_content_at_annotated_start":rows.chunks_exact(2).filter(|p|p.iter().all(|r|r.1)).count(),
        "all_content_ids_somewhere_in_first_user_turn":rows.iter().filter(|r|r.2).count()})
    );
    Ok(())
}
