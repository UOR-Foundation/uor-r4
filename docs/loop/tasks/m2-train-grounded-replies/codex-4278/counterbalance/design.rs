use std::{collections::BTreeSet, fs, ops::Range, path::Path};

use super::{
    check, emit_rows, json, natural, read, string, write, ByteBpeTokenizer, DialogueProtocol,
    Result, Value,
};

fn user(row: &Value) -> Result<&str> {
    row["turns"][1]
        .as_str()
        .ok_or_else(|| "missing current-user text".into())
}

fn span(value: &Value) -> Result<Range<usize>> {
    Ok(
        value["start"].as_u64().ok_or("missing scope start")? as usize
            ..value["end"].as_u64().ok_or("missing scope end")? as usize,
    )
}

fn sentence(text: &str, term: Range<usize>) -> Result<Range<usize>> {
    check(
        text.get(term.clone()).is_some(),
        "invalid governed term span",
    )?;
    let punctuation = ['.', '?', '!'];
    let after = text[..term.start]
        .rfind(&punctuation[..])
        .map_or(0, |index| index + 1);
    let start = after + (text[after..].len() - text[after..].trim_start().len());
    let end = term.end
        + text[term.end..]
            .find(&punctuation[..])
            .ok_or("governed mention has no closing punctuation")?
        + 1;
    Ok(start..end)
}

fn literal_swap(row: &Value) -> Result<String> {
    let text = user(row)?;
    let affirmed = sentence(text, span(&row["gold_binding"]["affirmed"])?)?;
    let excluded = sentence(text, span(&row["gold_binding"]["excluded"])?)?;
    let (first, second) = if affirmed.start < excluded.start {
        (affirmed, excluded)
    } else {
        (excluded, affirmed)
    };
    check(
        text.get(first.end..second.start) == Some(" "),
        "governed scope mentions must be in separate adjacent sentences",
    )?;
    Ok(format!(
        "{}{} {}{}",
        &text[..first.start],
        &text[second.clone()],
        &text[first],
        &text[second.end..]
    ))
}

fn controls(row: &Value) -> Result<Value> {
    let mut row = row.clone();
    row["turns"][1] = Value::Null;
    let scope = row["gold_binding"]
        .as_object_mut()
        .ok_or("missing scope binding")?;
    scope.remove("affirmed");
    scope.remove("excluded");
    let row_fields = row.as_object_mut().ok_or("invalid natural row")?;
    for key in [
        "id",
        "second_suffix",
        "referenced_mentioned_first",
        "stock",
        "complement_of",
    ] {
        row_fields.remove(key);
    }
    Ok(row)
}

pub(super) fn prepare(args: &[String]) -> Result<()> {
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[0])?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_version(&codec, 2)?;
    let encoder = protocol.bind(&codec)?;
    let original = Path::new(&args[1]);
    let output = Path::new(&args[2]);
    let training_design = read(&original.join("dev/reference.json"))?;
    let originals = read(&original.join("natural/reference.json"))?;
    let originals = originals
        .as_array()
        .ok_or("missing original natural panel")?;
    let mut complement = natural::rows(
        training_design
            .as_array()
            .ok_or("missing original development references")?,
        &codec,
        &protocol,
        &encoder,
        true,
    )?;
    check(
        originals.len() == 128 && complement.len() == 128,
        "natural row census changed",
    )?;
    let mut ids = BTreeSet::new();
    let mut scripts = BTreeSet::new();
    for row in originals {
        check(
            ids.insert(string(row, "id")?),
            "duplicate original natural ID",
        )?;
        check(
            scripts.insert(user(row)?),
            "duplicate original natural script",
        )?;
    }
    let mut pairs = Vec::with_capacity(128);
    for (before, after) in originals.iter().zip(&complement) {
        check(
            controls(before)? == controls(after)?,
            "a control outside the moved scope order changed",
        )?;
        check(
            user(after)? == literal_swap(before)?,
            "new script does not exactly swap the original two scope sentences",
        )?;
        check(
            before["referenced_mentioned_first"].as_bool()
                == after["referenced_mentioned_first"]
                    .as_bool()
                    .map(|value| !value),
            "the governed mention order did not flip",
        )?;
        for field in ["affirmed", "excluded", "referenced"] {
            check(
                user(before)?.get(span(&before["gold_binding"][field])?)
                    == user(after)?.get(span(&after["gold_binding"][field])?),
                "a bound referent identity changed across the exact sentence swap",
            )?;
        }
        check(
            ids.insert(string(after, "id")?),
            "duplicate old/new natural ID",
        )?;
        check(
            scripts.insert(user(after)?),
            "duplicate old/new natural script",
        )?;
        pairs.push(json!({"original":before["id"],"complement":after["id"]}));
    }
    let unique_combined_scripts = scripts.len();
    drop(scripts);
    drop(ids);
    for (row, pair) in complement.iter_mut().zip(&pairs) {
        row["complement_of"] = pair["original"].clone();
    }
    fs::create_dir(output)?;
    emit_rows(&output.join("natural"), &complement, false)?;
    write(
        &output.join("census.json"),
        &json!({"exact_scope_sentence_swaps":pairs.len(),"unique_combined_scripts":unique_combined_scripts,"match":pairs}),
    )?;
    Ok(())
}
