use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, VecDeque},
    env,
    error::Error,
    fs,
    io::Read,
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const TRAIN: &str = "4ed4b6cb556f1aa55a63d7224b04b9fffe62ed2996149f6b17b8fdc544176f5c";
const CKPT: &str = "0bccf4b9d1c3d1e6e9994153114121e81f83ac95e3882d711de48a47f93d138b";
const HEADER: usize = 60;
const V: usize = 4096;

fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn need(ok: bool, msg: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(msg.into())
    }
}
fn file(path: &str, pin: &str) -> Result<Vec<u8>> {
    let b = fs::read(path)?;
    need(sha(&b) == pin, "source digest mismatch")?;
    Ok(b)
}
fn is_sha(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

fn permutation(path: &str, pin: &str) -> Result<Vec<u16>> {
    // The complete artifact is pinned in the already authenticated release.
    // Read only its typed header and its first (vocabulary) array.
    let mut bytes = vec![0; HEADER + 2 * V];
    fs::File::open(path)?.read_exact(&mut bytes)?;
    let u32_at = |n: usize| -> Result<u32> { Ok(u32::from_le_bytes(bytes[n..n + 4].try_into()?)) };
    need(
        sha(&bytes) == pin
            && &bytes[..8] == b"UORBFY04"
            && u32_at(8)? == 1
            && u32_at(12)? == V as u32
            && u32_at(16)? == 1024
            && u32_at(20)? == 6
            && bytes[37..40] == [1, 0, 0],
        "wrong pinned UORBFY04 vocabulary preamble",
    )?;
    let p = bytes[HEADER..]
        .chunks_exact(2)
        .map(|x| u16::from_le_bytes([x[0], x[1]]))
        .collect::<Vec<_>>();
    need(
        p.iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .eq(0..V as u16),
        "permutation is not bijective",
    )?;
    Ok(p)
}

#[derive(Deserialize)]
struct Truth {
    schema: String,
    cohort: String,
    rows: Vec<Row>,
}
#[derive(Deserialize)]
struct Row {
    id: usize,
    group_id: String,
    version: usize,
    slot: usize,
    edited_slot: usize,
    prefix_u16le_sha256: String,
    target: Vec<u16>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
enum Axis {
    Question,
    Fact,
}
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Debug)]
#[serde(rename_all = "snake_case")]
enum Decision {
    Coarse,
    Fine,
}
fn name(axis: Axis) -> &'static str {
    match axis {
        Axis::Question => "question",
        Axis::Fact => "fact",
    }
}
fn decision_name(d: Decision) -> &'static str {
    match d {
        Decision::Coarse => "coarse",
        Decision::Fine => "fine",
    }
}
fn coarse(p: &[u16], id: u16) -> u16 {
    p[id as usize] / 64
}
fn decision(p: &[u16], gold: u16, rival: u16) -> Decision {
    if coarse(p, gold) == coarse(p, rival) {
        Decision::Fine
    } else {
        Decision::Coarse
    }
}

#[derive(Serialize)]
struct Edge {
    axis: Axis,
    group: usize,
    pair: usize,
    row: usize,
    partner: usize,
    offset: usize,
    gold: u16,
    rival: u16,
    decision: Decision,
    ordinary_prefix_sha256: String,
    teacher_prefix: Vec<u16>,
}

fn edges(input: Truth, p: &[u16]) -> Result<Vec<Edge>> {
    let mut refs = input.rows;
    refs.sort_by_key(|r| r.id);
    need(
        input.schema == "uor-r4.4411-recurrent-transfer-truth/1"
            && input.cohort == "train"
            && refs.len() == 96,
        "wrong sealed TRAIN truth",
    )?;
    let mut group_ids = BTreeSet::new();
    let mut edges = Vec::new();
    for (group, rows) in refs.chunks_exact(4).enumerate() {
        let edited = rows[0].edited_slot;
        need(
            edited < 2 && group_ids.insert(&rows[0].group_id),
            "invalid article identity",
        )?;
        for (j, r) in rows.iter().enumerate() {
            need(
                r.id == group * 4 + j
                    && r.group_id == rows[0].group_id
                    && r.version == j / 2
                    && r.slot == j % 2
                    && r.edited_slot == edited
                    && is_sha(&r.prefix_u16le_sha256)
                    && r.target.len() > 1
                    && r.target.last() == Some(&1)
                    && r.target[..r.target.len() - 1]
                        .iter()
                        .all(|&i| (2..V as u16).contains(&i)),
                "invalid TRAIN role or IDs",
            )?;
        }
        need(
            rows[edited ^ 1].target == rows[(edited ^ 1) + 2].target,
            "edited control changes the other fact",
        )?;
        for (ordinal, (axis, i, j)) in [
            (Axis::Question, 0, 1),
            (Axis::Question, 2, 3),
            (Axis::Fact, edited, edited + 2),
        ]
        .into_iter()
        .enumerate()
        {
            let a = &rows[i];
            let b = &rows[j];
            let offset = a
                .target
                .iter()
                .zip(&b.target)
                .position(|(x, y)| x != y)
                .ok_or("paired targets do not differ")?;
            need(
                a.target[offset] > 1 && b.target[offset] > 1,
                "first difference includes EOS",
            )?;
            for (gold, rival) in [(a, b), (b, a)] {
                let (x, y) = (gold.target[offset], rival.target[offset]);
                edges.push(Edge {
                    axis,
                    group,
                    pair: group * 3 + ordinal,
                    row: gold.id,
                    partner: rival.id,
                    offset,
                    gold: x,
                    rival: y,
                    decision: decision(p, x, y),
                    ordinary_prefix_sha256: gold.prefix_u16le_sha256.clone(),
                    teacher_prefix: gold.target[..offset].to_vec(),
                });
            }
        }
    }
    need(
        edges.len() == 144
            && edges
                .iter()
                .map(|e| (e.row, e.offset))
                .collect::<BTreeSet<_>>()
                .len()
                == 142,
        "wrong directed contrast or distinct boundary count",
    )?;
    Ok(edges)
}

#[derive(Clone, Copy)]
struct Policy {
    offset: bool,
    lock_donor_decision: bool,
    exclude_licensed_coarse_group: bool,
}

fn graph(edges: &[Edge], p: &[u16], policy: Policy) -> Vec<Vec<usize>> {
    let mut licensed: BTreeMap<(usize, usize), BTreeSet<u16>> = BTreeMap::new();
    for e in edges {
        licensed
            .entry((e.row, e.offset))
            .or_default()
            .insert(e.rival);
    }
    edges
        .iter()
        .map(|recipient| {
            let rivals = &licensed[&(recipient.row, recipient.offset)];
            edges
                .iter()
                .enumerate()
                .filter_map(|(i, donor)| {
                    let sham = donor.rival;
                    (recipient.axis == donor.axis
                        && recipient.group != donor.group
                        && (!policy.offset || recipient.offset == donor.offset)
                        && (!policy.lock_donor_decision || recipient.decision == donor.decision)
                        && sham != recipient.gold
                        && !rivals.contains(&sham)
                        && decision(p, recipient.gold, sham) == recipient.decision
                        && (!policy.exclude_licensed_coarse_group
                            || recipient.decision != Decision::Coarse
                            || rivals.iter().all(|&id| coarse(p, id) != coarse(p, sham))))
                    .then_some(i)
                })
                .collect()
        })
        .collect()
}

fn augment(u: usize, g: &[Vec<usize>], seen: &mut [bool], right: &mut [Option<usize>]) -> bool {
    for &v in &g[u] {
        if seen[v] {
            continue;
        }
        seen[v] = true;
        if right[v].is_none_or(|i| augment(i, g, seen, right)) {
            right[v] = Some(u);
            return true;
        }
    }
    false
}

#[derive(Serialize)]
struct Certificate {
    left_to_right: Vec<Option<usize>>,
    left_cover: Vec<usize>,
    right_cover: Vec<usize>,
    size: usize,
}

fn maximum(g: &[Vec<usize>], n: usize) -> Result<Certificate> {
    let mut right = vec![None; n];
    for u in 0..g.len() {
        augment(u, g, &mut vec![false; n], &mut right);
    }
    let mut left = vec![None; g.len()];
    for (v, x) in right.iter().enumerate() {
        if let Some(u) = x {
            left[*u] = Some(v);
        }
    }
    let mut seen_l = left.iter().map(Option::is_none).collect::<Vec<_>>();
    let mut seen_r = vec![false; n];
    let mut queue: VecDeque<_> = seen_l
        .iter()
        .enumerate()
        .filter_map(|(u, &b)| b.then_some(u))
        .collect();
    while let Some(u) = queue.pop_front() {
        for &v in g[u].iter().filter(|&&v| left[u] != Some(v)) {
            if seen_r[v] {
                continue;
            }
            seen_r[v] = true;
            if let Some(next) = right[v] {
                if !seen_l[next] {
                    seen_l[next] = true;
                    queue.push_back(next);
                }
            }
        }
    }
    let certificate = Certificate {
        size: left.iter().filter(|m| m.is_some()).count(),
        left_to_right: left,
        left_cover: seen_l
            .iter()
            .enumerate()
            .filter_map(|(u, &b)| (!b).then_some(u))
            .collect(),
        right_cover: seen_r
            .iter()
            .enumerate()
            .filter_map(|(v, &b)| b.then_some(v))
            .collect(),
    };
    verify_cover(g, n, &certificate)?;
    Ok(certificate)
}

fn verify_cover(g: &[Vec<usize>], n: usize, c: &Certificate) -> Result<()> {
    let left: BTreeSet<_> = c.left_cover.iter().copied().collect();
    let right: BTreeSet<_> = c.right_cover.iter().copied().collect();
    let mut used = BTreeSet::new();
    need(
        c.left_to_right.len() == g.len()
            && left.len() == c.left_cover.len()
            && right.len() == c.right_cover.len()
            && left.iter().all(|&u| u < g.len())
            && right.iter().all(|&v| v < n)
            && left.len() + right.len() == c.size,
        "invalid vertex-cover dimensions",
    )?;
    for (u, neighbors) in g.iter().enumerate() {
        need(
            neighbors
                .iter()
                .all(|v| left.contains(&u) || right.contains(v)),
            "vertex cover misses an edge",
        )?;
        if let Some(v) = c.left_to_right[u] {
            need(
                v < n && neighbors.contains(&v) && used.insert(v),
                "invalid matched edge",
            )?;
        }
    }
    need(used.len() == c.size, "matching and covering numbers differ")
}

#[derive(Serialize)]
struct Closed {
    assignment: Vec<usize>,
    left_dual: Vec<i64>,
    right_dual: Vec<i64>,
    retained: usize,
}

/// Minimum cost perfect assignment with diagonal skip at cost 1. Every
/// retained vertex then supplies exactly one other retained vertex.
fn closed(g: &[Vec<usize>]) -> Result<Closed> {
    let n = g.len();
    let cost = |i: usize, j: usize| -> i64 {
        if i == j {
            1
        } else if g[i].contains(&j) {
            0
        } else {
            n as i64 + 1
        }
    };
    let mut u = vec![0i64; n + 1];
    let mut v = u.clone();
    let mut p = vec![0; n + 1];
    let mut way = p.clone();
    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut best = vec![i64::MAX / 4; n + 1];
        let mut used = vec![false; n + 1];
        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = i64::MAX / 4;
            let mut j1 = 0;
            for j in (1..=n).filter(|&j| !used[j]) {
                let cur = cost(i0 - 1, j - 1) - u[i0] - v[j];
                if cur < best[j] {
                    best[j] = cur;
                    way[j] = j0;
                }
                if best[j] < delta {
                    delta = best[j];
                    j1 = j;
                }
            }
            for j in 0..=n {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    best[j] -= delta;
                }
            }
            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }
        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }
    let mut assignment = vec![0; n];
    for j in 1..=n {
        assignment[p[j] - 1] = j - 1;
    }
    let left_dual = u[1..].to_vec();
    let right_dual = v[1..].to_vec();
    let retained = assignment
        .iter()
        .enumerate()
        .filter(|&(i, &j)| i != j)
        .count();
    for (i, &j) in assignment.iter().enumerate() {
        need(
            (i == j || g[i].contains(&j)) && left_dual[i] + right_dual[j] == cost(i, j),
            "closed assignment invalid or not dual-tight",
        )?;
        need(
            (0..n).all(|j| left_dual[i] + right_dual[j] <= cost(i, j)),
            "closed assignment dual bound invalid",
        )?;
    }
    need(
        assignment
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .eq(0..n)
            && left_dual.iter().chain(&right_dual).sum::<i64>() == (n - retained) as i64,
        "closed assignment does not certify optimum",
    )?;
    Ok(Closed {
        assignment,
        left_dual,
        right_dual,
        retained,
    })
}

fn coverage(edges: &[Edge], selected: &[bool]) -> Value {
    let by = |axis: Axis| {
        let mut pairs: BTreeMap<usize, [usize; 2]> = BTreeMap::new();
        let mut articles: BTreeMap<usize, [usize; 2]> = BTreeMap::new();
        for (i, e) in edges.iter().enumerate().filter(|(_, e)| e.axis == axis) {
            for count in [
                pairs.entry(e.pair).or_default(),
                articles.entry(e.group).or_default(),
            ] {
                count[0] += 1;
                count[1] += usize::from(selected[i]);
            }
        }
        json!({"pairs_total":pairs.len(),"pairs_both_directions":pairs.values().filter(|x|x[0]==x[1]).count(),
            "articles_complete_for_axis":articles.values().filter(|x|x[0]==x[1]).count()})
    };
    let articles = (0..24)
        .filter(|&i| {
            edges
                .iter()
                .enumerate()
                .filter(|(_, e)| e.group == i)
                .all(|(j, _)| selected[j])
        })
        .count();
    json!({"question":by(Axis::Question),"fact":by(Axis::Fact),"article_groups_all_six_directions":articles})
}

fn analyze(edges: &[Edge], p: &[u16], policy: Policy) -> Result<(Value, Value)> {
    let g = graph(edges, p, policy);
    let cert = maximum(&g, edges.len())?;
    let closed = closed(&g)?;
    let partial = cert
        .left_to_right
        .iter()
        .map(Option::is_some)
        .collect::<Vec<_>>();
    let balanced = closed
        .assignment
        .iter()
        .enumerate()
        .map(|(i, &j)| i != j)
        .collect::<Vec<_>>();
    let rival_bag = |selection: &[bool], copy: bool| -> BTreeMap<u16, usize> {
        let mut bag = BTreeMap::new();
        for (i, &selected) in selection.iter().enumerate().filter(|(_, s)| **s) {
            let index = if copy { closed.assignment[i] } else { i };
            *bag.entry(edges[index].rival).or_default() += usize::from(selected);
        }
        bag
    };
    need(
        closed.retained <= cert.size && rival_bag(&balanced, false) == rival_bag(&balanced, true),
        "closed witness changes rival multiset",
    )?;
    let mut partitions: BTreeMap<(Axis, usize), [usize; 5]> = BTreeMap::new();
    let mut strata: BTreeMap<(Axis, usize, Decision), Vec<usize>> = BTreeMap::new();
    let mut axes: BTreeMap<Axis, [usize; 3]> = BTreeMap::new();
    for (i, e) in edges.iter().enumerate() {
        let part = partitions.entry((e.axis, e.offset)).or_default();
        part[0] += 1;
        part[1] += usize::from(partial[i]);
        part[2] += usize::from(balanced[i]);
        part[3] += usize::from(g[i].is_empty());
        strata
            .entry((e.axis, e.offset, e.decision))
            .or_default()
            .push(i);
        let a = axes.entry(e.axis).or_default();
        a[0] += 1;
        a[1] += usize::from(partial[i]);
        a[2] += usize::from(balanced[i]);
    }
    let alternatives=partitions.into_iter().map(|((axis,offset),[n,w,c,none,_])|
        json!({"axis":name(axis),"offset":offset,"edges":n,"maximum_witness_covered":w,"closed_witness_covered":c,"no_admissible_donor":none})).collect::<Vec<_>>();
    let mut decision_rows = Vec::new();
    for ((axis, offset, decision), indices) in strata {
        let subset = indices.iter().map(|&i| g[i].clone()).collect::<Vec<_>>();
        let alone = maximum(&subset, edges.len())?.size;
        decision_rows.push(json!({"axis":name(axis),"offset":offset,"decision":decision_name(decision),"edges":indices.len(),
            "standalone_maximum_competing_for_donors":alone,
            "maximum_witness_covered":indices.iter().filter(|&&i|partial[i]).count(),
            "closed_witness_covered":indices.iter().filter(|&&i|balanced[i]).count()}));
    }
    let summary = json!({
        "preserve_donor_axis_and_offset":policy.offset,"lock_donor_decision_class":policy.lock_donor_decision,
        "exclude_licensed_rival_coarse_group_on_coarse_edges":policy.exclude_licensed_coarse_group,
        "edges":edges.len(),"maximum_partial_matching":cert.size,
        "maximum_closed_multiset_preserving_subset":closed.retained,"full_bijection_exists":cert.size==edges.len(),
        "no_admissible_donor":g.iter().filter(|x|x.is_empty()).count(),
        "by_axis":axes.into_iter().map(|(axis,[n,w,c])|json!({"axis":name(axis),"edges":n,"maximum":w,"closed_maximum":c})).collect::<Vec<_>>(),
        "by_axis_offset_witness":alternatives,"by_axis_offset_decision":decision_rows,
        "paired_coverage_max_cardinality_witness":coverage(edges,&partial),
        "paired_coverage_max_closed_witness":coverage(edges,&balanced),
    });
    Ok((summary, json!({"matching":cert,"closed_assignment":closed})))
}

fn controls() -> Result<Value> {
    let pass = vec![vec![1], vec![2], vec![0]];
    let fail = vec![vec![1], vec![2], vec![]];
    let hall = vec![vec![2], vec![2], vec![0, 1]];
    let mut witness = maximum(&hall, 3)?;
    need(
        maximum(&pass, 3)?.size == 3
            && closed(&pass)?.retained == 3
            && maximum(&fail, 3)?.size == 2
            && closed(&fail)?.retained == 0
            && witness.size == 2
            && closed(&hall)?.retained == 2,
        "planted matching, Hall or closed controls failed",
    )?;
    witness.left_cover.clear();
    witness.right_cover.clear();
    need(
        verify_cover(&hall, 3, &witness).is_err(),
        "corrupt cover was accepted",
    )?;
    Ok(
        json!({"perfect_cycle":true,"acyclic_partial_is_not_a_reduced_permutation":true,"hall_shortage":true,"invalid_cover_rejected":true}),
    )
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().skip(1).collect();
    let [truth, parent, header_sha, out] = args.as_slice() else {
        return Err("usage TRAIN_TRUTH CROSSED_PARENT PREAMBLE_SHA NEW_OUTPUT".into());
    };
    let p = permutation(parent, header_sha)?;
    let edges = edges(serde_json::from_slice(&file(truth, TRAIN)?)?, &p)?;
    let finite = controls()?;
    let mut policies = BTreeMap::new();
    let mut proof = BTreeMap::new();
    for (name, offset, lock, strong) in [
        ("axis_and_offset", true, false, false),
        ("axis_only", false, false, false),
        ("axis_offset_donor_decision_locked", true, true, false),
        ("axis_only_donor_decision_locked", false, true, false),
        ("axis_offset_decision_level_exclusion", true, false, true),
        ("axis_only_decision_level_exclusion", false, false, true),
    ] {
        let (s, c) = analyze(
            &edges,
            &p,
            Policy {
                offset,
                lock_donor_decision: lock,
                exclude_licensed_coarse_group: strong,
            },
        )?;
        policies.insert(name, s);
        proof.insert(name, c);
    }
    fs::create_dir(out)?;
    let writes = [
        (
            "receipt.json",
            json!({"schema":"uor-r4.4411-rival-matching/1","truth_sha256":TRAIN,
            "parent_sha256_from_4411_release":CKPT,"vocab_preamble_sha256":header_sha,
            "vocab_permutation_u16le_sha256":sha(&p.iter().flat_map(|i|i.to_le_bytes()).collect::<Vec<_>>()),
            "directed_edges":edges.len(),"distinct_row_offsets":142,"controls":finite,"policies":policies}),
        ),
        (
            "witnesses.json",
            json!({"edges":edges,"certificates":proof}),
        ),
    ];
    for (name, value) in writes {
        let mut bytes = serde_json::to_vec_pretty(&value)?;
        bytes.push(b'\n');
        fs::write(Path::new(out).join(name), bytes)?;
    }
    Ok(())
}
