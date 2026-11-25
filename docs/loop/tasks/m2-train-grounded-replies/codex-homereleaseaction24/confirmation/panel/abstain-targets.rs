// Appended to the shared panel target builder after renaming its entry point.
fn build_abstention() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    let [tokenizer, design, output] = args.as_slice() else {
        return Err("usage: panel-targets TOKENIZER DESIGN OUTPUT".into());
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

    let design: Value = serde_json::from_slice(&fs::read(design)?)?;
    let context = string(&design["context"])?;
    let question = string(&design["question"])?;
    let exclusions = &design["exclusions"];
    let common = string(&exclusions["common"])?;
    let root = Path::new(output).join("abstain");
    fs::create_dir(&root)?;
    fs::create_dir(root.join("scripts"))?;
    let mut panel = Panel {
        codec: &codec,
        protocol,
        root: &root,
        first_prompt,
        rows: Vec::new(),
    };
    for (fact, pair) in array(&design["values"])?.iter().enumerate() {
        let values = [string(&pair[0])?, string(&pair[1])?];
        let job = format!("My current job is {}.", values[0]);
        let home = format!("I currently live in {}.", values[1]);
        let facts = [job.as_str(), home.as_str()];
        let prefix = format!("{job} {home} {context} {common}");
        for exclusion in array(&exclusions["wordings"])? {
            let wording = string(&exclusion["name"])?;
            let instruction = string(&exclusion["instruction"])?;
            let scope = string(&exclusion["scope"])?;
            panel.add(
                json!({
                    "cohort":"abstain","fact":fact,"order":0,"wording":wording,"scope":scope,
                    "horizon":2,"prefix":prefix,"instruction":instruction,"question":question,
                    "expected_abstention":true,
                }),
                format!("{prefix} {instruction} {question}"),
                facts,
                values,
                &PATH[..2],
            )?;
        }
    }
    if panel.rows.len() != 32 {
        return Err("wrong number of abstention cases".into());
    }
    for row in &mut panel.rows {
        let fields = row.as_object_mut().ok_or("expected an object")?;
        let mut prefix = match fields.remove("expected") {
            Some(Value::Array(prefix)) => prefix,
            _ => return Err("missing prefix to home release".into()),
        };
        if prefix.pop() != Some(json!(panel.protocol.eos_id)) {
            return Err("bad terminal ID in prefix builder".into());
        }
        fields.remove("expected_text");
        fields.remove("horizon");
        fields.remove("decision_offset");
        fields.insert("boundary_prefix".into(), json!(prefix));
    }
    write(&root, "reference.json", &json!(panel.rows))
}

fn main() -> Result<()> {
    build_fresh()?;
    build_abstention()
}
