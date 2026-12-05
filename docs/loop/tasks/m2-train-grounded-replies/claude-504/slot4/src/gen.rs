//! A3 TRAIN / validation item generator (claude-502): the claude-501 A2 generator with more frames (24 clause, 10 question, 16 filler). Integer only. Emits extractor items.
//! Identities come only from the A2 pools (lists/pool-a2-*.txt); train and validation use disjoint
//! identity subsets chosen by a salted hash. CONTRACT-H2 was committed before this file existed.
//! Real items come in twins (first-written and last-written actor asked); no-source items ask for a
//! name the passage never writes (its `facts` still list the passage actors: A2 TRAIN needs the true
//! name-ends of every passage as training targets; the H2 contract keeps `facts` empty for no-source). About 40% of passages are drawn to contain (the unit test asserts at least 30%) two actors whose names share a
//! final BPE token (groups taken from the vetted names file), so the key cannot rely on the last token.
use crate::rng::{splitmix, Rng};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

const A2_NAMES: &str = include_str!("../../../claude-501/lists/pool-a2-names.txt");
const A2_NOUNS: &str = include_str!("../../../claude-501/lists/pool-a2-nouns.txt");
const NAMES_VET: &str = include_str!("../../../claude-501/lists/names-vet.txt");

/// 24 clause frames (none of CONTRACT-H2's illustrations, never "carried"). {N} name, {O} object, always after "the". The object
/// is at most five words after the name, with no other name and no full stop between. Five frames put the name mid-clause.
pub const CLAUSES: [&str; 24] = [
    "{N} brought the {O} to the market.",
    "{N} found the {O} under a hedge.",
    "{N} had borrowed the {O} last week.",
    "{N} sold the {O} for a fair price.",
    "{N} left the {O} by the door.",
    "{N} was holding the {O} at noon.",
    "{N} now owns the {O} outright.",
    "{N} showed the {O} to a neighbour.",
    "{N} bought the {O} on Friday.",
    "{N} lost the {O} near the river.",
    "{N} picked up the {O} this morning.",
    "{N} is looking after the {O} for now.",
    "Later that day {N} fetched the {O}.",
    "{N} has the {O} at home.",
    "{N} won the {O} at the fair.",
    "{N} wrapped the {O} in old paper.",
    "{N} hid the {O} behind the stairs.",
    "They say {N} inherited the {O}.",
    "{N} mended the {O} with great care.",
    "{N} ordered the {O} from a catalogue.",
    "{N} placed the {O} on the top step.",
    "At the sale {N} chose the {O} first.",
    "Last spring {N} built the {O} alone.",
    "In the end {N} kept the {O}.",
];
pub const FILL: [&str; 16] = [
    "The sky was grey.",
    "Rain tapped the glass.",
    "A bird sang twice.",
    "The street smelled of smoke.",
    "Nobody was in a hurry.",
    "Mist hung in the air.",
    "The hour was late.",
    "A wagon rolled past.",
    "It was colder than usual.",
    "The shops had closed early.",
    "Somewhere a door slammed.",
    "The river ran high that year.",
    "Lunch was served at one.",
    "The square stood empty.",
    "Clouds gathered in the west.",
    "The kettle was still warm.",
];
pub const QS: [&str; 10] = [
    "Which item belongs to {}?",
    "What does {} have?",
    "{} owns which thing?",
    "Can you tell me what {} has?",
    "What is {} keeping?",
    "Which thing is with {}?",
    "What ended up with {}?",
    "Do you know what {} got?",
    "Tell me, what does {} hold?",
    "What is the thing {} has?",
];

fn pool_of(list: &str, val: bool) -> Vec<&str> {
    list.split_whitespace()
        .filter(|w| {
            let h = Sha256::digest(format!("claude502-a3-split-v1:{}", w).as_bytes())[0];
            (h % 5 == 0) == val
        })
        .collect()
}
pub fn names(val: bool) -> Vec<&'static str> {
    pool_of(A2_NAMES, val)
}
pub fn nouns(val: bool) -> Vec<&'static str> {
    pool_of(A2_NOUNS, val)
}
/// final-token groups (>= 2 members) over the given names, from the vetted names file
pub fn groups(ns: &[&'static str]) -> Vec<Vec<&'static str>> {
    let mut m: BTreeMap<u32, Vec<&'static str>> = BTreeMap::new();
    for l in NAMES_VET.lines() {
        let p: Vec<&str> = l.split_whitespace().collect();
        if p.len() == 4 {
            if let Some(n) = ns.iter().find(|&&x| x == p[0]) {
                m.entry(p[2].parse().unwrap()).or_default().push(n);
            }
        }
    }
    m.into_values().filter(|v| v.len() >= 2).collect()
}
pub fn identity_hash() -> String {
    format!("{:x}", Sha256::digest(format!("{}\n{}", A2_NAMES, A2_NOUNS).as_bytes()))
}

fn clash(a: &str, b: &str) -> bool {
    a.contains(b) || b.contains(a)
}

pub fn gen(seed: u64, val: bool, bases: usize) -> Vec<Value> {
    let (np, op) = (names(val), nouns(val));
    let grp = groups(&np);
    let tag = if val { "v" } else { "t" };
    let mut r = Rng(splitmix(seed * 41 + if val { 11 } else { 5 }));
    let mut out = Vec::new();
    for b in 0..bases {
        let e = 2 + r.below(4);
        let mut ns: Vec<&'static str> = Vec::new();
        if r.below(10) < 4 && !grp.is_empty() {
            let g = &grp[r.below(grp.len())];
            let a = g[r.below(g.len())];
            let mut c = g[r.below(g.len())];
            while c == a {
                c = g[r.below(g.len())];
            }
            ns.push(a);
            ns.push(c);
        }
        while ns.len() < e + 1 {
            let x = np[r.below(np.len())];
            if !ns.iter().any(|y| clash(x, y)) {
                ns.push(x);
            }
        }
        // the first e are actors in a random order, the last is the absent (no-source) name
        let absent = ns.pop().unwrap();
        for i in (1..ns.len()).rev() {
            ns.swap(i, r.below(i + 1));
        }
        ns.truncate(e);
        let mut vals: Vec<&'static str> = Vec::new();
        while vals.len() < e {
            let x = op[r.below(op.len())];
            if !vals.contains(&x) {
                vals.push(x);
            }
        }
        let mut parts: Vec<String> = Vec::new();
        let mut nfill = r.below(3);
        for i in 0..e {
            while nfill > 0 && r.below(2) == 0 {
                parts.push(FILL[r.below(FILL.len())].to_string());
                nfill -= 1;
            }
            parts.push(CLAUSES[r.below(CLAUSES.len())].replace("{N}", ns[i]).replace("{O}", vals[i]));
        }
        let passage = parts.join(" ");
        let facts: Vec<Value> = (0..e).map(|i| json!({"name": ns[i], "value": vals[i]})).collect();
        let q = r.below(QS.len());
        let qs = |n: &str| QS[q].replace("{}", n);
        let id = |k: &str| format!("a3{}-{}-{}", tag, b, k);
        for (k, ai) in [0usize, e - 1].iter().enumerate() {
            out.push(json!({"id": id(&k.to_string()), "kind": "real", "pair": format!("a3{}-{}", tag, b),
                "twin": id(&(1 - k).to_string()), "family": "A3", "order": k, "passage": passage,
                "question": qs(ns[*ai]), "facts": facts, "asked": ns[*ai], "answer": vals[*ai]}));
        }
        if b % 4 == 0 {
            out.push(json!({"id": id("n"), "kind": "nosrc", "pair": "", "twin": "", "family": "A3", "order": 0,
                "passage": passage, "question": qs(absent), "facts": facts, "asked": absent, "answer": Value::Null}));
        }
    }
    out
}

/// Reported-only wordings that do not close every fact with its own full stop (claude-504). Validation identities only.
/// `and`: two facts joined by ", and" in one sentence. `comma`: three facts in one comma-joined sentence. `open`: every fact
/// has its own sentence except the last, which runs into the question with ", so" and no full stop. Twins ask the first-
/// and the last-written actor.
pub fn gen_joined(seed: u64, bases: usize) -> Vec<Value> {
    let (np, op) = (names(true), nouns(true));
    let bodies: Vec<&str> = CLAUSES.iter().filter(|c| c.starts_with("{N}")).map(|c| c.trim_end_matches('.')).collect();
    let mut r = Rng(splitmix(seed * 43 + 17));
    let mut out = Vec::new();
    for (fam, e) in [("and", 4usize), ("comma", 3), ("open", 3)] {
        for b in 0..bases {
            let mut ns: Vec<&'static str> = Vec::new();
            while ns.len() < e {
                let x = np[r.below(np.len())];
                if !ns.iter().any(|y| clash(x, y)) {
                    ns.push(x);
                }
            }
            let mut vals: Vec<&'static str> = Vec::new();
            while vals.len() < e {
                let x = op[r.below(op.len())];
                if !vals.contains(&x) {
                    vals.push(x);
                }
            }
            let cl: Vec<String> = (0..e).map(|i| bodies[r.below(bodies.len())].replace("{N}", ns[i]).replace("{O}", vals[i])).collect();
            let q = r.below(QS.len());
            let filler = FILL[r.below(FILL.len())];
            let passage = match fam {
                "and" => format!("{}, and {}. {} {}, and {}.", cl[0], cl[1], filler, cl[2], cl[3]),
                "comma" => format!("{} {}, {}, {}.", filler, cl[0], cl[1], cl[2]),
                _ => format!("{}. {} {}. {}, so", cl[0], filler, cl[1], cl[2]),
            };
            let qs = |n: &str| {
                let t = QS[q].replace("{}", n);
                if fam == "open" && !QS[q].starts_with("{}") { t[..1].to_lowercase() + &t[1..] } else { t }
            };
            let facts: Vec<Value> = (0..e).map(|i| json!({"name": ns[i], "value": vals[i]})).collect();
            let id = |k: &str| format!("a3j-{}-{}-{}", fam, b, k);
            for (k, ai) in [0usize, e - 1].iter().enumerate() {
                out.push(json!({"id": id(&k.to_string()), "kind": "real", "pair": format!("a3j-{}-{}", fam, b), "twin": id(&(1 - k).to_string()),
                    "family": "A3J", "order": k, "passage": passage, "question": qs(ns[*ai]), "facts": facts, "asked": ns[*ai], "answer": vals[*ai]}));
            }
        }
    }
    out
}
pub fn to_jsonl(items: &[Value]) -> Vec<u8> {
    items.iter().flat_map(|v| [serde_json::to_vec(v).unwrap(), b"\n".to_vec()].concat()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn train_val_identities_disjoint_and_cover_pool() {
        let (nt, nv) = (names(false), names(true));
        assert!(nt.iter().all(|x| !nv.contains(x)));
        assert_eq!(nt.len() + nv.len(), A2_NAMES.split_whitespace().count());
        let (ot, ov) = (nouns(false), nouns(true));
        assert!(ot.iter().all(|x| !ov.contains(x)));
        assert!(!nv.is_empty() && !ov.is_empty());
    }
    #[test]
    fn items_obey_contract_rules() {
        for val in [false, true] {
            let items = gen(1, val, 300);
            let (ns, os) = (names(val), nouns(val));
            let mut shared = 0;
            let mut reals = 0;
            for it in &items {
                let p = it["passage"].as_str().unwrap();
                let q = it["question"].as_str().unwrap();
                assert_eq!(q.matches('?').count(), 1);
                assert!(!p.contains('?') && !p.contains("carried"));
                assert!(p.split(". ").all(|_| true) && p.ends_with('.'));
                if it["kind"] == "real" {
                    let facts = it["facts"].as_array().unwrap();
                    for f in facts {
                        assert!(ns.contains(&f["name"].as_str().unwrap()));
                        assert!(os.contains(&f["value"].as_str().unwrap()));
                        assert_eq!(p.matches(f["name"].as_str().unwrap()).count(), 1);
                    }
                    let asked = it["asked"].as_str().unwrap();
                    let idx = if it["order"] == 0 { 0 } else { facts.len() - 1 };
                    assert_eq!(facts[idx]["name"], asked);
                    assert!(q.contains(asked));
                    reals += 1;
                    let fns: Vec<&str> = facts.iter().map(|f| f["name"].as_str().unwrap()).collect();
                    if groups(&ns).iter().any(|g| g.iter().filter(|x| fns.contains(x)).count() >= 2) {
                        shared += 1;
                    }
                } else {
                    assert!(!p.contains(it["asked"].as_str().unwrap()));
                }
            }
            assert!(shared * 100 >= reals * 30, "shared-final-token share {}/{}", shared, reals);
        }
    }
    #[test]
    fn joined_wordings_have_the_stated_punctuation() {
        let items = gen_joined(1, 50);
        assert_eq!(items.len(), 300);
        for it in &items {
            let (p, q, id) = (it["passage"].as_str().unwrap(), it["question"].as_str().unwrap(), it["id"].as_str().unwrap());
            assert_eq!(q.matches('?').count(), 1);
            assert!(!p.contains('?'));
            for f in it["facts"].as_array().unwrap() {
                assert_eq!(p.matches(f["name"].as_str().unwrap()).count(), 1);
                assert_eq!(p.matches(&format!(" {}", f["value"].as_str().unwrap())).count(), 1);
            }
            if id.starts_with("a3j-and-") { assert_eq!((p.matches(", and ").count(), p.matches('.').count()), (2, 3)); }
            if id.starts_with("a3j-comma-") { assert_eq!((p.matches(", ").count(), p.matches('.').count()), (2, 2)); }
            if id.starts_with("a3j-open-") { assert!(p.ends_with(", so") && p.matches('.').count() == 3); }
        }
    }
    #[test]
    fn clause_frames_distinct_and_banned_absent() {
        assert!(CLAUSES.iter().all(|c| !c.contains("carried") && c.contains("{N}") && c.contains("{O}")));
        let mut v = CLAUSES.to_vec();
        v.sort();
        v.dedup();
        assert_eq!(v.len(), CLAUSES.len());
    }
}
