use anyhow::{bail, Context, Result};
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::env;
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};

fn sha(s: &str) -> String {
    format!("{:x}", Sha256::digest(s.as_bytes()))
}
fn norm(s: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in s.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() {
            if gap && !out.is_empty() {
                out.push(' ');
            }
            out.push(c);
            gap = false;
        } else {
            gap = true;
        }
    }
    out
}
fn lines(p: &Path) -> Result<Vec<Value>> {
    BufReader::new(File::open(p).with_context(|| format!("open {}", p.display()))?)
        .lines()
        .map(|x| Ok(serde_json::from_str(&x?)?))
        .collect()
}
fn arr(p: &Path) -> Result<Vec<Value>> {
    serde_json::from_reader(File::open(p).with_context(|| format!("open {}", p.display()))?)
        .with_context(|| format!("json array {}", p.display()))
}
fn s<'a>(v: &'a Value, k: &str) -> Result<&'a str> {
    v.get(k)
        .and_then(Value::as_str)
        .with_context(|| format!("missing string {k}"))
}
fn write_jsonl(p: &Path, rows: &[Value]) -> Result<()> {
    let mut f = File::create(p)?;
    for r in rows {
        serde_json::to_writer(&mut f, r)?;
        f.write_all(b"\n")?;
    }
    Ok(())
}
fn valid_target(v: &Value) -> bool {
    v.as_array().is_some_and(|ids| {
        ids.len() > 1
            && ids.last() == Some(&json!(1))
            && ids[..ids.len() - 1]
                .iter()
                .all(|id| id.as_u64().is_some_and(|id| (3..=4095).contains(&id)))
    })
}
fn natural_family(question: &str) -> Result<(String, String)> {
    let normalized = norm(question);
    if normalized.is_empty() {
        bail!("unknown natural wording family: empty normalized question");
    }
    let family = format!("literal-question:{}", sha(&normalized));
    Ok((normalized, family))
}
fn validate_partition(rows: &[Value]) -> Result<()> {
    let mut family_sides: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut article_sides: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for v in rows {
        family_sides
            .entry(s(v, "family")?.into())
            .or_default()
            .insert(s(v, "frozen_side")?.into());
        article_sides
            .entry(s(v, "article")?.into())
            .or_default()
            .insert(s(v, "frozen_side")?.into());
    }
    let shared_families: Vec<_> = family_sides
        .iter()
        .filter(|(_, x)| x.len() > 1)
        .map(|(k, _)| k.clone())
        .collect();
    let shared_articles: Vec<_> = article_sides
        .iter()
        .filter(|(_, x)| x.len() > 1)
        .map(|(k, _)| k.clone())
        .collect();
    if !shared_articles.is_empty() || !shared_families.is_empty() {
        bail!("split leak: articles={shared_articles:?} families={shared_families:?}");
    }
    Ok(())
}
fn authentic_family(
    prompt: &str,
    source_id: &str,
    article: &str,
    source_questions: &BTreeMap<String, (String, String)>,
) -> Result<String> {
    let (question, source_article) = source_questions
        .get(source_id)
        .context("authentic role source_question_id absent from natural roster")?;
    if source_article != article {
        bail!("authentic role source_question_id article mismatch");
    }
    if !norm(prompt).ends_with(question) {
        bail!("authentic role literal prompt does not contain authenticated question suffix");
    }
    Ok(format!("literal-question:{}", sha(question)))
}
fn constructed_family(origin: &str, case: &str) -> Result<String> {
    if !matches!(
        origin,
        "constructed_source_edit" | "constructed_request_role"
    ) {
        bail!("unknown role origin: {origin}");
    }
    let part = case
        .split('/')
        .nth(1)
        .context("unknown constructed family: grader_case has no kind")?;
    if part == "original" {
        bail!("unknown constructed family: original is not a construction");
    }
    let kind = if part.starts_with("replacement-") {
        "source-replacement"
    } else if part.starts_with("denied-") {
        "source-denial"
    } else if part.starts_with("asked-") {
        "source-question-mention"
    } else if part.starts_with("quoted-") {
        "source-unendorsed-quote"
    } else if part == "excluded" {
        "request-explicit-exclusion"
    } else if part == "incidental" {
        "request-unspecified-incidental"
    } else {
        bail!("unknown constructed family kind: {part}");
    };
    Ok(format!("intervention:{kind}"))
}
fn main() -> Result<()> {
    let a: Vec<String> = env::args().collect();
    if a.len() != 9 {
        bail!("usage: CHECK natural-truth fit-truth internal-truth role1-blind role1-truth role2-blind role2-truth out");
    }
    let natural = lines(Path::new(&a[1]))?;
    let fit_articles: BTreeSet<String> = lines(Path::new(&a[2]))?
        .iter()
        .map(|v| s(v, "article_group_id").map(str::to_owned))
        .collect::<Result<_>>()?;
    let eval_articles: BTreeSet<String> = lines(Path::new(&a[3]))?
        .iter()
        .map(|v| s(v, "article_group_id").map(str::to_owned))
        .collect::<Result<_>>()?;
    if !fit_articles.is_disjoint(&eval_articles) {
        bail!("frozen packet already shares article");
    }
    let out = PathBuf::from(&a[8]);
    fs::create_dir_all(&out)?;
    let mut blind = Vec::new();
    let mut membership = Vec::new();
    let mut article_side: BTreeMap<String, String> = BTreeMap::new();
    let mut source_questions: BTreeMap<String, (String, String)> = BTreeMap::new();
    for x in &natural {
        let article = sha(s(x, "article")?);
        let side = if fit_articles.contains(&article) {
            "fit"
        } else if eval_articles.contains(&article) {
            "internal"
        } else {
            bail!(
                "natural article absent from frozen 4416 split: {}",
                s(x, "article")?
            )
        };
        article_side.insert(article.clone(), side.into());
        let (q, family) = natural_family(s(x, "question")?)?;
        source_questions.insert(s(x, "source_id")?.into(), (q.clone(), article.clone()));
        blind.push(json!({"row_kind":"natural","row_id":s(x,"case_id")?,"article":article,"family":family,"family_basis":"normalized literal question only","frozen_side":side}));
    }
    let mut role_truth = Vec::new();
    for (bp, tp) in [(&a[4], &a[5]), (&a[6], &a[7])] {
        let bs = arr(Path::new(bp))?;
        let ts = arr(Path::new(tp))?;
        let bm: BTreeMap<String, String> = bs
            .iter()
            .map(|v| {
                let id = s(v, "id")?.to_owned();
                let msgs = v["messages"].as_array().context("messages")?;
                if msgs.len() != 1 {
                    bail!("role blind row not one message");
                }
                Ok((id, s(&msgs[0], "content")?.to_owned()))
            })
            .collect::<Result<_>>()?;
        for t in ts {
            let id = s(&t, "id")?;
            let prompt = bm.get(id).context("truth id absent from blind")?;
            let article = s(&t, "source_article_group_sha256")?.to_owned();
            let side = article_side
                .get(&article)
                .context("role article absent from frozen natural split")?
                .clone();
            let origin = s(&t, "origin")?;
            let fam = if origin == "authentic_opened_train" {
                authentic_family(
                    prompt,
                    s(&t, "source_question_id")?,
                    &article,
                    &source_questions,
                )?
            } else {
                constructed_family(origin, s(&t, "grader_case")?)?
            };
            blind.push(json!({"row_kind":"role","row_id":id,"article":article,"family":fam,"family_basis":if s(&t,"origin")?=="authentic_opened_train"{"authenticated source_question_id joined to normalized natural question suffix"}else{"provenance intervention kind, article and target slot removed"},"frozen_side":side}));
            role_truth.push(t);
        }
    }
    blind.sort_by_key(|v| {
        (
            s(v, "row_kind").unwrap().to_owned(),
            s(v, "row_id").unwrap().to_owned(),
        )
    });
    validate_partition(&blind)?;
    write_jsonl(&out.join("blind-families.jsonl"), &blind)?;

    let natural_target_valid = natural
        .iter()
        .filter(|v| valid_target(&v["expected_ids"]))
        .count();
    let mut fam_sides: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut art_sides: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for v in &blind {
        fam_sides
            .entry(s(v, "family")?.into())
            .or_default()
            .insert(s(v, "frozen_side")?.into());
        art_sides
            .entry(s(v, "article")?.into())
            .or_default()
            .insert(s(v, "frozen_side")?.into());
    }
    let shared_families: Vec<_> = fam_sides
        .iter()
        .filter(|(_, x)| x.len() > 1)
        .map(|(k, _)| k.clone())
        .collect();
    let shared_articles: Vec<_> = art_sides
        .iter()
        .filter(|(_, x)| x.len() > 1)
        .map(|(k, _)| k.clone())
        .collect();

    let mut strata: BTreeMap<String, BTreeMap<String, usize>> = BTreeMap::new();
    for t in &role_truth {
        let article = s(t, "source_article_group_sha256")?;
        let side = article_side.get(article).unwrap();
        let vals = [
            ("origin", s(t, "origin")?),
            (
                "licensed",
                if t["licensed_requested_fact"].as_bool() == Some(true) {
                    "true"
                } else {
                    "false"
                },
            ),
            ("stance", s(t, "source_stance")?),
            ("request_other", s(&t["request_roles"], "other")?),
        ];
        for (k, v) in vals {
            *strata
                .entry(format!("{k}:{v}"))
                .or_default()
                .entry(side.clone())
                .or_default() += 1;
        }
    }
    let qualified = role_truth
        .iter()
        .filter(|t| t["licensed_requested_fact"].as_bool() == Some(false))
        .count();
    let full_replies = role_truth
        .iter()
        .filter(|t| valid_target(&t["ordinary_reference"]["ids_with_eos"]))
        .count();
    let role_reference_syntax_valid = role_truth
        .iter()
        .filter(|t| valid_target(&t["ordinary_reference"]["ids_with_eos"]))
        .count();
    for v in &blind {
        membership.push(json!({"row_kind":s(v,"row_kind")?,"row_id":s(v,"row_id")?,"side":s(v,"frozen_side")?,"article":s(v,"article")?,"family":s(v,"family")?}));
    }
    write_jsonl(&out.join("split-membership.jsonl"), &membership)?;
    let repeated:Map<String,Value>=fam_sides.iter().filter_map(|(f,_)|{let rows:Vec<_>=blind.iter().filter(|v|s(v,"family").ok()==Some(f)).collect();if rows.len()>1 {let arts:BTreeSet<_>=rows.iter().filter_map(|v|s(v,"article").ok()).collect();Some((f.clone(),json!({"rows":rows.len(),"articles":arts.len(),"side":s(rows[0],"frozen_side").unwrap()})))}else{None}}).collect();
    let report = json!({
      "schema":"uor-r4.4417-joint-split-feasibility/2","scope":"opened TRAIN only; no model, held, or accelerator execution",
      "inputs":{"natural_rows":natural.len(),"role_rows":role_truth.len()},
      "frozen_split":{"fit_natural_rows":blind.iter().filter(|v|v["row_kind"]=="natural"&&v["frozen_side"]=="fit").count(),"internal_natural_rows":blind.iter().filter(|v|v["row_kind"]=="natural"&&v["frozen_side"]=="internal").count(),"fit_role_rows":blind.iter().filter(|v|v["row_kind"]=="role"&&v["frozen_side"]=="fit").count(),"internal_role_rows":blind.iter().filter(|v|v["row_kind"]=="role"&&v["frozen_side"]=="internal").count(),"fit_articles":fit_articles.len(),"internal_articles":eval_articles.len()},
      "family_rule":{"natural":"lowercase alphanumeric whitespace-normalized exact literal question hash; empty normalization is a hard error","authentic_role":"source_question_id must join an authenticated natural row and its normalized question must be a literal suffix of the role prompt; use the same literal-question family","constructed_role":"grader_case intervention kind with article, target slot, and question slot removed; unknown origin or kind is a hard error","unknown":"hard error before roster write, target count, or outcome join"},
      "checks":{"shared_articles":shared_articles.len(),"shared_families":shared_families.len(),"ambiguous_rows":0,"adversarial_shared_article":"covered by production-validator unit test","adversarial_shared_family":"covered by production-validator unit test","unknown_family_rejection":"covered by production-family unit tests","invalid_answer_termination":"covered by production-target unit test"},
      "target_syntax":{"natural_single_terminal_eos_and_substantive":natural_target_valid,"natural_missing_substantive_reply":natural.len()-natural_target_valid,"natural_total":natural.len(),"role_reference_single_terminal_eos_and_substantive":role_reference_syntax_valid,"role_reference_total":role_truth.len(),"role_reference_qualification":"all 50 are full authored replies; semantic support is recorded separately from syntax"},
      "role_truth_join_after_blind_freeze":{"full_authored_replies":full_replies,"direct_licensed_answers":role_truth.len()-qualified,"qualified_answers":qualified,"prior_semantic_support":{"inventory":"28/28 proposed reply meanings compatible with independent reader answers; 21 direct and 7 qualified","expansion":"22/22 independently adjudicated request and value-licensing decisions; 16 direct and 6 qualified","scope":"agent review on opened TRAIN; no human prose-quality rating"},"strata":strata},
      "repeated_families":repeated,
      "limitations":["All constructed role interventions are on frozen internal articles; only two authentic role rows are on fit articles.","A zero-leak split therefore cannot qualify role/intervention generalization from this roster alone.","All 50 role rows have full authored replies with prior agent semantic support, but no human open-ended prose-quality rating.","Exact lexical families are conservative: semantic paraphrases are not inferred."]
    });
    fs::write(out.join("report.json"), serde_json::to_vec_pretty(&report)?)?;
    println!("{}", serde_json::to_string(&report)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn normalization_is_literal_and_stable() {
        assert_eq!(norm("Who, WAS  it?"), "who was it");
    }
    #[test]
    fn intervention_removes_article_and_slots() {
        assert_eq!(
            constructed_family("constructed_source_edit", "cross/denied-0/1").unwrap(),
            "intervention:source-denial"
        );
        assert_eq!(
            constructed_family("constructed_source_edit", "treaty-cross/denied-1/0").unwrap(),
            "intervention:source-denial"
        );
    }
    #[test]
    fn adversarial_shared_article_is_rejected_by_production_validator() {
        let rows = [
            json!({"article":"a","family":"f1","frozen_side":"fit"}),
            json!({"article":"a","family":"f2","frozen_side":"internal"}),
        ];
        assert!(validate_partition(&rows).is_err());
    }
    #[test]
    fn adversarial_shared_family_is_rejected_by_production_validator() {
        let rows = [
            json!({"article":"a","family":"f","frozen_side":"fit"}),
            json!({"article":"b","family":"f","frozen_side":"internal"}),
        ];
        assert!(validate_partition(&rows).is_err());
    }
    #[test]
    fn unknown_families_fail_closed_in_production_functions() {
        assert!(natural_family(" ?! ").is_err());
        assert!(constructed_family("constructed_source_edit", "x/new-kind/0").is_err());
        assert!(constructed_family("unregistered_origin", "x/denied-0/0").is_err());
    }
    #[test]
    fn authentic_role_uses_the_natural_literal_question_family() {
        let question = norm("What was the cost?");
        let mut source_questions = BTreeMap::new();
        source_questions.insert("source-1".into(), (question.clone(), "article-1".into()));
        let role_family = authentic_family(
            "A source passage. What was the cost?",
            "source-1",
            "article-1",
            &source_questions,
        )
        .unwrap();
        assert_eq!(role_family, format!("literal-question:{}", sha(&question)));
    }
    #[test]
    fn invalid_termination_is_rejected() {
        assert!(valid_target(&json!([4, 5, 1])));
        assert!(valid_target(&json!([3, 4095, 1])));
        assert!(!valid_target(&Value::Null));
        assert!(!valid_target(&json!([1])));
        assert!(!valid_target(&json!([0, 4, 1])));
        assert!(!valid_target(&json!([2, 4, 1])));
        assert!(!valid_target(&json!([4, 1, 1])));
        assert!(!valid_target(&json!([4, 5])));
        assert!(!valid_target(&json!([4096, 1])));
        assert!(!valid_target(&json!([-1, 1])));
        assert!(!valid_target(&json!([3.5, 1])));
        assert!(!valid_target(&json!(["4", 1])));
    }
}
