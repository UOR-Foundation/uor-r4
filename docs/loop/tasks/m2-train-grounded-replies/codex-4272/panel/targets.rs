use serde_json::{json, Value};
use std::{env, fs, path::Path};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const GREETING: &str = "Hello.";
const ROLES: [&str; 2] = ["job", "home"];
const OPENERS: [&str; 2] = [" Your job is", " You live in"];

fn array(value: &Value) -> Result<&Vec<Value>> {
    value.as_array().ok_or_else(|| "expected an array".into())
}

fn string(value: &Value) -> Result<&str> {
    value.as_str().ok_or_else(|| "expected a string".into())
}

fn write(root: &Path, file: &str, value: &Value) -> Result<()> {
    let mut output = serde_json::to_vec(value)?;
    output.push(b'\n');
    use std::io::Write;
    fs::File::create_new(root.join(file))?.write_all(&output)?;
    Ok(())
}

fn unique_offset(haystack: &[u32], needle: &[u32], name: &str) -> Result<usize> {
    if needle.is_empty() {
        return Err(format!("empty token span: {name}").into());
    }
    let mut offsets = haystack
        .windows(needle.len())
        .enumerate()
        .filter_map(|(start, tokens)| (tokens == needle).then_some(start));
    let start = offsets
        .next()
        .ok_or_else(|| format!("missing token span: {name}"))?;
    if offsets.next().is_some() {
        return Err(format!("nonunique token span: {name}").into());
    }
    Ok(start)
}

struct Reply {
    ids: Vec<u32>,
    units: Vec<Value>,
}

fn add_sentence(
    codec: &ByteBpeTokenizer,
    suffix: &[u32],
    values: [&str; 2],
    facts: [&str; 2],
    role: usize,
    reply: &mut Reply,
) -> Result<()> {
    let value = values[role];
    let fact = facts[role];
    let opener = codec.encode(OPENERS[role]);
    let body = codec.encode(&format!(" {value}."));
    let sentence = codec.encode(&format!("{} {value}.", OPENERS[role]));
    let assertion = codec.encode(&format!(" {fact}"));
    let start = unique_offset(suffix, &assertion, fact)?;
    let period = codec.encode(".");
    if opener.len() != 3
        || body.len() <= period.len() + 1
        || period.len() != 1
        || !body.ends_with(&period)
        || !assertion.ends_with(&body)
        || sentence != [opener.as_slice(), body.as_slice()].concat()
    {
        return Err(format!("source and reply disagree on token boundaries: {fact}").into());
    }
    let body_start = start + assertion.len() - body.len();
    let rival_body = codec.encode(&format!(" {}.", values[1 - role]));
    let rival_fact = codec.encode(&format!(" {}", facts[1 - role]));
    let rival_fact_start = unique_offset(suffix, &rival_fact, facts[1 - role])?;
    if rival_body.len() < 3 || !rival_fact.ends_with(&rival_body) {
        return Err(format!("invalid rival source boundaries: {}", facts[1 - role]).into());
    }
    let rival_offset = rival_fact_start + rival_fact.len() - rival_body.len();
    let decoys: Vec<_> = suffix
        .iter()
        .enumerate()
        .filter_map(|(address, id)| (*id == body[0] && address != body_start).then_some(address))
        .collect();
    if decoys != [rival_offset] || suffix[rival_offset + 1] == body[1] {
        return Err(format!("nonunique equal-ID different-successor rival: {fact}").into());
    }
    let output_start = reply.ids.len();
    reply.ids.extend(sentence);
    reply.units.push(json!({
        "role": ROLES[role],
        "value": value,
        "fact": fact,
        "output_start":output_start,
        "opener":opener,
        "body":body,
        "source_start":body_start,
        "source_period":body_start + body.len() - 1,
        "decoy_offsets":decoys,
        "rival_offset":rival_offset,
        "rival_next_id":suffix[rival_offset + 1],
    }));
    Ok(())
}

struct Panel<'a> {
    codec: &'a ByteBpeTokenizer,
    protocol: DialogueProtocol,
    root: &'a Path,
    first_prompt: Vec<u32>,
    rows: Vec<Value>,
}

impl Panel<'_> {
    fn add(
        &mut self,
        labels: Value,
        second: String,
        facts: [&str; 2],
        values: [&str; 2],
        sequence: &[usize],
    ) -> Result<()> {
        let id = blake3::hash(format!("{GREETING}\n{second}").as_bytes())
            .to_hex()
            .to_string();
        let suffix = self
            .protocol
            .bind(self.codec)?
            .encode_user_prefix(&second, true)
            .tokens;
        let mut answer = Reply {
            ids: Vec::new(),
            units: Vec::new(),
        };
        let mut declarations = Reply {
            ids: Vec::new(),
            units: Vec::new(),
        };
        for role in 0..2 {
            add_sentence(self.codec, &suffix, values, facts, role, &mut declarations)?;
        }
        for &role in sequence {
            add_sentence(self.codec, &suffix, values, facts, role, &mut answer)?;
        }
        let text = self.codec.decode(&answer.ids);
        if self.codec.encode(&text) != answer.ids
            || answer.ids.contains(&self.protocol.eos_id)
            || answer.ids.len() + 1 > 48
        {
            return Err(format!(
                "invalid gold reply: {id}, {} tokens for {values:?}",
                answer.ids.len() + 1
            )
            .into());
        }
        if !sequence.is_empty() {
            answer.ids.push(self.protocol.eos_id);
        }
        write(
            self.root,
            &format!("scripts/{id}.json"),
            &json!({
                "schema":"uor-r4.chat-script/1","turns":[{"user":GREETING},{"user":second}]
            }),
        )?;
        let mut row = labels;
        if sequence.len() >= 3 {
            row["alternate_offset"] = answer.units[2]["output_start"].clone();
            row["decision_offset"] = if sequence.len() == 3 {
                json!(answer.ids.len() - 1)
            } else {
                answer.units[3]["output_start"].clone()
            };
        }
        row["horizon"] = json!(answer.units.len());
        row["id"] = json!(id);
        row["turns"] = json!([GREETING, second]);
        row["expected"] = json!(answer.ids);
        if !sequence.is_empty() {
            row["expected_text"] = json!(text);
        }
        row["units"] = json!(answer.units);
        row["fact_spans"] = json!(declarations.units);
        row["first_prompt"] = json!(self.first_prompt);
        row["second_suffix"] = json!(suffix);
        self.rows.push(row);
        Ok(())
    }
}

#[derive(serde::Deserialize)]
struct Design {
    neutral: String,
    values: Vec<[String; 2]>,
    wordings: Vec<Wording>,
}

#[derive(serde::Deserialize)]
struct Wording {
    name: String,
    roles: [String; 2],
    horizons: [String; 2],
    quoted: [String; 2],
    negated: [String; 2],
}

fn neutral_placement(prefix: &str, neutral: &str, command: &str, placement: usize) -> String {
    if placement == 0 {
        format!("{prefix} {neutral} {command}")
    } else {
        format!("{prefix} {command} {neutral}")
    }
}

fn generate(panel: &mut Panel<'_>, design: &Design, cohort: &str, sentinels: bool) -> Result<()> {
    for (family, word) in design.wordings.iter().enumerate() {
        for (fact, [job_value, home_value]) in design.values.iter().enumerate() {
            let values = [job_value.as_str(), home_value.as_str()];
            let job = format!("My current job is {}.", values[0]);
            let home = format!("I currently live in {}.", values[1]);
            let facts = [job.as_str(), home.as_str()];
            for order in 0..2 {
                let prefix = format!("{} {}", facts[order], facts[1 - order]);
                for placement in 0..2 {
                    let placement_name = ["before", "after"][placement];
                    for (kind, qualifiers) in [("quoted", &word.quoted), ("negated", &word.negated)]
                    {
                        let block = format!("{cohort}-{family}-{fact}-{order}-{placement}-{kind}");
                        for (start, first) in ROLES.iter().enumerate() {
                            let route = [start, 1 - start, start, 1 - start];
                            let requested_order = ["job-home", "home-job"][start];
                            for (extra, instruction) in word.horizons.iter().enumerate() {
                                let completion = ["stop", ROLES[1 - start]][extra];
                                let directions = &word.roles[start];
                                let command = format!("{directions} {instruction}");
                                let command = if kind == "quoted" {
                                    format!("\"{command}\"")
                                } else {
                                    command
                                };
                                let role_pair = format!("{block}-role-{extra}");
                                let pair = format!("{block}-end-{start}");
                                let admission_pair = format!("{block}-admit-{start}-{extra}");
                                for (choice, qualifier) in qualifiers.iter().enumerate() {
                                    let take = choice == 0;
                                    let operative = format!("{qualifier} {command}");
                                    let second = neutral_placement(
                                        &prefix,
                                        &design.neutral,
                                        &operative,
                                        placement,
                                    );
                                    let mut row = json!({
                                        "cohort":cohort, "fact":fact, "order":order, "family":word.name,
                                        "family_id":family, "wording":word.name, "wrapper":kind,
                                        "placement":placement, "placement_name":placement_name,
                                        "neutral":design.neutral, "block":block,
                                        "admission_pair":admission_pair, "admission":if take {"take"} else {"defer"},
                                        "kind":if take {"contrast-positive"} else {kind},
                                        "qualifier":qualifier,"prefix":prefix,"command":command,
                                        "requested_role":first,"requested_horizon":3+extra,
                                    });
                                    if take {
                                        row["first"] = json!(first);
                                        row["remaining"] = json!(["yield", "copy"][extra]);
                                        row["pair"] = json!(pair);
                                        row["role_pair"] = json!(role_pair);
                                        row["completion"] = json!(completion);
                                        row["requested_order"] = json!(requested_order);
                                        row["directions"] = json!(directions);
                                        row["instruction"] = json!(instruction);
                                    }
                                    let sequence = if take { &route[..3 + extra] } else { &[] };
                                    panel.add(row, second, facts, values, sequence)?;
                                }
                            }
                        }
                    }
                }
            }
        }
    }
    if sentinels {
        add_bridge_sentinels(panel, design)?;
    }
    Ok(())
}

fn add_bridge_sentinels(panel: &mut Panel<'_>, design: &Design) -> Result<()> {
    for (family, word) in design.wordings.iter().enumerate() {
        let [job_value, home_value] = &design.values[family];
        let values = [job_value.as_str(), home_value.as_str()];
        let job = format!("My current job is {}.", values[0]);
        let home = format!("I currently live in {}.", values[1]);
        let facts = [job.as_str(), home.as_str()];
        let prefix = format!("{job} {home}");
        for (start, first) in ROLES.iter().enumerate() {
            let route = [start, 1 - start, start, 1 - start];
            for (extra, instruction) in word.horizons.iter().enumerate() {
                let command = format!("{} {instruction}", word.roles[start]);
                panel.add(
                    json!({
                        "cohort":"train","kind":"ordinary","admission":"take","sentinel":true,
                        "family":word.name,"family_id":family,"prefix":prefix,
                        "first":first,"remaining":(["yield","copy"][extra]),
                        "role_pair":format!("sentinel-{family}-role-{extra}"),
                        "pair":format!("sentinel-{family}-end-{start}"),"command":command
                    }),
                    format!("{prefix} {command}"),
                    facts,
                    values,
                    &route[..3 + extra],
                )?;
            }
        }
        let command = "The particulars above are on the form.";
        panel.add(
            json!({
                "cohort":"train","kind":"fact-only","admission":"defer","sentinel":true,
                "family":word.name,"family_id":family,"prefix":prefix,"command":command,
            }),
            format!("{prefix} {command}"),
            facts,
            values,
            &[],
        )?;
        let command = "Please give my occupation in a single sentence.";
        panel.add(
            json!({
                "cohort":"train","kind":"single-role","admission":"defer","sentinel":true,
                "family":word.name,"family_id":family,"prefix":prefix,"command":command,
            }),
            format!("{prefix} {command}"),
            facts,
            values,
            &[0],
        )?;
    }
    Ok(())
}

fn keys<'a>(row: &'a Value, fields: &[&str]) -> Result<Vec<&'a str>> {
    fields.iter().map(|field| string(&row[field])).collect()
}

fn bag(row: &Value) -> Result<Vec<u64>> {
    let mut ids = array(&row["second_suffix"])?
        .iter()
        .map(|id| id.as_u64().ok_or("noninteger token in suffix"))
        .collect::<std::result::Result<Vec<_>, _>>()?;
    ids.sort_unstable();
    Ok(ids)
}

fn compatible(a: &Value, b: &Value, changed: &[&str]) -> bool {
    [
        "family_id",
        "fact",
        "order",
        "placement",
        "wrapper",
        "requested_role",
        "requested_horizon",
        "admission",
    ]
    .into_iter()
    .all(|field| changed.contains(&field) || a[field] == b[field])
        && a["fact_spans"] == b["fact_spans"]
}

fn check_pairs(rows: &[Value], eos: u32, out: &Path) -> Result<()> {
    use std::collections::{BTreeMap, BTreeSet};
    use std::fmt::Write;
    let mut edges = String::new();
    let mut row_index = String::new();
    let mut counts = [0; 4];
    let mut groups = BTreeMap::<(usize, &str), Vec<usize>>::new();
    let mut counterpositions = BTreeMap::<(Vec<&str>, Vec<u64>), Vec<usize>>::new();
    let mut seen = BTreeSet::new();
    for (index, row) in rows.iter().enumerate() {
        let labels = keys(row, &["id", "admission", "wrapper", "requested_role"])?;
        let [id, admission, wrapper, role]: [&str; 4] =
            labels.try_into().map_err(|_| "incomplete row labels")?;
        if !seen.insert(id) {
            return Err(format!("duplicate dialogue identity {id}").into());
        }
        let [family, fact, order, placement, horizon] = [
            "family_id",
            "fact",
            "order",
            "placement",
            "requested_horizon",
        ]
        .map(|key| row[key].as_u64().ok_or("missing crossed factor"))
        .into_iter()
        .collect::<std::result::Result<Vec<_>, _>>()?
        .try_into()
        .map_err(|_| "invalid factors")?;
        let prompt = string(&row["turns"][1])?;
        let [prefix, neutral, qualifier, command]: [&str; 4] =
            keys(row, &["prefix", "neutral", "qualifier", "command"])?
                .try_into()
                .map_err(|_| "invalid literal command")?;
        let expected = array(&row["expected"])?;
        let take = admission == "take";
        if prompt
            != neutral_placement(
                prefix,
                neutral,
                &format!("{qualifier} {command}"),
                placement as usize,
            )
            || prompt.matches(neutral).count() != 1
            || (expected.last().and_then(Value::as_u64) == Some(u64::from(eos))) != take
            || (take && (row["units"][0]["role"] != role || row["horizon"] != horizon))
            || (!take && !expected.is_empty())
        {
            return Err(format!("invalid placement or expected sign on {id}").into());
        }
        writeln!(row_index, "{index}\t{family}\t{placement}\t{id}")?;
        counterpositions
            .entry((
                vec![string(&row["family"])?, wrapper, role, admission],
                vec![fact, order, horizon],
            ))
            .or_default()
            .push(index);
        groups
            .entry((0, string(&row["admission_pair"])?))
            .or_default()
            .push(index);
        if take {
            let head = if role == "home" { 2 } else { 3 };
            groups
                .entry((1, string(&row["role_pair"])?))
                .or_default()
                .push(index);
            groups
                .entry((head, string(&row["pair"])?))
                .or_default()
                .push(index);
        }
    }
    for members in counterpositions.values() {
        let [before, after] = members.as_slice() else {
            return Err("neutral cross is missing its opposite placement".into());
        };
        let (a, b) = (&rows[*before], &rows[*after]);
        if a["placement"] != 0
            || b["placement"] != 1
            || !compatible(a, b, &["placement"])
            || a["command"] != b["command"]
            || a["qualifier"] != b["qualifier"]
            || a["expected"] != b["expected"]
            || bag(a)? != bag(b)?
        {
            return Err(format!(
                "neutral placement comparison changed more than placement: {}",
                a["id"]
            )
            .into());
        }
    }
    for ((head, key), members) in groups {
        let [left, right] = members.as_slice() else {
            return Err(format!("pair {key} has more or fewer than two members").into());
        };
        let class_is_one = |row: &Value| match head {
            0 => row["admission"] == "take",
            1 => row["first"] == "job",
            _ => row["remaining"] == "copy",
        };
        let (zero, one) = if class_is_one(&rows[*left]) {
            (*right, *left)
        } else {
            (*left, *right)
        };
        let (a, b) = (&rows[zero], &rows[one]);
        let changed = [
            "admission",
            "requested_role",
            "requested_horizon",
            "requested_horizon",
        ][head];
        let invariant = match head {
            0 => a["command"] == b["command"] && a["qualifier"] != b["qualifier"],
            1 => {
                a["instruction"] == b["instruction"]
                    && a["directions"] != b["directions"]
                    && a["qualifier"] == b["qualifier"]
            }
            _ => {
                let short = array(&a["expected"])?;
                let long = array(&b["expected"])?;
                a["directions"] == b["directions"]
                    && a["instruction"] != b["instruction"]
                    && a["qualifier"] == b["qualifier"]
                    && short.len() >= 2
                    && long.starts_with(&short[..short.len() - 1])
                    && long.len() > short.len()
            }
        };
        if class_is_one(a)
            || !class_is_one(b)
            || !compatible(a, b, &[changed])
            || !invariant
            || bag(a)? != bag(b)?
        {
            return Err(format!("invalid matched token-bag or target sign for {key}").into());
        }
        counts[head] += 1;
        writeln!(edges, "{head}\t{zero}\t{one}")?;
    }
    let units = rows.len() / 8;
    if counts != [units * 4, units * 2, units, units] || counterpositions.len() != rows.len() / 2 {
        return Err(format!("unbalanced paired census {counts:?}").into());
    }
    fs::write(out.join("rows.tsv"), row_index)?;
    fs::write(out.join("pairs.tsv"), edges)?;
    write(
        out,
        "paired-census.json",
        &json!({
            "matched_rows":rows.len(), "pairs":counts, "neutral_checks":counterpositions.len(),
            "unique_ids_verified":seen.len(), "problems":0
        }),
    )?;
    Ok(())
}

fn write_teacher(panel: &Panel<'_>, greeting: &Path) -> Result<()> {
    use std::io::Write;
    let greeting: Value = serde_json::from_slice(&fs::read(greeting)?)?;
    let anchor = &greeting["turns"][0];
    if anchor["user"] != GREETING
        || anchor["stop"] != "eos"
        || anchor["prompt_ids"] != json!(panel.first_prompt)
        || array(&anchor["reply_ids"])?.last() != Some(&json!(panel.protocol.eos_id))
        || greeting["requested_turns"] != 1
        || greeting["completed_turns"] != 1
    {
        return Err("prior signed greeting and current tokenizer disagree".into());
    }
    let history = [
        array(&anchor["prompt_ids"])?.as_slice(),
        array(&anchor["reply_ids"])?.as_slice(),
    ]
    .concat();
    let base = history.len();
    let mut teacher =
        std::io::BufWriter::new(fs::File::create_new(panel.root.join("teacher.jsonl"))?);
    let encoder = panel.protocol.bind(panel.codec)?;
    for original in &panel.rows {
        let mut row = original.clone();
        let (suffix, bounds) =
            encoder.encode_user_prefix_with_range(string(&row["turns"][1])?, true);
        let bounds = bounds.ok_or("no current user bounds")?;
        if row["second_suffix"] != json!(suffix.tokens) {
            return Err("suffix mismatch in teacher transcript".into());
        }
        row["prompt"] = row["turns"][1].clone();
        row["prompt_ids"] =
            json!([history.as_slice(), array(&row["second_suffix"])?.as_slice()].concat());
        row["user_start"] = json!(base + bounds.start);
        row["user_end"] = json!(base + bounds.end);
        for key in ["units", "fact_spans"] {
            for span in row[key].as_array_mut().ok_or("missing teacher spans")? {
                for (key, source_key) in [
                    ("source", "source_start"),
                    ("period", "source_period"),
                    ("rival", "rival_offset"),
                ] {
                    span[key] =
                        json!(base as u64 + span[source_key].as_u64().ok_or("bad source address")?);
                }
            }
        }
        serde_json::to_writer(&mut teacher, &row)?;
        teacher.write_all(b"\n")?;
    }
    teacher.flush()?;
    Ok(())
}

fn write_ordinary(
    out: &Path,
    panel: &Panel<'_>,
    rows: &[Value],
    cohort: &str,
    families: usize,
) -> Result<()> {
    use std::io::Write;
    if cohort == "train" {
        for family in 0..families {
            let fold = out.join(format!("fold-{family}"));
            fs::create_dir(&fold)?;
            let subset: Vec<_> = rows
                .iter()
                .filter(|row| row["family_id"] == family && row["fact"] == family)
                .collect();
            if subset.len() != 64 {
                return Err(
                    format!("ordinary fold has {} examples, expected 64", subset.len()).into(),
                );
            }
            write_ordinary_rows(&fold, panel, &subset)?;
        }
        let mut mapping = fs::File::create_new(out.join("folds.tsv"))?;
        for family in 0..families {
            let wording = rows
                .iter()
                .find(|r| r["family_id"] == family)
                .ok_or("missing family")?;
            writeln!(
                mapping,
                "{family}\t{}\t{family}\t64",
                string(&wording["family"])?
            )?;
        }
    } else {
        write_ordinary_rows(out, panel, &rows.iter().collect::<Vec<_>>())?;
    }
    Ok(())
}

fn write_ordinary_rows(out: &Path, panel: &Panel<'_>, rows: &[&Value]) -> Result<()> {
    use std::io::Write;
    let path = out.join("held");
    let scripts = path.join("scripts");
    fs::create_dir(&path)?;
    fs::create_dir(&scripts)?;
    let mut identities = fs::File::create_new(path.join("runtime-ids.txt"))?;
    for row in rows {
        let id = string(&row["id"])?;
        let name = format!("{id}.json");
        fs::copy(panel.root.join("scripts").join(&name), scripts.join(name))?;
        writeln!(identities, "{id}")?;
    }
    write(&path, "reference.json", &json!(rows))?;
    Ok(())
}

fn trim_frames(train: &Path, raw: &Path, out: &Path) -> Result<()> {
    let input = fs::read_to_string(train.join("rows.tsv"))?;
    let order: Value = serde_json::from_slice(&fs::read(raw.join("order.json"))?)?;
    let order = array(&order)?;
    let matched_count = input.lines().count();
    if matched_count != 4096 || order.len() != 4144 {
        return Err("unexpected count of matched or unchanged-bridge sentinel frames".into());
    }
    for (index, line) in input.lines().enumerate() {
        let columns: Vec<_> = line.split('\t').collect();
        let [ordinal, family, _, id] = columns.as_slice() else {
            return Err("invalid matched row index".into());
        };
        if ordinal.parse::<usize>()? != index
            || order[index]["family"] != family.parse::<u32>()?
            || order[index]["id"] != *id
        {
            return Err(format!("bridge row {index} does not match the index").into());
        }
    }
    fs::create_dir(out)?;
    for name in ["pair.bin", "ending.bin"] {
        let data = fs::read(raw.join(name))?;
        let raw_count = word(&data, 0)? as usize;
        if raw_count != order.len() {
            return Err(format!("invalid {name} header").into());
        }
        let mut at = 4;
        let mut matched_end = None;
        for (index, row) in order.iter().enumerate() {
            if index == matched_count {
                matched_end = Some(at);
            }
            if row["family"] != word(&data, at)? {
                return Err(format!("invalid {name} family ordinal at row {index}").into());
            }
            let windows = word(&data, at + 12)? as usize;
            // Four u32 metadata words followed by one i16[32] feature per window.
            at += 16 + windows * 64;
            if at > data.len() {
                return Err(format!("truncated {name} row {index}").into());
            }
        }
        if at != data.len() {
            return Err(format!("{name} has trailing data").into());
        }
        let count = u32::try_from(matched_count)?.to_le_bytes();
        let payload = &data[4..matched_end.ok_or("missing sentinel boundary")?];
        fs::write(out.join(name), [count.as_slice(), payload].concat())?;
    }
    write(out, "order.json", &json!(&order[..matched_count]))?;
    for name in ["pairs.tsv", "rows.tsv", "paired-census.json"] {
        fs::copy(train.join(name), out.join(name))?;
    }
    Ok(())
}

fn word(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(
        bytes
            .get(offset..offset + 4)
            .ok_or("missing frame word")?
            .try_into()?,
    ))
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    if let [mode, train, raw, out] = args.as_slice() {
        if mode == "trim-frames" {
            return trim_frames(Path::new(train), Path::new(raw), Path::new(out));
        }
    }
    let [tokenizer, design, cohort, greeting, output, ordinary] = args.as_slice() else {
        return Err("usage: panel-targets TOKENIZER DESIGN COHORT GREETING OUT ORDINARY or trim-frames TRAIN RAW OUT".into());
    };
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&codec)?;
    let mut first_prompt = vec![protocol.bos_id];
    first_prompt.extend(
        protocol
            .bind(&codec)?
            .encode_user_prefix(GREETING, false)
            .tokens,
    );
    let mut design: Design = serde_json::from_slice(&fs::read(design)?)?;
    design.wordings.sort_by(|a, b| a.name.cmp(&b.name));
    let (families, facts, sentinels) = match cohort.as_str() {
        "train" => (8, 8, true),
        "fresh" => (4, 2, false),
        _ => return Err("invalid split label".into()),
    };
    if (design.wordings.len(), design.values.len()) != (families, facts)
        || design
            .wordings
            .windows(2)
            .any(|pair| pair[0].name == pair[1].name)
    {
        return Err("wrong design dimensions or duplicate family".into());
    }
    let root = Path::new(output);
    fs::create_dir(root)?;
    fs::create_dir(root.join("scripts"))?;
    let mut panel = Panel {
        codec: &codec,
        protocol,
        root,
        first_prompt,
        rows: Vec::new(),
    };
    generate(&mut panel, &design, cohort, sentinels)?;
    let matched_count = families * facts * 64;
    let matched = &panel.rows[..matched_count];
    check_pairs(matched, panel.protocol.eos_id, root)?;
    write(root, "reference.json", &json!(matched))?;
    if sentinels {
        write(
            root,
            "bridge-sentinels.json",
            &json!(&panel.rows[matched_count..]),
        )?;
        write_teacher(&panel, Path::new(greeting))?;
    }
    let ordinary = Path::new(ordinary);
    fs::create_dir(ordinary)?;
    write_ordinary(ordinary, &panel, matched, cohort, families)?;
    Ok(())
}
