#[allow(dead_code)]
mod census {
    include!("../../../supply/src/main.rs");

    const RELEASED: &str = "b64ccfdf68a2440b86908b7f6de7fa2218f953a5a5f61a1f1669fb59f80254a0";

    fn add(counts: &mut BTreeMap<String, usize>, key: &str) {
        *counts.entry(key.to_owned()).or_default() += 1;
    }

    fn question_ids(
        tokenizer: &ByteBpeTokenizer,
        encoder: &DialogueEncoder<'_>,
        passage: &str,
        question: &str,
    ) -> Option<usize> {
        let prompt = format!("{passage} {question}");
        let (encoded, user) = encoder.encode_assistant_prefix_with_user_range(&[Message {
            role: "user",
            content: &prompt,
        }]);
        // The user range starts with an inserted space. The question range
        // starts at the separator immediately after the passage.
        let boundary = 1 + passage.len();
        let mut cursor = 0;
        let mut count = 0;
        for index in user? {
            let end = cursor + tokenizer.decode_bytes(&[encoded.tokens[index]]).len();
            if cursor < boundary && boundary < end {
                return None;
            }
            count += usize::from(cursor >= boundary);
            cursor = end;
        }
        (cursor == 1 + prompt.len() && count > 0).then_some(count)
    }

    pub fn run() -> Result<()> {
        let args: Vec<_> = env::args_os().skip(1).collect();
        let [projection, released, tokenizer, out] = &args[..] else {
            return Err("usage: census PROJECTED_SQUAD RELEASED_TRAIN TOKENIZER NEW_OUTPUT".into());
        };
        let released = fs::read(released)?;
        let tokenizer = fs::read(tokenizer)?;
        require(
            sha(&released) == RELEASED && sha(&tokenizer) == TOKENIZER,
            "release/tokenizer pin mismatch",
        )?;
        let released = std::str::from_utf8(&released)?
            .lines()
            .map(serde_json::from_str::<Value>)
            .collect::<std::result::Result<Vec<_>, _>>()?;
        let by_title = released
            .iter()
            .map(|g| Ok((g["article"].as_str().ok_or("released article")?, g)))
            .collect::<Result<BTreeMap<_, _>>>()?;
        require(
            released.len() == 24 && by_title.len() == 24,
            "mismatched released identities",
        )?;
        let released_ids: HashSet<_> = released
            .iter()
            .flat_map(|g| g["questions"].as_array().unwrap())
            .map(|q| q["id"].as_str().unwrap())
            .collect();
        let released_questions: HashSet<_> = released
            .iter()
            .flat_map(|g| g["questions"].as_array().unwrap())
            .map(|q| normalize(q["question"].as_str().unwrap()))
            .collect();
        require(
            released_ids.len() == 48 && released_questions.len() == 48,
            "mismatched released question cardinalities",
        )?;
        let released_passages: HashSet<_> = released
            .iter()
            .map(|g| g["passage"].as_str().unwrap())
            .collect();
        let projected_bytes = fs::read(projection)?;
        let projected: Corpus = serde_json::from_slice(&projected_bytes)?;
        require(
            projected.data.len() == 24
                && projected
                    .data
                    .iter()
                    .map(|a| a.title.as_str())
                    .collect::<HashSet<_>>()
                    == by_title.keys().copied().collect(),
            "projection exceeds released article identities",
        )?;
        for article in &projected.data {
            let prior = by_title[article.title.as_str()];
            let prior_paragraph = prior["paragraph_index"].as_u64().unwrap() as usize;
            require(
                article
                    .paragraphs
                    .get(prior_paragraph)
                    .map(|p| p.context.as_str())
                    == prior["passage"].as_str(),
                "released paragraph does not match pinned source",
            )?;
            let paragraph = &article.paragraphs[prior_paragraph];
            for question in prior["questions"].as_array().unwrap() {
                require(
                    paragraph.qas.iter().any(|q| {
                        Some(q.id.as_str()) == question["id"].as_str()
                            && Some(q.question.as_str()) == question["question"].as_str()
                    }),
                    "released question does not match pinned source",
                )?;
            }
        }
        let tokenizer =
            ByteBpeTokenizer::from_tokenizer_json_bytes(&tokenizer).ok_or("invalid tokenizer")?;
        let protocol = DialogueProtocol::literal_roles_v2(&tokenizer)?;
        let encoder = protocol.bind(&tokenizer)?;
        let out = PathBuf::from(out);
        fs::create_dir(&out)?;
        let mut private = BufWriter::new(
            fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(out.join("private-candidates.jsonl"))?,
        );
        let mut counts = BTreeMap::new();
        let mut matches = BTreeMap::new();
        let mut width = BTreeMap::new();
        let mut target = BTreeMap::new();
        let mut question_width = BTreeMap::new();
        let mut questions = HashSet::new();
        let mut passages = HashSet::new();
        let mut articles = HashSet::new();
        let mut pairs = HashSet::new();
        let mut ids = HashSet::new();
        let mut question_incidence = BTreeMap::new();
        let mut normalized_question_incidence = BTreeMap::new();
        let mut by_article = BTreeMap::new();
        let mut corpus_qids = HashSet::new();
        let no_deny = Denied::default();
        for article in &projected.data {
            for (index, paragraph) in article.paragraphs.iter().enumerate() {
                add(&mut counts, "paragraphs");
                let mut facts = Vec::new();
                for question in &paragraph.qas {
                    add(&mut counts, "source_questions");
                    require(
                        corpus_qids.insert(&question.id),
                        "duplicate source question ID",
                    )?;
                    if let Some(fact) = one_fact(&paragraph.context, question, &no_deny) {
                        add(&mut counts, "eligible_source_spans");
                        facts.push(fact);
                    }
                }
                facts.sort_by(|a, b| (a.start, a.end, &a.id).cmp(&(b.start, b.end, &b.id)));
                for (i, a) in facts.iter().enumerate() {
                    for b in &facts[i + 1..] {
                        add(&mut counts, "source_span_pairs");
                        for (slot, fact) in [a, b].into_iter().enumerate() {
                            let Some(replacement) = year_edit(&paragraph.context, fact) else {
                                continue;
                            };
                            add(&mut counts, "proposed_single_year_edit_directions");
                            let Some(group) = qualify(
                                &tokenizer,
                                &encoder,
                                &article.title,
                                index,
                                &paragraph.context,
                                a,
                                b,
                                slot,
                                replacement,
                            ) else {
                                continue;
                            };
                            add(&mut counts, "qualified_single_year_edit_directions");
                            let tapes = [&group.passage, &group.edited_passage]
                                .into_iter()
                                .enumerate()
                                .flat_map(|(version, passage)| {
                                    group.questions.iter().map(move |q| (version, passage, q))
                                })
                                .map(|(version, passage, q)| {
                                    checked_ids(
                                        &tokenizer,
                                        &encoder,
                                        passage,
                                        &group.questions,
                                        q,
                                        version == 1,
                                    )
                                    .ok_or_else(|| {
                                        Box::<dyn Error>::from("qualified tape failed replay")
                                    })
                                })
                                .collect::<Result<Vec<_>>>()?;
                            let equal_prefix = tapes
                                .iter()
                                .all(|t| t.prefix.len() == tapes[0].prefix.len());
                            let equal_target = tapes
                                .iter()
                                .all(|t| t.target.len() == tapes[0].target.len());
                            let span_width = tapes[0].fact_sites[0].len();
                            let equal_width = tapes
                                .iter()
                                .all(|t| t.fact_sites.iter().all(|s| s.len() == span_width));
                            add(
                                &mut matches,
                                &format!(
                                    "prefix_{}_target_{}_width_{}",
                                    equal_prefix, equal_target, equal_width
                                ),
                            );
                            if !(equal_prefix && equal_target && equal_width) {
                                continue;
                            }
                            let same_positions =
                                tapes.iter().all(|t| t.fact_sites == tapes[0].fact_sites);
                            require(same_positions, "equal-length matched pair unexpectedly moved source sites across histories")?;
                            let q_widths = [&group.passage, &group.edited_passage]
                                .into_iter()
                                .flat_map(|passage| {
                                    group.questions.iter().map(|q| {
                                        question_ids(&tokenizer, &encoder, passage, &q.question)
                                    })
                                })
                                .collect::<Option<Vec<_>>>();
                            let Some(q_widths) = q_widths else {
                                add(&mut counts, "rejected_straddled_question_boundary");
                                continue;
                            };
                            if !q_widths.iter().all(|&n| n == q_widths[0]) {
                                add(&mut counts, "rejected_unequal_question_token_count");
                                continue;
                            }
                            require(ids.insert(group.id.clone()), "duplicate eligible group ID")?;
                            articles.insert(article.title.clone());
                            passages.insert(sha(group.passage.as_bytes()));
                            pairs.insert((a.id.clone(), b.id.clone()));
                            *by_article.entry(sha(article.title.as_bytes())).or_insert(0) += 1;
                            let exact = group
                                .questions
                                .iter()
                                .filter(|q| released_ids.contains(q.id.as_str()))
                                .count();
                            let text = group
                                .questions
                                .iter()
                                .filter(|q| released_questions.contains(&normalize(&q.question)))
                                .count();
                            let reused_passage = released_passages.contains(group.passage.as_str());
                            add(
                                &mut counts,
                                &format!("eligible_released_question_id_overlap_{exact}"),
                            );
                            add(
                                &mut counts,
                                &format!("eligible_released_normalized_question_overlap_{text}"),
                            );
                            add(
                                &mut counts,
                                if reused_passage {
                                    "eligible_released_passage"
                                } else {
                                    "eligible_other_passage_in_released_article"
                                },
                            );
                            add(&mut counts, &format!("eligible_edited_slot_{slot}"));
                            add(&mut width, &span_width.to_string());
                            add(&mut target, &tapes[0].target.len().to_string());
                            add(&mut question_width, &q_widths[0].to_string());
                            for q in &group.questions {
                                questions.insert(q.id.clone());
                                *question_incidence.entry(q.id.clone()).or_insert(0) += 1;
                                *normalized_question_incidence
                                    .entry(normalize(&q.question))
                                    .or_insert(0) += 1;
                            }
                            serde_json::to_writer(
                                &mut private,
                                &json!({
                                    "group": group, "editorial": "UNREVIEWED",
                                    "original_ids_per_prompt": tapes[0].prefix.len(),
                                    "target_ids_including_eos": tapes[0].target.len(),
                                    "source_positions_in_original_prompt": tapes[0].fact_sites,
                                    "released_overlap": {"question_ids": exact, "normalized_questions": text, "passage": reused_passage}
                                }),
                            )?;
                            writeln!(private)?;
                        }
                    }
                }
            }
        }
        private.flush()?;
        let private_hash = sha(&fs::read(out.join("private-candidates.jsonl"))?);
        let summary = json!({
            "schema": "uor-r4.4411-natural-credit-matches/1",
            "source_sha256": SOURCE, "tokenizer_sha256": TOKENIZER, "released_train_sha256": RELEASED,
            "restricted_source_sha256": sha(&projected_bytes), "private_candidates_sha256": private_hash,
            "released_articles": 24, "released_questions": 48, "counts": counts, "matching_conditions_joint": matches,
            "eligible": {
                "edit_directions": ids.len(), "underlying_question_pairs": pairs.len(), "articles": articles.len(), "passages": passages.len(),
                "distinct_question_ids": questions.len(), "distinct_normalized_questions": normalized_question_incidence.len(),
                "question_ids_in_multiple_directions": question_incidence.values().filter(|&&n| n > 1).count(),
                "normalized_questions_in_multiple_directions": normalized_question_incidence.values().filter(|&&n| n > 1).count(),
                "directions_per_article": by_article.values().copied().collect::<Vec<_>>(),
                "source_span_width_ids": width, "target_ids_including_eos": target,
                "serialized_question_ids": question_width,
                "editorially_reviewed": 0, "certified_determinate_reversals": 0
            }
        });
        fs::write(
            out.join("aggregate.json"),
            format!("{}\n", serde_json::to_string_pretty(&summary)?),
        )?;
        Ok(())
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    census::run()
}
