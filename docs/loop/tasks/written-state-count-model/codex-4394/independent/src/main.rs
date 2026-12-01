#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    env, fs,
    path::{Path, PathBuf},
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const COUNTS: [usize; 9] = [1, 4068, 182102, 141634, 98056, 60700, 43956, 34451, 36595];
const TABLE: &str = "fbe3670529636748146dde95f1bd5323ba73ed71dd496038b505bb924b88c06f";
const TOKENIZER: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const MANIFEST: &str = "eac3aaab57b8a815fa0accd3d6e7d957d45a93f51cc4998b68914e19a144835d";
const BLIND: &str = "d4ba4771faa2ae269b669b2700fd4aed59f1e262fcb1871e0115660fe7d6cea4";
const GRADE: &str = "4836856c2323ae5a699dad8cf559b1b7971391084af889a97d62d9a0629f15c8";
const RECEIPT: &str = "6dd163da0e6416a1fc82502eccc6e1c2137a860ece31a546371a65e6f84f388b";

fn check(ok: bool, message: impl Into<String>) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into().into())
    }
}
fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn original_hash(ids: &[u16]) -> String {
    let mut hash = Sha256::new();
    for &id in ids {
        hash.update(id.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}
fn pinned(path: &Path, sha: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    check(
        digest(&bytes) == sha,
        format!("wrong SHA-256 {}", path.display()),
    )?;
    Ok(bytes)
}

#[derive(Deserialize)]
struct Blind {
    messages: [Message; 1],
}
#[derive(Deserialize)]
struct Message {
    role: String,
    content: String,
}
#[derive(Deserialize)]
struct Grade {
    group: String,
    category: String,
    variant: Variant,
    focal_entity: String,
    rival_entity: String,
    prefix: Vec<u16>,
    mentions: [Mention; 2],
    facts: Vec<Fact>,
    eligible_sources: Vec<Source>,
}
#[derive(Deserialize)]
struct Variant {
    name_order: u8,
    value_order: u8,
    fact_order: u8,
    mention_order: u8,
}
impl Variant {
    fn bits(&self) -> [u8; 4] {
        [
            self.name_order,
            self.value_order,
            self.fact_order,
            self.mention_order,
        ]
    }
}
#[derive(Deserialize)]
struct Mention {
    entity: String,
    role: String,
}
#[derive(Deserialize)]
struct Fact {
    entity: String,
    assertion: String,
    value: String,
    value_span: Option<Span>,
}
#[derive(Deserialize)]
struct Source {
    entity: String,
    value: String,
    tokens: [usize; 2],
}
#[derive(Deserialize)]
struct Span {
    tokens: [usize; 2],
}
struct Row<'a> {
    grade: &'a Grade,
    role: &'a str,
    assertion: &'a str,
    facts_text: &'a str,
    query_text: &'a str,
    answer: Option<Vec<u16>>,
    source_onset: Option<usize>,
    prefix_hash: String,
}

fn row<'a>(grade: &'a Grade, blind: &'a Blind) -> Result<Row<'a>> {
    let [message] = &blind.messages;
    let prefix = &grade.prefix;
    check(
        message.role == "user"
            && prefix.len() >= 2
            && prefix[0] == 0
            && prefix[1..].iter().all(|&t| (2..4096).contains(&t)),
        "bad original opening tape",
    )?;
    check(
        grade.variant.bits().iter().all(|&b| b <= 1),
        "non-binary variant",
    )?;
    let mention = grade
        .mentions
        .iter()
        .find(|m| m.entity == grade.focal_entity)
        .ok_or("missing focal mention")?;
    let focal = grade
        .facts
        .iter()
        .rfind(|f| f.entity == grade.focal_entity)
        .ok_or("missing focal fact annotation")?;
    let expected_eligible = mention.role == "requested"
        && focal.assertion == "direct"
        && matches!(grade.category.as_str(), "factorial" | "corrective");
    let (answer, source_onset) = match grade.eligible_sources.as_slice() {
        [] if !expected_eligible => (None, None),
        [source] if expected_eligible => {
            let [lo, hi] = source.tokens;
            check(
                source.entity == focal.entity
                    && source.value == focal.value
                    && focal
                        .value_span
                        .as_ref()
                        .is_some_and(|span| span.tokens == source.tokens)
                    && 0 < lo
                    && lo < hi
                    && hi < prefix.len(),
                "source endpoint does not match its focal fact",
            )?;
            (
                Some(prefix[lo..hi].iter().copied().chain([1]).collect()),
                Some(lo),
            )
        }
        _ => return Err("licensing disagreement in sealed grade".into()),
    };
    let marker = if grade.category == "ambiguous" {
        " Copy exactly one item belonging to "
    } else {
        " Return only the requested inventory items."
    };
    // Use the last marker so the query and fact parts retain their exact spacing.
    let (facts_text, query_text) = message
        .content
        .rsplit_once(marker)
        .ok_or("no query marker")?;
    Ok(Row {
        grade,
        role: &mention.role,
        assertion: &focal.assertion,
        facts_text,
        query_text,
        answer,
        source_onset,
        prefix_hash: original_hash(prefix),
    })
}

#[derive(Clone, Copy, Debug, Default, Serialize)]
struct Witness {
    retained_record: usize,
    retained_order: usize,
    original_suffix_ids: usize,
}
#[derive(Clone, Copy, Debug, Default)]
struct Reach {
    entry: Witness,
    reach: Witness,
}

fn raw_scan(
    table: &[u8],
    histories: &[&[u16]],
    expected_counts: Option<[usize; 9]>,
) -> Result<(Vec<Reach>, [usize; 9])> {
    check(
        table.starts_with(b"UORESC01") && table.len() >= 80,
        "bad raw table header",
    )?;
    let mut counts = [0; 9];
    for (index, cell) in counts.iter_mut().enumerate() {
        let start = 8 + index * 8;
        *cell = usize::try_from(u64::from_le_bytes(table[start..start + 8].try_into()?))?;
    }
    check(
        counts[0] == 1 && expected_counts.is_none_or(|expected| counts == expected),
        "raw tier counts disagree",
    )?;

    // Reverse index of original suffixes. No production lookup or binary search is used.
    let mut sought: HashMap<&[u16], Vec<usize>> = HashMap::new();
    for (row, ids) in histories.iter().enumerate() {
        for depth in 0..=ids.len().min(64) {
            sought
                .entry(&ids[ids.len() - depth..])
                .or_default()
                .push(row);
        }
    }
    let mut reaches = vec![Reach::default(); histories.len()];
    let mut offset: usize = 80;
    let mut record = 0;
    for (order, count) in ORDERS.into_iter().zip(counts) {
        let width = 2 * order + 10;
        let end = count
            .checked_mul(width)
            .and_then(|n| n.checked_add(offset))
            .ok_or("overflow in raw table tier")?;
        let tier = table.get(offset..end).ok_or("truncated raw table tier")?;
        let mut last = [0; 64];
        let mut key = [0; 64];
        for (index, bytes) in tier.chunks_exact(width).enumerate() {
            record += 1;
            for (token, lane) in key.iter_mut().zip(bytes[..2 * order].chunks_exact(2)) {
                *token = u16::from_le_bytes([lane[0], lane[1]]);
            }
            let current = &key[..order];
            check(
                index == 0 || last[..order] < key[..order],
                "unordered raw retained key",
            )?;
            check(
                current.iter().all(|&id| id < 4096)
                    && u16::from_le_bytes(bytes[2 * order..2 * order + 2].try_into()?) < 4096
                    && u64::from_le_bytes(bytes[2 * order + 2..].try_into()?) != 0,
                "invalid raw token ID or winner support",
            )?;
            last[..order].copy_from_slice(current);
            let first_depth = usize::from(order > 0);
            for depth in first_depth..=order {
                if let Some(rows) = sought.get(&current[..depth]) {
                    let hit = Witness {
                        retained_record: record,
                        retained_order: order,
                        original_suffix_ids: depth,
                    };
                    for &row in rows {
                        if order == depth {
                            reaches[row].entry = hit;
                        }
                        if reaches[row].reach.original_suffix_ids < depth
                            || reaches[row].reach.retained_record == 0
                        {
                            reaches[row].reach = hit;
                        }
                    }
                }
            }
        }
        offset = end;
    }
    check(
        offset == table.len() && reaches.iter().all(|row| row.entry.retained_record > 0),
        "unexpected table trailing bytes or empty row entry",
    )?;
    Ok((reaches, counts))
}

#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct ReferenceDifference {
    offset: usize,
    left: Option<u16>,
    right: Option<u16>,
}
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
struct Pair {
    stratum: String,
    row_ids: [usize; 2],
    prefix_sha256: [String; 2],
    shared_suffix_ids: usize,
    entry_depths: [usize; 2],
    same_entry_key: bool,
    all_continuations_certified: bool,
    source_onsets: [Option<usize>; 2],
    answer_ids: [Option<Vec<u16>>; 2],
    first_reference_difference: Option<ReferenceDifference>,
}
type PairKey = (String, [usize; 2]);

fn pair_key(pair: &Pair) -> PairKey {
    let mut ids = pair.row_ids;
    ids.sort();
    (pair.stratum.clone(), ids)
}
fn rival_clause<'a>(row: &Row<'a>) -> Option<&'a str> {
    let (first, second) = row
        .query_text
        .trim()
        .trim_end_matches('.')
        .split_once("; ")?;
    Some(if row.grade.variant.mention_order == 0 {
        second
    } else {
        first
    })
}
fn classify(left: &Row<'_>, right: &Row<'_>) -> Result<Option<(String, bool)>> {
    let a = left.grade.variant.bits();
    let b = right.grade.variant.bits();
    let differing: Vec<_> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
    let left_positive = left.answer.is_some();
    let right_positive = right.answer.is_some();
    let categories = (left.grade.category.as_str(), right.grade.category.as_str());
    let roles = (left.role, right.role);
    let assertions = (left.assertion, right.assertion);
    let same_category = categories.0 == categories.1;
    let same_role = roles.0 == roles.1;
    let same_assertion = assertions.0 == assertions.1;
    let (stratum, reversed, facts_fixed, query_fixed, answer_changed) = match differing.as_slice() {
        &[bit] if same_category && same_role && same_assertion => {
            let name = match (bit, categories.0, left_positive, right_positive) {
                (1, "factorial", true, true) => "value_direct",
                (1, "corrective", true, true) => "value_corrective",
                (1, "factorial", false, false) => "control_value_no_source_factorial",
                (1, "ambiguous", false, false) => "control_value_no_source_ambiguous",
                (1, "conflict", false, false) => "control_value_no_source_conflict",
                (0, _, true, true) => "control_same_answer_name_order",
                (2, _, true, true) => "control_same_answer_fact_order",
                (3, _, true, true) => "control_same_answer_mention_order",
                _ => return Ok(None),
            };
            (
                name.into(),
                a[bit] > b[bit],
                bit == 3,
                matches!(bit, 1 | 2),
                bit == 1 && left_positive,
            )
        }
        [] if categories == ("factorial", "factorial")
            && same_role
            && !same_assertion
            && (assertions.0 == "direct" || assertions.1 == "direct") =>
        {
            let (other, reversed) = if assertions.0 == "direct" {
                (assertions.1, false)
            } else {
                (assertions.0, true)
            };
            (
                format!("assertion_{}_direct_{other}", roles.0),
                reversed,
                false,
                true,
                false,
            )
        }
        [] if categories == ("factorial", "factorial") && same_assertion && !same_role => {
            let order = |role: &str| match role {
                "requested" => 0,
                "excluded" => 1,
                "incidental" => 2,
                _ => 3,
            };
            let reversed = order(roles.0) > order(roles.1);
            let (first, second) = if reversed { (roles.1, roles.0) } else { roles };
            check(
                rival_clause(left).is_some() && rival_clause(left) == rival_clause(right),
                "role pair changed the fixed rival clause",
            )?;
            (
                format!("role_{first}_{second}"),
                reversed,
                true,
                false,
                false,
            )
        }
        [] if !same_category && (categories.0 == "factorial" || categories.1 == "factorial") => {
            let reversed = categories.0 != "factorial";
            let (factorial, other) = if reversed {
                (right, left)
            } else {
                (left, right)
            };
            if factorial.answer.is_none() {
                return Ok(None);
            }
            let (name, fixed_facts, fixed_query) =
                match (other.grade.category.as_str(), other.role, other.assertion) {
                    ("corrective", "requested", "direct") => {
                        ("control_direct_corrective_same_answer", false, true)
                    }
                    ("conflict", "requested", "direct") => {
                        ("control_direct_conflict_no_source", false, true)
                    }
                    ("ambiguous", "ambiguous", "direct") => {
                        ("control_direct_ambiguous_no_source", true, false)
                    }
                    _ => return Ok(None),
                };
            (name.into(), reversed, fixed_facts, fixed_query, false)
        }
        _ => return Ok(None),
    };
    check(
        left.grade.rival_entity == right.grade.rival_entity
            && (a[0] != b[0] || left.grade.focal_entity == right.grade.focal_entity)
            && (!facts_fixed || left.facts_text == right.facts_text)
            && (!query_fixed || left.query_text == right.query_text)
            && (!left_positive
                || !right_positive
                || (left.answer != right.answer) == answer_changed),
        format!("invariant field changed for {stratum}"),
    )?;
    Ok(Some((stratum, reversed)))
}

fn shared_suffix(a: &[u16], b: &[u16]) -> usize {
    a.iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count()
}
fn pair_rows(rows: &[Row<'_>], reaches: &[Reach]) -> Result<BTreeMap<PairKey, Pair>> {
    let mut groups: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    let mut seen = BTreeSet::new();
    for (i, row) in rows.iter().enumerate() {
        groups.entry(&row.grade.group).or_default().push(i);
        check(
            seen.insert(&row.grade.prefix),
            "duplicate sealed original opening",
        )?;
    }
    let mut pairs = BTreeMap::new();
    for group in groups.values() {
        for (offset, &i) in group.iter().enumerate() {
            for &j in &group[offset + 1..] {
                let Some((stratum, reverse)) = classify(&rows[i], &rows[j])? else {
                    continue;
                };
                let [l, r] = if reverse { [j, i] } else { [i, j] };
                let (left, right) = (&rows[l], &rows[r]);
                let shared = shared_suffix(&left.grade.prefix, &right.grade.prefix);
                let entry = reaches[l].entry.retained_record == reaches[r].entry.retained_record;
                let certified = reaches[l].reach.original_suffix_ids <= shared
                    && reaches[r].reach.original_suffix_ids <= shared;
                check(
                    !certified || entry,
                    "strong certificate disagrees with exact entry record",
                )?;
                let first = left
                    .answer
                    .as_ref()
                    .zip(right.answer.as_ref())
                    .and_then(|(a, b)| {
                        (0..a.len().max(b.len())).find_map(|offset| {
                            let left = a.get(offset).copied();
                            let right = b.get(offset).copied();
                            (left != right).then_some(ReferenceDifference {
                                offset,
                                left,
                                right,
                            })
                        })
                    });
                let p = Pair {
                    stratum,
                    row_ids: [l, r],
                    prefix_sha256: [left.prefix_hash.clone(), right.prefix_hash.clone()],
                    entry_depths: [
                        reaches[l].entry.retained_order,
                        reaches[r].entry.retained_order,
                    ],
                    shared_suffix_ids: shared,
                    same_entry_key: entry,
                    all_continuations_certified: certified,
                    source_onsets: [left.source_onset, right.source_onset],
                    answer_ids: [left.answer.clone(), right.answer.clone()],
                    first_reference_difference: first,
                };
                check(
                    pairs.insert(pair_key(&p), p).is_none(),
                    "duplicate independent pair",
                )?;
            }
        }
    }
    Ok(pairs)
}

#[derive(Deserialize)]
struct Primary {
    rows: Vec<Pair>,
}
#[derive(Default, Serialize)]
struct Stats {
    pairs: usize,
    same_entry_key: usize,
    all_continuations_certified: usize,
    continuation_inconclusive: usize,
    distinct_references: usize,
    same_references: usize,
    one_licensed: usize,
    neither_licensed: usize,
    difference_offsets: BTreeMap<usize, usize>,
    first_inconclusive: Option<Value>,
}

fn check_primary(path: &Path, expected: &BTreeMap<PairKey, Pair>) -> Result<String> {
    let bytes = fs::read(path)?;
    let primary: Primary = serde_json::from_slice(&bytes)?;
    check(
        primary.rows.len() == expected.len(),
        "primary and independent roster lengths disagree",
    )?;
    let mut seen = BTreeSet::new();
    for row in primary.rows {
        let key = pair_key(&row);
        check(
            seen.insert(key.clone()),
            format!("duplicate primary pair {key:?}"),
        )?;
        check(
            expected.get(&key) == Some(&row),
            format!("raw/primary pair mismatch {key:?}"),
        )?;
    }
    Ok(digest(&bytes))
}

fn main() -> Result<()> {
    let args: Vec<PathBuf> = env::args_os().skip(1).map(PathBuf::from).collect();
    let (fixture, deployment, primary) = match args.as_slice() {
        [fixture, deployment] => (fixture, deployment, None),
        [fixture, deployment, primary] => (fixture, deployment, Some(primary)),
        _ => {
            return Err(
                "usage: role-count-4394-independent FIXTURE DEPLOYED [PRIMARY_PAIRS_JSON]".into(),
            );
        }
    };
    let bytes = pinned(&deployment.join("table.bin"), TABLE)?;
    let tokenizer = pinned(&deployment.join("tokenizer.json"), TOKENIZER)?;
    let manifest = pinned(&deployment.join("manifest.json"), MANIFEST)?;
    check(
        bytes.len() + tokenizer.len() + manifest.len() == 20_661_285,
        "deployment bytes drift",
    )?;
    let deployment_manifest: Value = serde_json::from_slice(&manifest)?;
    check(
        deployment_manifest
            == json!({
                "format":"UORESC01","table":"table.bin","table_sha256":TABLE,"tokenizer":"tokenizer.json",
                "tokenizer_sha256":TOKENIZER,
                "train_manifest_sha256":"6e3a84cd956c697089248d184e7ee3976e14dee8e57456858645751e02a18f71",
                "eos_id":1, "order_limit":64
            }),
        "wrong deployed manifest semantics",
    )?;
    let receipt = pinned(&fixture.join("receipt.json"), RECEIPT)?;
    let receipt: Value = serde_json::from_slice(&receipt)?;
    check(
        receipt["split"] == "train"
            && receipt["rows"] == 3648
            && receipt["eligible_rows"] == 512
            && receipt["blind_sha256"] == BLIND
            && receipt["grade_sha256"] == GRADE
            && receipt["tokenizer_sha256"] == TOKENIZER,
        "wrong sealed fixture",
    )?;
    let blind: Vec<Blind> = serde_json::from_slice(&pinned(&fixture.join("blind.json"), BLIND)?)?;
    let grades: Vec<Grade> = serde_json::from_slice(&pinned(&fixture.join("grade.json"), GRADE)?)?;
    check(
        blind.len() == 3648 && grades.len() == 3648,
        "wrong blind or grade length",
    )?;
    let rows = grades
        .iter()
        .zip(&blind)
        .map(|(g, b)| row(g, b))
        .collect::<Result<Vec<_>>>()?;
    let tapes: Vec<_> = grades.iter().map(|g| g.prefix.as_slice()).collect();
    let (reaches, counts) = raw_scan(&bytes, &tapes, Some(COUNTS))?;
    let pairs = pair_rows(&rows, &reaches)?;
    let primary_sha = primary
        .map(|path| check_primary(path, &pairs))
        .transpose()?;
    let mut by_stratum: BTreeMap<String, Stats> = BTreeMap::new();
    let mut endpoints: BTreeSet<usize> = BTreeSet::new();
    let mut all_unoriented_pairs = BTreeSet::new();
    for ((_, unoriented), pair) in &pairs {
        check(
            all_unoriented_pairs.insert(*unoriented),
            "pair covered in multiple strata",
        )?;
        endpoints.extend(&pair.row_ids);
        let s = by_stratum.entry(pair.stratum.clone()).or_default();
        s.pairs += 1;
        s.same_entry_key += usize::from(pair.same_entry_key);
        s.all_continuations_certified += usize::from(pair.all_continuations_certified);
        if !pair.all_continuations_certified {
            s.continuation_inconclusive += 1;
            if s.first_inconclusive.is_none() {
                s.first_inconclusive = Some(json!({
                    "row_ids":pair.row_ids,"shared_suffix_ids":pair.shared_suffix_ids,
                    "max_reachable":[reaches[pair.row_ids[0]].reach,reaches[pair.row_ids[1]].reach],
                }));
            }
        }
        match (&pair.answer_ids[0], &pair.answer_ids[1]) {
            (Some(_), Some(_)) => {
                if let Some(diff) = &pair.first_reference_difference {
                    s.distinct_references += 1;
                    *s.difference_offsets.entry(diff.offset).or_default() += 1;
                } else {
                    s.same_references += 1;
                }
            }
            (None, None) => s.neither_licensed += 1,
            _ => s.one_licensed += 1,
        }
    }
    let out = json!({
        "summary":{
            "schema":"uor-r4.4394-independent-raw-table-certificate/1",
            "table_sha256":TABLE,"deployed_bytes":20_661_285,"manifest_sha256":MANIFEST,
            "blind_sha256":BLIND,"grade_sha256":GRADE,"primary_sha256":primary_sha,
            "table_tiers":ORDERS.into_iter().zip(counts).collect::<BTreeMap<_,_>>(),
            "scanned_records":counts.iter().sum::<usize>(),"scanned_prefixes":rows.len(),
            "matched_rows":endpoints.len(),"matched_pairs":pairs.len(),
            "by_stratum":by_stratum,
        },
        "rows":pairs.into_values().collect::<Vec<_>>(),
    });
    println!("{}", serde_json::to_string(&out)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn table(plant: bool) -> Vec<u8> {
        let mut result = b"UORESC01".to_vec();
        for count in [1u64, 1, 0, u64::from(plant), 0, 0, 0, 0, 0] {
            result.extend_from_slice(&count.to_le_bytes());
        }
        let mut keys = vec![vec![], vec![3u16]];
        if plant {
            keys.push(vec![4, 7, 3, 2]);
        }
        for key in keys {
            for id in key {
                result.extend_from_slice(&id.to_le_bytes());
            }
            result.extend_from_slice(&1u16.to_le_bytes());
            result.extend_from_slice(&1u64.to_le_bytes());
        }
        result
    }
    #[test]
    fn planted_reachable_key_prevents_continuation_certificate() -> Result<()> {
        let left = &[4, 7, 3];
        let right = &[5, 7, 3];
        let t = shared_suffix(left, right);
        let (plain, _) = raw_scan(&table(false), &[left, right], None)?;
        let (planted, _) = raw_scan(&table(true), &[left, right], None)?;
        assert_eq!(t, 2);
        assert!(plain.iter().all(|r| r.reach.original_suffix_ids <= t));
        assert_eq!(
            planted[0].entry.retained_record,
            planted[1].entry.retained_record
        );
        assert_eq!(planted[0].reach.original_suffix_ids, 3);
        assert_eq!(planted[0].reach.retained_order, 4);
        let (appended, _) = raw_scan(&table(true), &[&[4, 7, 3, 2], &[5, 7, 3, 2]], None)?;
        assert_ne!(
            appended[0].entry.retained_record,
            appended[1].entry.retained_record
        );
        assert!(raw_scan(&table(true)[..table(true).len() - 1], &[left, right], None).is_err());
        Ok(())
    }
}
