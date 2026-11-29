use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeMap, env, error::Error, fs, ops::Range};
use uor_r4_integer::ordinary_p4::split_user_source_question;
use uor_r4_native_vector::source_reader::{
    source_sites, SourceReader, ARTIFACT_LEN, ARTIFACT_MAGIC, MAX_COORDINATE, MAX_RELEASE,
    SITE_WORDS, WIDTH,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Entry = [i32; WIDTH];
type Site = [u32; SITE_WORDS];

fn need(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn read(path: &str, pin: &str) -> Result<Vec<u8>> {
    let b = fs::read(path)?;
    need(sha(&b) == pin, "input digest mismatch")?;
    Ok(b)
}
fn string(v: &Value) -> Result<&str> {
    v.as_str().ok_or("expected string".into())
}
fn number(v: &Value) -> Result<usize> {
    Ok(usize::try_from(v.as_u64().ok_or("expected integer")?)?)
}

fn entry(site: &Site) -> Entry {
    std::array::from_fn(|i| site[i + 1] as i32)
}

/// The constant first entry coordinate cannot distinguish candidates. The
/// remaining seven coordinates each admit one monotone direction. For a
/// coordinate, choose support at the goal and rival at the hostile extreme.
/// That witness saturates at the goal and loses strictly on the other side.
/// If any earlier site weakly dominates the goal, that orientation always
/// loses under the stock smaller-index tie rule.
fn orientations(entries: &[Entry], goal: usize) -> u128 {
    let gold = entries[goal];
    (0..1 << (WIDTH - 1))
        .filter(|&orientation| {
            !entries[..goal].iter().any(|rival| {
                (1..WIDTH).all(|i| {
                    if orientation & (1 << (i - 1)) == 0 {
                        rival[i] >= gold[i]
                    } else {
                        rival[i] <= gold[i]
                    }
                })
            })
        })
        .fold(0, |bits, i| bits | (1 << i))
}

fn possible(entries: &[Entry], goal: usize) -> Option<usize> {
    let bits = orientations(entries, goal);
    (bits != 0).then(|| bits.trailing_zeros() as usize)
}

fn mask_words(bits: u128) -> [u64; 2] {
    [bits as u64, (bits >> 64) as u64]
}

fn read_mask(value: &Value) -> Result<u128> {
    if value.is_null() {
        return Ok(0);
    }
    let [lo, hi]: [u64; 2] = serde_json::from_value(value.clone())?;
    Ok(u128::from(lo) | (u128::from(hi) << 64))
}

fn terminal(len: usize) -> bool {
    (1..=MAX_RELEASE).contains(&len)
}

fn metrics(sites: &[Site], entries: &[Entry], candidate: &Range<usize>) -> Value {
    let gold = candidate.start;
    let len = candidate.len();
    let represented = candidate.end <= sites.len() && terminal(len) && gold < candidate.end;
    if !represented {
        return json!({"represented":false});
    }
    let earlier_identical = entries[..gold]
        .iter()
        .filter(|&&s| s == entries[gold])
        .count();
    let later_identical = entries[gold + 1..]
        .iter()
        .filter(|&&s| s == entries[gold])
        .count();
    let earlier_full_word_identical = sites[..gold].iter().filter(|&&s| s == sites[gold]).count();
    let attainable = orientations(entries, gold);
    json!({
        "represented":true,
        "earlier_identical_entry":earlier_identical,"later_identical_entry":later_identical,
        "earlier_identical_full_abi":earlier_full_word_identical,
        "entry_unique":earlier_identical+later_identical==0,
        "entry_possible":attainable!=0,
        "orientation_mask_u64le":mask_words(attainable),
        "terminal_possible_if_start_selected":true,
    })
}

fn witness(sites: &[Entry], start: usize, len: usize, orientation: usize) -> Result<SourceReader> {
    let gold = sites[start];
    let other = [-MAX_COORDINATE; WIDTH];
    let mut rival = other;
    for (i, value) in rival.iter_mut().enumerate().skip(1) {
        if orientation & (1 << (i - 1)) != 0 {
            *value = MAX_COORDINATE;
        }
    }
    let mut end_support = [0; WIDTH];
    let mut end_rival = [0; WIDTH];
    end_support[0] = len as i32;
    end_rival[0] = len as i32 - 1;
    let mut artifact = [0; ARTIFACT_LEN];
    artifact[..8].copy_from_slice(ARTIFACT_MAGIC);
    for (word, chunk) in gold
        .into_iter()
        .chain(rival)
        .chain(end_support)
        .chain(end_rival)
        .zip(artifact[72..].chunks_exact_mut(4))
    {
        chunk.copy_from_slice(&word.to_le_bytes());
    }
    Ok(SourceReader::from_bytes(&artifact)?)
}

fn controls(tok: &ByteBpeTokenizer) -> Result<Value> {
    let source = [13, 7, 17, 7];
    let question = [7];
    let sites: Vec<_> = source_sites(&source, &question)
        .into_iter()
        .map(|s| entry(&s.to_words()))
        .collect();
    let direction = possible(&sites, 1).ok_or("synthetic positive cannot attain site")?;
    need(
        witness(&sites, 1, 2, direction)?
            .select(&source, &question)
            .map(|s| s.range())
            == Some(1..3),
        "stock finite selection or terminal witness differs",
    )?;
    let no_contact = [13, 17];
    let no_question = [7];
    let sites_abi: Vec<_> = source_sites(&no_contact, &no_question)
        .into_iter()
        .map(|s| s.to_words())
        .collect();
    let same: Vec<_> = sites_abi.iter().map(entry).collect();
    need(
        sites_abi[0] != sites_abi[1]
            && same[0] == same[1]
            && possible(&same, 1).is_none()
            && witness(&same, 1, 1, 0)?
                .select(&no_contact, &no_question)
                .map(|s| s.range())
                == Some(0..1),
        "earlier same-score fixture did not defeat later address",
    )?;
    let mut a = [1; WIDTH];
    a[1] = 0;
    let mut b = [1; WIDTH];
    b[1] = 2;
    need(
        possible(&[a, b, [1; WIDTH]], 2).is_none(),
        "unique, orientation-blocked fixture passed",
    )?;
    let good = tok.encode(" A box holds a stone. Which item is inside?");
    let bad = tok.encode(" A box holds a stone. Describe the contents.");
    need(
        split_user_source_question(&good, tok).is_ok()
            && split_user_source_question(&bad, tok).is_err(),
        "finite punctuation parser control failed",
    )?;
    let long = vec![7; 32];
    let entries: Vec<_> = source_sites(&long, &question)
        .into_iter()
        .map(|s| entry(&s.to_words()))
        .collect();
    need(
        witness(&entries, 0, 31, 0)?
            .select(&long, &question)
            .map(|s| s.range())
            == Some(0..31)
            && !terminal(32),
        "stock terminal bound control failed",
    )?;
    Ok(
        json!({"positive_native_entry_terminal":true,"earlier_equal_feature_tie":true,
        "unique_but_orientation_blocked":true,"punctuation_positive_and_negative":true,"terminal_31_versus_32":true}),
    )
}

fn tally(rows: &[&Value]) -> Value {
    let count = |predicate: &dyn Fn(&Value) -> bool| rows.iter().filter(|r| predicate(r)).count();
    let classify = |name: &str| {
        let site = |predicate: &dyn Fn(&Value) -> bool| count(&|r| predicate(&r[name]));
        json!({
            "represented":site(&|s|s["represented"]==true),
            "entry_unique":site(&|s|s["entry_unique"]==true),
            "earlier_identical_scored_entry":site(&|s|s["earlier_identical_entry"].as_u64().is_some_and(|n|n>0)),
            "later_identical_scored_entry":site(&|s|s["later_identical_entry"].as_u64().is_some_and(|n|n>0)),
            "earlier_identical_full_abi":site(&|s|s["earlier_identical_full_abi"].as_u64().is_some_and(|n|n>0)),
            "unique_entry_but_orientation_blocked":site(&|s|s["entry_unique"]==true && s["entry_possible"]==false),
            "no_earlier_identical_entry_but_orientation_blocked":site(&|s|s["earlier_identical_entry"]==0 && s["entry_possible"]==false),
            "start_and_terminal_independently_attainable":site(&|s|s["entry_possible"]==true && s["terminal_possible_if_start_selected"]==true),
        })
    };
    let mut statuses = BTreeMap::new();
    for row in rows {
        *statuses
            .entry(row["parse"].as_str().unwrap_or("invalid"))
            .or_insert(0_usize) += 1;
    }
    json!({"rows":rows.len(),"parser_status":statuses,
        "parsed":count(&|r|r["parsed"]==true),
        "exact_passage_question_cut":count(&|r|r["exact_cut"]==true),
        "cut_too_early":count(&|r|r["cut_relation"]=="early"),
        "cut_too_late":count(&|r|r["cut_relation"]=="late"),
        "source_question_within_reader_limits":count(&|r|r["reader_limits"]==true),
        "annotated_source_contained_in_parsed_source":count(&|r|r["source_in_parser"]==true),
        "annotated_semantic_source":classify("source"),
        "annotated_canonical_reply":classify("reply_site"),
        "any_exact_lexical_copy_from_parsed_source":count(&|r|r["any_lexical_copy"]==true),
        "any_exact_lexical_copy_attainable_from_parsed_source":count(&|r|r["any_lexical_possible"]==true)
    })
}

/// These sets are necessary for one reader to achieve all of the counted
/// starts. They grant free breakpoints, terminal prototypes, and a constant
/// entry bias. No fitted or hypothetical reader is run on the corpus.
fn shared_ceiling(rows: &[(usize, u128)]) -> Result<Value> {
    let mut groups: BTreeMap<usize, [Option<u128>; 4]> = BTreeMap::new();
    for &(row, mask) in rows {
        let slot = &mut groups.entry(row / 4).or_default()[row % 4];
        need(
            slot.replace(mask).is_none(),
            "duplicate row in shared orientation scan",
        )?;
    }
    let mut intersections = Vec::new();
    for (group, row_masks) in groups {
        let [Some(a), Some(b), Some(c), Some(d)] = row_masks else {
            return Err("incomplete orientation group".into());
        };
        let shared = a & b & c & d;
        let individually_eligible = [a, b, c, d].iter().all(|&m| m != 0);
        intersections.push((group, shared, individually_eligible));
    }
    let mut counts = Vec::new();
    for orientation in 0..128 {
        let flag = 1u128 << orientation;
        counts.push((
            rows.iter().filter(|(_, mask)| mask & flag != 0).count(),
            intersections
                .iter()
                .filter(|(_, mask, _)| mask & flag != 0)
                .count(),
        ));
    }
    let max_rows = counts
        .iter()
        .map(|&(rows, _)| rows)
        .max()
        .ok_or("missing row ceiling")?;
    let max_groups = counts
        .iter()
        .map(|&(_, groups)| groups)
        .max()
        .ok_or("missing group ceiling")?;
    let maximizing = |component: usize, maximum: usize| {
        counts
            .iter()
            .enumerate()
            .filter_map(|(i, &(r, g))| {
                ([r, g][component] == maximum)
                    .then_some(json!({"orientation":i,"rows":r,"all_four_groups":g}))
            })
            .collect::<Vec<_>>()
    };
    Ok(json!({
        "maximum_rows_under_one_orientation":max_rows,
        "maximum_all_four_groups_under_one_orientation":max_groups,
        "row_maximizers":maximizing(0,max_rows),
        "group_maximizers":maximizing(1,max_groups),
        "groups_with_nonempty_internal_intersection":intersections.iter().filter(|(_,m,_)|*m!=0).count(),
        "groups_independently_eligible_but_empty_intersection":intersections.iter().filter(|(_,m,eligible)|*eligible && *m==0).count(),
        "per_group_orientation_intersections":intersections.into_iter().map(|(group,mask,all)|
            json!({"group_ordinal":group,"mask_u64le":mask_words(mask),"orientations":mask.count_ones(),
                "all_four_independently_eligible":all})).collect::<Vec<_>>(),
    }))
}

fn verify_shared_controls() -> Result<()> {
    let mut disjoint = vec![(0, 1), (1, 2), (2, 1), (3, 2)];
    let forward = shared_ceiling(&disjoint)?;
    disjoint.reverse();
    need(
        forward == shared_ceiling(&disjoint)?
            && forward["maximum_rows_under_one_orientation"] == 2
            && forward["maximum_all_four_groups_under_one_orientation"] == 0
            && forward["groups_independently_eligible_but_empty_intersection"] == 1,
        "disjoint shared-orientation or row-order control failed",
    )?;
    let any_instance = [(0, 1 | 2), (1, 2), (2, 1 | 2), (3, 2)];
    let union = shared_ceiling(&any_instance)?;
    need(
        union["maximum_rows_under_one_orientation"] == 4
            && union["maximum_all_four_groups_under_one_orientation"] == 1,
        "per-row equivalent-instance union control failed",
    )
}

fn main() -> Result<()> {
    let a: Vec<_> = env::args().skip(1).collect();
    let [tok, source, projection, truth] = a.as_slice() else {
        return Err("usage TOKENIZER TRAIN_SOURCE TRAIN_PROJECTION TRAIN_TRUTH".into());
    };
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&read(
        tok,
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    )?)
    .ok_or("invalid tokenizer")?;
    let mut finite = controls(&tok)?;
    verify_shared_controls()?;
    finite["disjoint_shared_orientation_and_row_order"] = json!(true);
    finite["equivalent_copy_union_before_group_intersection"] = json!(true);
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let encoder = protocol.bind(&tok)?;
    let mut records = BTreeMap::new();
    for line in std::str::from_utf8(&read(
        source,
        "b64ccfdf68a2440b86908b7f6de7fa2218f953a5a5f61a1f1669fb59f80254a0",
    )?)?
    .lines()
    {
        let v: Value = serde_json::from_str(line)?;
        need(
            records.insert(string(&v["id"])?.to_owned(), v).is_none(),
            "duplicate TRAIN article",
        )?;
    }
    let p: Value = serde_json::from_slice(&read(
        projection,
        "3755e47496c5eb59d092c19b4e2cba9950772adef53626673ccdc36a2f74e6d5",
    )?)?;
    let t: Value = serde_json::from_slice(&read(
        truth,
        "4ed4b6cb556f1aa55a63d7224b04b9fffe62ed2996149f6b17b8fdc544176f5c",
    )?)?;
    let prompts = p["rows"].as_array().ok_or("bad projection")?;
    let truths = t["rows"].as_array().ok_or("bad truth")?;
    need(
        records.len() == 24 && prompts.len() == 96 && truths.len() == 96 && t["cohort"] == "train",
        "wrong TRAIN roster",
    )?;
    let mut rows = Vec::new();
    for (i, (prompt, truth)) in prompts.iter().zip(truths).enumerate() {
        let version = number(&truth["version"])?;
        let slot = number(&truth["slot"])?;
        let raw = records
            .get(string(&truth["group_id"])?)
            .ok_or("unknown article")?;
        let q = &raw["questions"][slot];
        let (passage, answer, left, right) = if version == 0 {
            (
                string(&raw["passage"])?,
                string(&q["answer"])?,
                number(&q["start"])?,
                number(&q["end"])?,
            )
        } else {
            (
                string(&raw["edited_passage"])?,
                string(&q["edited_answer"])?,
                number(&q["edited_start"])?,
                number(&q["edited_end"])?,
            )
        };
        let content = format!("{passage} {}", string(&q["question"])?);
        let turn = Message {
            role: "user",
            content: &content,
        };
        let (opening, user) = encoder.encode_assistant_prefix_with_user_range(&[turn]);
        let user = user.ok_or("missing user range")?;
        let user_ids = &opening.tokens[user];
        let target: Vec<u32> = serde_json::from_value(truth["target"].clone())?;
        let complete = encoder.encode_document(&[
            turn,
            Message {
                role: "assistant",
                content: answer,
            },
        ]);
        need(
            prompt["id"] == i
                && truth["id"] == i
                && slot == i % 2
                && version == i % 4 / 2
                && prompt["prefix"] == json!(opening.tokens)
                && prompt["messages"] == json!([{"role":"user","content":content}])
                && passage.get(left..right) == Some(answer)
                && complete.tokens.strip_prefix(opening.tokens.as_slice()) == Some(&target)
                && target.len() > 1
                && target.last() == Some(&1),
            "native user/answer join mismatch",
        )?;
        let lexical = &target[..target.len() - 1];
        let mut boundaries = vec![0];
        let native = format!(" {content}");
        for &id in user_ids {
            let piece = tok.decode_bytes(&[id]);
            let start = *boundaries.last().ok_or("missing first boundary")?;
            let end = start + piece.len();
            need(
                end > start && native.as_bytes().get(start..end) == Some(piece.as_slice()),
                "failed original raw user-byte readback",
            )?;
            boundaries.push(end);
        }
        need(
            boundaries.last() == Some(&native.len()),
            "incomplete user byte readback",
        )?;
        let source_l = boundaries.partition_point(|&x| x <= left + 1) - 1;
        let source_r = boundaries.partition_point(|&x| x < right + 1);
        let semantic = source_l..source_r;
        need(
            semantic.start < semantic.end
                && semantic.end <= user_ids.len()
                && boundaries[semantic.end] == right + 1
                && [answer.as_bytes(), format!(" {answer}").as_bytes()]
                    .contains(&tok.decode_bytes(&user_ids[semantic.clone()]).as_slice()),
            "annotation cannot be represented as source-native original IDs",
        )?;
        let mut row = json!({"row":i,"changed_fact":truth["slot"]==truth["edited_slot"],
            "source_id_length":semantic.len(),"lexical_reply_id_length":lexical.len()});
        let layout = match split_user_source_question(user_ids, &tok) {
            Ok(layout) => layout,
            Err(reason) => {
                row["parse"] = json!(reason.name());
                rows.push(row);
                continue;
            }
        };
        let cut = boundaries[layout.question.start];
        need(layout.source.start == 0, "unexpected parser source origin")?;
        row["parsed"] = json!(true);
        row["parse"] = json!("split");
        row["exact_cut"] = json!(cut == passage.len() + 1);
        row["cut_relation"] = json!(if cut < passage.len() + 1 {
            "early"
        } else if cut > passage.len() + 1 {
            "late"
        } else {
            "exact"
        });
        row["source_in_parser"] = json!(semantic.end <= layout.source.end);
        let src = &user_ids[layout.source];
        let question = &user_ids[layout.question];
        row["parsed_source_tokens"] = json!(src.len());
        row["parsed_question_tokens"] = json!(question.len());
        let sites: Vec<_> = source_sites(src, question)
            .into_iter()
            .map(|s| s.to_words())
            .collect();
        row["reader_limits"] = json!(!sites.is_empty());
        let entries: Vec<_> = sites.iter().map(entry).collect();
        need(
            entries.iter().all(|e| {
                e[0] == 1
                    && e.iter()
                        .all(|&v| (-MAX_COORDINATE..=MAX_COORDINATE).contains(&v))
            }),
            "derived entry coordinates outside orientation proof",
        )?;
        row["source"] = metrics(&sites, &entries, &semantic);
        let rich = if &user_ids[semantic.clone()] == lexical {
            Some(semantic.clone())
        } else if semantic.start > 0 && &user_ids[semantic.start - 1..semantic.end] == lexical {
            Some(semantic.start - 1..semantic.end)
        } else {
            None
        };
        row["same_answer_site_canonical_ids"] = json!(rich.is_some());
        if let Some(range) = rich {
            row["reply_site"] = metrics(&sites, &entries, &range);
        }
        if terminal(lexical.len()) && !sites.is_empty() {
            let starts: Vec<_> = src
                .windows(lexical.len())
                .enumerate()
                .filter_map(|(i, w)| (w == lexical).then_some(i))
                .collect();
            row["any_lexical_copy"] = json!(!starts.is_empty());
            let masks = starts
                .iter()
                .fold(0, |union, &start| union | orientations(&entries, start));
            row["any_lexical_possible"] = json!(masks != 0);
            row["any_lexical_orientation_mask_u64le"] = json!(mask_words(masks));
        }
        rows.push(row);
    }
    let grouped = |selection: Option<bool>| {
        rows.iter()
            .filter(|row| selection.is_none_or(|s| row["changed_fact"] == s))
            .collect::<Vec<_>>()
    };
    let groups_all = |key: &str| {
        rows.chunks_exact(4)
            .filter(|r| r.iter().all(|p| p[key]["entry_possible"] == true))
            .count()
    };
    let get_shared = |key: &str| -> Result<Value> {
        let mut masks = rows
            .iter()
            .map(|r| {
                let mask = if key == "any_lexical" {
                    &r["any_lexical_orientation_mask_u64le"]
                } else {
                    &r[key]["orientation_mask_u64le"]
                };
                Ok((number(&r["row"])?, read_mask(mask)?))
            })
            .collect::<Result<Vec<_>>>()?;
        let bound = shared_ceiling(&masks)?;
        masks.reverse();
        need(
            bound == shared_ceiling(&masks)?,
            "real shared bounds depend on row order",
        )?;
        Ok(bound)
    };
    let shared = json!({
        "all_rows_source_native":get_shared("source")?,
        "all_rows_annotated_canonical_reply":get_shared("reply_site")?,
        "all_rows_any_equivalent_canonical_reply":get_shared("any_lexical")?,
        "positions_and_group_intersections_independent_of_row_order":true,
        "necessary_orientation_ceiling_only":true,
    });
    println!(
        "{}",
        serde_json::to_string_pretty(
            &json!({"schema":"uor-r4.4411-source-site-layout/1","controls":finite,
        "all":tally(&grouped(None)),"changed":tally(&grouped(Some(true))),"unaffected":tally(&grouped(Some(false))),
        "groups_all_four_source_independently_attainable":groups_all("source"),
            "groups_all_four_reply_independently_attainable":groups_all("reply_site"),"shared_orientation":shared,
        "rows":rows})
        )?
    );
    Ok(())
}
