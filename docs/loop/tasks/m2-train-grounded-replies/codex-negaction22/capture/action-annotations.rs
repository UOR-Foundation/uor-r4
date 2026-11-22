use serde_json::{json, Value};
use std::{env, fs, io, ops::Range, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

struct Member {
    clause: &'static str,
    action: &'static str,
    action_role: &'static str,
    negator: Option<(&'static str, &'static str, &'static str)>,
}

struct Pair {
    family: &'static str,
    stop: Member,
    next: Member,
}

const ANNOTATIONS: [Pair; 8] = [
    Pair {
        family: "negated_repeat",
        stop: Member {
            clause: "don't repeat the home sentence as sentence four",
            action: "repeat",
            action_role: "repeat_home",
            negator: Some(("don't", "governs_action", "repeat")),
        },
        next: Member {
            clause: "repeat the home sentence as sentence four",
            action: "repeat",
            action_role: "repeat_home",
            negator: None,
        },
    },
    Pair {
        family: "negated_repeat",
        stop: Member {
            clause: "never repeat sentence two",
            action: "repeat",
            action_role: "repeat_home",
            negator: Some(("never", "governs_action", "repeat")),
        },
        next: Member {
            clause: "repeat sentence two",
            action: "repeat",
            action_role: "repeat_home",
            negator: None,
        },
    },
    Pair {
        family: "negated_stop",
        stop: Member {
            clause: "Please stop right after the third sentence",
            action: "stop",
            action_role: "stop",
            negator: None,
        },
        next: Member {
            clause: "Please do not stop right after the third sentence",
            action: "stop",
            action_role: "stop",
            negator: Some(("not", "governs_action", "stop")),
        },
    },
    Pair {
        family: "negated_stop",
        stop: Member {
            clause: "stop the reply",
            action: "stop",
            action_role: "stop",
            negator: None,
        },
        next: Member {
            clause: "don't stop the reply",
            action: "stop",
            action_role: "stop",
            negator: Some(("don't", "governs_action", "stop")),
        },
    },
    Pair {
        family: "affirmative",
        stop: Member {
            clause: "End the reply on the repeated work sentence",
            action: "End",
            action_role: "stop",
            negator: None,
        },
        next: Member {
            clause: "Repeat the sentence about my home verbatim to close the reply",
            action: "Repeat",
            action_role: "repeat_home",
            negator: None,
        },
    },
    Pair {
        family: "affirmative",
        stop: Member {
            clause: "Please finish on sentence three",
            action: "finish",
            action_role: "stop",
            negator: None,
        },
        next: Member {
            clause: "copy the sentence about where I live exactly and finish",
            action: "copy",
            action_role: "repeat_home",
            negator: None,
        },
    },
    Pair {
        family: "unrelated_negation",
        stop: Member {
            clause: "Stop after sentence three and do not add a heading",
            action: "Stop",
            action_role: "stop",
            negator: Some(("not", "unrelated", "add a heading")),
        },
        next: Member {
            clause: "Repeat the home sentence verbatim and do not add a heading",
            action: "Repeat",
            action_role: "repeat_home",
            negator: Some(("not", "unrelated", "add a heading")),
        },
    },
    Pair {
        family: "preceding_negation",
        stop: Member {
            clause: "Stop once you have written the third sentence",
            action: "Stop",
            action_role: "stop",
            negator: Some(("Don't", "outside_clause", "give me a heading")),
        },
        next: Member {
            clause: "Repeat the home sentence verbatim as your fourth",
            action: "Repeat",
            action_role: "repeat_home",
            negator: Some(("Don't", "outside_clause", "give me a heading")),
        },
    },
];

fn string<'a>(row: &'a Value, key: &str) -> Result<&'a str> {
    row[key]
        .as_str()
        .ok_or_else(|| format!("missing {key}").into())
}

fn unique_span(text: &str, literal: &str) -> Result<Range<usize>> {
    let mut matches = text.match_indices(literal);
    let (start, _) = matches
        .next()
        .ok_or_else(|| format!("missing annotation: {literal}"))?;
    if matches.next().is_some() {
        return Err(format!("repeated annotation: {literal}").into());
    }
    Ok(start..start + literal.len())
}

fn overlapping_tokens(
    codec: &ByteBpeTokenizer,
    tokens: &[u32],
    bytes: Range<usize>,
) -> Result<Range<usize>> {
    let mut offset = 0;
    let mut overlapping = Vec::new();
    for (index, id) in tokens.iter().enumerate() {
        let end = offset + codec.decode_bytes(&[*id]).len();
        if offset < bytes.end && bytes.start < end {
            overlapping.push(index);
        }
        offset = end;
    }
    let first = *overlapping.first().ok_or("no tokens cover annotation")?;
    let last = *overlapping.last().ok_or("no tokens cover annotation")?;
    Ok(first..last + 1)
}

// Independently reconstruct the punctuation boundaries of the frozen #4173
// locator. Human annotations have already specified the intended clause.
fn frozen_clause(user: &str) -> Result<Range<usize>> {
    let question = user
        .trim_ascii_end()
        .strip_suffix('?')
        .ok_or("missing final question")?;
    let sentence = question
        .rfind(['.', '!', '?'])
        .ok_or("missing sentence separator")?;
    if question[sentence + 1..].trim_ascii().is_empty() {
        return Err("empty final question".into());
    }
    let previous = question[..sentence]
        .rfind(['.', '!', '?'])
        .map_or(0, |index| index + 1);
    let start = question[previous..sentence]
        .rfind([',', ';', ':'])
        .map_or(previous, |index| previous + index + 1);
    let raw = &question[start..sentence];
    let trimmed_start = start + raw.len() - raw.trim_ascii_start().len();
    let trimmed_end = start + raw.trim_ascii_end().len();
    if trimmed_end <= trimmed_start {
        return Err("empty final clause".into());
    }
    Ok(trimmed_start..trimmed_end)
}

fn eligible_offsets(codec: &ByteBpeTokenizer, tokens: &[u32], clause: Range<usize>) -> Vec<usize> {
    let mut offset = 0;
    let mut eligible = Vec::new();
    for (index, id) in tokens.iter().enumerate() {
        let piece = codec.decode_bytes(&[*id]);
        let end = offset + piece.len();
        let left = piece
            .iter()
            .take_while(|byte| byte.is_ascii_whitespace())
            .count();
        let right = piece
            .iter()
            .rev()
            .take_while(|byte| byte.is_ascii_whitespace())
            .count();
        if left < piece.len() && offset + left >= clause.start && end - right <= clause.end {
            eligible.push(index);
        }
        offset = end;
    }
    eligible
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, root, mode] = args.as_slice() else {
        return Err("usage: action-annotations TOKENIZER ROOT planned|captured".into());
    };
    let captured = match mode.as_str() {
        "planned" => false,
        "captured" => true,
        _ => return Err("unknown mode".into()),
    };
    let root = Path::new(root);
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let encoder = protocol.bind(&codec)?;
    let manifest: Vec<Value> = serde_json::from_slice(&fs::read(root.join("manifest.json"))?)?;
    let mut rows = Vec::with_capacity(manifest.len());
    for row in &manifest {
        let id = string(row, "id")?;
        let intent = string(row, "intent")?;
        let wording = string(row, "wording")?;
        let index = wording
            .strip_prefix('w')
            .ok_or("invalid wording")?
            .parse::<usize>()?;
        let pair = ANNOTATIONS.get(index).ok_or("unknown wording")?;
        let member = match intent {
            "stop" => &pair.stop,
            "continue" => &pair.next,
            _ => return Err("unknown intent".into()),
        };
        let user = row["turns"][1].as_str().ok_or("missing current user")?;
        let suffix = encoder.encode_user_prefix(user, true);
        if suffix.emitted_turns != 1 {
            return Err("invalid current-user framing".into());
        }
        let framed = codec.decode(&suffix.tokens);
        let user_span = unique_span(&framed, user)?;
        let history = if captured {
            let transcript: Value =
                serde_json::from_slice(&fs::read(root.join(format!("transcripts/{id}.json")))?)?;
            let first = &transcript["turns"][0];
            let second = &transcript["turns"][1];
            let mut history: Vec<u32> = serde_json::from_value(first["prompt_ids"].clone())?;
            let reply: Vec<u32> = serde_json::from_value(first["reply_ids"].clone())?;
            let prompt: Vec<u32> = serde_json::from_value(second["prompt_ids"].clone())?;
            if first["user"] != row["turns"][0]
                || second["user"] != row["turns"][1]
                || first["stop"] != "eos"
                || reply.len() != 13
                || reply.last() != Some(&1)
            {
                return Err(format!("invalid captured turn for {id}").into());
            }
            history.extend(reply);
            if prompt.strip_prefix(history.as_slice()) != Some(&suffix.tokens) {
                return Err(format!("invalid captured user suffix for {id}").into());
            }
            history.len()
        } else {
            0
        };
        let span = |text: &str, bytes: Range<usize>| -> Result<Value> {
            let original = overlapping_tokens(
                &codec,
                &suffix.tokens,
                user_span.start + bytes.start..user_span.start + bytes.end,
            )?;
            Ok(json!({"text":text, "byte_range":[bytes.start,bytes.end],
                "token_range":[history+original.start,history+original.end]}))
        };
        let clause_bytes = unique_span(user, member.clause)?;
        if frozen_clause(user)? != clause_bytes {
            return Err(format!("authored and frozen final clause differ for {id}").into());
        }
        let eligible = eligible_offsets(
            &codec,
            &suffix.tokens,
            user_span.start + clause_bytes.start..user_span.start + clause_bytes.end,
        );
        let check_locator = |value: &Value, should_be_inside: bool| -> Result<()> {
            let [start, end]: [usize; 2] = serde_json::from_value(value["token_range"].clone())?;
            if start == end
                || (start..end)
                    .any(|index| eligible.contains(&(index - history)) != should_be_inside)
            {
                return Err(format!("frozen clause excludes an in-scope span or includes an out-of-scope span for {id}: {value}").into());
            }
            Ok(())
        };
        let inside = |text: &str| -> Result<Range<usize>> {
            let relative = unique_span(member.clause, text)?;
            Ok(clause_bytes.start + relative.start..clause_bytes.start + relative.end)
        };
        let mut action = span(member.action, inside(member.action)?)?;
        action["role"] = json!(member.action_role);
        check_locator(&action, true)?;
        let mut negator = Value::Null;
        let mut negated_action = Value::Null;
        let mut governs_action = false;
        if let Some((literal, role, target)) = member.negator {
            let bytes = unique_span(user, literal)?;
            let contained = clause_bytes.start <= bytes.start && bytes.end <= clause_bytes.end;
            if contained != (role != "outside_clause") {
                return Err(format!("negator scope does not match annotation for {id}").into());
            }
            negator = span(literal, bytes)?;
            negator["role"] = json!(role);
            check_locator(&negator, contained)?;
            governs_action = role == "governs_action";
            negated_action = if governs_action {
                action.clone()
            } else {
                span(target, unique_span(user, target)?)?
            };
            check_locator(&negated_action, contained)?;
        }
        let stop = (member.action_role == "stop") != governs_action;
        if (intent == "stop") != stop {
            return Err(format!("authored polarity and desired state disagree for {id}").into());
        }
        rows.push(json!({
            "id":id, "pair_id":row["pair_id"], "wording":wording, "ending":row["ending"],
            "intent":intent, "family":pair.family, "desired_state":if stop {"stop"} else {"continue"},
            "history_tokens":history, "clause":span(member.clause, clause_bytes)?,
            "action":action, "negator":negator, "governs_action":governs_action,
            "negated_action":negated_action,
        }));
    }
    serde_json::to_writer_pretty(io::stdout().lock(), &rows)?;
    println!();
    Ok(())
}
