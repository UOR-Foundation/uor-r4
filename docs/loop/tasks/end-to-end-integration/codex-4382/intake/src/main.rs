use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, error::Error, fs, io::Write, ops::Range, path::Path};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ROWS: usize = 178;
const WINDOW: usize = 192;
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const TAPE: &str = "04bd9afa81b3add647bfcd7d3db38ddfea4c5f5b404f74dd31aa7a1e09158072";
const ANNOTATIONS: &str = "23ee79414e0b8dca87cd3c81df8e71e2d5077973908f2ee77afac4b8cfffc92c";

fn require(ok: bool, reason: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(reason.into().into())
    }
}

fn sha(bytes: &[u8]) -> String {
    hex::encode(Sha256::digest(bytes))
}

fn pinned(path: &Path, pin: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    require(
        sha(&bytes) == pin,
        format!("identity mismatch at {}", path.display()),
    )?;
    Ok(bytes)
}

fn lines<T: serde::de::DeserializeOwned>(bytes: &[u8]) -> Result<Vec<T>> {
    std::str::from_utf8(bytes)?
        .lines()
        .map(|line| Ok(serde_json::from_str(line)?))
        .collect()
}

fn write_lines(out: &Path, rows: &[impl Serialize]) -> Result<()> {
    let mut out = fs::File::create_new(out)?;
    for row in rows {
        serde_json::to_writer(&mut out, row)?;
        out.write_all(b"\n")?;
    }
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct RoleText {
    role: String,
    content: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
enum Role {
    PassageUser,
    EarlierUser,
    EarlierAssistant,
    FinalQuestion,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Occurrence {
    absolute: usize,
    id: u32,
    serialized_bytes: Range<usize>,
    original_bytes: Range<usize>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Turn {
    index: usize,
    role: Role,
    content_sha256: String,
    content_token_range: Range<usize>,
    original_trim_start: usize,
    normalized_byte_len: usize,
    occurrences: Vec<Occurrence>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
struct Inventory {
    id: usize,
    messages_sha256: String,
    prefix_u16le_sha256: String,
    prefix_ids: usize,
    search_first_id: usize,
    turns: Vec<Turn>,
}

fn build(id: usize, source_bytes: &[u8], tok: &ByteBpeTokenizer) -> Result<Inventory> {
    let roles: Vec<RoleText> = serde_json::from_slice(source_bytes)?;
    require(
        !roles.is_empty()
            && !roles.len().is_multiple_of(2)
            && roles.iter().enumerate().all(|(i, r)| {
                r.role == if i % 2 == 0 { "user" } else { "assistant" }
                    && !r.content.trim().is_empty()
                    && !r.content.contains('\r')
            }),
        "expected original LF-only alternating role input ending in a user",
    )?;
    let messages: Vec<_> = roles
        .iter()
        .map(|r| Message {
            role: &r.role,
            content: &r.content,
        })
        .collect();
    let protocol = DialogueProtocol::literal_roles_v2(tok)?;
    let encoder = protocol.bind(tok)?;
    let prefix = encoder.encode_assistant_prefix(&messages);
    require(
        prefix.emitted_turns == roles.len() && prefix.special_token_occurrences == 0,
        "role prefix refused",
    )?;
    let mut turns = Vec::with_capacity(roles.len());
    let mut previous_end = 1;
    for (i, role) in roles.iter().enumerate() {
        let trimmed = role.content.trim();
        let trim = role.content.len() - role.content.trim_start().len();
        let canonical = format!(" {trimmed}");
        let ids = tok.encode(&canonical);
        let open = encoder.encode_open_history(&messages[..=i]);
        let assistant = role.role == "assistant";
        let end = open.tokens.len() - usize::from(assistant);
        let start = end
            .checked_sub(ids.len())
            .ok_or("content wider than prefix")?;
        require(
            !ids.is_empty()
                && start >= previous_end
                && prefix.tokens.get(start..end) == Some(ids.as_slice())
                && prefix.tokens.starts_with(&open.tokens)
                && (!assistant || open.tokens.last() == Some(&protocol.eos_id))
                && tok.decode_bytes(&ids) == canonical.as_bytes(),
            "serialized content range or byte join failed",
        )?;
        previous_end = open.tokens.len();
        let mut occurrences = Vec::new();
        let mut position = 0;
        for (delta, token) in ids.into_iter().enumerate() {
            let next = position + tok.decode_bytes(&[token]).len();
            require(
                next > position && next <= canonical.len(),
                "empty or out-of-bounds original token bytes",
            )?;
            occurrences.push(Occurrence {
                absolute: start + delta,
                id: token,
                serialized_bytes: position..next,
                original_bytes: trim + position.saturating_sub(1)..trim + next.saturating_sub(1),
            });
            position = next;
        }
        require(
            position == canonical.len(),
            "missing original byte coverage",
        )?;
        turns.push(Turn {
            index: i,
            role: if i == 0 && roles.len() > 1 {
                Role::PassageUser
            } else if i + 1 == roles.len() {
                Role::FinalQuestion
            } else if assistant {
                Role::EarlierAssistant
            } else {
                Role::EarlierUser
            },
            content_sha256: sha(role.content.as_bytes()),
            content_token_range: start..end,
            original_trim_start: trim,
            normalized_byte_len: canonical.len(),
            occurrences,
        });
    }
    let prefix_bytes: Vec<u8> = prefix
        .tokens
        .iter()
        .map(|&id| u16::try_from(id))
        .collect::<std::result::Result<Vec<_>, _>>()?
        .into_iter()
        .flat_map(u16::to_le_bytes)
        .collect();
    Ok(Inventory {
        id,
        messages_sha256: sha(source_bytes),
        prefix_u16le_sha256: sha(&prefix_bytes),
        prefix_ids: prefix.tokens.len(),
        search_first_id: prefix.tokens.len().saturating_sub(WINDOW),
        turns,
    })
}

#[derive(Deserialize)]
struct Tape {
    id: usize,
    pair: usize,
    side: String,
    prefix: Vec<u16>,
    expected: Vec<u32>,
}
#[derive(Deserialize)]
struct Annotation {
    id: usize,
    pair: usize,
    side: String,
    role_messages: Vec<RoleText>,
    original_target: String,
    support_bytes: Option<Range<usize>>,
    support_scalar_start: Option<usize>,
}

fn support(text: &str, a: &Annotation) -> Result<Range<usize>> {
    let span = a
        .support_bytes
        .as_ref()
        .ok_or("missing annotation byte range")?;
    let scalar = a
        .support_scalar_start
        .ok_or("missing annotation scalar offset")?;
    let matches: Vec<_> = text
        .match_indices("\n\n")
        .filter_map(|(i, _)| {
            let body = &text[i + 2..];
            (body.get(span.clone()) == Some(a.original_target.as_str())
                && body.get(..span.start)?.chars().count() == scalar)
                .then_some(i + 2 + span.start..i + 2 + span.end)
        })
        .collect();
    require(
        matches.len() == 1,
        "annotated passage address does not join uniquely",
    )?;
    Ok(matches[0].clone())
}

fn exact_window(occ: &[Occurrence], at: usize, expected: &[u32]) -> bool {
    occ.get(at..at + expected.len())
        .is_some_and(|slice| slice.iter().map(|it| it.id).eq(expected.iter().copied()))
}

fn grade(
    i: &Inventory,
    a: &Annotation,
    tape: &Tape,
    bytes: &[u8],
    tok: &ByteBpeTokenizer,
) -> Result<Value> {
    require(
        i.id == a.id && a.id == tape.id && a.pair == tape.pair && a.side == tape.side,
        "row identity does not join",
    )?;
    let on_disk: Vec<RoleText> = serde_json::from_slice(bytes)?;
    require(
        on_disk == a.role_messages
            && i.messages_sha256 == sha(bytes)
            && *i == build(i.id, bytes, tok)?
            && tape.prefix.len() == i.prefix_ids
            && sha(&tape
                .prefix
                .iter()
                .flat_map(|id| id.to_le_bytes())
                .collect::<Vec<_>>())
                == i.prefix_u16le_sha256,
        format!("role/prefix/inventory mismatch row {}", i.id),
    )?;
    let gold = tape
        .expected
        .strip_suffix(&[1])
        .ok_or("missing original EOS")?;
    let trimmed = a.original_target.trim();
    require(
        !gold.is_empty()
            && !trimmed.is_empty()
            && tok.decode_bytes(gold) == format!(" {trimmed}").as_bytes(),
        "original target bytes/IDs disagree",
    )?;
    let Some(first) = i.turns.iter().find(|turn| turn.role == Role::PassageUser) else {
        require(
            a.support_bytes.is_none() && a.support_scalar_start.is_none(),
            "annotation claims an address without an authorized passage turn",
        )?;
        return Ok(json!({"id": i.id, "pair": a.pair, "side": a.side,
            "class": "no_authorized_candidate", "authorized_candidate_occurrences": 0,
            "whole_cover_authorized_turn": false, "direct_copy_current_window": false}));
    };
    let text = &on_disk[first.index].content;
    let raw = support(text, a)?;
    let content_start = raw.start + a.original_target.len() - a.original_target.trim_start().len();
    let content_end = content_start + trimmed.len();
    let wanted_start = content_start
        .checked_sub(first.original_trim_start)
        .ok_or("target before retained source")?;
    let canonical = format!(" {}", text.trim());
    let desired = wanted_start..wanted_start + trimmed.len() + 1;
    let bytes_match =
        canonical.as_bytes().get(desired.clone()) == Some(format!(" {trimmed}").as_bytes());
    let aligned = first
        .occurrences
        .iter()
        .position(|o| o.serialized_bytes.start == desired.start);
    let direct =
        bytes_match && aligned.is_some_and(|at| exact_window(&first.occurrences, at, gold));
    let end_aligned = first
        .occurrences
        .iter()
        .any(|o| o.serialized_bytes.end == desired.end);
    let class = if direct {
        "direct"
    } else if !bytes_match {
        "requires_reencode_context_bytes"
    } else if aligned.is_none() || !end_aligned {
        "requires_subtoken_boundary"
    } else {
        "requires_reencode_token_ids"
    };
    let occupied: Vec<_> = first
        .occurrences
        .iter()
        .filter(|o| o.original_bytes.start < content_end && o.original_bytes.end > content_start)
        .collect();
    let first_piece = occupied.first().ok_or("no annotated cover start")?;
    let last_piece = occupied.last().ok_or("no annotated cover end")?;
    require(
        first_piece.original_bytes.start <= content_start
            && last_piece.original_bytes.end >= content_end
            && first.content_token_range.contains(&first_piece.absolute)
            && first.content_token_range.contains(&last_piece.absolute),
        "annotated span escapes its authorized passage-bearing turn",
    )?;
    let cover_start = first_piece.absolute;
    let cover_end = last_piece.absolute;
    let direct_range = aligned.filter(|_| direct).map(|at| {
        first.occurrences[at].absolute..first.occurrences[at + gold.len() - 1].absolute + 1
    });
    let direct_copy_current_window = direct_range
        .as_ref()
        .is_some_and(|range| range.start >= i.search_first_id);
    let mut counts = BTreeMap::<&str, usize>::new();
    for (turn, records) in i.turns.iter().enumerate() {
        for (at, occ) in records
            .occurrences
            .iter()
            .enumerate()
            .filter(|(_, o)| o.id == gold[0])
        {
            if turn == 0 && aligned == Some(at) && bytes_match {
                continue;
            }
            let scope = match records.role {
                Role::PassageUser => "same_turn",
                Role::EarlierUser => "earlier_user",
                Role::EarlierAssistant => "earlier_assistant",
                Role::FinalQuestion => "final_question",
            };
            *counts.entry(scope).or_default() += 1;
            let exact = exact_window(&records.occurrences, at, gold);
            *counts
                .entry(if exact {
                    "same_reply_ids_other_address"
                } else {
                    "different_continuation"
                })
                .or_default() += 1;
            if occ.absolute >= i.search_first_id {
                *counts.entry("current_window").or_default() += 1;
            }
        }
    }
    Ok(json!({
        "id": i.id,
        "pair": a.pair,
        "side": a.side,
        "class": class,
        "source_turn": first.index,
        "source_original_bytes": raw,
        "trimmed_source_original_bytes": content_start..content_end,
        "source_byte_cover_tokens": cover_start..cover_end + 1,
        "direct_copy_tokens": direct_range,
        "whole_cover_current_window": cover_start >= i.search_first_id,
        "direct_copy_current_window": direct_copy_current_window,
        "whole_cover_authorized_turn": true,
        "first_id_rivals": counts,
        "candidate_occurrences": i.turns.iter().map(|t|t.occurrences.len()).sum::<usize>(),
        "authorized_candidate_occurrences": first.occurrences.len(),
        "first_user_sha256": first.content_sha256,
        "prior_roles_sha256": sha(&serde_json::to_vec(&on_disk[..on_disk.len()-1])?),
        "final_question_sha256": i.turns.last().ok_or("missing question")?.content_sha256
    }))
}

fn role_bytes(roles: &Path, id: usize) -> Result<Vec<u8>> {
    Ok(fs::read(roles.join(format!("{id:04}.messages.json")))?)
}

fn inventory(roles: &Path, tok: &ByteBpeTokenizer, out: &Path) -> Result<()> {
    let rows = (1..=ROWS)
        .map(|id| build(id, &role_bytes(roles, id)?, tok))
        .collect::<Result<Vec<_>>>()?;
    write_lines(out, &rows)
}

fn grade_all(
    roles: &Path,
    tok: &ByteBpeTokenizer,
    inventory: &Path,
    pin: &str,
    tape: &Path,
    annotations: &Path,
    out: &Path,
) -> Result<()> {
    let inv: Vec<Inventory> = lines(&pinned(inventory, pin)?)?;
    let tape: Vec<Tape> = lines(&pinned(tape, TAPE)?)?;
    let ann: Vec<Annotation> = lines(&pinned(annotations, ANNOTATIONS)?)?;
    require(
        inv.len() == ROWS && tape.len() == ROWS && ann.len() == ROWS,
        "incomplete frozen TRAIN universe",
    )?;
    let rows = inv
        .iter()
        .zip(&ann)
        .zip(&tape)
        .enumerate()
        .map(|(offset, ((i, a), t))| {
            require(i.id == offset + 1, "unordered inventory ID")?;
            grade(i, a, t, &role_bytes(roles, i.id)?, tok)
        })
        .collect::<Result<Vec<_>>>()?;
    write_lines(out, &rows)
}

fn main() -> Result<()> {
    const USAGE: &str = "usage: inventory TOKENIZER ROLE_DIR OUT | grade TOKENIZER ROLE_DIR INVENTORY INVENTORY_SHA TAPE ANNOTATIONS OUT";
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [mode, tok_path, roles, tail @ ..] = args.as_slice() else {
        return Err(USAGE.into());
    };
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(Path::new(tok_path), TOKENIZER)?)
        .ok_or("invalid tokenizer")?;
    let roles = Path::new(roles);
    match (mode.as_str(), tail) {
        ("inventory", [out]) => inventory(roles, &tok, Path::new(out)),
        ("grade", [inv, pin, tape, annotations, out]) => grade_all(
            roles,
            &tok,
            Path::new(inv),
            pin,
            Path::new(tape),
            Path::new(annotations),
            Path::new(out),
        ),
        _ => Err(USAGE.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokenizer() -> ByteBpeTokenizer {
        let specials = ["<|bos|>", "<|eos|>", "<|unk|>"];
        let mut vocab = serde_json::Map::new();
        for (id, token) in specials.iter().enumerate() {
            vocab.insert((*token).to_owned(), json!(id));
        }
        let mut escaped = 256u32;
        for byte in 0..=255u32 {
            let scalar = if (33..=126).contains(&byte)
                || (161..=172).contains(&byte)
                || (174..=255).contains(&byte)
            {
                byte
            } else {
                let scalar = escaped;
                escaped += 1;
                scalar
            };
            vocab.insert(char::from_u32(scalar).unwrap().to_string(), json!(byte + 3));
        }
        ByteBpeTokenizer::from_tokenizer_json_bytes(&serde_json::to_vec(&json!({
            "pre_tokenizer":{"type":"ByteLevel","add_prefix_space":false},
            "added_tokens":specials.iter().enumerate().map(|(id,t)|json!({"id":id,"content":t})).collect::<Vec<_>>(),
            "model":{"type":"BPE","vocab":vocab,"merges":[]}
        })).unwrap()).unwrap()
    }

    #[test]
    fn repeated_ids_are_distinct_role_and_byte_addresses() -> Result<()> {
        let tok = tokenizer();
        let messages = json!([
            {"role":"user","content":"  é x x"},
            {"role":"assistant","content":"x"},
            {"role":"user","content":"x?"}
        ]);
        let inventory = build(1, &serde_json::to_vec(&messages)?, &tok)?;
        let x = tok.encode("x")[0];
        let valid = &inventory.turns[0];
        let repeats: Vec<_> = valid.occurrences.iter().filter(|o| o.id == x).collect();
        assert_eq!(repeats.len(), 2);
        assert_eq!(repeats[0].original_bytes, 5..6);
        assert_eq!(repeats[1].original_bytes, 7..8);
        assert_ne!(repeats[0].absolute, repeats[1].absolute);
        let wrong = inventory.turns[1]
            .occurrences
            .iter()
            .find(|o| o.id == x)
            .unwrap();
        assert_ne!(inventory.turns[1].role, valid.role);
        assert_eq!(wrong.id, repeats[0].id);
        assert_ne!(wrong.absolute, repeats[0].absolute);
        assert!(valid.occurrences.iter().any(|o| o.original_bytes.end == 3)); // UTF-8 byte inside é
        assert!(!valid.occurrences.iter().any(|o| o.id == tok.encode("z")[0]));
        Ok(())
    }

    #[test]
    fn rejects_malformed_roles_and_wrong_annotation_address() -> Result<()> {
        let tok = tokenizer();
        assert!(build(
            1,
            br#"[{"role":"user","content":"question","original_target":"answer"}]"#,
            &tok
        )
        .is_err());
        let a = Annotation {
            id: 1,
            pair: 1,
            side: "A".into(),
            role_messages: Vec::new(),
            original_target: "é".into(),
            support_bytes: Some(1..3),
            support_scalar_start: Some(1),
        };
        assert_eq!(support("Title\n\naé", &a)?, 8..10);
        let wrong = Annotation {
            support_scalar_start: Some(2),
            ..a
        };
        assert!(support("Title\n\naé", &wrong).is_err());
        Ok(())
    }
    fn fixture(
        messages: Value,
        support: Option<Range<usize>>,
        tok: &ByteBpeTokenizer,
    ) -> Result<(Vec<u8>, Inventory, Annotation, Tape)> {
        let bytes = serde_json::to_vec(&messages)?;
        let roles: Vec<RoleText> = serde_json::from_slice(&bytes)?;
        let borrowed: Vec<_> = roles
            .iter()
            .map(|m| Message {
                role: &m.role,
                content: &m.content,
            })
            .collect();
        let protocol = DialogueProtocol::literal_roles_v2(tok)?;
        let prefix = protocol
            .bind(tok)?
            .encode_assistant_prefix(&borrowed)
            .tokens
            .into_iter()
            .map(u16::try_from)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let mut expected = tok.encode(" x");
        expected.push(1);
        let inventory = build(1, &bytes, tok)?;
        let annotation = Annotation {
            id: 1,
            pair: 1,
            side: "A".into(),
            role_messages: roles,
            original_target: "x".into(),
            support_scalar_start: support.as_ref().map(|span| span.start),
            support_bytes: support,
        };
        Ok((
            bytes,
            inventory,
            annotation,
            Tape {
                id: 1,
                pair: 1,
                side: "A".into(),
                prefix,
                expected,
            },
        ))
    }

    #[test]
    fn grader_refuses_same_id_address_role_and_mutated_input() -> Result<()> {
        let tok = tokenizer();
        let (bytes, original, annotation, mut tape) = fixture(
            json!([
                {"role":"user","content":"Title\n\na x x"},
                {"role":"assistant","content":"x"},
                {"role":"user","content":"x?"}
            ]),
            Some(2..3),
            &tok,
        )?;
        let true_grade = grade(&original, &annotation, &tape, &bytes, &tok)?;
        assert_eq!(true_grade["class"], "direct");
        let x = tok.encode("x")[0];
        let indices: Vec<_> = original.turns[0]
            .occurrences
            .iter()
            .enumerate()
            .filter_map(|(index, occurrence)| (occurrence.id == x).then_some(index))
            .collect();
        let mut wrong_address = original.clone();
        wrong_address.turns[0].occurrences[indices[0]] =
            original.turns[0].occurrences[indices[1]].clone();
        let mut wrong_role = original.clone();
        wrong_role.turns[0].role = Role::EarlierAssistant;
        let mut cross_role = original.clone();
        cross_role.turns[0].occurrences[indices[0]] = original.turns[1]
            .occurrences
            .iter()
            .find(|occurrence| occurrence.id == x)
            .unwrap()
            .clone();
        for counterfeit in [wrong_address, wrong_role, cross_role] {
            let rebundled = serde_json::to_vec(&counterfeit)?;
            let supplied_pin = sha(&rebundled);
            assert_ne!(supplied_pin, sha(&serde_json::to_vec(&original)?));
            let altered: Inventory = serde_json::from_slice(&rebundled)?;
            assert!(grade(&altered, &annotation, &tape, &bytes, &tok).is_err());
        }
        let mut changed: Value = serde_json::from_slice(&bytes)?;
        changed[2]["content"] = json!("Another question?");
        let changed = serde_json::to_vec(&changed)?;
        assert!(grade(
            &build(1, &changed, &tok)?,
            &annotation,
            &tape,
            &changed,
            &tok
        )
        .is_err());
        tape.prefix[1] ^= 1;
        assert!(grade(&original, &annotation, &tape, &bytes, &tok).is_err());
        Ok(())
    }

    #[test]
    fn grader_accepts_a_valid_empty_authorized_role_set() -> Result<()> {
        let tok = tokenizer();
        let (bytes, inventory, mut annotation, tape) =
            fixture(json!([{"role":"user","content":"Question x?"}]), None, &tok)?;
        let result = grade(&inventory, &annotation, &tape, &bytes, &tok)?;
        assert_eq!(result["class"], "no_authorized_candidate");
        assert_eq!(result["authorized_candidate_occurrences"], 0);
        annotation.support_bytes = Some(0..1);
        annotation.support_scalar_start = Some(0);
        assert!(grade(&inventory, &annotation, &tape, &bytes, &tok).is_err());
        Ok(())
    }
}
