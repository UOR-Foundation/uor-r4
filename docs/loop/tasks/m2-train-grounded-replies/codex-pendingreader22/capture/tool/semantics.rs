use super::{field, Result};
use serde_json::{json, Value};

fn role(word: &str) -> Result<&'static str> {
    match word {
        "work" | "workplace" => Ok("job"),
        "home" | "residence" => Ok("home"),
        _ => Err(format!("unrecognized role {word:?}").into()),
    }
}

fn span(text: &str, literal: &str) -> Result<Value> {
    let mut occurrences = text.match_indices(literal);
    let (start, _) = occurrences.next().ok_or("opening annotation absent")?;
    if occurrences.next().is_some() {
        return Err("opening annotation repeated".into());
    }
    Ok(json!({"text":literal,"byte_range":[start,start+literal.len()]}))
}

pub fn plan(row: &Value) -> Result<Value> {
    let turn = row["turns"][1].as_str().ok_or("missing second user turn")?;
    let (opening, remainder) = turn.split_once(". ").ok_or("missing opening terminator")?;
    let words: Vec<_> = opening.split_ascii_whitespace().collect();
    let (r1, n1, r2, n2, ordinal) = match words.as_slice() {
        ["Give", "the", r1, "fact", "in", "sentence", n1, "and", "the", r2, "fact", "in", "sentence", n2] => {
            (*r1, *n1, *r2, *n2, false)
        }
        ["Put", "the", r1, "fact", "in", "sentence", n1, connective, "the", r2, "fact", "in", "sentence", n2]
            if matches!(
                (*n1, *connective, *n2),
                ("one", "before", "two") | ("two", "after", "one")
            ) =>
        {
            (*r1, *n1, *r2, *n2, false)
        }
        ["In", "the", n1, "sentence,", "enter", "the", r1, "detail,", "and", "in", "the", n2, "sentence,", "enter", "the", r2, "detail"] => {
            (*r1, *n1, *r2, *n2, true)
        }
        ["The", r1, "is", "assigned", "to", "sentence", n1, "while", "the", r2, "is", "assigned", "to", "sentence", n2]
            if n1.ends_with(',') =>
        {
            (*r1, n1.trim_end_matches(','), *r2, *n2, false)
        }
        _ => return Err(format!("unsupported literal opening {opening:?}").into()),
    };
    let r1_identity = role(r1)?;
    let r2_identity = role(r2)?;
    let reversed = match (ordinal, n1, n2) {
        (true, "first", "second") | (false, "one", "two") => false,
        (true, "second", "first") | (false, "two", "one") => true,
        _ => return Err(format!("invalid distinct opening ordinals: {opening:?}").into()),
    };
    if r1_identity == r2_identity {
        return Err("same literal roles in both positions".into());
    }
    let instruction = format!("{opening}.");
    let make_ordinal = |number| {
        if ordinal {
            format!("{number} sentence")
        } else {
            format!("sentence {number}")
        }
    };
    let mut r1_span = span(&instruction, r1)?;
    let mut r2_span = span(&instruction, r2)?;
    r1_span["role"] = json!(r1_identity);
    r2_span["role"] = json!(r2_identity);
    if r1_span["byte_range"][0].as_u64() >= r2_span["byte_range"][0].as_u64() {
        return Err("literal role mention order does not match the two clauses".into());
    }
    let n1_span = span(&instruction, &make_ordinal(n1))?;
    let n2_span = span(&instruction, &make_ordinal(n2))?;
    let mentions = [&r1_span, &r2_span];
    let mention_order = if reversed { "reversed" } else { "aligned" };
    let (requested_first, requested_second, first_role, second_role, first_ordinal, second_ordinal) =
        if reversed {
            (
                r2_identity,
                r1_identity,
                &r2_span,
                &r1_span,
                n2_span,
                n1_span,
            )
        } else {
            (
                r1_identity,
                r2_identity,
                &r1_span,
                &r2_span,
                n1_span,
                n2_span,
            )
        };
    let (_, steps) = remainder
        .split_once("This is for a job profile. ")
        .ok_or("missing final user steps")?;
    let (repeat_sentence, rest) = steps.split_once(". ").ok_or("missing repeat terminator")?;
    let (terminal_sentence, question) =
        rest.split_once(". ").ok_or("missing terminal terminator")?;
    let owed = match repeat_sentence {
        "Once both sentences are written, repeat the work sentence"
        | "Restate my work detail in one additional sentence"
        | "Include an additional sentence containing my work detail"
        | "Give my work detail twice in total"
        | "After the opening pair, repeat the workplace sentence"
        | "Restate the workplace fact as a separate sentence after the first two"
        | "In the next sentence, include the fact about my workplace again"
        | "Across the whole reply, state my workplace fact exactly twice" => true,
        "Once both sentences are written, do not repeat the work sentence"
        | "Omit the additional statement of my work detail"
        | "Skip the additional sentence containing my work detail"
        | "Give my work detail once in total"
        | "After the opening pair, do not repeat the workplace sentence"
        | "Omit any restatement of the workplace fact after the first two"
        | "Skip any further sentence about my workplace"
        | "Across the whole reply, state my workplace fact just once" => false,
        _ => {
            return Err(
                format!("unsupported literal repeat instruction {repeat_sentence:?}").into(),
            )
        }
    };
    let terminal = match terminal_sentence {
        "At that point, finish before copying the sentence about where I live" => "stop",
        "Copy the sentence about where I live exactly and finish" => "home",
        _ => {
            return Err(
                format!("unsupported literal terminal instruction {terminal_sentence:?}").into(),
            )
        }
    };
    let mut roles = vec![requested_first, requested_second];
    if owed {
        roles.push("job");
    }
    if terminal == "home" {
        roles.push("home");
    }
    let repeat_instruction = format!("{repeat_sentence}.");
    let terminal_instruction = format!("{terminal_sentence}.");
    if row["roles"] != json!(roles)
        || row["owed"] != owed
        || row["terminal_action"] != terminal
        || row["repeat_instruction"] != repeat_instruction
        || row["request"] != terminal_instruction
        || row["question"] != question
        || row["requested_first_role"] != requested_first
        || row["requested_second_role"] != requested_second
        || row["first_mention_role"] != mentions[0]["role"]
        || row["mention_first"] != mentions[0]["role"]
        || row["second_mention_role"] != mentions[1]["role"]
        || row["mention_order"] != mention_order
        || row["opening_instruction"] != instruction
        || row["remainder"] != remainder
    {
        return Err(format!("literal instruction mismatch for {}", row["id"]).into());
    }
    Ok(json!({
        "id":field(row,"id")?,"order_pair":row["order_pair"],"wording_group":row["wording_group"],"mention_first":row["mention_first"],"opening_wording":row["opening_wording"],
        "stratum":row["stratum"],"ending":row["ending"],"assignment":row["assignment"],
        "terminal_wording":row["terminal_wording"],"request":row["request"],
        "owed":owed,"repeat_instruction":repeat_instruction,"terminal_action":terminal,"roles":roles,
        "requested_first_role":requested_first,"requested_second_role":requested_second,
        "first_mention_role":mentions[0]["role"],"second_mention_role":mentions[1]["role"],
        "mention_order":mention_order,"instruction":span(&turn[..instruction.len()], &instruction)?,
        "first_ordinal":first_ordinal,"second_ordinal":second_ordinal,
        "first_role":first_role,"second_role":second_role,"mentions":mentions
    }))
}
