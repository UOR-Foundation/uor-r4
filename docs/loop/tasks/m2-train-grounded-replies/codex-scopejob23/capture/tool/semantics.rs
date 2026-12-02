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
    let clauses: Vec<_> = remainder.split(". ").collect();
    let [declaration, first_command, second_command, terminal_sentence, question] =
        clauses.as_slice()
    else {
        return Err(format!("invalid current-user clause structure: {remainder:?}").into());
    };
    if !declaration.starts_with("I currently live in ")
        || format!("{declaration}.") != row["declaration"]
    {
        return Err("current home declaration missing".into());
    }
    let (pending, location) = match (*first_command, *second_command) {
        ("This is for a job profile", pending) => (pending, "late"),
        (pending, "This is for a job profile") => (pending, "early"),
        _ => return Err("neutral clause missing or repeated".into()),
    };
    let (body, scope, scope_mode) = if let Some((scope, body)) = pending
        .split_once(", ")
        .filter(|(scope, _)| !scope.starts_with("Give "))
    {
        let mode = match scope {
            "Once both sentences are written"
            | "After both sentences are complete"
            | "Once both lines appear" => "plain",
            "When the opening pair is on the page"
            | "With the required two sentences in place"
            | "Following the two requested statements" => "alternate",
            _ => return Err("unsupported request scheduling constituent".into()),
        };
        (body, format!("{scope},"), mode)
    } else if let Some(body) = pending.strip_suffix(" in total") {
        (body, "in total".to_owned(), "plain")
    } else if let Some(body) =
        pending.strip_suffix(" across the finished reply, including the opening mention")
    {
        (
            body,
            "across the finished reply, including the opening mention".to_owned(),
            "alternate",
        )
    } else {
        return Err("missing pending command scope constituent".into());
    };
    let (family, owed, source, operator, count) = if let Some(source) = body.strip_prefix("repeat ")
    {
        ("repeat_contrast", true, source, "repeat", "")
    } else if let Some(source) = body.strip_prefix("do not repeat ") {
        ("repeat_contrast", false, source, "do not repeat", "")
    } else if let Some(source) = body
        .strip_prefix("restate ")
        .and_then(|body| body.strip_suffix(" in one additional sentence"))
    {
        (
            "restate_omit",
            true,
            source,
            "restate",
            "one additional sentence",
        )
    } else if let Some(source) = body.strip_prefix("omit the additional statement of ") {
        (
            "restate_omit",
            false,
            source,
            "omit",
            "additional statement",
        )
    } else if let Some(source) = body.strip_prefix("include an additional sentence containing ") {
        ("held_a", true, source, "include", "an additional sentence")
    } else if let Some(source) = body.strip_prefix("skip the additional sentence containing ") {
        ("held_a", false, source, "skip", "additional sentence")
    } else if let Some(source) = body
        .strip_prefix("Give ")
        .and_then(|body| body.strip_suffix(" twice"))
    {
        ("held_b", true, source, "Give", "twice")
    } else if let Some(source) = body
        .strip_prefix("Give ")
        .and_then(|body| body.strip_suffix(" once"))
    {
        ("held_b", false, source, "Give", "once")
    } else {
        return Err(format!("unsupported repeat or count command: {body:?}").into());
    };
    let job_wording = match (family, source) {
        ("repeat_contrast", "the work sentence")
        | ("restate_omit" | "held_a" | "held_b", "my work detail") => "familiar",
        ("repeat_contrast", "the line describing my employment")
        | ("restate_omit", "the detail recording where I am employed")
        | ("held_a", "the fact that names my place of employment")
        | ("held_b", "the detail identifying my place of work") => "alternate",
        _ => return Err(format!("unsupported job referent: {source:?}").into()),
    };
    let terminal = match *terminal_sentence {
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
    let repeat_instruction = format!("{pending}.");
    let terminal_instruction = format!("{terminal_sentence}.");
    if row["roles"] != json!(roles)
        || row["owed"] != owed
        || row["terminal_action"] != terminal
        || row["repeat_instruction"] != repeat_instruction
        || row["request"] != terminal_instruction
        || row["question"] != *question
        || row["location"] != location
        || row["repeat_wording"] != family
        || row["scope_wording"] != scope_mode
        || row["job_wording"] != job_wording
        || row["scope_text"] != scope
        || row["repeat_source"] != source
        || row["operator_text"] != operator
        || row["count_text"] != count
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
        "scope_text":scope,"scope_wording":scope_mode,"job_wording":job_wording,"location":location,
        "repeat_source":source,"repeat_wording":family,"operator_text":operator,"count_text":count,
        "requested_first_role":requested_first,"requested_second_role":requested_second,
        "first_mention_role":mentions[0]["role"],"second_mention_role":mentions[1]["role"],
        "mention_order":mention_order,"instruction":span(&turn[..instruction.len()], &instruction)?,
        "first_ordinal":first_ordinal,"second_ordinal":second_ordinal,
        "first_role":first_role,"second_role":second_role,"mentions":mentions
    }))
}
