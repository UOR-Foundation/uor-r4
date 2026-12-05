//! A1 TRAIN/VAL item generator (written by this unit). Emits extractor items. Integer only.
//! Real items come in twins: one passage, asked for its first-written fact (order 0) and its
//! last-written fact (order 1). No-source items ask for a name that the passage never writes.
use crate::model::{splitmix, Rng};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};

const NAMES: &str = "Abel Agnes Alder Alma Amos Anselm Ariel Arlo Astrid Barnaby Beatrix Benedict Bernice Bertram Blythe Bram Briar Bronwen Caleb Calista Cedric Clarice Clement Colette Conrad Cosima Cyrus Dahlia Damian Dalton Desmond Dorian Edmund Eleanor Elias Elmer Elodie Emory Enid Ephraim Esme Eugene Evander Fabian Felix Fenella Ferris Fiona Flora Gareth Gemma Gideon Gladys Gordon Greta Gwen Hamish Harlan Hattie Hector Henrietta Hilda Hollis Horace Hugo Ignatius Imogen Ingrid Isidore Ivor Jasper Jethro Jocelyn Josiah Judith Julian Kenneth Kieran Lachlan Lavinia Leopold Lila Linus Lorna Lucian Lydia Magnus Marcus Marigold Matilda Maxwell Mercer Mildred Milo Mortimer Nadia Nathaniel Nell Nigel Nora Octavia Olwen Orson Osmond Otis Pascal Penelope Percival Phoebe Piers Priscilla Quentin Quincy Rafferty Rhoda Rolf Rosalind Rupert Sabrina Samson Selwyn Seraphina Silas Sonia Stanley Sylvia Tamsin Thaddeus Theo Tobias Tristan Ulysses Ursula Valerie Vera Victor Vivian Waldo Walter Wendell Wilfred Winifred Xavier Yolanda Zachary Zelda Zora";
const NOUNS: &str = "anchor apple basket bell blanket book boot bottle bowl box brick broom brush button cage camera candle cane carpet chain cheese clock coat coin comb compass cord crate crown cup curtain dish door drum feather fence flag flask flute fork frame gate glass globe glove hammer hat helmet hook horn jar jug kettle key kite ladder lamp lantern leaf letter lock mask mat mirror net needle nest oar package pan paper pen pillow pipe plate pole pot purse quilt radio rake rope rug saddle sack saw scarf shell shield shoe shovel sign spade spoon stool stove sword table tent tool torch towel toy tray trunk tub umbrella vase violin wagon wheel whistle window wire wrench";
const FILL: [&str; 8] = [
    "The day was quiet.",
    "It had rained all morning.",
    "The road was long.",
    "Nobody spoke for a while.",
    "The light was fading.",
    "A dog barked nearby.",
    "The market was crowded.",
    "Wind moved the trees.",
];
const QS: [&str; 3] = ["What did {} carry?", "What was {} carrying?", "{} carried what?"];

pub fn lists() -> (Vec<&'static str>, Vec<&'static str>) {
    (NAMES.split_whitespace().collect(), NOUNS.split_whitespace().collect())
}
pub fn identity_hash() -> String {
    format!("{:x}", Sha256::digest(format!("{}\n{}", NAMES, NOUNS).as_bytes()))
}

fn pick_distinct(r: &mut Rng, pool: &[&'static str], n: usize) -> Vec<&'static str> {
    let mut v: Vec<&'static str> = Vec::new();
    while v.len() < n {
        let x = pool[r.below(pool.len())];
        if !v.contains(&x) {
            v.push(x);
        }
    }
    v
}

/// `val`: use the last fifth of each pool; otherwise the first four fifths.
fn pools(val: bool) -> (Vec<&'static str>, Vec<&'static str>) {
    let (n, o) = lists();
    let cut = |v: Vec<&'static str>| {
        let k = v.len() * 4 / 5;
        if val { v[k..].to_vec() } else { v[..k].to_vec() }
    };
    (cut(n), cut(o))
}

pub fn gen(seed: u64, val: bool, bases: usize) -> Vec<Value> {
    let (np, op) = pools(val);
    let mut r = Rng(splitmix(seed * 31 + if val { 7 } else { 3 }));
    let mut out = Vec::new();
    for b in 0..bases {
        let e = 2 + r.below(4); // 2..=5 actors
        let names = pick_distinct(&mut r, &np, e + 1);
        let vals = pick_distinct(&mut r, &op, e);
        // passage clauses, filler allowed between them
        let mut parts: Vec<String> = Vec::new();
        let mut nfill = r.below(3);
        for i in 0..e {
            while nfill > 0 && r.below(2) == 0 {
                parts.push(FILL[r.below(FILL.len())].to_string());
                nfill -= 1;
            }
            parts.push(format!("{} carried the {}.", names[i], vals[i]));
        }
        let passage = parts.join(" ");
        let facts: Vec<Value> = (0..e).map(|i| json!({"name": names[i], "value": vals[i]})).collect();
        let q = r.below(QS.len());
        let qs = |n: &str| QS[q].replace("{}", n);
        let ids = (format!("a1{}-{}-0", if val { "v" } else { "t" }, b), format!("a1{}-{}-1", if val { "v" } else { "t" }, b));
        for (k, (ai, id)) in [(0usize, &ids.0), (e - 1, &ids.1)].iter().enumerate() {
            let other = if k == 0 { &ids.1 } else { &ids.0 };
            out.push(json!({"id": id, "kind": "real", "pair": format!("a1{}-{}", if val { "v" } else { "t" }, b),
                "twin": other, "family": "A1", "order": k, "passage": passage, "question": qs(names[*ai]),
                "facts": facts, "asked": names[*ai], "answer": vals[*ai]}));
        }
        if b % 4 == 0 {
            // no-source: the asked name is written nowhere in the passage
            out.push(json!({"id": format!("a1{}-{}-n", if val { "v" } else { "t" }, b), "kind": "nosrc", "pair": "", "twin": "",
                "family": "A1", "order": 0, "passage": passage, "question": qs(names[e]),
                "facts": [], "asked": names[e], "answer": Value::Null}));
        }
    }
    out
}
