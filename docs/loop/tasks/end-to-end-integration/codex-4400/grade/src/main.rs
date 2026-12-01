use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::error::Error;
use std::fs;
use std::path::Path;

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ARMS: [&str; 6] = [
    "aligned",
    "exchanged",
    "frozen",
    "correct",
    "partner",
    "absent",
];
const OLD_GRADE: &str = include_str!("../../../codex-4398/evidence/grade.json");
const OLD_TRUTH_SHA: &str = "31668f0d00cde23891d0344d1202e34525c1a44bb9ac07cf74187fc200c11741";

fn require(ok: bool, msg: &str) -> Result<()> {
    if !ok {
        return Err(msg.to_owned().into());
    }
    Ok(())
}
fn lines<T: DeserializeOwned>(p: &Path, expected: Option<&str>) -> Result<Vec<T>> {
    let bytes = fs::read(p)?;
    if let Some(sha) = expected {
        require(
            format!("{:x}", Sha256::digest(&bytes)) == sha,
            "input hash differs from release",
        )?;
    }
    let rows: Vec<T> = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(rows.len() == 64, "expected all 64 registered rows")?;
    Ok(rows)
}
#[derive(Deserialize)]
struct Span {
    token_start: usize,
    token_ids: Vec<u16>,
}
#[derive(Deserialize)]
struct Label {
    id: usize,
    pair: usize,
    gold: Span,
    partner: Span,
    expected: Vec<u16>,
    split: String,
    domain: String,
}
#[derive(Deserialize)]
struct Original {
    id: usize,
    pair: usize,
    expected: Vec<u16>,
    identity: Value,
    split: String,
    domain: String,
}
#[derive(Deserialize, PartialEq, Debug, Serialize, Clone)]
struct Source {
    token_index: usize,
    token_id: u16,
    byte_start: usize,
    byte_end: usize,
    messages_sha256: String,
    prefix_u16le_sha256: String,
}
#[derive(Deserialize)]
struct Capture {
    id: usize,
    emitted: Vec<u16>,
    stop: String,
    response_bytes: Vec<u8>,
    state_boundaries: Vec<Value>,
    prefix_u16le_sha256: String,
    vocabulary_proposal: u16,
    copy_source: Option<Source>,
}
#[derive(Deserialize)]
struct Pick {
    id: usize,
    token_index: Option<usize>,
    token_id: Option<u16>,
    strict: bool,
}
#[derive(Default, Serialize)]
struct Totals {
    rows: usize,
    source_selected: usize,
    exact_source: usize,
    correct_id_wrong_source: usize,
    correct_opening: usize,
    natural_eos: usize,
    exact_eos: usize,
    both_sources: usize,
    both_openings: usize,
    both_exact: usize,
    first_wrong: BTreeMap<usize, usize>,
}
#[derive(Serialize, Clone)]
struct Outcome {
    id: usize,
    selected: Option<usize>,
    selected_id: Option<u16>,
    exact_source: bool,
    wrong_site_right_id: bool,
    opening: bool,
    natural_eos: bool,
    exact: bool,
    first_wrong: Option<usize>,
    wanted: Option<u16>,
    got: Option<u16>,
    next_proposal: Option<u16>,
}

fn outcome(row: &Capture, label: &Label) -> Outcome {
    let want = &label.expected;
    let selected = row.copy_source.as_ref().map(|s| s.token_index);
    let token = row.copy_source.as_ref().map(|s| s.token_id);
    let address = selected == Some(label.gold.token_start);
    let wrong = (0..want.len().max(row.emitted.len())).find(|&i| want.get(i) != row.emitted.get(i));
    Outcome {
        id: row.id,
        selected,
        selected_id: token,
        exact_source: address,
        wrong_site_right_id: !address && token == want.first().copied(),
        opening: want.first() == row.emitted.first(),
        natural_eos: row.stop == "eos",
        exact: row.stop == "eos" && wrong.is_none(),
        first_wrong: wrong,
        wanted: wrong.and_then(|i| want.get(i).copied()),
        got: wrong.and_then(|i| row.emitted.get(i).copied()),
        next_proposal: row.emitted.get(1).copied(),
    }
}

fn check_capture(a: &Capture, b: &Capture, id: usize) -> Result<()> {
    require(
        a.id == id
            && b.id == id
            && a.emitted == b.emitted
            && !a.emitted.is_empty()
            && a.emitted.len() <= 8
            && a.stop == b.stop
            && a.response_bytes == b.response_bytes
            && a.prefix_u16le_sha256 == b.prefix_u16le_sha256
            && a.copy_source == b.copy_source
            && a.state_boundaries == b.state_boundaries
            && !a.state_boundaries.is_empty()
            && a.vocabulary_proposal == b.vocabulary_proposal,
        "ordinary and device replay disagree",
    )?;
    if let Some(site) = &a.copy_source {
        require(
            site.prefix_u16le_sha256 == a.prefix_u16le_sha256
                && site.token_id > 1
                && site.byte_start < site.byte_end
                && a.emitted[0] == site.token_id,
            "copy did not emit the authenticated source",
        )?;
    } else {
        require(
            a.emitted[0] == a.vocabulary_proposal,
            "no-source proposal changed",
        )?;
    }
    require(
        (a.stop == "eos") == (a.emitted.last() == Some(&1)),
        "stop and EOS differ",
    )
}
fn add_pairs(total: &mut Totals, pair: &[Outcome]) {
    for r in pair {
        total.rows += 1;
        total.source_selected += usize::from(r.selected.is_some());
        total.exact_source += usize::from(r.exact_source);
        total.correct_id_wrong_source += usize::from(r.wrong_site_right_id);
        total.correct_opening += usize::from(r.opening);
        total.natural_eos += usize::from(r.natural_eos);
        total.exact_eos += usize::from(r.exact);
        if let Some(i) = r.first_wrong {
            *total.first_wrong.entry(i).or_default() += 1;
        }
    }
    total.both_sources += usize::from(pair.iter().all(|r| r.exact_source));
    total.both_openings += usize::from(pair.iter().all(|r| r.opening));
    total.both_exact += usize::from(pair.iter().all(|r| r.exact));
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [oldtruth, grade, pin, ordinary, physical, picks, out] = args.as_slice() else {
        return Err(
            "expected OLD_TRUTH PANEL_GRADE PIN ORDINARY PHYSICAL LEARNED_PICKS OUTPUT".into(),
        );
    };
    let labels = lines::<Label>(Path::new(grade), Some(pin))?;
    let prior = lines::<Original>(Path::new(oldtruth), Some(OLD_TRUTH_SHA))?;
    let old: Value = serde_json::from_str(OLD_GRADE)?;
    for (i, (l, o)) in labels.iter().zip(&prior).enumerate() {
        require(
            l.id == i
                && o.id == i
                && l.pair == i / 2
                && o.pair == l.pair
                && o.split == l.split
                && o.domain == l.domain
                && o.expected == l.expected
                && !l.gold.token_ids.is_empty()
                && !l.partner.token_ids.is_empty()
                && l.expected.last() == Some(&1),
            "panel and prior truth do not align",
        )?;
    }
    let mut records = BTreeMap::new();
    for arm in ARMS {
        let rows = lines::<Capture>(&Path::new(ordinary).join(format!("{arm}.jsonl")), None)?;
        let dev = lines::<Capture>(&Path::new(physical).join(format!("{arm}.jsonl")), None)?;
        let pickups = if ["aligned", "exchanged", "frozen"].contains(&arm) {
            Some(lines::<Pick>(
                &Path::new(picks).join(format!("{arm}.jsonl")),
                None,
            )?)
        } else {
            None
        };
        let mut outcomes = Vec::new();
        for (i, ((a, b), l)) in rows.iter().zip(&dev).zip(&labels).enumerate() {
            check_capture(a, b, i)?;
            let base = &old["rows"]["true"][i];
            require(
                base["id"] == i && base["emitted"][0] == a.vocabulary_proposal,
                "native opening differs from sealed 4398",
            )?;
            let expected = match arm {
                "correct" => Some((l.gold.token_start, l.gold.token_ids[0])),
                "partner" => Some((l.partner.token_start, l.partner.token_ids[0])),
                "absent" => None,
                _ => {
                    let pick = &pickups.as_ref().unwrap()[i];
                    require(
                        pick.id == i
                            && pick.token_index.is_some() == pick.strict
                            && pick.token_id.is_some() == pick.strict,
                        "invalid learned selection",
                    )?;
                    pick.token_index.zip(pick.token_id)
                }
            };
            require(
                a.copy_source.as_ref().map(|s| (s.token_index, s.token_id)) == expected,
                "client did not apply registered selection",
            )?;
            if expected.is_none() {
                require(
                    base["emitted"] == json!(a.emitted) && base["stop"] == a.stop,
                    "fallback differs from 4398 stream",
                )?;
            }
            outcomes.push(outcome(a, l));
        }
        let mut groups = BTreeMap::<String, Totals>::new();
        let mut overall = Totals::default();
        let mut blocks = BTreeMap::<(String, bool, bool), Vec<(u64, String, Outcome)>>::new();
        for pair in outcomes.chunks_exact(2) {
            let i = pair[0].id;
            let key = format!("{}-{}", labels[i].split, labels[i].domain);
            add_pairs(groups.entry(key).or_default(), pair);
            add_pairs(&mut overall, pair);
            for row in pair {
                let p = &prior[row.id];
                if p.domain == "synthetic" {
                    let k = &p.identity;
                    blocks
                        .entry((
                            p.split.clone(),
                            k["far"].as_bool().ok_or("far")?,
                            k["reverse_fact_order"].as_bool().ok_or("order")?,
                        ))
                        .or_default()
                        .push((
                            k["assignment"].as_u64().ok_or("assignment")?,
                            k["requested"].as_str().ok_or("requested")?.to_string(),
                            row.clone(),
                        ));
                }
            }
        }
        let mut reversals = Vec::new();
        for ((split, far, reverse), items) in blocks {
            let distinct: BTreeSet<_> = items.iter().map(|(a, n, _)| (a, n)).collect();
            require(
                items.len() == 4 && distinct.len() == 4,
                "incomplete crossed record",
            )?;
            reversals.push(json!({"split":split,"far":far,"reverse_order":reverse,"rows":items.iter().map(|(_,_,r)|r.id).collect::<Vec<_>>(),"all_four_sources":items.iter().all(|(_,_,r)|r.exact_source),"all_four_openings":items.iter().all(|(_,_,r)|r.opening),"all_four_exact":items.iter().all(|(_,_,r)|r.exact)}));
        }
        records.insert(
            arm,
            json!({"overall":overall,"groups":groups,"reversals":reversals,"rows":outcomes}),
        );
    }
    let file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(out)?;
    serde_json::to_writer(file, &json!({"arms":records,"panel_grade_sha256":pin}))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching_token_at_wrong_address_cannot_win_source() {
        let label:Label=serde_json::from_value(json!({"id":0,"pair":0,"split":"fit","domain":"test","gold":{"token_start":8,"token_ids":[9]},"partner":{"token_start":5,"token_ids":[9]},"expected":[9,1]})).unwrap();
        let mut probe: Capture=serde_json::from_value(json!({"id":0,"prefix_u16le_sha256":"prefix","emitted":[9,1],"stop":"eos","vocabulary_proposal":23,"state_boundaries":[{}],"response_bytes":[],"copy_source":{"messages_sha256":"m","prefix_u16le_sha256":"prefix","token_id":9,"token_index":5,"byte_start":2,"byte_end":4}})).unwrap();
        let bad = outcome(&probe, &label);
        assert!(bad.exact && bad.wrong_site_right_id && !bad.exact_source);
        probe.copy_source.as_mut().unwrap().token_index = 8;
        probe.emitted = vec![9, 42];
        probe.stop = "cap".into();
        let copied = outcome(&probe, &label);
        assert!(copied.exact_source && copied.opening && !copied.exact);
        assert_eq!(copied.first_wrong, Some(1));
        let mut counts = Totals::default();
        add_pairs(&mut counts, &[bad, copied]);
        assert_eq!(
            (counts.both_sources, counts.both_openings, counts.both_exact),
            (0, 1, 0)
        );
    }
}
