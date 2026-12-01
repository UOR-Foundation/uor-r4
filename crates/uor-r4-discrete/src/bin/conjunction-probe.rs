//! Write the conjunction memory from TRAIN and read it beside the model on
//! DEV (`uor_r4_discrete::conjunction`). Its own binary, so the driver source
//! pin (which covers `main.rs`) and every existing checkpoint stay valid.
//!
//! Usage: conjunction-probe CONFIG_JSON CHECKPOINT_JSON|- OUT_JSON
//! MODEL_TARGETS BULK_TARGETS SLOTS unordered|ordered HOLDOUT
//! OUT_JSON must not exist. `-` reads a new model from the config.

use std::process::ExitCode;

#[cfg(feature = "cuda")]
fn run(args: &[String]) -> Result<(), String> {
    use std::path::Path;
    use uor_r4_discrete::conjunction::{self, Options};
    use uor_r4_discrete::training::DriverConfig;

    if args.first().map(String::as_str) == Some("replies") {
        // conjunction-probe replies CONFIG_JSON PANEL_JSON OUT_JSON SLOTS
        // unordered|ordered WINDOW LIMIT EOS ORDERS_CSV|-
        if args.len() != 10 {
            return Err(
                "usage: conjunction-probe replies CONFIG_JSON PANEL_JSON OUT_JSON SLOTS unordered|ordered WINDOW LIMIT EOS ORDERS_CSV|-"
                    .into(),
            );
        }
        let order = match args[5].as_str() {
            "unordered" => conjunction::Order::Unordered,
            "ordered" => conjunction::Order::Ordered,
            other => return Err(format!("order {other}: unordered or ordered")),
        };
        let bytes = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
        let config: DriverConfig = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
        let orders: Vec<usize> = if args[9] == "-" {
            Vec::new()
        } else {
            args[9]
                .split(',')
                .map(|text| text.parse::<usize>().map_err(|e| format!("{text}: {e}")))
                .collect::<Result<_, _>>()?
        };
        let number = |text: &String| text.parse::<u32>().map_err(|e| format!("{text}: {e}"));
        let summary = conjunction::run_replies(
            config,
            Path::new(&args[2]),
            Path::new(&args[3]),
            number(&args[4])? as usize,
            order,
            number(&args[6])? as usize,
            number(&args[7])? as usize,
            number(&args[8])?,
            &orders,
        )
        .map_err(|e| e.to_string())?;
        println!("{summary}");
        return Ok(());
    }
    if args.len() != 8 {
        return Err(
            "usage: conjunction-probe CONFIG_JSON CHECKPOINT_JSON|- OUT_JSON MODEL_TARGETS BULK_TARGETS SLOTS unordered|ordered HOLDOUT"
                .into(),
        );
    }
    let order = match args[6].as_str() {
        "unordered" => conjunction::Order::Unordered,
        "ordered" => conjunction::Order::Ordered,
        other => return Err(format!("order {other}: unordered or ordered")),
    };
    let bytes = std::fs::read(&args[0]).map_err(|e| format!("{}: {e}", args[0]))?;
    let config: DriverConfig = serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
    let checkpoint = (args[1] != "-").then(|| Path::new(&args[1]));
    let number = |text: &String| text.parse::<u64>().map_err(|e| format!("{text}: {e}"));
    let options = Options {
        model_targets: number(&args[3])?,
        bulk_targets: number(&args[4])?,
        slots: number(&args[5])? as usize,
        order,
        holdout: number(&args[7])?,
    };
    let report = conjunction::run(config, checkpoint, Path::new(&args[2]), options)
        .map_err(|e| e.to_string())?;
    println!(
        "{}",
        serde_json::json!({
            "empty": report["dev_empty_memory"],
            "model_written": report["model_written"]["dev"],
            "bulk_written": report["bulk_written"]["dev"],
            "tail": report["bulk_written"]["tail"],
        })
    );
    Ok(())
}

#[cfg(not(feature = "cuda"))]
fn run(_: &[String]) -> Result<(), String> {
    Err("conjunction-probe needs the cuda feature".into())
}

/// The token pieces of the M2 reply panel's public wording
/// (`m2-reply512`: two current-role statements and one question a case).
#[derive(serde::Deserialize)]
struct M2Grammar {
    bos: u32,
    eos: u32,
    period: u32,
    newline: u32,
    /// `User:` and `\nAssistant:`.
    user: Vec<u32>,
    assistant: Vec<u32>,
    /// Statement openings a role, the value and a period follow:
    /// index 0 job, 1 home.
    statements: [Vec<Vec<u32>>; 2],
    queries: [Vec<Vec<u32>>; 2],
    /// Reply openings a role, the value and a period follow.
    replies: [Vec<u32>; 2],
    /// Ids a TRAIN value is drawn from. None stands in a development value.
    pool: Vec<u32>,
}

#[derive(serde::Deserialize)]
#[serde(tag = "kind")]
enum M2Segment {
    Context { token_ids: Vec<u32> },
    Source { relation: u32 },
}

#[derive(serde::Deserialize)]
struct M2Case {
    id: String,
    segments: Vec<serde_json::Value>,
    query_ids: Vec<u32>,
}

#[derive(serde::Deserialize)]
struct M2Inputs {
    cases: Vec<M2Case>,
}

impl M2Grammar {
    /// One case as the reader's prompt: each statement its own user turn
    /// with an empty assistant turn, then the question.
    fn prompt(&self, statements: [&[u32]; 2], query: &[u32]) -> Vec<u32> {
        let mut tokens = vec![self.bos];
        for statement in statements {
            tokens.extend(&self.user);
            tokens.extend(statement);
            tokens.extend(&self.assistant);
            tokens.extend([self.eos, self.newline]);
        }
        tokens.extend(&self.user);
        tokens.extend(query);
        tokens.extend(&self.assistant);
        tokens
    }
    fn reply(&self, role: usize, value: &[u32]) -> Vec<u32> {
        let mut tokens = self.replies[role].clone();
        tokens.extend(value);
        tokens.extend([self.period, self.eos]);
        tokens
    }
}

/// A fixed integer sequence (splitmix64) for the TRAIN draw.
struct Draw {
    state: u64,
}

impl Draw {
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut word = self.state;
        word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        word ^ (word >> 31)
    }
    fn below(&mut self, bound: usize) -> usize {
        (self.next() % bound as u64) as usize
    }
}

/// conjunction-probe m2-format GRAMMAR_JSON INPUTS_JSON OUT_DIR EXAMPLES SEED
///
/// Writes `OUT_DIR/panel.json` (the M2 development cases as prompts and
/// references) and a TRAIN of EXAMPLES cases of the same wording with values
/// drawn from the grammar's pool (`tokens.u16`, `response_mask.u8`).
fn m2_format(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::path::Path;

    if args.len() != 6 {
        return Err(
            "usage: conjunction-probe m2-format GRAMMAR_JSON INPUTS_JSON OUT_DIR EXAMPLES SEED"
                .into(),
        );
    }
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let grammar: M2Grammar = serde_json::from_slice(&read(&args[1])?).map_err(|e| e.to_string())?;
    let inputs: M2Inputs = serde_json::from_slice(&read(&args[2])?).map_err(|e| e.to_string())?;
    let out = Path::new(&args[3]);
    let examples: usize = args[4].parse().map_err(|e| format!("{}: {e}", args[4]))?;
    let seed: u64 = args[5].parse().map_err(|e| format!("{}: {e}", args[5]))?;
    if grammar.pool.is_empty() || grammar.queries.iter().any(Vec::is_empty) {
        return Err("the grammar needs a value pool and questions for both roles".into());
    }
    std::fs::create_dir(out).map_err(|e| format!("{}: {e}", out.display()))?;

    let mut panel = Vec::new();
    for case in &inputs.cases {
        let mut contexts: Vec<Vec<u32>> = Vec::new();
        let mut roles = Vec::new();
        for segment in &case.segments {
            match serde_json::from_value::<M2Segment>(strip(segment)) {
                Ok(M2Segment::Context { token_ids }) => contexts.push(token_ids),
                Ok(M2Segment::Source { relation }) => roles.push(relation as usize),
                Err(e) => return Err(format!("{}: {e}", case.id)),
            }
        }
        if contexts.len() != 2 || roles.len() != 2 {
            return Err(format!("{}: two statements expected", case.id));
        }
        let role = (0..2)
            .find(|&role| grammar.queries[role].contains(&case.query_ids))
            .ok_or_else(|| format!("{}: question not in the grammar", case.id))?;
        let at = roles
            .iter()
            .position(|&relation| relation == role + 1)
            .ok_or_else(|| format!("{}: no statement for the asked role", case.id))?;
        let value = grammar.statements[role]
            .iter()
            .find_map(|opening| contexts[at].strip_prefix(opening.as_slice()))
            .and_then(|rest| rest.strip_suffix(&[grammar.period]))
            .ok_or_else(|| format!("{}: statement not in the grammar", case.id))?;
        panel.push(serde_json::json!({
            "id": case.id,
            "prompt": grammar.prompt([&contexts[0], &contexts[1]], &case.query_ids),
            "reference": grammar.reply(role, value),
        }));
    }

    let mut draw = Draw { state: seed };
    let mut tokens: Vec<u32> = Vec::new();
    let mut mask: Vec<u8> = Vec::new();
    for _ in 0..examples {
        let mut values = Vec::new();
        let mut statements = Vec::new();
        for role in 0..2 {
            let value: Vec<u32> = (0..1 + draw.below(12))
                .map(|_| grammar.pool[draw.below(grammar.pool.len())])
                .collect();
            let openings = &grammar.statements[role];
            let mut statement = openings[draw.below(openings.len())].clone();
            statement.extend(&value);
            statement.push(grammar.period);
            values.push(value);
            statements.push(statement);
        }
        let first = draw.below(2);
        let role = draw.below(2);
        let queries = &grammar.queries[role];
        let prompt = grammar.prompt(
            [&statements[first], &statements[1 - first]],
            &queries[draw.below(queries.len())],
        );
        let reply = grammar.reply(role, &values[role]);
        mask.extend(std::iter::repeat_n(0u8, prompt.len()));
        mask.extend(std::iter::repeat_n(1u8, reply.len()));
        tokens.extend(prompt);
        tokens.extend(reply);
    }
    let bytes =
        uor_r4_discrete::carrier_fresh::uort_bytes(&tokens, 4096).map_err(|e| e.to_string())?;
    let write = |name: &str, bytes: &[u8]| {
        std::fs::write(out.join(name), bytes).map_err(|e| format!("{name}: {e}"))
    };
    let sha = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    write("tokens.u16", &bytes)?;
    write("response_mask.u8", &mask)?;
    write(
        "panel.json",
        &serde_json::to_vec(&panel).map_err(|e| e.to_string())?,
    )?;
    println!(
        "{}",
        serde_json::json!({
            "panel_rows": panel.len(),
            "train_examples": examples,
            "train_tokens": tokens.len(),
            "train_eligible": mask.iter().filter(|&&bit| bit == 1).count(),
            "tokens_sha256": sha(&bytes),
            "mask_sha256": sha(&mask),
        })
    );
    Ok(())
}

/// One level of wording outside the grammar: statement openings and
/// questions a role (index 0 job, 1 home), as token ids.
#[derive(serde::Deserialize)]
struct M2Wording {
    statements: [Vec<Vec<u32>>; 2],
    queries: [Vec<Vec<u32>>; 2],
}

#[derive(serde::Deserialize)]
struct M2Rewording {
    levels: std::collections::BTreeMap<String, M2Wording>,
}

/// A formatted case taken apart again: the two statements as (role, value)
/// in prompt order, each with the index of its opening, and the asked role.
struct M2Stated {
    role: usize,
    value: Vec<u32>,
    opening: usize,
}

struct M2Parsed {
    stated: [M2Stated; 2],
    asked: usize,
    query: Vec<u32>,
}

impl M2Grammar {
    /// The pieces of a prompt [`M2Grammar::prompt`] wrote.
    fn parse(&self, prompt: &[u32]) -> Result<M2Parsed, String> {
        let mut rest = prompt
            .strip_prefix(&[self.bos])
            .ok_or("the prompt does not open with BOS")?;
        let mut close = self.assistant.clone();
        close.extend([self.eos, self.newline]);
        let mut stated = Vec::new();
        for _ in 0..2 {
            rest = rest
                .strip_prefix(self.user.as_slice())
                .ok_or("no user turn")?;
            let end = rest
                .windows(close.len())
                .position(|window| window == close.as_slice())
                .ok_or("a statement turn does not close")?;
            let statement = &rest[..end];
            rest = &rest[end + close.len()..];
            let found = (0..2).find_map(|role| {
                self.statements[role]
                    .iter()
                    .enumerate()
                    .find_map(|(index, opening)| {
                        let value = statement
                            .strip_prefix(opening.as_slice())?
                            .strip_suffix(&[self.period])?;
                        Some(M2Stated {
                            role,
                            value: value.to_vec(),
                            opening: index,
                        })
                    })
            });
            stated.push(found.ok_or("a statement is not in the grammar")?);
        }
        let query = rest
            .strip_prefix(self.user.as_slice())
            .and_then(|rest| rest.strip_suffix(self.assistant.as_slice()))
            .ok_or("no question turn")?;
        let asked = (0..2)
            .find(|&role| self.queries[role].iter().any(|held| held == query))
            .ok_or("the question is not in the grammar")?;
        let [first, second] = <[_; 2]>::try_from(stated).map_err(|_| "two statements expected")?;
        Ok(M2Parsed {
            stated: [first, second],
            asked,
            query: query.to_vec(),
        })
    }
}

/// conjunction-probe m2-reword GRAMMAR_JSON WORDING_IDS_JSON PANEL_JSON OUT_DIR
///
/// Writes the cases of a panel `m2-format` wrote again in wording the
/// grammar does not hold, values and references unchanged. For each level
/// of WORDING_IDS_JSON: `q-NAME.json` (the question reworded), `s-NAME.json`
/// (both statements reworded) and `qs-NAME.json` (both). Two controls in the
/// grammar's own wording, references unchanged: `swapped.json` (the two
/// statements carry each other's value, so a reader that reads the asked
/// role's statement gives the other value) and `untold.json` (the asked
/// role's statement is left out and the other one stands twice).
fn m2_reword(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::path::Path;

    if args.len() != 5 {
        return Err(
            "usage: conjunction-probe m2-reword GRAMMAR_JSON WORDING_IDS_JSON PANEL_JSON OUT_DIR"
                .into(),
        );
    }
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let grammar: M2Grammar = serde_json::from_slice(&read(&args[1])?).map_err(|e| e.to_string())?;
    let wording: M2Rewording =
        serde_json::from_slice(&read(&args[2])?).map_err(|e| e.to_string())?;
    let panel: Vec<serde_json::Value> =
        serde_json::from_slice(&read(&args[3])?).map_err(|e| e.to_string())?;
    let out = Path::new(&args[4]);
    for (name, level) in &wording.levels {
        for role in 0..2 {
            if level.statements[role].is_empty() || level.queries[role].is_empty() {
                return Err(format!("{name}: wording for both roles expected"));
            }
            let held = |new: &[Vec<u32>], old: &[Vec<u32>]| new.iter().any(|w| old.contains(w));
            if held(&level.statements[role], &grammar.statements[role])
                || held(&level.queries[role], &grammar.queries[role])
            {
                return Err(format!("{name}: a wording is in the grammar"));
            }
        }
    }
    std::fs::create_dir(out).map_err(|e| format!("{}: {e}", out.display()))?;

    let mut cases = Vec::new();
    for row in &panel {
        let prompt: Vec<u32> = serde_json::from_value(row["prompt"].clone())
            .map_err(|e| format!("{}: {e}", row["id"]))?;
        let parsed = grammar
            .parse(&prompt)
            .map_err(|e| format!("{}: {e}", row["id"]))?;
        cases.push(parsed);
    }
    let statement = |opening: &[u32], value: &[u32]| {
        let mut tokens = opening.to_vec();
        tokens.extend(value);
        tokens.push(grammar.period);
        tokens
    };
    let mut written = serde_json::Map::new();
    let mut write = |name: String, prompts: Vec<Vec<u32>>| -> Result<(), String> {
        let rows: Vec<serde_json::Value> = panel
            .iter()
            .zip(prompts)
            .map(|(row, prompt)| {
                serde_json::json!({"id": row["id"], "prompt": prompt, "reference": row["reference"]})
            })
            .collect();
        let bytes = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
        std::fs::write(out.join(&name), &bytes).map_err(|e| format!("{name}: {e}"))?;
        let sha = Sha256::digest(&bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>();
        written.insert(name, serde_json::json!(sha));
        Ok(())
    };
    // A case in the grammar's wording with other values under its statements.
    let told = |case: &M2Parsed, exchanged: bool| {
        let [first, second] = &case.stated;
        let values = if exchanged {
            [&second.value, &first.value]
        } else {
            [&first.value, &second.value]
        };
        grammar.prompt(
            [
                &statement(&grammar.statements[first.role][first.opening], values[0]),
                &statement(&grammar.statements[second.role][second.opening], values[1]),
            ],
            &case.query,
        )
    };
    write(
        "same.json".into(),
        cases.iter().map(|case| told(case, false)).collect(),
    )?;
    write(
        "swapped.json".into(),
        cases.iter().map(|case| told(case, true)).collect(),
    )?;
    write(
        "untold.json".into(),
        cases
            .iter()
            .map(|case| {
                let other = case
                    .stated
                    .iter()
                    .find(|stated| stated.role != case.asked)
                    .unwrap_or(&case.stated[0]);
                let turn = statement(&grammar.statements[other.role][other.opening], &other.value);
                grammar.prompt([&turn, &turn], &case.query)
            })
            .collect(),
    )?;
    for (name, level) in &wording.levels {
        for (arm, new_question, new_statements) in
            [("q", true, false), ("s", false, true), ("qs", true, true)]
        {
            let prompts = cases
                .iter()
                .enumerate()
                .map(|(index, case)| {
                    let turns: Vec<Vec<u32>> = case
                        .stated
                        .iter()
                        .map(
                            |M2Stated {
                                 role,
                                 value,
                                 opening,
                             }| {
                                let openings = if new_statements {
                                    &level.statements[*role]
                                } else {
                                    &grammar.statements[*role]
                                };
                                let at = if new_statements { index } else { *opening };
                                statement(&openings[at % openings.len()], value)
                            },
                        )
                        .collect();
                    let queries = &level.queries[case.asked];
                    let query = if new_question {
                        &queries[index % queries.len()]
                    } else {
                        &case.query
                    };
                    grammar.prompt([&turns[0], &turns[1]], query)
                })
                .collect();
            write(format!("{arm}-{name}.json"), prompts)?;
        }
    }
    println!(
        "{}",
        serde_json::json!({
            "rows": panel.len(),
            "rows_with_one_role_stated_twice": cases
                .iter()
                .filter(|case| case.stated.iter().all(|stated| stated.role == case.asked))
                .count(),
            "panels_sha256": written,
        })
    );
    Ok(())
}

/// conjunction-probe m2-stated GRAMMAR_JSON PANEL_JSON OUT_JSON
///
/// Writes a panel in the grammar's wording again, prompts unchanged, with
/// the reference each prompt states: the reply of the asked role with the
/// value of the asked role's statement (the later one where it stands
/// twice). Where no statement of the asked role stands, the reference is
/// the asked role's reply with the value of the later statement, the only
/// value such a prompt holds; it says what an echo gives and is right about
/// nothing. For the controls `m2-reword` writes with references unchanged
/// (`swapped.json`, `untold.json`).
fn m2_stated(args: &[String]) -> Result<(), String> {
    if args.len() != 4 {
        return Err("usage: conjunction-probe m2-stated GRAMMAR_JSON PANEL_JSON OUT_JSON".into());
    }
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let grammar: M2Grammar = serde_json::from_slice(&read(&args[1])?).map_err(|e| e.to_string())?;
    let panel: Vec<serde_json::Value> =
        serde_json::from_slice(&read(&args[2])?).map_err(|e| e.to_string())?;
    let mut rows = Vec::new();
    let mut stated_rows = 0u64;
    let mut twice = 0u64;
    let mut unchanged = 0u64;
    for row in &panel {
        let prompt: Vec<u32> = serde_json::from_value(row["prompt"].clone())
            .map_err(|e| format!("{}: {e}", row["id"]))?;
        let case = grammar
            .parse(&prompt)
            .map_err(|e| format!("{}: {e}", row["id"]))?;
        let of_the_asked = case
            .stated
            .iter()
            .filter(|stated| stated.role == case.asked)
            .count();
        stated_rows += u64::from(of_the_asked > 0);
        twice += u64::from(of_the_asked == 2);
        let value = case
            .stated
            .iter()
            .rev()
            .find(|stated| stated.role == case.asked)
            .unwrap_or(&case.stated[1]);
        let reference = serde_json::json!(grammar.reply(case.asked, &value.value));
        unchanged += u64::from(reference == row["reference"]);
        rows.push(serde_json::json!({"id": row["id"], "prompt": prompt, "reference": reference}));
    }
    let bytes = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
    if std::path::Path::new(&args[3]).exists() {
        return Err(format!("{}: exists", args[3]));
    }
    std::fs::write(&args[3], &bytes).map_err(|e| format!("{}: {e}", args[3]))?;
    println!(
        "{}",
        serde_json::json!({
            "rows": panel.len(),
            "rows_with_the_asked_role_stated": stated_rows,
            "rows_with_the_asked_role_stated_twice": twice,
            "references_unchanged": unchanged,
        })
    );
    Ok(())
}

/// conjunction-probe reader-route TOKENS_U16 MASK_U8 EOS LEAST REPORT_JSON PANEL_JSON OUT_PANEL_JSON
///
/// A host check of `conjunction::route` in front of a saved reader. The
/// turns TRAIN asked at least LEAST times are kept; every panel prompt whose
/// reply in REPORT_JSON (a `reader-replies` report of the same panel) takes
/// its first place from the ladder, so that no held row answered, has its
/// asked turn replaced by the nearest kept turn, unless two kept turns are as
/// near as each other. Prompts a row answered are written unchanged, as are
/// the references. The routed panel is then read
/// by `reader-replies` again.
fn reader_route(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use uor_r4_discrete::conjunction::{route::Routes, FORM_TOKENS};

    if args.len() != 8 {
        return Err(
            "usage: conjunction-probe reader-route TOKENS_U16 MASK_U8 EOS LEAST REPORT_JSON PANEL_JSON OUT_PANEL_JSON"
                .into(),
        );
    }
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let hex = |bytes: &[u8]| bytes.iter().map(|b| format!("{b:02x}")).collect::<String>();
    let number = |text: &String| text.parse::<u32>().map_err(|e| format!("{text}: {e}"));
    let tokens: Vec<u32> = uor_r4_discrete::w2_capacity::parse_uort_tokens(&read(&args[1])?)?
        .into_iter()
        .map(u32::from)
        .collect();
    let mask = read(&args[2])?;
    if mask.len() != tokens.len() {
        return Err("the mask and the stream differ in length".into());
    }
    let starts = (0..tokens.len()).filter(|&at| mask[at] != 0 && (at == 0 || mask[at - 1] == 0));
    let routes = Routes::count(
        &tokens,
        starts,
        number(&args[3])?,
        FORM_TOKENS,
        number(&args[4])?,
    );
    let report: serde_json::Value =
        serde_json::from_slice(&read(&args[5])?).map_err(|e| format!("{}: {e}", args[5]))?;
    let panel_bytes = read(&args[6])?;
    if report["panel_sha256"].as_str()
        != Some(hex(Sha256::digest(&panel_bytes).as_slice()).as_str())
    {
        return Err("the report is not of this panel".into());
    }
    let panel: Vec<serde_json::Value> =
        serde_json::from_slice(&panel_bytes).map_err(|e| format!("{}: {e}", args[6]))?;
    let trace = report["trace"]
        .as_array()
        .ok_or("the report has no trace")?;
    if trace.len() != panel.len() {
        return Err("the report's trace is not one line a panel row".into());
    }
    if std::path::Path::new(&args[7]).exists() {
        return Err(format!("{} already exists", args[7]));
    }

    let mut unanswered = 0u64;
    let mut routed = 0u64;
    let mut tied = 0u64;
    let mut distances = std::collections::BTreeMap::<u32, u64>::new();
    let mut rows = Vec::with_capacity(panel.len());
    // One line a row: the kept turn, the distance, the tied turns and the
    // next distance; null where the prompt was not routed.
    let mut each = Vec::with_capacity(panel.len());
    for (row, steps) in panel.iter().zip(trace) {
        let mut prompt: Vec<u32> = serde_json::from_value(row["prompt"].clone())
            .map_err(|e| format!("{}: {e}", row["id"]))?;
        let mut taken = serde_json::Value::Null;
        if steps[0].as_str() == Some("ladder") {
            unanswered += 1;
            if let Some((tokens, how)) = routes.route(&prompt) {
                taken = serde_json::json!([how.turn, how.distance, how.tied, how.next]);
                // Two kept turns as near as each other name no route.
                if how.tied > 1 {
                    tied += 1;
                } else {
                    routed += 1;
                    *distances.entry(how.distance).or_default() += 1;
                    prompt = tokens;
                }
            }
        }
        each.push(taken);
        rows.push(serde_json::json!({
            "id": row["id"],
            "prompt": prompt,
            "reference": row["reference"],
        }));
    }
    let out = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
    std::fs::write(&args[7], &out).map_err(|e| format!("{}: {e}", args[7]))?;
    println!(
        "{}",
        serde_json::json!({
            "kept_turns": routes.len(),
            "rows": panel.len(),
            "first_place_from_the_ladder": unanswered,
            "routed": routed,
            "left_on_a_tie": tied,
            "routed_by_distance": distances,
            "routes": each,
            "reader_sha256": report["reader_sha256"],
            "panel_sha256": report["panel_sha256"],
            "routed_panel_sha256": hex(Sha256::digest(&out).as_slice()),
        })
    );
    Ok(())
}

/// A pre-pass in front of a saved reader, for the told turns: every frame
/// the TRAIN stream's told turns hold often (a told turn is one whose EOS
/// stands outside the reply mask: it is answered with nothing) is counted
/// over the first `TURNS` of them, and each panel prompt is written with its
/// told turns read as their nearest frames. References are unchanged.
fn reader_told(args: &[String]) -> Result<(), String> {
    use uor_r4_discrete::conjunction::{route::Frames, FORM_GAP};

    if args.len() != 8 {
        return Err(
            "usage: conjunction-probe reader-told TOKENS_U16 MASK_U8 EOS LEAST TURNS PANEL_JSON OUT_PANEL_JSON"
                .into(),
        );
    }
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let number = |text: &String| text.parse::<u32>().map_err(|e| format!("{text}: {e}"));
    let tokens: Vec<u32> = uor_r4_discrete::w2_capacity::parse_uort_tokens(&read(&args[1])?)?
        .into_iter()
        .map(u32::from)
        .collect();
    let mask = read(&args[2])?;
    if mask.len() != tokens.len() {
        return Err("the mask and the stream differ in length".into());
    }
    let eos = number(&args[3])?;
    let ends: Vec<usize> = (1..tokens.len())
        .filter(|&at| tokens[at] == eos && mask[at] == 0 && tokens[at - 1] != eos)
        .take(number(&args[5])? as usize)
        .collect();
    let frames = Frames::count(
        &tokens,
        ends.iter().copied(),
        eos,
        64,
        FORM_GAP,
        number(&args[4])?,
    );
    let panel: Vec<serde_json::Value> =
        serde_json::from_slice(&read(&args[6])?).map_err(|e| format!("{}: {e}", args[6]))?;
    if std::path::Path::new(&args[7]).exists() {
        return Err(format!("{} already exists", args[7]));
    }
    let mut told_rows = 0u64;
    let mut told_turns = 0u64;
    let mut rows = Vec::with_capacity(panel.len());
    for row in &panel {
        let prompt: Vec<u32> = serde_json::from_value(row["prompt"].clone())
            .map_err(|e| format!("{}: {e}", row["id"]))?;
        let (prompt, told) = frames.route(&prompt);
        told_rows += u64::from(told > 0);
        told_turns += u64::from(told);
        rows.push(serde_json::json!({
            "id": row["id"],
            "prompt": prompt,
            "reference": row["reference"],
        }));
    }
    let out = serde_json::to_vec(&rows).map_err(|e| e.to_string())?;
    std::fs::write(&args[7], &out).map_err(|e| format!("{}: {e}", args[7]))?;
    println!(
        "{}",
        serde_json::json!({
            "told_turns_counted": ends.len(),
            "kept_frames": frames.len(),
            "rows": panel.len(),
            "rows_with_a_told_turn_read_as_a_frame": told_rows,
            "told_turns_read_as_a_frame": told_turns,
        })
    );
    Ok(())
}

/// A segment with only the fields the format reads.
/// An order-free TRAIN choice: `free` is one pass, `freeN` is N passes (N
/// from 1 to 64, written without a leading zero); `readfree` and
/// `readfreeN` are the same with the next-token and copy reads before
/// pointers on a tie.
fn free_update(choice: &str) -> Option<uor_r4_discrete::conjunction::free::Update> {
    use uor_r4_discrete::conjunction::free::Update;
    // `readfreeNemptyM`: the rows for an empty read counted M times (host).
    if let Some((passes, empty_passes)) = choice
        .strip_prefix("readfree")
        .and_then(|rest| rest.split_once("empty"))
    {
        let count = |text: &str| {
            text.parse::<usize>()
                .ok()
                .filter(|count| !text.starts_with('0') && (1..=64).contains(count))
        };
        return Some(Update::FreeEmptyAgain {
            passes: count(passes)?,
            empty_passes: count(empty_passes)?,
        });
    }
    let (count, reads_first) = match choice.strip_prefix("readfree") {
        Some(count) => (count, true),
        None => (choice.strip_prefix("free")?, false),
    };
    let passes = if count.is_empty() {
        1
    } else if count.starts_with('0') {
        return None;
    } else {
        count
            .parse::<usize>()
            .ok()
            .filter(|passes| (1..=64).contains(passes))?
    };
    Some(if reads_first {
        Update::FreeReadsFirst { passes }
    } else {
        Update::Free { passes }
    })
}

fn strip(segment: &serde_json::Value) -> serde_json::Value {
    match segment["kind"].as_str() {
        Some("Context") => {
            serde_json::json!({"kind": "Context", "token_ids": segment["token_ids"]})
        }
        _ => serde_json::json!({"kind": "Source", "relation": segment["relation"]}),
    }
}

/// `reader-save` trains the reader from a TRAIN stream and writes it as one
/// integer file; `reader-replies` answers a panel from such a file alone.
/// Neither needs a model, a driver config or the cuda feature.
fn reader(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::time::Instant;
    use uor_r4_discrete::conjunction::{self, saved::Reader};

    let sha = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let number = |text: &String| text.parse::<u32>().map_err(|e| format!("{text}: {e}"));
    let fresh = |path: &String| {
        if std::path::Path::new(path).exists() {
            return Err(format!("{path} already exists"));
        }
        Ok(())
    };
    let trunk_key = |path: &str| -> Result<conjunction::trunk_key::TrunkKey, String> {
        let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
        serde_json::from_slice::<conjunction::trunk_key::TrunkKey>(&bytes)
            .map_err(|e| format!("{path}: {e}"))?
            .checked()
            .map_err(|e| e.to_string())
    };
    if args[0] == "bind-census" {
        if args.len() != 2 {
            return Err("usage: conjunction-probe bind-census CODEBOOK_TABLE_JSON".into());
        }
        let bytes = read(&args[1])?;
        let file: serde_json::Value =
            serde_json::from_slice(&bytes).map_err(|e| format!("{}: {e}", args[1]))?;
        let size = |name: &str| {
            file["spec"][name]
                .as_u64()
                .ok_or(format!("the codebook table has no spec.{name}"))
        };
        let table: Vec<i32> = serde_json::from_value(file["table"].clone())
            .map_err(|e| format!("{} table: {e}", args[1]))?;
        let census = uor_r4_discrete::conjunction::bind::census(
            &table,
            size("vocabulary")? as usize,
            size("blocks")? as usize,
        )
        .map_err(|e| e.to_string())?;
        println!(
            "{}",
            serde_json::json!({ "codebook_sha256": sha(&bytes), "census": census })
        );
        return Ok(());
    }
    // `reader-form-rows` takes the arguments of `reader-replay` with `-` for
    // the panel: it trains the reader again and counts, by form, the rows
    // TRAIN leaves in memory against the rows the file keeps
    // (`Asked::form_census`). The trained bytes must be the file.
    let form_rows = args[0] == "reader-form-rows";
    let replay = args[0] == "reader-replay" || form_rows;
    if replay && args.len() != 18 && args.len() != 19 {
        return Err(
            "usage: conjunction-probe reader-replay TOKENS_U16 MASK_U8 READER_FILE VOCABULARY WINDOW LIMIT BOS EOS SLOTS ORDERS_CSV|- LADDER_LEAST CODEBOOK_TABLE_JSON|- latest|pair|octonion:CODEBOOK_TABLE_JSON open|- READS_CSV PANEL_JSON OUT_JSON [TRUNK_KEY_ARGUMENT] (the arguments of reader-save that wrote READER_FILE, then the panel; the trunk argument of reader-save last, for a reader keyed by a trunk)"
                .into(),
        );
    }
    if args[0] == "reader-save" || replay {
        if !replay && !(12..=17).contains(&args.len()) {
            return Err(
                "usage: conjunction-probe reader-save TOKENS_U16 MASK_U8 OUT_FILE VOCABULARY WINDOW LIMIT BOS EOS SLOTS ORDERS_CSV|- LADDER_LEAST [CODEBOOK_TABLE_JSON|- [latest|pair|octonion:CODEBOOK_TABLE_JSON [open|- [READS_CSV(precise,explain,tail,across,agree,stay,named,carry,carryheld,nextfirst,nextvalue,nexttoken; free|freeN|readfreeN|readfreeNemptyM for the order-free TRAIN of N passes) [TRUNK_KEY_JSON|-]]]]]"
                    .into(),
            );
        }
        fresh(&args[if replay { 17 } else { 3 }])?;
        let stream = read(&args[1])?;
        let mask = read(&args[2])?;
        let tokens: Vec<u32> = uor_r4_discrete::w2_capacity::parse_uort_tokens(&stream)?
            .into_iter()
            .map(u32::from)
            .collect();
        if mask.len() != tokens.len() || mask.iter().any(|&bit| bit > 1) {
            return Err("the mask must hold one 0 or 1 for each token".into());
        }
        let eligible: Vec<usize> = (0..mask.len()).filter(|&place| mask[place] == 1).collect();
        let orders: Vec<usize> = if args[10] == "-" {
            Vec::new()
        } else {
            args[10]
                .split(',')
                .map(|text| text.parse::<usize>().map_err(|e| format!("{text}: {e}")))
                .collect::<Result<_, _>>()?
        };
        // Class codes: each token's writer cell in an address-cells table.
        let mut codebook_sha256 = None;
        use uor_r4_discrete::conjunction::{bind::BindTable, StandBy};
        let (by, bind) = match args.get(13).map(String::as_str) {
            None | Some("latest") => (StandBy::Latest, BindTable::default()),
            Some("pair") => (StandBy::Pair, BindTable::default()),
            Some(other) => {
                let path = other
                    .strip_prefix("octonion:")
                    .ok_or(format!("unknown stand choice {other}"))?
                    .to_string();
                let file: serde_json::Value =
                    serde_json::from_slice(&read(&path)?).map_err(|e| format!("{path}: {e}"))?;
                let blocks = file["spec"]["blocks"]
                    .as_u64()
                    .ok_or("the codebook table has no spec.blocks")?;
                let table: Vec<i32> = serde_json::from_value(file["table"].clone())
                    .map_err(|e| format!("{path} table: {e}"))?;
                let bind =
                    BindTable::from_codebook(&table, number(&args[4])? as usize, blocks as usize)
                        .map_err(|e| e.to_string())?;
                (StandBy::Octonion, bind)
            }
        };
        let stand = format!("{by:?}");
        let open = match args.get(14).map(String::as_str) {
            None => false,
            Some("-") => false,
            Some("open") => true,
            Some(other) => return Err(format!("unknown form choice {other}")),
        };
        let codes: Vec<u16> = match args.get(12).filter(|path| path.as_str() != "-") {
            None => Vec::new(),
            Some(path) => {
                let bytes = read(path)?;
                codebook_sha256 = Some(sha(&bytes));
                let file: serde_json::Value =
                    serde_json::from_slice(&bytes).map_err(|e| format!("{path}: {e}"))?;
                let blocks = file["spec"]["blocks"]
                    .as_u64()
                    .ok_or("the codebook table has no spec.blocks")?;
                let table: Vec<i32> = serde_json::from_value(file["table"].clone())
                    .map_err(|e| format!("{path} table: {e}"))?;
                uor_r4_discrete::address_cells::cell_codes(
                    &table,
                    number(&args[4])? as usize,
                    blocks as usize,
                )
                .map_err(|e| e.to_string())?
            }
        };
        let mut reads = uor_r4_discrete::conjunction::Reads::default();
        // A TRAIN choice, not saved: the order-free count and its passes.
        let mut update = conjunction::free::Update::InOrder;
        // A TRAIN choice, not saved: how far the pointers written may reach
        // (`back16` and `ahead4` are the reader's own).
        // Third, `beside` (1) or `besidefirst` (2): a row also gains its
        // pointers where a next or copy slot answered.
        // Fourth and fifth, `replyN` or `replyfirstN` (N 1 to 8): a pointer
        // may also anchor on the reply's own last N ids, tried after or
        // before the tokens of the question. Such a reader is read on the
        // host only.
        let mut reach = [0usize; 5];
        for choice in args.get(15).map(String::as_str).unwrap_or("").split(',') {
            if let Some(count) = choice.strip_prefix("reply") {
                let (first, count) = match count.strip_prefix("first") {
                    Some(count) => (1, count),
                    None => (0, count),
                };
                reach[3] = number(&count.to_string())? as usize;
                reach[4] = first;
                continue;
            }
            if choice == "beside" || choice == "besidefirst" {
                reach[2] = if choice == "beside" { 1 } else { 2 };
                continue;
            }
            if let Some(back) = choice.strip_prefix("back") {
                reach[0] = number(&back.to_string())? as usize;
                continue;
            }
            if let Some(ahead) = choice.strip_prefix("ahead") {
                reach[1] = number(&ahead.to_string())? as usize;
                continue;
            }
            match choice {
                "" => {}
                "precise" => reads.precise = true,
                "explain" => reads.explain = true,
                "tail" => reads.tail_row = true,
                "across" => reads.across = true,
                "agree" => reads.agree = true,
                "stay" => reads.stay = true,
                "named" => reads.named = true,
                "carry" => reads.carry = true,
                "carryheld" => reads.carry_held = true,
                "nextfirst" => reads.next_first = true,
                "nextvalue" => {
                    reads.next_first = true;
                    reads.next_keeps_end = true;
                }
                "nexttoken" => {
                    reads.next_first = true;
                    reads.next_keeps_end = true;
                    reads.next_keeps_token = true;
                }
                other => match free_update(other) {
                    Some(free) => update = free,
                    None => return Err(format!("unknown read choice {other}")),
                },
            }
        }
        // The trunk tables the question forms are keyed by, from
        // `question-reader-d11 trunk-key`.
        let mut rest = None;
        let mut rest_keys = conjunction::KEYS_ALL;
        let trunk_at = if replay { 18 } else { 16 };
        let mut trunk_file: Option<String> = None;
        let trunk = match args.get(trunk_at).filter(|path| path.as_str() != "-") {
            None => None,
            // `path:` or `address:` before the file keys a form a kept
            // token at a time; the bare file keys it by the last frame.
            Some(path) => {
                use conjunction::trunk_key::Keyed;
                // `frame+frame:` or `address+address:` reads the reply so
                // far, the tail and a pointer's word from the trunk as well.
                // `/h`, `/t`, `/w` or several of the letters after it read only
                // the reply so far, the tail or the pointer's word so.
                // `a` reads the tail from the trunk address of its token.
                let split = path
                    .split_once(':')
                    .map(|(head, file)| match head.split_once('/') {
                        Some((arm, letters)) => (arm, Some(letters), file),
                        None => (head, None, file),
                    });
                if let Some((_, Some(letters), _)) = split {
                    rest_keys = key_letters(letters)?;
                }
                let (by, path) = match split.map(|(arm, _, file)| (arm, file)) {
                    Some(("path", file)) => (Keyed::Path, file),
                    Some(("address", file)) => (Keyed::Address, file),
                    Some(("frame+frame", file)) => {
                        rest = Some(Keyed::Frame);
                        (Keyed::Frame, file)
                    }
                    Some(("address+address", file)) => {
                        rest = Some(Keyed::Address);
                        (Keyed::Address, file)
                    }
                    _ => (Keyed::Frame, path.as_str()),
                };
                trunk_file = Some(path.to_string());
                Some(trunk_key(path)?.keyed(by).map_err(|e| e.to_string())?)
            }
        };
        let trunk_sha256 = trunk.as_ref().map(|key| {
            key.sha256()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>()
        });
        let started = Instant::now();
        let (reader, trained) = Reader::train_reach(
            &tokens,
            &eligible,
            number(&args[4])?,
            number(&args[5])? as usize,
            number(&args[7])?,
            number(&args[8])?,
            number(&args[9])? as usize,
            &orders,
            number(&args[6])? as usize,
            &codes,
            by,
            bind,
            open,
            reads,
            update,
            trunk.clone(),
            rest,
            rest_keys,
            reach,
        )
        .map_err(|e| e.to_string())?;
        let train_ms = started.elapsed().as_millis() as u64;
        let started = Instant::now();
        let (bytes, saved) = reader.to_bytes(number(&args[11])?);
        // The file must read back to the same bytes before it is kept.
        let loaded = Reader::from_bytes_beside(&bytes, trunk).map_err(|e| e.to_string())?;
        let (again, resaved) = loaded.to_bytes(1);
        if again != bytes || resaved != saved {
            return Err("the saved reader does not read back to its own bytes".into());
        }
        if replay {
            // The reader TRAIN leaves in memory must be the file, byte for
            // byte; the served reader is read from the file alone.
            let file = read(&args[3])?;
            if form_rows {
                if bytes != file {
                    return Err("the reader trained again is not the file".into());
                }
                let census = reader.asked.form_census(&tokens, &eligible, &[]);
                let report = serde_json::json!({
                    "schema": "uor-r4.discrete-reader-form-rows/1",
                    "tokens_sha256": sha(&stream),
                    "mask_sha256": sha(&mask),
                    "reader_sha256": sha(&file),
                    "trained_bytes_are_the_file": true,
                    "trained": trained,
                    "saved": saved,
                    "census_of_the_reader_in_memory": census,
                });
                std::fs::write(&args[17], report.to_string())
                    .map_err(|e| format!("{}: {e}", args[17]))?;
                println!("{report}");
                return Ok(());
            }
            // A reader keyed by a trunk is served beside the trunk tables as
            // `reader-replies` reads them, with no word of how TRAIN keyed
            // it: the file names that. Without the tables it must be refused.
            let served = match &trunk_file {
                None => Reader::from_bytes(&file),
                Some(path) => Reader::from_bytes_beside(&file, Some(trunk_key(path)?)),
            }
            .map_err(|e| e.to_string())?;
            let refused_alone = trunk_file
                .as_ref()
                .map(|_| Reader::from_bytes(&file).is_err());
            let panel_bytes = read(&args[16])?;
            let panel: Vec<conjunction::PanelRow> =
                serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
            let found = uor_r4_discrete::conjunction::saved::replay(
                &reader,
                &served,
                panel.iter().map(|row| row.prompt.as_slice()),
                number(&args[6])? as usize,
            );
            let report = serde_json::json!({
                "schema": "uor-r4.discrete-reader-replay/1",
                "tokens_sha256": sha(&stream),
                "mask_sha256": sha(&mask),
                "panel_sha256": sha(&panel_bytes),
                "reader_sha256": sha(&file),
                "trained_bytes_sha256": sha(&bytes),
                "trained_bytes_are_the_file": bytes == file,
                "trunk_key_sha256": trunk_sha256,
                "other_keys_read_from": rest,
                "other_keys_marks": rest.map(|_| rest_keys),
                "file_refused_without_the_trunk": refused_alone,
                "target": format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
                "replay": found,
            });
            std::fs::write(&args[17], report.to_string())
                .map_err(|e| format!("{}: {e}", args[17]))?;
            println!("{report}");
            return Ok(());
        }
        std::fs::write(&args[3], &bytes).map_err(|e| format!("{}: {e}", args[3]))?;
        println!(
            "{}",
            serde_json::json!({
                "tokens_sha256": sha(&stream),
                "mask_sha256": sha(&mask),
                "codebook_sha256": codebook_sha256,
                "trunk_key_sha256": trunk_sha256,
                "other_keys_read_from": rest,
                "other_keys_marks": rest.map(|_| rest_keys),
                "class_codes": codes.iter().collect::<std::collections::BTreeSet<_>>().len(),
                "stand": stand,
                "open_forms": open,
                "reads": reads,
                "pointer_reach_back_ahead": reader.asked.reach(),
                "pointers_beside_a_read": reach[2],
                "pointer_reply_anchors": reach[3],
                "pointer_reply_anchors_first": reach[4] != 0,
                "update": update,
                "trained": trained,
                "saved": saved,
                "reader_sha256": sha(&bytes),
                "train_ms": train_ms,
                "save_ms": started.elapsed().as_millis() as u64,
            })
        );
        return Ok(());
    }
    let sharper = args.get(5).map(String::as_str) == Some("sharper");
    let rows = args.get(5).map(String::as_str) == Some("rows");
    // `routed`: an asked turn no held row answers is read as the nearest
    // turn TRAIN asked often (`conjunction::route`).
    let routed = args.get(5).map(String::as_str) == Some("routed");
    let beside = match args.get(5).and_then(|text| text.strip_prefix("trunk:")) {
        None => None,
        Some(path) => Some(trunk_key(path)?),
    };
    // `kin:KIN_FILE` after `routed`: the kin table read in beside the reader
    // (`conjunction::kin`, written by `kin-probe build`).
    let kin_path = args.get(6).and_then(|text| text.strip_prefix("kin:"));
    // `told:TOLD_FILE` after the kin table: the told table read in beside
    // the reader (`conjunction::told`, written by `kin-probe told`).
    let told_path = args.get(7).and_then(|text| text.strip_prefix("told:"));
    if args.len() != 5
        && !(args.len() == 6 && (sharper || rows || routed || beside.is_some()))
        && !(args.len() == 7 && routed && kin_path.is_some())
        && !(args.len() == 8 && routed && kin_path.is_some() && told_path.is_some())
    {
        return Err(
            "usage: conjunction-probe reader-replies READER_FILE PANEL_JSON OUT_JSON LIMIT [sharper|rows|routed [kin:KIN_FILE [told:TOLD_FILE]]|trunk:TRUNK_KEY_JSON]"
                .into(),
        );
    }
    fresh(&args[3])?;
    let bytes = read(&args[1])?;
    let panel_bytes = read(&args[2])?;
    let limit = number(&args[4])? as usize;
    let started = Instant::now();
    let mut reader = Reader::from_bytes_beside(&bytes, beside).map_err(|e| e.to_string())?;
    reader.asked.read_sharper_classes(sharper);
    reader.asked.trace_rows(rows);
    let kin_read = match kin_path {
        None => None,
        Some(path) => {
            let file = read(&path.to_string())?;
            let kin = conjunction::kin::Kin::from_bytes(&file)?;
            let grams = kin.len();
            reader.asked.read_kin(kin);
            Some((sha(&file), grams))
        }
    };
    let told_read = match told_path {
        None => None,
        Some(path) => {
            let file = read(&path.to_string())?;
            reader
                .asked
                .read_told(conjunction::told::Told::from_bytes(&file)?);
            Some(sha(&file))
        }
    };
    let load_ms = started.elapsed().as_millis() as u64;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    if panel
        .iter()
        .flat_map(|row| row.prompt.iter())
        .any(|&id| id >= reader.vocabulary)
    {
        return Err("a panel id is past the vocabulary".into());
    }
    let started = Instant::now();
    let (count, replies) = conjunction::count_replies_by(&panel, reader.asked.eos(), &|prompt| {
        if routed {
            let (reply, _, _) = reader.reply_routed(prompt, limit);
            reply
        } else {
            reader.reply(prompt, limit)
        }
    });
    let reply_us = (started.elapsed().as_micros() as u64).max(1);
    // Kept turns read to place them while the replies were read.
    let placement_reads = reader.asked.placement_reads();
    let ids: usize = replies.iter().map(Vec::len).sum();
    // Where class forms could matter: prompts with no token form, with any
    // class form, and with a class form of a shorter gap than the token form.
    let mut no_token_form = 0u64;
    let mut no_token_form_turns: Vec<usize> = Vec::new();
    let mut any_class_form = 0u64;
    let mut class_sharper = 0u64;
    let mut class_sharper_exact = 0u64;
    for (row, reply) in panel.iter().zip(&replies) {
        let (turn, [tokens, classes]) = reader.asked.sharpest(&row.prompt);
        if tokens.is_none() {
            no_token_form += 1;
            no_token_form_turns.push(turn);
        }
        any_class_form += u64::from(classes.is_some());
        if let (Some(tokens), Some(classes)) = (tokens, classes) {
            if classes < tokens {
                class_sharper += 1;
                class_sharper_exact += u64::from(reply == &row.reference);
            }
        }
    }
    no_token_form_turns.sort_unstable();
    // Replies read under class forms alone, and how many of those are exact.
    let mut class_read = 0u64;
    let mut class_read_exact = 0u64;
    let mut open_read = 0u64;
    let mut open_read_exact = 0u64;
    for (row, reply) in panel.iter().zip(&replies) {
        if reader.asked.reads_classes(&row.prompt) {
            class_read += 1;
            class_read_exact += u64::from(reply == &row.reference);
        }
        if reader.asked.reads_open(&row.prompt) {
            open_read += 1;
            open_read_exact += u64::from(reply == &row.reference);
        }
    }
    let summary = serde_json::json!({
        "schema": "uor-r4.discrete-reader-replies/1",
        "reader_sha256": sha(&bytes),
        "reader_bytes": bytes.len(),
        "panel_sha256": sha(&panel_bytes),
        "reply_limit": limit,
        "sharper_class_read": sharper,
        "count": count,
        "no_token_form": no_token_form,
        "no_token_form_turn_lengths": no_token_form_turns,
        "any_class_form": any_class_form,
        "class_sharper": class_sharper,
        "class_sharper_exact": class_sharper_exact,
        "class_read": class_read,
        "class_read_exact": class_read_exact,
        "open_read": open_read,
        "open_read_exact": open_read_exact,
        "load_ms": load_ms,
        "reply_us": reply_us,
        "placement_reads": placement_reads,
        "reply_ids": ids,
        "ids_per_second": ids as u64 * 1_000_000 / reply_us,
    });
    let mut report = summary.clone();
    report["replies"] = serde_json::json!(replies);
    let traces: Vec<Vec<String>> = panel
        .iter()
        .map(|row| {
            if routed {
                let (_, trace, _) = reader.reply_routed(&row.prompt, limit);
                trace
            } else {
                let (_, trace) = reader.reply_traced(&row.prompt, limit);
                trace
            }
        })
        .collect();
    // A reply that is the end token alone says nothing, whether the reader
    // marked it or a form closed it at once: both are counted as left
    // unread, and the second kind is counted beside.
    let end = [reader.asked.eos()];
    let marked = |trace: &Vec<String>| trace.first().is_some_and(|named| named == "unread");
    report["replies_left_unread"] = serde_json::json!(traces
        .iter()
        .zip(&replies)
        .filter(|(trace, reply)| marked(trace) || reply.as_slice() == end)
        .count());
    report["replies_empty_not_marked_unread"] = serde_json::json!(traces
        .iter()
        .zip(&replies)
        .filter(|(trace, reply)| !marked(trace) && reply.as_slice() == end)
        .count());
    report["trace"] = serde_json::json!(traces);
    if routed {
        // One line a row: the kept turn, the distance, the tied turns and
        // the next distance; null where the prompt was read as given.
        // The told turns are read as their nearest frames first, as the
        // routed read takes them; `told` counts them a row.
        let mut told = Vec::with_capacity(panel.len());
        let mut bound = Vec::with_capacity(panel.len());
        let routes: Vec<serde_json::Value> = panel
            .iter()
            .map(|row| {
                let (prompt, frames, turns) =
                    reader.asked.told_read(&reader.ladder, &row.prompt, limit);
                told.push(frames);
                bound.push(turns);
                match reader.asked.routed(&reader.ladder, &prompt, limit) {
                    Some((_, how)) => {
                        serde_json::json!([how.turn, how.distance, how.tied, how.next])
                    }
                    None => serde_json::Value::Null,
                }
            })
            .collect();
        report["kept_frames"] = serde_json::json!(reader.asked.frames().len());
        report["frames"] = serde_json::json!(reader.asked.frames().each().collect::<Vec<_>>());
        report["wording_alone"] = serde_json::json!(reader.asked.frames().wording());
        report["told_rows"] = serde_json::json!(told.iter().filter(|&&count| count > 0).count());
        report["told"] = serde_json::json!(told);
        report["bound"] = serde_json::json!(bound);
        report["bindings"] =
            serde_json::json!(reader.asked.bindings(&reader.ladder, limit).as_ref());
        report["kept_turns"] = serde_json::json!(reader.asked.routes().len());
        // The kept turns in table order, and each row's asked turn's
        // distance to every one of them.
        let kept = reader.asked.routes();
        report["turns"] =
            serde_json::json!((0..kept.len()).map(|at| kept.turn(at)).collect::<Vec<_>>());
        // Each row's told turns' names and where every kept turn is placed.
        report["placed"] = serde_json::json!(panel
            .iter()
            .map(|row| {
                let (prompt, _, _) = reader.asked.told_read(&reader.ladder, &row.prompt, limit);
                let first = kept.turn_start(&prompt, prompt.len());
                reader.asked.placed(&reader.ladder, &prompt[..first], limit)
            })
            .collect::<Vec<_>>());
        // The kept placements against the same reads made afresh: the rows
        // where the two differ, and how many placements were kept.
        report["placed_differs"] = serde_json::json!(panel
            .iter()
            .filter(|row| {
                let (prompt, _, _) = reader.asked.told_read(&reader.ladder, &row.prompt, limit);
                let told = &prompt[..kept.turn_start(&prompt, prompt.len())];
                let (_, placed) = reader.asked.placed(&reader.ladder, told, limit);
                placed != reader.asked.placed_read(&reader.ladder, told, limit)
            })
            .count());
        report["placements_kept"] = serde_json::json!(reader.asked.placements_kept());
        // The same reads made a batch at a time (`conjunction::batch`): the
        // rows whose reply or route is another, and the prompts the batch
        // read to place the kept turns and read again routed.
        let prompts: Vec<&[u32]> = panel.iter().map(|row| row.prompt.as_slice()).collect();
        let batch =
            conjunction::batch::host(&reader, &prompts, limit).map_err(|e| e.to_string())?;
        report["batch_differs"] = serde_json::json!(prompts
            .iter()
            .enumerate()
            .filter(|&(index, prompt)| {
                let (reply, _, way) = reader.reply_routed(prompt, limit);
                reply != batch.replies[index] || way != batch.ways[index]
            })
            .count());
        report["batch_placing"] = serde_json::json!(batch.placing);
        report["batch_routed"] = serde_json::json!(batch.routed);
        report["batch_looked_up"] = serde_json::json!(batch.looked_up);
        report["apart"] = serde_json::json!(panel
            .iter()
            .map(|row| {
                let (prompt, _, _) = reader.asked.told_read(&reader.ladder, &row.prompt, limit);
                let first = kept.turn_start(&prompt, prompt.len());
                kept.apart(&prompt[first..])
            })
            .collect::<Vec<_>>());
        // What each row's route is asked with ([`route::With`]): the words
        // told with each told turn, the words of statements not told here,
        // and the words the asked turn's grams are kin to.
        let reads = reader.asked.binding_reads(&reader.ladder, limit);
        report["with"] = serde_json::json!(panel
            .iter()
            .map(|row| {
                let (prompt, _, _) = reader.asked.told_read(&reader.ladder, &row.prompt, limit);
                let first = kept.turn_start(&prompt, prompt.len());
                let with = reader
                    .asked
                    .told_with_kin(&prompt[..first], &reads, &prompt[first..]);
                serde_json::json!([with.each, with.elsewhere, with.kin])
            })
            .collect::<Vec<_>>());
        report["routed"] =
            serde_json::json!(routes.iter().filter(|route| !route.is_null()).count());
        report["routes"] = serde_json::json!(routes);
    }
    if let Some((sha, grams)) = &kin_read {
        report["kin_sha256"] = serde_json::json!(sha);
        report["kin_grams"] = serde_json::json!(grams);
    }
    if let Some(sha) = &told_read {
        // Told turns the table read: those read with it beyond the frames'.
        let by_table: Vec<u32> = panel
            .iter()
            .map(|row| {
                let (_, with) = reader.asked.route_told(&row.prompt);
                let (_, frames) = reader.asked.frames().route(&row.prompt);
                with.saturating_sub(frames)
            })
            .collect();
        report["told_sha256"] = serde_json::json!(sha);
        report["told_table_turns"] = serde_json::json!(by_table.iter().sum::<u32>());
        report["told_table_rows"] =
            serde_json::json!(by_table.iter().filter(|&&turns| turns > 0).count());
    }
    std::fs::write(
        &args[3],
        serde_json::to_vec(&report).map_err(|e| e.to_string())?,
    )
    .map_err(|e| format!("{}: {e}", args[3]))?;
    println!("{summary}");
    Ok(())
}

/// `ends-trace BASE_READER BASE_TRUNK|- OTHER_READER OTHER_TRUNK|- PANEL_JSON
/// LIMIT OUT_JSON`: a trace on the host, no count of it is a result of the
/// panel. Two readers of one stream answer every panel prompt, and the trace
/// says what each read where OTHER's reply leaves BASE's.
///
/// `held`: the whole reader. At the first place the two replies differ, each
/// reader's step (the kind of row, its tail, the token ahead of the copy, the
/// slot, the token), the ids that share OTHER's tail code with the token
/// ahead, BASE's rows under the same form and reply so far whose tail is one
/// of those ids, and OTHER's row.
///
/// `ladder`: the pair rows and the copy read alone ([`Ladder::reply`]). Every
/// step of OTHER's ladder is read by BASE's ladder on the same window; at the
/// first place the two ladders' replies differ and at the place OTHER's reply
/// ends, what each ladder read.
fn ends_trace(args: &[String]) -> Result<(), String> {
    use std::collections::{BTreeMap, HashMap};
    use uor_r4_discrete::conjunction::{self, saved::Reader, Ladder, Stepped, NO_WORD, STEP_WORDS};

    if args.len() != 8 {
        return Err(
            "usage: conjunction-probe ends-trace BASE_READER BASE_TRUNK|- OTHER_READER OTHER_TRUNK|- PANEL_JSON LIMIT OUT_JSON"
                .into(),
        );
    }
    if std::path::Path::new(&args[7]).exists() {
        return Err(format!("{} already exists", args[7]));
    }
    let load = |file: &String, key: &String| -> Result<Reader, String> {
        let bytes = std::fs::read(file).map_err(|e| format!("{file}: {e}"))?;
        let trunk = match key.as_str() {
            "-" => None,
            path => {
                let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
                let trunk = serde_json::from_slice::<conjunction::trunk_key::TrunkKey>(&bytes)
                    .map_err(|e| format!("{path}: {e}"))?
                    .checked()
                    .map_err(|e| e.to_string())?;
                Some(trunk)
            }
        };
        Reader::from_bytes_beside(&bytes, trunk).map_err(|e| format!("{file}: {e}"))
    };
    let base = load(&args[1], &args[2])?;
    let other = load(&args[3], &args[4])?;
    let panel_bytes = std::fs::read(&args[5]).map_err(|e| format!("{}: {e}", args[5]))?;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let limit: usize = args[6].parse().map_err(|e| format!("LIMIT: {e}"))?;
    let (eos, bos, context) = (other.asked.eos(), other.asked.bos(), other.asked.context());
    if (base.asked.eos(), base.asked.bos(), base.asked.context()) != (eos, bos, context)
        || base.vocabulary != other.vocabulary
    {
        return Err("the two readers are not of one stream".into());
    }
    let vocabulary = other.vocabulary;
    let tally = |map: &mut BTreeMap<String, u64>, key: String| {
        *map.entry(key).or_insert(0) += 1;
    };
    let spread = |sizes: &mut Vec<usize>| {
        sizes.sort_unstable();
        serde_json::json!({
            "least": sizes.first(),
            "middle": sizes.get(sizes.len() / 2),
            "most": sizes.last(),
        })
    };

    // The whole reader: the first place the replies differ.
    const WORDS: usize = STEP_WORDS + 13;
    let kind_of = |kind: u32| match kind {
        0 => "own_row",
        1 => "shared_row",
        2 => "ladder",
        _ => "no_form",
    };
    let base_forms = base.asked.forms_by_id();
    let other_forms = other.asked.forms_by_id();
    let ids_of = |forms: &HashMap<u32, [u32; 14]>| -> HashMap<[u32; 14], u32> {
        forms.iter().map(|(&id, &words)| (words, id)).collect()
    };
    let (base_ids, other_ids) = (ids_of(&base_forms), ids_of(&other_forms));
    let step_json = |step: Option<&[u32]>| match step {
        None => serde_json::Value::Null,
        Some(step) => serde_json::json!({
            "kind": kind_of(step[0]),
            "tail": step[18],
            "ahead": step[28],
            "slot": &step[29..34],
            "token": step[35],
        }),
    };
    let top_names = |row: &conjunction::TailRow| {
        let mut best: Option<&conjunction::TailSlot> = None;
        for slot in &row.slots {
            if best.is_none_or(|held| slot.right > held.right) {
                best = Some(slot);
            }
        }
        best.map(|slot| slot.names.clone())
    };
    let end_slot = format!("Token({eos})");
    let mut held_differ = Vec::new();
    let mut held_kinds: BTreeMap<String, u64> = BTreeMap::new();
    let mut held_ahead: BTreeMap<u32, u64> = BTreeMap::new();
    let mut held_sizes: Vec<usize> = Vec::new();
    let mut held_counts = [0u64; 6];
    for (index, row) in panel.iter().enumerate() {
        let (base_reply, base_words, _) = base.replay_words(&base_forms, &row.prompt, limit);
        let (other_reply, other_words, _) = other.replay_words(&other_forms, &row.prompt, limit);
        if base_reply == other_reply {
            continue;
        }
        let at = base_reply
            .iter()
            .zip(&other_reply)
            .take_while(|(a, b)| a == b)
            .count();
        let base_step = base_words.chunks_exact(WORDS).nth(at);
        let other_step = other_words.chunks_exact(WORDS).nth(at);
        let kinds = format!(
            "{} > {}",
            base_step.map_or("no_step", |step| kind_of(step[0])),
            other_step.map_or("no_step", |step| kind_of(step[0])),
        );
        tally(&mut held_kinds, kinds);
        let mut entry = serde_json::json!({
            "prompt": index,
            "step": at,
            "reference_token": row.reference.get(at),
            "base_reply_is_the_reference": base_reply == row.reference,
            "base": step_json(base_step),
            "other": step_json(other_step),
        });
        held_counts[0] += 1;
        held_counts[1] += u64::from(other_reply.get(at) == Some(&eos));
        if let Some(step) = other_step {
            let word = |parts: &[u32]| {
                parts
                    .iter()
                    .fold(0u128, |word, &part| (word << 32) | u128::from(part))
            };
            let history = [word(&step[19..23]), word(&step[23..27])];
            let mut form = [0u32; 14];
            form.copy_from_slice(&step[2..16]);
            let ahead = step[28];
            entry["same_reply_so_far_address"] =
                serde_json::json!(base_step.is_some_and(|base| base[19..27] == step[19..27]));
            let other_row = other_ids.get(&form).and_then(|&id| {
                other
                    .asked
                    .rows_by_tail(id, history)
                    .into_iter()
                    .find(|row| row.tail == step[18])
            });
            entry["other_row"] = serde_json::json!(other_row);
            if ahead != NO_WORD && ahead < vocabulary {
                let code = other.asked.tail_code(ahead);
                let class: Vec<u32> = (0..vocabulary)
                    .filter(|&id| other.asked.tail_code(id) == code)
                    .collect();
                let rows = base_ids
                    .get(&form)
                    .map(|&id| base.asked.rows_by_tail(id, history))
                    .unwrap_or_default();
                let of_ahead = rows.iter().any(|row| row.tail == ahead);
                let in_class: Vec<&conjunction::TailRow> = rows
                    .iter()
                    .filter(|row| row.tail < vocabulary && class.contains(&row.tail))
                    .collect();
                let ends: Vec<u32> = in_class
                    .iter()
                    .filter(|row| top_names(row).as_deref() == Some(end_slot.as_str()))
                    .map(|row| row.tail)
                    .collect();
                *held_ahead.entry(ahead).or_insert(0) += 1;
                held_sizes.push(class.len());
                held_counts[2] += u64::from(of_ahead);
                held_counts[3] += u64::from(!ends.is_empty());
                held_counts[4] += u64::from(ends.iter().any(|&tail| tail != ahead));
                held_counts[5] += u64::from(base_ids.contains_key(&form));
                entry["ahead"] = serde_json::json!(ahead);
                entry["ahead_tail_code_in_other"] = serde_json::json!(code);
                entry["ids_sharing_that_code"] = serde_json::json!(class.len());
                entry["first_ids_sharing_that_code"] =
                    serde_json::json!(class.iter().take(48).collect::<Vec<_>>());
                entry["base_has_a_row_whose_tail_is_the_token_ahead"] = serde_json::json!(of_ahead);
                entry["base_rows_whose_tail_shares_the_code"] = serde_json::json!(in_class);
                entry["base_tails_sharing_the_code_whose_best_slot_is_the_end"] =
                    serde_json::json!(ends);
            }
        }
        held_differ.push(entry);
    }
    let held = serde_json::json!({
        "prompts_replies_differ": held_counts[0],
        "other_token_there_is_the_end": held_counts[1],
        "kinds_base_then_other": held_kinds,
        "tokens_ahead_and_prompts": held_ahead,
        "ids_sharing_the_tail_code_of_the_token_ahead": spread(&mut held_sizes),
        "base_holds_the_form": held_counts[5],
        "base_has_a_row_whose_tail_is_the_token_ahead": held_counts[2],
        "base_has_a_row_of_the_code_whose_best_slot_is_the_end": held_counts[3],
        "that_row_is_of_another_id_than_the_token_ahead": held_counts[4],
    });

    // The ladder alone.
    let by = |step: &Stepped| match (step.output, step.copy, step.next) {
        (None, None, _) => "nothing",
        (None, Some(_), _) => "copy_with_no_row",
        (Some(output), Some(copy), Some(next)) if copy != output && next == copy => {
            "copy_trusted_over_the_row"
        }
        (Some(output), Some(copy), _) if copy != output => "row_over_the_copy",
        (Some(_), Some(_), _) => "row_and_copy_agree",
        (Some(_), None, _) => "row_with_no_copy",
    };
    let walk = |ladder: &Ladder, prompt: &[u32]| {
        let mut tokens = prompt.to_vec();
        let mut steps: Vec<Stepped> = Vec::new();
        while tokens.len() - prompt.len() < limit {
            let seen = conjunction::window_at(&tokens, tokens.len(), context, bos);
            let step = ladder.stepped(seen, true);
            let Some(next) = step.next else { break };
            steps.push(step);
            tokens.push(next);
            if next == eos {
                break;
            }
        }
        (tokens.split_off(prompt.len()), steps)
    };
    // The shortest run, of at most sixteen tokens, a reply closes on twice.
    let period = |reply: &[u32]| {
        (1..=16usize).find(|&p| {
            reply.len() >= 2 * p
                && reply[reply.len() - p..] == reply[reply.len() - 2 * p..reply.len() - p]
        })
    };
    let codes = other.ladder.pair_codes();
    let mut sharing: HashMap<u32, usize> = HashMap::new();
    for &code in codes {
        *sharing.entry(code).or_insert(0) += 1;
    }
    let shares = |token: u32| match codes.get(token as usize) {
        None => 1,
        Some(code) => sharing[code],
    };
    let live = |row: &conjunction::Row| -> Vec<[u32; 2]> {
        (0..conjunction::MAX_SLOTS)
            .filter(|&slot| row.count[slot] > 0)
            .map(|slot| [row.pointer[slot], row.count[slot]])
            .collect()
    };
    let mut steps_by: [BTreeMap<String, u64>; 2] = [BTreeMap::new(), BTreeMap::new()];
    let mut ended = [0u64; 2];
    let mut closes_on_a_run = [0u64; 2];
    let mut stopped_with_nothing = [0u64; 2];
    let mut first_differs: BTreeMap<String, u64> = BTreeMap::new();
    let mut ended_by: BTreeMap<String, u64> = BTreeMap::new();
    let mut base_there: BTreeMap<String, u64> = BTreeMap::new();
    let mut end_counts = [0u64; 4];
    let mut end_pairs: BTreeMap<String, u64> = BTreeMap::new();
    let mut sizes: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
    let mut ends = Vec::new();
    let mut ladder_differ = 0u64;
    for (index, row) in panel.iter().enumerate() {
        let (base_reply, base_steps) = walk(&base.ladder, &row.prompt);
        let (other_reply, other_steps) = walk(&other.ladder, &row.prompt);
        for (side, (reply, steps)) in [(&base_reply, &base_steps), (&other_reply, &other_steps)]
            .into_iter()
            .enumerate()
        {
            for step in steps {
                tally(&mut steps_by[side], by(step).into());
            }
            ended[side] += u64::from(reply.last() == Some(&eos));
            stopped_with_nothing[side] +=
                u64::from(reply.last() != Some(&eos) && reply.len() < limit);
            closes_on_a_run[side] +=
                u64::from(reply.last() != Some(&eos) && period(reply).is_some());
        }
        let same = base_reply
            .iter()
            .zip(&other_reply)
            .take_while(|(a, b)| a == b)
            .count();
        if base_reply != other_reply {
            ladder_differ += 1;
            // Up to the first differing place both ladders saw one window.
            let key = format!(
                "{} > {}",
                base_steps.get(same).map_or("no_step", |step| by(step)),
                other_steps.get(same).map_or("no_step", |step| by(step)),
            );
            tally(&mut first_differs, key);
        }
        if other_reply.last() != Some(&eos) {
            continue;
        }
        // The place OTHER's reply ends, read by BASE's ladder on that window.
        let mut tokens = row.prompt.clone();
        tokens.extend(&other_reply[..other_reply.len() - 1]);
        let seen = conjunction::window_at(&tokens, tokens.len(), context, bos);
        let there = base.ladder.stepped(seen, true);
        let Some(last) = other_steps.last() else {
            continue;
        };
        let [.., a, b] = *seen else { continue };
        let base_holds_end = there
            .pair
            .is_some_and(|row| live(&row).iter().any(|slot| slot[0] == eos));
        tally(&mut ended_by, by(last).into());
        tally(&mut base_there, by(&there).into());
        tally(&mut end_pairs, format!("{a} {b}"));
        end_counts[0] += u64::from(there.pair.is_some());
        end_counts[1] += u64::from(base_holds_end);
        end_counts[2] += u64::from(there.next == Some(eos));
        end_counts[3] += u64::from(same == other_reply.len() - 1);
        sizes[0].push(shares(a));
        sizes[1].push(shares(b));
        ends.push(serde_json::json!({
            "prompt": index,
            "step": other_reply.len() - 1,
            "first_step_the_ladders_differ": same,
            "pair": [a, b],
            "ids_sharing_each_code": [shares(a), shares(b)],
            "other": {
                "by": by(last),
                "copy": last.copy,
                "output": last.output,
                "trust": last.trust,
                "pair_row_slots": last.pair.as_ref().map(live),
            },
            "base_on_that_window": {
                "by": by(&there),
                "copy": there.copy,
                "output": there.output,
                "trust": there.trust,
                "next": there.next,
                "pair_row_slots": there.pair.as_ref().map(live),
            },
        }));
    }
    let mut pairs: Vec<(String, u64)> = end_pairs.into_iter().collect();
    pairs.sort_by(|(a_pair, a_count), (b_pair, b_count)| {
        b_count.cmp(a_count).then_with(|| a_pair.cmp(b_pair))
    });
    let [base_by, other_by] = steps_by;
    let [first_sizes, second_sizes] = &mut sizes;
    let ladder = serde_json::json!({
        "other_pair_codes": codes.iter().collect::<std::collections::BTreeSet<_>>().len(),
        "prompts_ladder_replies_differ": ladder_differ,
        "base": {
            "replies_ended": ended[0],
            "replies_stopped_with_nothing_read": stopped_with_nothing[0],
            "replies_not_ended_that_close_on_a_run_said_twice": closes_on_a_run[0],
            "steps_by": base_by,
        },
        "other": {
            "replies_ended": ended[1],
            "replies_stopped_with_nothing_read": stopped_with_nothing[1],
            "replies_not_ended_that_close_on_a_run_said_twice": closes_on_a_run[1],
            "steps_by": other_by,
        },
        "first_differing_step_base_then_other": first_differs,
        "other_end_read_by": ended_by,
        "base_on_the_window_of_the_end_read_by": base_there,
        "ends_where_base_has_a_pair_row": end_counts[0],
        "ends_where_base_pair_row_holds_the_end_in_a_slot": end_counts[1],
        "ends_where_base_also_ends": end_counts[2],
        "ends_at_the_first_differing_step": end_counts[3],
        "distinct_pairs_at_the_end": pairs.len(),
        "most_frequent_pairs_at_the_end": pairs.iter().take(12).collect::<Vec<_>>(),
        "ids_sharing_the_code_of_the_farther_token": spread(first_sizes),
        "ids_sharing_the_code_of_the_nearer_token": spread(second_sizes),
    });
    let summary = serde_json::json!({
        "schema": "uor-r4.discrete-reader-ends-trace/1",
        "prompts": panel.len(),
        "limit": limit,
        "end_token": eos,
        "held": held,
        "ladder": ladder,
    });
    let mut report = summary.clone();
    report["held_prompts"] = serde_json::json!(held_differ);
    report["ladder_ends"] = serde_json::json!(ends);
    std::fs::write(&args[7], report.to_string()).map_err(|e| format!("{}: {e}", args[7]))?;
    println!("{summary}");
    Ok(())
}

#[cfg(not(feature = "cuda"))]
fn reader_gpu(_: &[String]) -> Result<(), String> {
    Err("reader-gpu needs the cuda feature".into())
}

/// `key-trace READER_FILE TRUNK_KEY_JSON|- PANEL_JSON OUT_JSON`: for every
/// panel prompt, what the first place of its reply is keyed by on the host
/// (`Asked::key_trace`): the forms met, the rows held under each and the
/// rows at the place's tails. One trace a prompt in OUT_JSON, the prompts
/// grouped by what they meet on standard output.
fn key_trace(args: &[String]) -> Result<(), String> {
    use std::collections::BTreeMap;
    use uor_r4_discrete::conjunction::{self, saved::Reader};

    if args.len() != 5 {
        return Err(
            "usage: conjunction-probe key-trace READER_FILE TRUNK_KEY_JSON|- PANEL_JSON OUT_JSON"
                .into(),
        );
    }
    if std::path::Path::new(&args[4]).exists() {
        return Err(format!("{} already exists", args[4]));
    }
    let bytes = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let trunk = match args[2].as_str() {
        "-" => None,
        path => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let trunk = serde_json::from_slice::<conjunction::trunk_key::TrunkKey>(&bytes)
                .map_err(|e| format!("{path}: {e}"))?
                .checked()
                .map_err(|e| e.to_string())?;
            Some(trunk)
        }
    };
    let reader = Reader::from_bytes_beside(&bytes, trunk).map_err(|e| e.to_string())?;
    let panel_bytes = std::fs::read(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let traces: Vec<conjunction::KeyTrace> = panel
        .iter()
        .map(|row| reader.asked.key_trace(&row.prompt))
        .collect();
    // Prompts by what their first place meets: the kind of form, whether a
    // row answers, and for the most specific form its gap and what it holds.
    let mut groups: BTreeMap<String, u64> = BTreeMap::new();
    for trace in &traces {
        let first = trace.forms.first().map_or("no form".to_string(), |form| {
            format!(
                "gap {} at {} of {} tokens, rows under it {}, at this address {}",
                form.gap,
                form.gap_at,
                trace.turn_tokens,
                if form.rows_under == 0 { "none" } else { "some" },
                form.rows_at_this_address,
            )
        });
        let line = format!(
            "{} forms {} answered {} rows at the tails {}: {first}",
            trace.kind,
            trace.forms.len(),
            trace.answered,
            trace.rows.len(),
        );
        *groups.entry(line).or_default() += 1;
    }
    let report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-key-trace/1",
        "prompts": traces.len(),
        "trace": traces,
    });
    std::fs::write(&args[4], report.to_string()).map_err(|e| format!("{}: {e}", args[4]))?;
    println!(
        "{}",
        serde_json::json!({ "prompts": panel.len(), "groups": groups })
    );
    Ok(())
}

/// `slot-trace READER_FILE TRUNK_KEY_JSON|- PANEL_JSON OUT_JSON LIMIT [CONTROL_PLACE]`: for
/// every panel prompt, the first place the reader's reply leaves the
/// reference and the slots there (`Asked::slot_trace`). Host only.
fn slot_trace(args: &[String]) -> Result<(), String> {
    use uor_r4_discrete::conjunction::{self, saved::Reader};

    if args.len() != 6 && args.len() != 7 {
        return Err(
            "usage: conjunction-probe slot-trace READER_FILE TRUNK_KEY_JSON|- PANEL_JSON OUT_JSON LIMIT [CONTROL_PLACE]"
                .into(),
        );
    }
    // A place whose pointer reach is recorded where the reply is right there.
    let control = match args.get(6) {
        Some(place) => Some(
            place
                .parse::<usize>()
                .map_err(|e| format!("{place}: {e}"))?,
        ),
        None => None,
    };
    if std::path::Path::new(&args[4]).exists() {
        return Err(format!("{} already exists", args[4]));
    }
    let limit = args[5]
        .parse::<usize>()
        .map_err(|e| format!("{}: {e}", args[5]))?;
    let bytes = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let trunk = match args[2].as_str() {
        "-" => None,
        path => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let trunk = serde_json::from_slice::<conjunction::trunk_key::TrunkKey>(&bytes)
                .map_err(|e| format!("{path}: {e}"))?
                .checked()
                .map_err(|e| e.to_string())?;
            Some(trunk)
        }
    };
    let reader = Reader::from_bytes_beside(&bytes, trunk).map_err(|e| e.to_string())?;
    let panel_bytes = std::fs::read(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let traces: Vec<conjunction::SlotTrace> = panel
        .iter()
        .map(|row| {
            reader
                .asked
                .slot_trace(&reader.ladder, &row.prompt, &row.reference, limit, control)
        })
        .collect();
    // The trace must agree with the reader's own reply on which are exact.
    let exact = panel
        .iter()
        .filter(|row| reader.reply(&row.prompt, limit) == row.reference)
        .count();
    let report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-slot-trace/1",
        "prompts": traces.len(),
        "limit": limit,
        "replies_exact_by_the_reader": exact,
        "trace": traces,
    });
    std::fs::write(&args[4], report.to_string()).map_err(|e| format!("{}: {e}", args[4]))?;
    println!(
        "{}",
        serde_json::json!({ "prompts": traces.len(), "replies_exact_by_the_reader": exact })
    );
    Ok(())
}

/// `walk-trace READER_FILE TRUNK_KEY_JSON|- PANEL_JSON OUT_JSON LIMIT
/// INDEX[,INDEX...]`: for the panel rows named, the history the reader
/// reads each place under beside those the order-free TRAIN's walk writes
/// the same reply under (`Asked::walk_traces`). Writes nothing to the
/// reader.
fn walk_trace(args: &[String]) -> Result<(), String> {
    use uor_r4_discrete::conjunction::{self, saved::Reader};

    if args.len() != 7 {
        return Err(
            "usage: conjunction-probe walk-trace READER_FILE TRUNK_KEY_JSON|- PANEL_JSON OUT_JSON LIMIT INDEX[,INDEX...]"
                .into(),
        );
    }
    if std::path::Path::new(&args[4]).exists() {
        return Err(format!("{} already exists", args[4]));
    }
    let limit = args[5]
        .parse::<usize>()
        .map_err(|e| format!("{}: {e}", args[5]))?;
    let indexes: Vec<usize> = args[6]
        .split(',')
        .map(|index| index.parse::<usize>().map_err(|e| format!("{index}: {e}")))
        .collect::<Result<_, _>>()?;
    let bytes = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let trunk = match args[2].as_str() {
        "-" => None,
        path => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let trunk = serde_json::from_slice::<conjunction::trunk_key::TrunkKey>(&bytes)
                .map_err(|e| format!("{path}: {e}"))?
                .checked()
                .map_err(|e| e.to_string())?;
            Some(trunk)
        }
    };
    let reader = Reader::from_bytes_beside(&bytes, trunk).map_err(|e| e.to_string())?;
    let panel_bytes = std::fs::read(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let mut replies: Vec<(&[u32], &[u32])> = Vec::new();
    for &index in &indexes {
        let row = panel
            .get(index)
            .ok_or_else(|| format!("panel has no row {index}"))?;
        replies.push((&row.prompt, &row.reference));
    }
    let traces = reader.asked.walk_traces(&reader.ladder, &replies, limit);
    let report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-walk-trace/1",
        "limit": limit,
        "indexes": indexes,
        "trace": traces,
    });
    std::fs::write(&args[4], report.to_string()).map_err(|e| format!("{}: {e}", args[4]))?;
    println!("{}", serde_json::json!({ "replies": traces.len() }));
    Ok(())
}

/// `form-census READER_FILE TRUNK_KEY_JSON|- TOKENS_U16 MASK_U8 OUT_JSON
/// [ID,ID,...]`: the reader's kept forms against the TRAIN stream it was
/// trained from (`Asked::form_census`): by kind and gap, the forms that hold
/// no row and whether every TRAIN turn meets them past the forms a reply is
/// written under. The forms of the ids given are listed one by one.
fn form_census(args: &[String]) -> Result<(), String> {
    use uor_r4_discrete::conjunction::{self, saved::Reader};

    if args.len() != 6 && args.len() != 7 {
        return Err(
            "usage: conjunction-probe form-census READER_FILE TRUNK_KEY_JSON|- TOKENS_U16 MASK_U8 OUT_JSON [ID,ID,...]"
                .into(),
        );
    }
    if std::path::Path::new(&args[5]).exists() {
        return Err(format!("{} already exists", args[5]));
    }
    let bytes = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let trunk = match args[2].as_str() {
        "-" => None,
        path => {
            let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let trunk = serde_json::from_slice::<conjunction::trunk_key::TrunkKey>(&bytes)
                .map_err(|e| format!("{path}: {e}"))?
                .checked()
                .map_err(|e| e.to_string())?;
            Some(trunk)
        }
    };
    let reader = Reader::from_bytes_beside(&bytes, trunk).map_err(|e| e.to_string())?;
    let stream = std::fs::read(&args[3]).map_err(|e| format!("{}: {e}", args[3]))?;
    let mask = std::fs::read(&args[4]).map_err(|e| format!("{}: {e}", args[4]))?;
    let tokens: Vec<u32> = uor_r4_discrete::w2_capacity::parse_uort_tokens(&stream)?
        .into_iter()
        .map(u32::from)
        .collect();
    if mask.len() != tokens.len() || mask.iter().any(|&bit| bit > 1) {
        return Err("the mask must hold one 0 or 1 for each token".into());
    }
    let eligible: Vec<usize> = (0..mask.len()).filter(|&place| mask[place] == 1).collect();
    let ids: Vec<u32> = match args.get(6) {
        None => Vec::new(),
        Some(text) => text
            .split(',')
            .map(|id| id.parse::<u32>().map_err(|e| format!("{id}: {e}")))
            .collect::<Result<_, _>>()?,
    };
    let census = reader.asked.form_census(&tokens, &eligible, &ids);
    let report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-form-census/1",
        "tokens": tokens.len(),
        "census": census,
    });
    std::fs::write(&args[5], report.to_string()).map_err(|e| format!("{}: {e}", args[5]))?;
    println!("{report}");
    Ok(())
}

/// `reader-gpu READER_FILE PANEL_JSON LIMIT OUT_JSON`: answers every panel
/// prompt twice, by the host reader read from its file and by the CUDA read
/// kernel over the same reader's flat tables, and compares reply ids and the
/// raw words of every step. The hashes are those of `reader-replay`
/// (`served_words_sha256`) and `question-reader-d11 words`. The replies
/// the kernel wrote are counted against the panel's references as
/// `reader-replies` counts the host's. Fails when any prompt differs or was
/// not read on the GPU.
#[cfg(feature = "cuda")]
fn reader_gpu(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::time::Instant;
    use uor_r4_discrete::conjunction::{self, flat::Flat, saved::Reader};
    use uor_r4_discrete::reader_read_device as device;

    if args.len() != 5 && args.len() != 6 {
        return Err(
            "usage: conjunction-probe reader-gpu READER_FILE PANEL_JSON LIMIT OUT_JSON [TRUNK_KEY_JSON]".into(),
        );
    }
    if std::path::Path::new(&args[4]).exists() {
        return Err(format!("{} already exists", args[4]));
    }
    let hex = |hash: Sha256| {
        hash.finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let take = |hash: &mut Sha256, words: &[u32]| {
        hash.update((words.len() as u64).to_le_bytes());
        for word in words {
            hash.update(word.to_le_bytes());
        }
    };
    let file = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let panel_bytes = std::fs::read(&args[2]).map_err(|e| format!("{}: {e}", args[2]))?;
    let limit: usize = args[3].parse().map_err(|e| format!("LIMIT: {e}"))?;
    // A reader keyed by a trunk is read beside that trunk's tables.
    let beside = args.get(5).map(|path| trunk_key_file(path)).transpose()?;
    let reader = Reader::from_bytes_beside(&file, beside).map_err(|e| e.to_string())?;
    let flat = Flat::of(&reader).map_err(|e| e.to_string())?;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let prompts: Vec<&[u32]> = panel.iter().map(|row| row.prompt.as_slice()).collect();

    let forms = reader.asked.forms_by_id();
    let started = Instant::now();
    let host: Vec<(Vec<u32>, Vec<u32>, bool)> = prompts
        .iter()
        .map(|prompt| reader.replay_words(&forms, prompt, limit))
        .collect();
    let host_ms = started.elapsed().as_millis() as u64;
    let started = Instant::now();
    let (gpu, kernel_micros) = device::read(&flat, &prompts, limit).map_err(|e| e.to_string())?;
    let gpu_ms = started.elapsed().as_millis() as u64;
    // A control the comparison must fail on: the same kernel over tables
    // whose times-wrong counts are gone, so slots rank by times right alone.
    let mut unranked = flat.clone();
    for slot in unranked
        .row_slots
        .chunks_exact_mut(conjunction::flat::SLOT_WORDS)
    {
        slot[6] = 0;
    }
    let (control, _) = device::read(&unranked, &prompts, limit).map_err(|e| e.to_string())?;
    let control_differs = host
        .iter()
        .zip(&control)
        .filter(|((_, words, _), read)| *words != read.words)
        .count();
    // A control for the ladder steps: the same kernel over pair rows whose
    // two trust counts are swapped, so the copy read and the row output
    // change places wherever one was trusted more.
    let mut swapped = flat.clone();
    for row in swapped
        .pair_reads
        .chunks_exact_mut(conjunction::flat::PAIR_READ_WORDS)
    {
        row.swap(1, 2);
    }
    let (control, _) = device::read(&swapped, &prompts, limit).map_err(|e| e.to_string())?;
    let swapped_differs = host
        .iter()
        .zip(&control)
        .filter(|((_, words, _), read)| *words != read.words)
        .count();
    // The same control over the prompts no kept form meets alone.
    let swapped_no_form_differs = gpu
        .iter()
        .zip(&control)
        .filter(|(read, other)| read.ladder_alone && read.words != other.words)
        .count();
    // A control for a reader keyed by a trunk beyond a code a kept id: the
    // same kernel over trunk tables turned by one id, so each id is stepped
    // and coded as its neighbour is. None where the reader has no such table.
    let mut turned = flat.clone();
    let mut turned_tables = 0u32;
    for table in [
        &mut turned.steps,
        &mut turned.history_codes,
        &mut turned.tail_codes,
        &mut turned.word_codes,
        &mut turned.stand_codes,
        &mut turned.pair_codes,
    ] {
        if !table.is_empty() {
            table.rotate_left(1);
            turned_tables += 1;
        }
    }
    // The replies of this control are kept: they are counted against the
    // references below.
    let turned_read = if turned_tables == 0 {
        None
    } else {
        let (control, _) = device::read(&turned, &prompts, limit).map_err(|e| e.to_string())?;
        let differs = host
            .iter()
            .zip(&control)
            .filter(|((_, words, _), read)| *words != read.words)
            .count();
        Some((differs, control))
    };
    let turned_differs = turned_read.as_ref().map(|(differs, _)| *differs);
    // A control for the transported frame alone: the same kernel with only
    // the step table turned by one id, every address code as it was. A form
    // and a reply so far keyed by the frame are then met under another
    // frame; a key that is an address code is not touched. None where no key
    // of the reader is a frame.
    let framed_read = if flat.steps.is_empty() {
        None
    } else {
        let mut framed = flat.clone();
        framed.steps.rotate_left(1);
        let (control, _) = device::read(&framed, &prompts, limit).map_err(|e| e.to_string())?;
        let differs = host
            .iter()
            .zip(&control)
            .filter(|((_, words, _), read)| *words != read.words)
            .count();
        Some((differs, control))
    };
    let framed_differs = framed_read.as_ref().map(|(differs, _)| *differs);
    // A control for a pointer's stand read from the trunk: the same kernel
    // with every id given one stand code, so a stand is the nearest place the
    // word before the value stands, whatever the question token. (Turning the
    // table by one id keeps which ids are equal wherever the codes are
    // distinct, so the control above does not test a stand.) None where the
    // stand compares ids.
    let stand_merged_differs = if flat.stand_codes.is_empty() {
        None
    } else {
        let mut merged = flat.clone();
        merged.stand_codes.fill(0);
        let (control, _) = device::read(&merged, &prompts, limit).map_err(|e| e.to_string())?;
        let differs = host
            .iter()
            .zip(&control)
            .filter(|((_, words, _), read)| *words != read.words)
            .count();
        Some(differs)
    };
    // A control for the named choice: the same kernel with the mark off, so
    // an id read from a place always stands in the reply so far as a copy.
    // None where the reader does not hold the choice.
    let named_off_differs = if flat.named {
        let mut off = flat.clone();
        off.named = false;
        let (control, _) = device::read(&off, &prompts, limit).map_err(|e| e.to_string())?;
        let differs = host
            .iter()
            .zip(&control)
            .filter(|((_, words, _), read)| *words != read.words)
            .count();
        Some(differs)
    } else {
        None
    };
    // A control for a pointer anchored on the reply: the same kernel with
    // each such slot's anchor counted back from the question's end instead.
    // None where the tables hold no such slot.
    let reply_anchored = flat
        .row_slots
        .chunks_exact(conjunction::flat::SLOT_WORDS)
        .filter(|slot| slot[0] == 2 && slot[1] >= u32::from(conjunction::REPLY_ANCHOR))
        .count();
    let reply_anchor_moved_differs = if reply_anchored == 0 {
        None
    } else {
        let mut moved = flat.clone();
        for slot in moved
            .row_slots
            .chunks_exact_mut(conjunction::flat::SLOT_WORDS)
        {
            if slot[0] == 2 && slot[1] >= u32::from(conjunction::REPLY_ANCHOR) {
                slot[1] -= u32::from(conjunction::REPLY_ANCHOR);
            }
        }
        let (control, _) = device::read(&moved, &prompts, limit).map_err(|e| e.to_string())?;
        let differs = host
            .iter()
            .zip(&control)
            .filter(|((_, words, _), read)| *words != read.words)
            .count();
        Some(differs)
    };
    // The pair rows and the copy read alone, which no prompt of a panel the
    // held rows answer reads: the same kernel over the tables with every held
    // row gone, so each place is a ladder step, against the host ladder's
    // reply. A control: the pair trust swapped; and, where the pair is
    // coded, every id given one pair code.
    let mut bare = flat.clone();
    bare.row_keys.clear();
    bare.row_slots.clear();
    let ladder_host: Vec<Vec<u32>> = prompts
        .iter()
        .map(|prompt| {
            let (context, bos, eos) = (flat.context as usize, flat.bos, flat.eos);
            reader.ladder.reply(prompt, true, context, bos, eos, limit)
        })
        .collect();
    let (ladder_gpu, _) = device::read(&bare, &prompts, limit).map_err(|e| e.to_string())?;
    let ladder_read = ladder_gpu.iter().filter(|read| read.replied()).count();
    let ladder_differs = ladder_host
        .iter()
        .zip(&ladder_gpu)
        .filter(|(host, read)| read.replied() && **host != read.reply)
        .count();
    let ladder_ids: usize = ladder_gpu.iter().map(|read| read.reply.len()).sum();
    let mut bare_swapped = bare.clone();
    for row in bare_swapped
        .pair_reads
        .chunks_exact_mut(conjunction::flat::PAIR_READ_WORDS)
    {
        row.swap(1, 2);
    }
    let (control, _) = device::read(&bare_swapped, &prompts, limit).map_err(|e| e.to_string())?;
    let ladder_swapped_differs = ladder_gpu
        .iter()
        .zip(&control)
        .filter(|(read, other)| read.reply != other.reply)
        .count();
    let ladder_merged_differs = if flat.pair_codes.is_empty() {
        None
    } else {
        let mut merged = bare.clone();
        merged.pair_codes.fill(0);
        let (control, _) = device::read(&merged, &prompts, limit).map_err(|e| e.to_string())?;
        let differs = ladder_gpu
            .iter()
            .zip(&control)
            .filter(|(read, other)| read.reply != other.reply)
            .count();
        Some(differs)
    };
    // Steps read from the ladder under a kept form (kind 2) and steps of a
    // prompt no kept form meets (kind 3), on the host and on the GPU.
    let steps_of = |words: &[u32], kind: u32| {
        words
            .chunks_exact(device::STEP_WORDS)
            .filter(|step| step[0] == kind)
            .count() as u64
    };
    let host_steps =
        |kind: u32| -> u64 { host.iter().map(|(_, words, _)| steps_of(words, kind)).sum() };
    let gpu_steps = |kind: u32| -> u64 { gpu.iter().map(|read| steps_of(&read.words, kind)).sum() };
    let host_ladder_steps = host_steps(2);
    let gpu_ladder_steps = gpu_steps(2);
    // Prompts no kept form meets: read from the ladder alone by the kernel,
    // or left with nothing read (a ladder with a suffix order above the pair).
    let no_form_read = gpu.iter().filter(|read| read.ladder_alone).count() as u64;
    let no_form_unread = gpu
        .iter()
        .filter(|read| read.status == device::STATUS_NO_FORM && !read.ladder_alone)
        .count() as u64;
    // Of the prompts the kernel read from the ladder alone, those whose
    // words or ids are not the host's.
    let no_form_differ = host
        .iter()
        .zip(&gpu)
        .filter(|((reply, words, _), read)| {
            read.ladder_alone && (*words != read.words || *reply != read.reply)
        })
        .count() as u64;

    let mut hashes = [Sha256::new(), Sha256::new(), Sha256::new(), Sha256::new()];
    let mut status = [0u64; 3];
    let mut differ = [0u64; 3];
    let mut read_differ = 0u64;
    let mut ids = [0u64; 2];
    let mut first: Option<serde_json::Value> = None;
    for (index, ((reply, words, empty), read)) in host.iter().zip(&gpu).enumerate() {
        let [host_words, gpu_words, host_ids, gpu_ids] = &mut hashes;
        take(host_words, words);
        take(gpu_words, &read.words);
        take(host_ids, reply);
        take(gpu_ids, &read.reply);
        status[read.status as usize] += 1;
        ids[0] += reply.len() as u64;
        ids[1] += read.reply.len() as u64;
        differ[0] += u64::from(*words != read.words);
        differ[1] += u64::from(*reply != read.reply);
        differ[2] += u64::from(*empty != read.empty);
        read_differ += u64::from(
            read.replied()
                && (*words != read.words || *reply != read.reply || *empty != read.empty),
        );
        if first.is_none() && *words != read.words {
            let word = words
                .iter()
                .zip(&read.words)
                .position(|(host, gpu)| host != gpu)
                .unwrap_or(words.len().min(read.words.len()));
            first = Some(serde_json::json!({
                "prompt": index,
                "step": word / device::STEP_WORDS,
                "word_in_step": word % device::STEP_WORDS,
                "host": words.get(word),
                "gpu": read.words.get(word),
                "host_words": words.len(),
                "gpu_words": read.words.len(),
                "gpu_status": read.status,
            }));
        }
    }
    // The count `reader-replies` reports (`count_replies_by`), over the ids
    // the kernel wrote and over the host's. A control the count must fail
    // on: each GPU reply against the next prompt's reference.
    let counted = |replies: Vec<&Vec<u32>>, references: &[conjunction::PanelRow]| {
        let next = std::cell::Cell::new(0usize);
        let (count, _) = conjunction::count_replies_by(references, reader.asked.eos(), &|_| {
            let at = next.get();
            next.set(at + 1);
            replies[at].clone()
        });
        count
    };
    let gpu_count = counted(gpu.iter().map(|read| &read.reply).collect(), &panel);
    let host_count = counted(host.iter().map(|(reply, _, _)| reply).collect(), &panel);
    let ladder_count = counted(ladder_gpu.iter().map(|read| &read.reply).collect(), &panel);
    let ladder_host_count = counted(ladder_host.iter().collect(), &panel);
    let mut shifted = panel.clone();
    let turn = usize::from(!shifted.is_empty());
    shifted.rotate_left(turn);
    let shifted_count = counted(gpu.iter().map(|read| &read.reply).collect(), &shifted);
    // The two trunk controls counted as the read is: the replies the kernel
    // wrote over the turned tables against the panel's references.
    let turned_count = turned_read
        .as_ref()
        .map(|(_, control)| counted(control.iter().map(|read| &read.reply).collect(), &panel));
    let framed_count = framed_read
        .as_ref()
        .map(|(_, control)| counted(control.iter().map(|read| &read.reply).collect(), &panel));
    let [host_words, gpu_words, host_ids, gpu_ids] = hashes;
    let equal = differ == [0; 3] && status[1] == 0 && no_form_unread == 0;
    // What of the trunk the tables hold, and the control over them.
    let trunk_keys = serde_json::json!({
        "forms_keyed_by_one_trunk_frame": flat.frame,
        "forms_keyed_by_a_trunk_code_a_kept_id": flat.trunk,
        "reply_so_far_keyed_by_a_trunk_frame": flat.framed_history,
        "reply_so_far_coded_an_id": !flat.history_codes.is_empty(),
        "tail_coded": !flat.tail_codes.is_empty(),
        "pointer_word_coded": !flat.word_codes.is_empty(),
        "pointer_stand_coded": !flat.stand_codes.is_empty(),
        "pair_coded": !flat.pair_codes.is_empty(),
        "control_prompts_differ_with_one_stand_code_for_every_id": stand_merged_differs,
        "trunk_tables_turned_in_the_control": turned_tables,
        "control_prompts_differ_with_trunk_tables_turned": turned_differs,
        "control_count_with_trunk_tables_turned": turned_count,
        "control_prompts_differ_with_only_the_step_table_turned": framed_differs,
        "control_count_with_only_the_step_table_turned": framed_count,
    });
    // The prompts no kept form meets, read from the ladder alone.
    let no_form = serde_json::json!({
        "gpu_prompts_read_from_the_ladder": no_form_read,
        "gpu_prompts_left_unread": no_form_unread,
        "prompts_read_on_the_gpu_that_differ": no_form_differ,
        "host_steps": host_steps(3),
        "gpu_steps": gpu_steps(3),
        "control_prompts_differ_with_pair_trust_swapped": swapped_no_form_differs,
    });
    let report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-gpu-read/1",
        "reader_sha256": hex({ let mut hash = Sha256::new(); hash.update(&file); hash }),
        "panel_sha256": hex({ let mut hash = Sha256::new(); hash.update(&panel_bytes); hash }),
        "kernel_cubin_sha256": device::kernel_hash(),
        "limit": limit,
        "flat_forms": flat.form_count(),
        "flat_rows": flat.row_count(),
        "prompts": prompts.len(),
        "host_reply_ids": ids[0],
        "gpu_reply_ids": ids[1],
        // The replies the kernel wrote, one per prompt in panel order, for a grader outside this command.
        "replies": gpu.iter().map(|read| read.reply.clone()).collect::<Vec<_>>(),
        "gpu_prompts_read": status[0],
        "gpu_prompts_stopped_at_the_ladder": status[1],
        "gpu_prompts_with_no_form": status[2],
        "no_form": no_form,
        "prompts_words_differ": differ[0],
        "prompts_reply_ids_differ": differ[1],
        "prompts_empty_mark_differs": differ[2],
        "prompts_read_on_the_gpu_that_differ": read_differ,
        "control_prompts_differ_with_wrong_counts_zeroed": control_differs,
        "flat_pair_rows": flat.pair_keys.len(),
        "ladder_is_the_pair_row_and_copy_read": flat.ladder,
        "host_ladder_steps": host_ladder_steps,
        "gpu_ladder_steps": gpu_ladder_steps,
        "control_prompts_differ_with_pair_trust_swapped": swapped_differs,
        "trunk_keys": trunk_keys,
        "ladder_alone": serde_json::json!({
            "prompts_read_on_the_gpu": ladder_read,
            "prompts_gpu_reply_differs_from_the_host_ladder": ladder_differs,
            "gpu_reply_ids": ladder_ids,
            "gpu_count": ladder_count,
            "host_count": ladder_host_count,
            "control_prompts_differ_with_pair_trust_swapped": ladder_swapped_differs,
            "control_prompts_differ_with_one_pair_code_for_every_id": ladder_merged_differs,
        }),
        "first_difference": first,
        "host_words_sha256": hex(host_words),
        "gpu_words_sha256": hex(gpu_words),
        "host_reply_ids_sha256": hex(host_ids),
        "gpu_reply_ids_sha256": hex(gpu_ids),
        "gpu_count": gpu_count,
        "host_count": host_count,
        "control_gpu_count_against_the_next_prompts_reference": shifted_count,
        "equal": equal,
        "host_ms": host_ms,
        "gpu_ms_with_context_and_table_load": gpu_ms,
        "gpu_kernel_micros": kernel_micros,
    });
    // The named choice and the pointers anchored on the reply, each with its
    // control; set after the report is built, which is as deep as the macro
    // that builds it expands.
    let mut report = report;
    report["named_read"] = serde_json::json!({
        "reads_named": flat.named,
        "control_prompts_differ_with_the_named_mark_off": named_off_differs,
        "flat_slots_anchored_on_the_reply": reply_anchored,
        "control_prompts_differ_with_reply_anchors_counted_from_the_question": reply_anchor_moved_differs,
    });
    // The replies of the two trunk controls, one per prompt in panel order,
    // for a grader outside this command; null where a control was not run.
    report["trunk_keys"]["control_replies_with_trunk_tables_turned"] =
        serde_json::json!(turned_read.as_ref().map(|(_, control)| control
            .iter()
            .map(|read| read.reply.clone())
            .collect::<Vec<_>>()));
    report["trunk_keys"]["control_replies_with_only_the_step_table_turned"] =
        serde_json::json!(framed_read.as_ref().map(|(_, control)| control
            .iter()
            .map(|read| read.reply.clone())
            .collect::<Vec<_>>()));
    std::fs::write(&args[4], report.to_string()).map_err(|e| format!("{}: {e}", args[4]))?;
    println!("{report}");
    if !equal {
        return Err("the GPU read is not the host read".into());
    }
    Ok(())
}

#[cfg(not(feature = "cuda"))]
fn reader_gpu_routed(_: &[String]) -> Result<(), String> {
    Err("reader-gpu-routed needs the cuda feature".into())
}

/// `reader-gpu-routed READER_FILE PANEL_JSON LIMIT OUT_JSON`: answers every
/// panel prompt by routes twice, by the host reader a prompt at a time
/// (`reader-replies … routed`) and with every reply read by the CUDA read
/// kernel (`reader_read_device::read_routed`), and compares the route, the
/// prompt read in the end, the reply ids and the raw words of every step.
/// Fails when any prompt differs or a prompt was not read whole on the GPU.
#[cfg(feature = "cuda")]
fn reader_gpu_routed(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::time::Instant;
    use uor_r4_discrete::conjunction::{self, flat::Flat, saved::Reader};
    use uor_r4_discrete::reader_read_device as device;

    let kin_path = args.get(5).and_then(|text| text.strip_prefix("kin:"));
    let told_path = args.get(6).and_then(|text| text.strip_prefix("told:"));
    if args.len() != 5
        && !(args.len() == 6 && kin_path.is_some())
        && !(args.len() == 7 && kin_path.is_some() && told_path.is_some())
    {
        return Err(
            "usage: conjunction-probe reader-gpu-routed READER_FILE PANEL_JSON LIMIT OUT_JSON [kin:KIN_FILE [told:TOLD_FILE]]"
                .into(),
        );
    }
    if std::path::Path::new(&args[4]).exists() {
        return Err(format!("{} already exists", args[4]));
    }
    let sha = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let file = std::fs::read(&args[1]).map_err(|e| format!("{}: {e}", args[1]))?;
    let panel_bytes = std::fs::read(&args[2]).map_err(|e| format!("{}: {e}", args[2]))?;
    let limit: usize = args[3].parse().map_err(|e| format!("LIMIT: {e}"))?;
    let mut reader = Reader::from_bytes(&file).map_err(|e| e.to_string())?;
    let kin_read = match kin_path {
        None => None,
        Some(path) => {
            let kin_file = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            let kin = conjunction::kin::Kin::from_bytes(&kin_file)?;
            let grams = kin.len();
            reader.asked.read_kin(kin);
            Some((sha(&kin_file), grams))
        }
    };
    let told_read = match told_path {
        None => None,
        Some(path) => {
            let told_file = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
            reader
                .asked
                .read_told(conjunction::told::Told::from_bytes(&told_file)?);
            Some(sha(&told_file))
        }
    };
    let flat = Flat::of(&reader).map_err(|e| e.to_string())?;
    let panel: Vec<conjunction::PanelRow> =
        serde_json::from_slice(&panel_bytes).map_err(|e| e.to_string())?;
    let prompts: Vec<&[u32]> = panel.iter().map(|row| row.prompt.as_slice()).collect();
    let forms = reader.asked.forms_by_id();

    // The host a prompt at a time: the reply and route of the routed read,
    // the prompt it read in the end, and that prompt's replay words.
    let started = Instant::now();
    let replied: Vec<_> = prompts
        .iter()
        .map(|prompt| reader.reply_routed(prompt, limit))
        .collect();
    let host_ms = started.elapsed().as_millis() as u64;
    let host: Vec<_> = prompts
        .iter()
        .map(|prompt| {
            let (framed, _, _) = reader.asked.told_read(&reader.ladder, prompt, limit);
            let read = reader
                .asked
                .routed(&reader.ladder, &framed, limit)
                .map_or(framed, |(tokens, _)| tokens);
            let (reply, words, empty) = reader.replay_words(&forms, &read, limit);
            (read, reply, words, empty)
        })
        .collect();
    let started = Instant::now();
    let (gpu, kernel_micros) =
        device::read_routed(&reader.asked, &flat, &prompts, limit).map_err(|e| e.to_string())?;
    let gpu_ms = started.elapsed().as_millis() as u64;
    // A control the comparison must fail on: the same read over tables
    // whose times-wrong counts are gone, so slots rank by times right alone.
    let mut unranked = flat.clone();
    for slot in unranked
        .row_slots
        .chunks_exact_mut(conjunction::flat::SLOT_WORDS)
    {
        slot[6] = 0;
    }
    let control_differs = device::read_routed(&reader.asked, &unranked, &prompts, limit)
        .ok()
        .map(|(control, _)| {
            host.iter()
                .zip(&control.reads)
                .filter(|((_, _, words, _), read)| *words != read.words)
                .count()
        });

    let mut differ = [0u64; 6];
    let mut status = [0u64; 3];
    let mut marked = 0u64;
    let mut formless = 0u64;
    let mut first: Option<usize> = None;
    for (index, ((read, reply, words, empty), (routed_reply, _, way))) in
        host.iter().zip(&replied).enumerate()
    {
        let seen = &gpu.reads[index];
        // No kept form meets the prompt on either side: the routed read
        // leaves the reply unread on both. The steps of the ladder alone
        // are not compared here; `reader-gpu` compares them.
        let no_form = seen.status == device::STATUS_NO_FORM && {
            let (_, under_form) = reader.asked.reply(&reader.ladder, read, limit);
            !under_form
        };
        formless += u64::from(no_form);
        let differs = [
            *way != gpu.ways[index],
            *read != gpu.prompts[index],
            (!no_form && *reply != seen.reply) || *routed_reply != gpu.replies[index],
            !no_form && *words != seen.words,
            *empty != seen.empty,
            // The kernel's mark against the host's look at the same place.
            reader.asked.first_answered(read) != seen.first_row,
        ];
        for (count, differs) in differ.iter_mut().zip(differs) {
            *count += u64::from(differs);
        }
        marked += u64::from(seen.first_row);
        status[seen.status as usize] += 1;
        if first.is_none() && differs.contains(&true) {
            first = Some(index);
        }
    }
    let counted = |replies: Vec<&Vec<u32>>, references: &[conjunction::PanelRow]| {
        let next = std::cell::Cell::new(0usize);
        let (count, _) = conjunction::count_replies_by(references, reader.asked.eos(), &|_| {
            let at = next.get();
            next.set(at + 1);
            replies[at].clone()
        });
        count
    };
    let gpu_count = counted(gpu.replies.iter().collect(), &panel);
    let host_count = counted(replied.iter().map(|(reply, _, _)| reply).collect(), &panel);
    let mut shifted = panel.clone();
    let turn = usize::from(!shifted.is_empty());
    shifted.rotate_left(turn);
    let shifted_count = counted(gpu.replies.iter().collect(), &shifted);
    let route = |way: &conjunction::route::Way| match way.asked {
        Some(how) => serde_json::json!([how.turn, how.distance, how.tied, how.next]),
        None => serde_json::Value::Null,
    };
    let equal = differ == [0; 6] && status[1] == 0 && status[2] == formless;
    // What each side holds at the first prompt that differs, as it stands.
    let first_sides = first.map(|index| {
        let (read, reply, words, empty) = &host[index];
        let seen = &gpu.reads[index];
        let (host_routed_reply, _, _) = &replied[index];
        serde_json::json!({
            "host_read_prompt": read,
            "gpu_read_prompt": gpu.prompts[index],
            "host_reply": reply,
            "gpu_reply": seen.reply,
            "host_routed_reply": host_routed_reply,
            "gpu_routed_reply": gpu.replies[index],
            "host_words": format!("{words:?}"),
            "gpu_words": format!("{:?}", seen.words),
            "host_empty": format!("{empty:?}"),
            "gpu_empty": format!("{:?}", seen.empty),
            "gpu_status": seen.status,
        })
    });
    let end = [reader.asked.eos()];
    let gpu_unread = gpu
        .ways
        .iter()
        .zip(&gpu.replies)
        .filter(|(way, reply)| way.unread || reply.as_slice() == end)
        .count();
    let gpu_unmarked = gpu
        .ways
        .iter()
        .zip(&gpu.replies)
        .filter(|(way, reply)| !way.unread && reply.as_slice() == end)
        .count();
    let host_unread = replied
        .iter()
        .filter(|(reply, _, way)| way.unread || reply.as_slice() == end)
        .count();
    let mut report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-gpu-routed/1",
        "first_prompt_that_differs_sides": first_sides,
        "reader_sha256": sha(&file),
        "panel_sha256": sha(&panel_bytes),
        "kin_sha256": kin_read.as_ref().map(|(sha, _)| sha.clone()),
        "kin_grams": kin_read.as_ref().map(|(_, grams)| *grams),
        "kernel_cubin_sha256": device::kernel_hash(),
        "limit": limit,
        "prompts": prompts.len(),
        "kept_turns": reader.asked.routes().len(),
        "kept_frames": reader.asked.frames().len(),
        "gpu_prompts_read_to_place_the_kept_turns": gpu.placing,
        "gpu_prompts_read_again_routed": gpu.routed,
        "gpu_prompts_read_to_bind_the_told_turns": gpu.binding,
        "bound": gpu.ways.iter().map(|way| way.bound).collect::<Vec<_>>(),
        "first_places_looked_up_on_the_host": gpu.looked_up,
        "replies": gpu.replies,
        "replies_left_unread": gpu_unread,
        "host_replies_left_unread": host_unread,
        "routes": gpu.ways.iter().map(route).collect::<Vec<_>>(),
        "told": gpu.ways.iter().map(|way| way.told).collect::<Vec<_>>(),
        "gpu_prompts_read": status[0],
        "gpu_prompts_stopped_at_the_ladder": status[1],
        "gpu_prompts_with_no_form": status[2],
        "prompts_route_differs": differ[0],
        "prompts_read_prompt_differs": differ[1],
        "prompts_reply_ids_differ": differ[2],
        "prompts_words_differ": differ[3],
        "prompts_empty_mark_differs": differ[4],
        "prompts_first_place_mark_differs": differ[5],
        "gpu_prompts_marked_a_held_row_answers_the_first_place": marked,
        "first_prompt_that_differs": first,
        "control_prompts_differ_with_wrong_counts_zeroed": control_differs,
        "ladder_is_the_pair_row_and_copy_read": flat.ladder,
        "gpu_count": gpu_count,
        "host_count": host_count,
        "control_gpu_count_against_the_next_prompts_reference": shifted_count,
        "equal": equal,
        "host_ms": host_ms,
        "gpu_ms_with_context_and_table_loads": gpu_ms,
        "gpu_kernel_micros": kernel_micros,
    });
    report["replies_empty_not_marked_unread"] = gpu_unmarked.into();
    report["told_sha256"] = serde_json::json!(told_read);
    report["prompts_with_no_form_on_host_and_gpu"] = formless.into();
    std::fs::write(&args[4], report.to_string()).map_err(|e| format!("{}: {e}", args[4]))?;
    println!("{report}");
    if !equal {
        return Err("the routed GPU read is not the routed host read".into());
    }
    Ok(())
}

#[cfg(not(feature = "cuda"))]
fn reader_gpu_train(_: &[String]) -> Result<(), String> {
    Err("reader-gpu-train needs the cuda feature".into())
}

/// The keys the letters after `/` mark as read from the trunk: `h` the reply so
/// far, `t` the tail, `w` a pointer's word, `a` the tail by the trunk address,
/// `s` a pointer's stand, `r` the stand by the trunk address, `p` the two
/// tokens of a pair row, `q` the pair by the trunk address.
fn key_letters(letters: &str) -> Result<u8, String> {
    use uor_r4_discrete::conjunction;
    let mut keys = 0;
    for letter in letters.chars() {
        keys |= match letter {
            'h' => conjunction::KEY_HISTORY,
            't' => conjunction::KEY_TAIL,
            'w' => conjunction::KEY_WORD,
            'a' => conjunction::KEY_TAIL_ADDRESS,
            's' => conjunction::KEY_STAND,
            'r' => conjunction::KEY_STAND_ADDRESS,
            'p' => conjunction::KEY_PAIR,
            'q' => conjunction::KEY_PAIR_ADDRESS,
            _ => return Err(format!("{letters}: the keys are h, t, w, a, s, r, p and q")),
        };
    }
    Ok(keys)
}

/// The trunk tables of `question-reader-d11 trunk-key`; `path:` or `address:`
/// before the file keys a form a kept token at a time, the bare file by the
/// last frame.
#[cfg(feature = "cuda")]
fn trunk_key_file(text: &str) -> Result<uor_r4_discrete::conjunction::trunk_key::TrunkKey, String> {
    use uor_r4_discrete::conjunction::trunk_key::{Keyed, TrunkKey};
    let (by, path) = match text.split_once(':') {
        Some(("path", rest)) => (Keyed::Path, rest),
        Some(("address", rest)) => (Keyed::Address, rest),
        _ => (Keyed::Frame, text),
    };
    let bytes = std::fs::read(path).map_err(|e| format!("{path}: {e}"))?;
    serde_json::from_slice::<TrunkKey>(&bytes)
        .map_err(|e| format!("{path}: {e}"))?
        .keyed(by)
        .map_err(|e| e.to_string())
}

/// `reader-gpu-train TOKENS_U16 MASK_U8 HOST_READER_FILE VOCABULARY WINDOW
/// LIMIT BOS EOS SLOTS OUT_READER_FILE OUT_JSON`: TRAIN on the GPU with the
/// choices of the saved M2 readers (`- 1 - pair open precise,across` of
/// `reader-save`), against the host's TRAIN of the same stream held in
/// memory and against the file `reader-save` wrote. Both readers are
/// compared map for map, every slot of every row, and byte for byte. A
/// control writes the replies last first. No reply is read or graded here.
/// Fails when the GPU reader's bytes are not the file's.
#[cfg(feature = "cuda")]
fn reader_gpu_train(args: &[String]) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    use std::time::Instant;
    use uor_r4_discrete::conjunction::trained::{differences, Differences, READS};
    use uor_r4_discrete::conjunction::{bind::BindTable, saved::Reader, StandBy};
    use uor_r4_discrete::reader_train_device as device;

    if !(12..=14).contains(&args.len()) {
        return Err(
            "usage: conjunction-probe reader-gpu-train TOKENS_U16 MASK_U8 HOST_READER_FILE VOCABULARY WINDOW LIMIT BOS EOS SLOTS OUT_READER_FILE OUT_JSON [inorder|free|freeN|readfreeN][,stay][,named][,carry][,carryheld][,nextfirst|,nextvalue|,nexttoken][,replyN|,replyfirstN] [path:TRUNK_KEY_JSON|address:TRUNK_KEY_JSON|TRUNK_KEY_JSON|frame+frame[/LETTERS]:TRUNK_KEY_JSON|address+address[/LETTERS]:TRUNK_KEY_JSON]"
                .into(),
        );
    }
    for path in [&args[10], &args[11]] {
        if std::path::Path::new(path).exists() {
            return Err(format!("{path} already exists"));
        }
    }
    let sha = |bytes: &[u8]| {
        Sha256::digest(bytes)
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    };
    let read = |path: &String| std::fs::read(path).map_err(|e| format!("{path}: {e}"));
    let number = |text: &String| text.parse::<u32>().map_err(|e| format!("{text}: {e}"));
    let stream = read(&args[1])?;
    let mask = read(&args[2])?;
    let file = read(&args[3])?;
    let tokens: Vec<u32> = uor_r4_discrete::w2_capacity::parse_uort_tokens(&stream)?
        .into_iter()
        .map(u32::from)
        .collect();
    if mask.len() != tokens.len() || mask.iter().any(|&bit| bit > 1) {
        return Err("the mask must hold one 0 or 1 for each token".into());
    }
    let eligible: Vec<usize> = (0..mask.len()).filter(|&place| mask[place] == 1).collect();
    let vocabulary = number(&args[4])?;
    let window = number(&args[5])? as usize;
    let limit = number(&args[6])? as usize;
    let bos = number(&args[7])?;
    let eos = number(&args[8])?;
    let slots = number(&args[9])? as usize;
    // The order-free count and its passes; the in-order TRAIN with none.
    use uor_r4_discrete::conjunction::free::Update;
    // After a comma, each of: `stay`, a copy slot stays on the place it was
    // reading; `named`, an id read from a place stands in the reply so far
    // as itself where the rows say it; `carry`, an id read from a place is
    // read from the place after the last copied one where that place holds
    // it; `carryheld`, the same only where the row holds a next-token slot;
    // `nextfirst`, a pointer gives way to the row's next-token read where
    // that names another token; `nextvalue`, the same except where the
    // pointer names the end; `nexttoken`, as `nextvalue` and also except
    // where a trusted token slot names the pointer's id; `replyN` or `replyfirstN` (N 1 to 8), a pointer may also anchor on
    // the reply's own last N ids, tried after or before the ids of the
    // question (as `reader-save`).
    let mut choices = args
        .get(12)
        .map(String::as_str)
        .unwrap_or("inorder")
        .split(',');
    let choice = choices.next().unwrap_or("inorder");
    let mut stay = false;
    let mut named = false;
    let mut carry = false;
    let mut carry_held = false;
    let mut next_first = false;
    let mut next_keeps_end = false;
    let mut next_keeps_token = false;
    let mut reply = 0u32;
    let mut reply_first = false;
    for more in choices {
        if let Some(count) = more.strip_prefix("reply") {
            let (first, count) = match count.strip_prefix("first") {
                Some(count) => (true, count),
                None => (false, count),
            };
            reply = number(&count.to_string())?;
            reply_first = first;
            continue;
        }
        match more {
            "stay" => stay = true,
            "named" => named = true,
            "carry" => carry = true,
            "carryheld" => carry_held = true,
            "nextfirst" => next_first = true,
            "nextvalue" => {
                next_first = true;
                next_keeps_end = true;
            }
            "nexttoken" => {
                next_first = true;
                next_keeps_end = true;
                next_keeps_token = true;
            }
            other => return Err(format!("unknown TRAIN choice {other}")),
        }
    }
    let reads = uor_r4_discrete::conjunction::Reads {
        stay,
        named,
        carry,
        carry_held,
        next_first,
        next_keeps_end,
        next_keeps_token,
        ..READS
    };
    let update = match choice {
        "inorder" => Update::InOrder,
        other => match free_update(other) {
            Some(free) => free,
            None => return Err(format!("unknown update {other}")),
        },
    };
    // The trunk tables the forms are keyed by: a kept token at a time
    // (`path:`, `address:`), or by one frame (the bare file). `frame+frame:`
    // keys the forms by one frame and reads the reply so far, the tail and a
    // pointer's word from the trunk as well, or the keys the letters after
    // `/` mark (as `reader-save`).
    let mut rest = None;
    let mut rest_keys = uor_r4_discrete::conjunction::KEYS_ALL;
    let trunk = match args.get(13) {
        None => None,
        Some(text) => {
            use uor_r4_discrete::conjunction::trunk_key::Keyed;
            let (arm, letters, file) = match text.split_once(':') {
                Some((head, file)) => match head.split_once('/') {
                    Some((arm, letters)) => (arm, Some(letters), file),
                    None => (head, None, file),
                },
                None => ("", None, text.as_str()),
            };
            let file = match arm {
                "frame+frame" => {
                    rest = Some(Keyed::Frame);
                    file.to_string()
                }
                "address+address" => {
                    rest = Some(Keyed::Address);
                    format!("address:{file}")
                }
                _ => text.clone(),
            };
            if let (Some(_), Some(letters)) = (rest, letters) {
                rest_keys = key_letters(letters)?;
            }
            Some(trunk_key_file(&file)?)
        }
    };
    let trunk_codes: Vec<u32> = trunk
        .iter()
        .flat_map(|key| key.codes.iter().map(|&code| u32::from(code)))
        .collect();
    let keyed = uor_r4_discrete::conjunction::trained::trunk_tables(
        vocabulary,
        window,
        bos,
        eos,
        trunk.clone(),
        rest,
        rest_keys,
    )
    .map_err(|e| e.to_string())?;

    let started = Instant::now();
    let (host, trained) = Reader::train_reach(
        &tokens,
        &eligible,
        vocabulary,
        window,
        bos,
        eos,
        slots,
        &[],
        limit,
        &[],
        StandBy::Pair,
        BindTable::default(),
        true,
        reads,
        update,
        trunk.clone(),
        rest,
        rest_keys,
        [0, 0, 0, reply as usize, usize::from(reply_first)],
    )
    .map_err(|e| e.to_string())?;
    let host_ms = started.elapsed().as_millis() as u64;
    let (host_bytes, _) = host.to_bytes(1);

    let on_gpu = |reversed: bool, profile: bool| -> Result<_, String> {
        let started = Instant::now();
        let (tables, stats) = device::train(
            &tokens,
            &eligible,
            vocabulary,
            window,
            bos,
            eos,
            slots,
            limit,
            true,
            reversed,
            update,
            &trunk_codes,
            stay,
            named,
            carry,
            carry_held,
            next_first,
            next_keeps_end,
            next_keeps_token,
            reply,
            reply_first,
            profile,
            &keyed,
        )
        .map_err(|e| e.to_string())?;
        let ms = started.elapsed().as_millis() as u64;
        let reader = tables
            .reader_named(
                vocabulary,
                window,
                bos,
                eos,
                slots,
                true,
                trunk.clone(),
                stay,
                named,
                carry,
                carry_held,
                next_first,
                next_keeps_end,
                next_keeps_token,
                rest,
                rest_keys,
            )
            .map_err(|e| e.to_string())?;
        let found = differences(&reader, &host);
        let (bytes, saved) = reader.to_bytes(1);
        Ok((bytes, saved, found, stats, ms))
    };
    let (bytes, saved, found, stats, gpu_ms) = on_gpu(false, false)?;
    // The second run waits for the device after every level and times it.
    let (again_bytes, _, _, profiled, _) = on_gpu(false, true)?;
    let (control_bytes, _, control_found, _, _) = on_gpu(true, false)?;
    // Under the order-free count the control must write the same reader.
    let free = update != Update::InOrder;
    let equal =
        bytes == file && found == Differences::default() && (!free || control_bytes == bytes);
    std::fs::write(&args[10], &bytes).map_err(|e| format!("{}: {e}", args[10]))?;
    let report = serde_json::json!({
        "schema": "uor-r4.discrete-reader-gpu-train/1",
        "copy_stays": stay,
        "copy_carries_the_run": carry,
        "copy_carries_the_run_where_the_row_holds_next": carry_held,
        "next_token_read_before_a_pointer_naming_another": next_first,
        "pointer_naming_the_end_kept": next_keeps_end,
        "pointer_a_token_slot_agrees_with_kept": next_keeps_token,
        "trunk_keys": serde_json::json!({
            "forms_keyed_by_one_trunk_frame": keyed.frame,
            "reply_so_far_keyed_by_a_trunk_frame": keyed.framed_history,
            "other_keys_marks": if rest.is_some() { Some(rest_keys) } else { None },
        }),
        "tokens_sha256": sha(&stream),
        "mask_sha256": sha(&mask),
        "host_reader_file_sha256": sha(&file),
        "host_trained_in_memory_sha256": sha(&host_bytes),
        "host_trained_bytes_are_the_file": host_bytes == file,
        "gpu_reader_sha256": sha(&bytes),
        "gpu_reader_bytes_are_the_file": bytes == file,
        "gpu_reader_bytes_are_the_same_on_a_second_run": bytes == again_bytes,
        "gpu_against_host_every_row_and_slot": found,
        "control_replies_written_last_first_sha256": sha(&control_bytes),
        "control_bytes_differ_from_the_file": control_bytes != file,
        "update": update,
        "control_against_host_every_row_and_slot": control_found,
        "kernel_sha256": device::kernel_hash(),
        "target": format!("{}-{}", std::env::consts::ARCH, std::env::consts::OS),
        "host_trained": trained,
        "gpu_saved": saved,
        "gpu": stats,
        "equal": equal,
        "host_train_ms": host_ms,
        "gpu_ms_with_context_table_load_and_readback": gpu_ms,
    });
    // Set after the report is built, which is as deep as its macro expands.
    let mut report = report;
    report["named_train"] = serde_json::json!({
        "reads_named": named,
        "pointer_reply_anchors": reply,
        "pointer_reply_anchors_first": reply_first,
    });
    report["second_run_waited_for_after_every_level"] = serde_json::json!(profiled);
    std::fs::write(&args[11], report.to_string()).map_err(|e| format!("{}: {e}", args[11]))?;
    println!("{report}");
    if !equal {
        return Err("the GPU-trained reader is not the host-trained reader".into());
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let done = if args.first().map(String::as_str) == Some("m2-format") {
        m2_format(&args)
    } else if args.first().map(String::as_str) == Some("m2-reword") {
        m2_reword(&args)
    } else if args.first().map(String::as_str) == Some("m2-stated") {
        m2_stated(&args)
    } else if args.first().map(String::as_str) == Some("reader-route") {
        reader_route(&args)
    } else if args.first().map(String::as_str) == Some("reader-told") {
        reader_told(&args)
    } else if args.first().map(String::as_str) == Some("slot-trace") {
        slot_trace(&args)
    } else if args.first().map(String::as_str) == Some("walk-trace") {
        walk_trace(&args)
    } else if args.first().map(String::as_str) == Some("form-census") {
        form_census(&args)
    } else if args.first().map(String::as_str) == Some("key-trace") {
        key_trace(&args)
    } else if args.first().map(String::as_str) == Some("ends-trace") {
        ends_trace(&args)
    } else if args.first().map(String::as_str) == Some("reader-gpu") {
        reader_gpu(&args)
    } else if args.first().map(String::as_str) == Some("reader-gpu-routed") {
        reader_gpu_routed(&args)
    } else if args.first().map(String::as_str) == Some("reader-gpu-train") {
        reader_gpu_train(&args)
    } else if matches!(
        args.first().map(String::as_str),
        Some(
            "reader-save" | "reader-replies" | "reader-replay" | "reader-form-rows" | "bind-census",
        )
    ) {
        reader(&args)
    } else {
        run(&args)
    };
    match done {
        Ok(()) => ExitCode::SUCCESS,
        Err(message) => {
            eprintln!("conjunction-probe: {message}");
            ExitCode::FAILURE
        }
    }
}
