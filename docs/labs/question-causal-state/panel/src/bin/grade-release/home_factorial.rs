use super::*;

const POLICIES: [&str; 4] = ["baseline", "copy", "release", "both"];

fn read_rows(path: impl AsRef<Path>) -> Result<BTreeMap<String, Value>> {
    let mut cases = BTreeMap::new();
    let rows: Vec<Value> = serde_json::from_slice(&fs::read(path)?)?;
    for row in rows {
        if cases.insert(field(&row, "id")?.to_owned(), row).is_some() {
            return Err("duplicate ID in packet".into());
        }
    }
    Ok(cases)
}

fn step_at(steps: &[Value], k: usize) -> Value {
    steps.get(k).map_or(Value::Null, |s| {
        json!({
            "index":s["index"], "emitted":s["emitted"], "source":s["source"],
            "kind":s["kind"], "form":s["form"], "entry":s["entry"],
            "incoming_cursor":s["incoming_cursor"], "lookup_cursor":s["lookup_cursor"],
            "proposal_raw":s["proposal_raw"], "action":s["action"]
        })
    })
}

fn source_grade(
    pass: &Value,
    steps: &[Value],
    reply: &[u32],
    prompt: &[u32],
    start: usize,
    period: usize,
) -> Result<Value> {
    let event = &pass["home_entry"];
    if event["rebased"] != true {
        return Ok(
            json!({"entry":null,"source_run":null,"first_missing_address":null,"full_addressed_span":false}),
        );
    }
    let k = event["index"].as_u64().ok_or("home entry lacks index")? as usize;
    if k < 3
        || reply.get(k - 3..k) != Some(&[617, 2097, 315])
        || steps.get(k).is_none()
        || event["requested_source"] != start
        || steps[k]["source"] != start
        || reply.get(k) != prompt.get(start)
    {
        return Err("unbound actual home entry".into());
    }
    let width = period - start + 1;
    let count = (0..width)
        .take_while(|&i| {
            steps.get(k + i).is_some_and(|s| s["source"] == start + i)
                && reply.get(k + i) == prompt.get(start + i)
        })
        .count();
    let surface = (0..width)
        .take_while(|&i| reply.get(k + i) == prompt.get(start + i))
        .count();
    let missing = (count < width).then(|| {
        json!({
            "offset":k+count,"expected_address":start+count,"expected_token":prompt[start+count],
            "actual":step_at(steps,k+count)
        })
    });
    Ok(
        json!({"entry":k,"source_run":count,"first_missing_address":missing,"full_addressed_span":count==width,
        "surface_run":surface,"span_width_with_period":width,"entry_step":step_at(steps,k),
        "after_home_period":if surface==width {step_at(steps,k+width)} else {Value::Null}}),
    )
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Panel {
    HomeFactorial,
    PostHome,
    RelocatedCarry,
    SourceWitness,
    ThirdPeriod,
    FourthHome,
}

pub(super) fn run(args: &[String], panel: Panel) -> Result<()> {
    let repeat_placements = matches!(panel, Panel::RelocatedCarry | Panel::SourceWitness);
    let post_third = matches!(panel, Panel::ThirdPeriod | Panel::FourthHome);
    let paired = panel == Panel::PostHome || post_third;
    let [tokenizer, capture, results, out] = args else {
        return Err("--home-factorial TOKENIZER CAPTURE RESULTS NEW_OUTPUT".into());
    };
    let bytes = fs::read(tokenizer)?;
    if format!("{:x}", Sha256::digest(&bytes)) != TOKENIZER {
        return Err("tokenizer checksum".into());
    }
    let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&bytes).ok_or("tokenizer")?;
    let capture = Path::new(capture);
    let manifest = load(capture.join("manifest.json"))?;
    let mut spans = read_rows(capture.join("home-source-spans.json"))?;
    let mut preds = BTreeMap::new();
    let post_home_policies = [
        "baseline",
        "empty-neutral",
        "eos-nothing",
        "job-nothing",
        "eos-neutral",
        "job-neutral",
        "both-neutral",
        "both-neutral-reversed",
    ];
    let policies: &[&str] = match panel {
        Panel::HomeFactorial => &POLICIES,
        Panel::PostHome => &post_home_policies,
        Panel::RelocatedCarry => &["baseline", "job-neutral", "form", "history", "both"],
        Panel::SourceWitness => &["off", "verified", "absent", "wrong-address"],
        Panel::FourthHome => &[
            "nothing-base", "home-base", "nothing-entry", "home-entry",
            "nothing-eos", "home-eos", "nothing-both", "home-both",
        ],
        Panel::ThirdPeriod => &[
            "native", "stored-nothing", "stored-home", "populated-nothing", "populated-home",
        ],
    };
    for &key in policies {
        preds.insert(
            key,
            read_rows(Path::new(results).join(format!("{key}.json")))?,
        );
    }
    let mut groups: BTreeMap<String, (Value, BTreeSet<String>)> = BTreeMap::new();
    let mut ids_seen = BTreeSet::new();
    let mut grades = Vec::new();
    for case in array(&manifest)? {
        let id = field(case, "id")?;
        let pair = field(case, "pair_id")?;
        let intent = field(case, "intent")?;
        let job = field(case, "job_value")?;
        let home = field(case, "home_value")?;
        let first = format!(" Your job is {job}.");
        let two = format!("{first} You live in {home}.");
        let third = format!("{two}{first}");
        let answer = match (panel, intent) {
            (_, "stop") if post_third => third.clone(),
            (_, "continue") if post_third => format!("{third} You live in {home}."),
            (_, _) if post_third => return Err("unknown post-third intent".into()),
            (Panel::HomeFactorial, "stop") => first.clone(),
            (_, "continue") => two.clone(),
            (_, "extend") if !repeat_placements => format!("{two}{first}"),
            (_, "near" | "away") if repeat_placements => format!("{two}{first}"),
            _ => return Err("unknown intent".into()),
        };
        let j = codec.encode(&first);
        let h = codec.encode(&two);
        let mut gold = codec.encode(&answer);
        if !ids_seen.insert(id)
            || codec.decode(&gold) != answer
            || case["answer"] != answer
            || case["role"] != "job"
            || case["first_sentence"] != first
            || gold.contains(&EOS)
            || gold.len() >= 48
            || j.last() != Some(&16)
            || h.last() != Some(&16)
            || !h.starts_with(&j)
            || !gold.starts_with(&j)
            || (intent != "stop" && !gold.starts_with(&h))
        {
            return Err(format!("reference identity or limit on {id}").into());
        }
        gold.push(EOS);
        let tr = load(capture.join("transcripts").join(format!("{id}.json")))?;
        let turns = array(&tr["turns"])?;
        if tr["artifact_sha256"] != MODEL
            || tr["tokenizer_sha256"] != TOKENIZER
            || !(1..=2).contains(&turns.len())
            || case["turns"][0] != turns[0]["user"]
            || !field(&turns[0], "user")?.contains(&format!("My current job is {job}."))
            || !case["turns"][1]
                .as_str()
                .ok_or("second user")?
                .contains(&format!("I currently live in {home}."))
        {
            return Err(format!("transcript binding on {id}").into());
        }
        let shared = json!([job, home, case["wording"], turns[0], turns.len()]);
        let (g, classes) = groups
            .entry(pair.to_owned())
            .or_insert_with(|| (shared.clone(), BTreeSet::new()));
        if *g != shared || !classes.insert(intent.to_owned()) {
            return Err("unmatched triplet".into());
        }
        let mut row = json!({"id":id,"pair_id":pair,"intent":intent,"wording":case["wording"],"job":job,"home":home,
            "gold":gold,"answer":answer,"job_boundary":j.len(),"home_boundary":h.len(),"reached":turns.len()==2,"arms":{}});
        if post_third {
            let prefix = codec.encode(&third);
            if !gold.starts_with(&prefix) || prefix.last() != Some(&16)
                || (intent == "continue" && gold.get(prefix.len()) != Some(&617))
            {
                return Err("invalid third-period token boundary".into());
            }
            row["third_boundary"] = json!(prefix.len());
        }
        if turns.len() == 1 {
            if turns[0]["stop"] == "eos" {
                return Err("missing second turn".into());
            }
            grades.push(row);
            continue;
        }
        let prompt = ids(&turns[1]["prompt_ids"])?;
        let mut history = ids(&turns[0]["prompt_ids"])?;
        let previous = ids(&turns[0]["reply_ids"])?;
        history.extend(&previous);
        let src = spans.remove(id).ok_or("missing span")?;
        let start = src["home_entry_start"].as_u64().ok_or("missing entry")? as usize;
        let period = src["home_value_end"].as_u64().ok_or("missing period")? as usize;
        if turns[0]["stop"] != "eos"
            || previous.last() != Some(&EOS)
            || !prompt.starts_with(&history)
            || turns[1]["user"] != case["turns"][1]
            || start < history.len()
            || period <= start
            || prompt.get(period) != Some(&16)
            || codec.decode(&prompt[start..period]) != format!(" {home}")
            || h[j.len() + 3..h.len() - 1] != prompt[start..period]
        {
            return Err(format!("actual source or history on {id}").into());
        }
        row["home_span"] = json!([start, period]);
        for (key, rows) in &mut preds {
            let p = rows.remove(id).ok_or("missing policy output")?;
            let arm = &p["baseline"];
            let passes = array(&arm["passes"])?;
            let pass = passes.last().ok_or("empty native pass list")?;
            let reply = ids(&arm["reply"])?;
            let steps = array(&arm["steps"])?;
            if p["prompt"] != turns[1]["prompt_ids"]
                || pass["steps"] != arm["steps"]
                || pass["reply"] != arm["reply"]
                || pass["discarded"] != false
                || reply.len() != steps.len()
                || reply.len() > 48
                || reply
                    .iter()
                    .position(|t| *t == EOS)
                    .is_some_and(|k| k + 1 != reply.len())
                || steps
                    .iter()
                    .enumerate()
                    .any(|(k, s)| s["emitted"] != reply[k] || s["index"] != k)
            {
                return Err(format!("invalid retained trajectory on {id}/{key}").into());
            }
            let mut s = score(&codec, &gold, j.len(), &reply);
            s["through_job"] = json!(reply.starts_with(&j));
            s["through_home"] = json!(reply.starts_with(&h));
            s["terminal"] = pass["terminal"].clone();
            s["pass_count"] = json!(passes.len());
            s["wrong_step"] = s["first"]
                .as_u64()
                .map_or(Value::Null, |k| step_at(steps, k as usize));
            let source = source_grade(pass, steps, &reply, &prompt, start, period)?;
            s.as_object_mut()
                .ok_or("score")?
                .extend(source.as_object().ok_or("source score")?.clone());
            if repeat_placements || post_third {
                let mut pass_scores = Vec::new();
                for pass in passes {
                    let trace = array(&pass["steps"])?;
                    let tokens = ids(&pass["reply"])?;
                    if trace.len() != tokens.len()
                        || trace.iter().zip(&tokens).any(|(r, t)| r["emitted"] != *t)
                    {
                        return Err("pass trace and reply mismatch".into());
                    }
                    let mut pass_grade = score(&codec, &gold, j.len(), &tokens);
                    pass_grade["terminal"] = pass["terminal"].clone();
                    pass_grade["discarded"] = pass["discarded"].clone();
                    pass_grade["entry"] = pass["home_entry"]["index"].clone();
                    pass_grade["anchor"] = pass["job_carry"]["anchor_index"].clone();
                    pass_grade["through_home"] = json!(tokens.starts_with(&h));
                    pass_grade["wrong_step"] = pass_grade["first"]
                        .as_u64()
                        .map_or(Value::Null, |k| step_at(trace, k as usize));
                    pass_scores.push(pass_grade);
                }
                s["pass_scores"] = json!(pass_scores);
            }
            row["arms"][key] = s;
        }
        grades.push(row);
    }
    let intents = if paired { 2 } else { 3 };
    if groups.len() != 64
        || grades.len() != 64 * intents
        || groups.values().any(|(_, s)| s.len() != intents)
        || !spans.is_empty()
        || preds.values().any(|p| !p.is_empty())
    {
        return Err("triplet or prediction coverage".into());
    }
    serde_json::to_writer(
        fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(out)?,
        &json!({(if paired {"pairs"} else {"triplets"}):groups.len(),"rows":grades}),
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_value_and_period_can_have_no_source() -> Result<()> {
        let prompt = [99, 280, 321, 16, 88];
        let reply = [617, 2097, 315, 280, 321, 16, EOS];
        let mut steps: Vec<_> = reply
            .iter()
            .enumerate()
            .map(|(i, t)| json!({"index":i,"source":null,"emitted":t}))
            .collect();
        steps[3]["source"] = json!(1);
        let pass = json!({"home_entry":{"index":3,"rebased":true,"requested_source":1}});
        let partial = source_grade(&pass, &steps, &reply, &prompt, 1, 3)?;
        assert_eq!(partial["source_run"], 1);
        assert_eq!(partial["surface_run"], 3);
        assert_eq!(partial["first_missing_address"]["offset"], 4);
        steps[4]["source"] = json!(2);
        steps[5]["source"] = json!(3);
        let full = source_grade(&pass, &steps, &reply, &prompt, 1, 3)?;
        assert_eq!(full["full_addressed_span"], true);
        assert_eq!(full["after_home_period"]["emitted"], EOS);
        Ok(())
    }

    #[test]
    fn post_third_pair_counts_the_fourth_sentence_and_final_eos() -> Result<()> {
        let Some(path) = std::env::var_os("UOR_RELEASE_TEST_TOKENIZER") else {
            return Ok(());
        };
        let tok =
            ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(path)?).ok_or("bad tokenizer")?;
        let job = " Your job is rose smith.";
        let home = " You live in pine hill.";
        let three = tok.encode(&format!("{job}{home}{job}"));
        let four = tok.encode(&format!("{job}{home}{job}{home}"));
        let boundary = three.len();
        assert!(four.starts_with(&three));
        assert_eq!(four[boundary], 617);
        let mut stop = three;
        stop.push(EOS);
        let mut more = four;
        more.push(EOS);
        let job_end = tok.encode(job).len();
        for reference in [&stop, &more] {
            assert_eq!(score(&tok, reference, job_end, reference)["exact"], true);
            let missing = score(&tok, reference, job_end, &reference[..reference.len() - 1]);
            assert_eq!(missing["first"], reference.len() - 1);
            assert_eq!(missing["expected"], EOS);
            assert!(missing["actual"].is_null());
        }
        for (reference, swapped, actual) in [(&stop, &more, 617), (&more, &stop, EOS)] {
            let miss = score(&tok, reference, job_end, swapped);
            assert_eq!(miss["first"], boundary);
            assert_eq!(miss["actual"], actual);
        }
        Ok(())
    }

    #[test]
    fn third_sentence_and_eos_are_independently_required() -> Result<()> {
        let Some(path) = std::env::var_os("UOR_RELEASE_TEST_TOKENIZER") else {
            return Ok(());
        };
        let tok =
            ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(path)?).ok_or("bad tokenizer")?;
        let job = " Your job is rose smith.";
        let two = format!("{job} You live in pine hill.");
        let mut three = tok.encode(&format!("{two}{job}"));
        let boundary = tok.encode(job).len();
        let mut stopped = tok.encode(&two);
        let after_home = stopped.len();
        stopped.push(EOS);
        three.push(EOS);
        assert_eq!(score(&tok, &three, boundary, &three)["exact"], true);
        assert_eq!(score(&tok, &stopped, boundary, &stopped)["exact"], true);
        let early = score(&tok, &three, boundary, &stopped);
        assert_eq!(early["first"], after_home);
        assert_eq!(early["actual"], EOS);
        assert_eq!(early["exact"], false);
        assert_eq!(
            score(&tok, &three, boundary, &three[..three.len() - 1])["exact"],
            false
        );
        Ok(())
    }
}
