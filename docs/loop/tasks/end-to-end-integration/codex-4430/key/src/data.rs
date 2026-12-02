use super::*;
use std::collections::BTreeMap;
use uor_r4_tokenizer::dialogue::{DialogueProtocol, Message};
const TRAIN:&str="Amelia Walter Jacob Lucy Oscar Zoe Henry Violet Clara Isaac Naomi Simon Emma Oliver Miles Alice Dylan Helen Leah Peter Nora Felix Ruby Caleb Louis Rachel Aaron Molly Lucas Stella Samuel Rose";
const DEV:&str="Sophie Evan Grace Colin Tessa Victor Iris Nolan Piper Hugo April Owen Julia Marcus Flora Axel Laura Gavin Fiona Jesse Penny Mason Hazel Adrian";
const VALUES: [[&str; 2]; 6] = [
    ["arrow", "balloon"],
    ["rod", "penny"],
    ["kayak", "nail"],
    ["camera", "glove"],
    ["cushion", "folder"],
    ["candle", "magnet"],
];
#[derive(Clone, Debug)]
pub struct Row {
    pub names: [String; 2],
    pub pair: usize,
    pub form: usize,
    pub swap: usize,
    pub rev: usize,
    pub side: usize,
    pub ids: Vec<u16>,
    pub actor: [usize; 2],
    pub value: [usize; 2],
    pub cue: usize,
}
fn toks(tok: &ByteBpeTokenizer, s: &str) -> Res<Vec<u16>> {
    Ok(tok
        .encode(&format!(" {s}"))
        .into_iter()
        .map(u16::try_from)
        .collect::<Result<_, _>>()?)
}
fn span(h: &[u16], n: &[u16]) -> Res<usize> {
    if n.is_empty() {
        return Err("empty span".into());
    }
    let mut idx = h
        .windows(n.len())
        .enumerate()
        .filter(|(_, w)| *w == n)
        .map(|(i, _)| i);
    let a = idx.next().ok_or("unmatched annotation")?;
    if idx.next().is_some() {
        return Err("ambiguous annotation".into());
    }
    Ok(a)
}
pub fn make(tok: &ByteBpeTokenizer, dev: bool) -> Res<Vec<Row>> {
    make_variant(tok, dev, None)
}
pub fn make_variant(
    tok: &ByteBpeTokenizer,
    dev: bool,
    variant: Option<(usize, usize, bool)>,
) -> Res<Vec<Row>> {
    let mut groups: BTreeMap<usize, Vec<&str>> = BTreeMap::new();
    for name in (if dev { DEV } else { TRAIN }).split_whitespace() {
        groups.entry(toks(tok, name)?.len()).or_default().push(name)
    }
    let pairs: Vec<_> = groups
        .values()
        .flat_map(|g| {
            g.chunks_exact(2)
                .map(|p| [p[0].to_owned(), p[1].to_owned()])
        })
        .collect();
    let cap = if dev { 8 } else { 12 };
    if pairs.len() < cap {
        return Err("insufficient same-length actor pairs".into());
    }
    build(
        tok,
        pairs.into_iter().take(cap).collect(),
        dev,
        false,
        variant,
    )
}
#[allow(dead_code)]
pub fn collision(tok: &ByteBpeTokenizer, wf: usize, qf: usize) -> Res<Vec<Row>> {
    let mut names = Vec::new();
    for [a, b] in [
        ["Adela", "Annika"],
        ["Aurelia", "Cordelia"],
        ["Callahan", "Fintan"],
        ["Avalon", "Halcyon"],
        ["Bastian", "Cillian"],
        ["Celina", "Evelina"],
        ["Delphine", "Emmeline"],
    ] {
        let x = toks(tok, a)?;
        let y = toks(tok, b)?;
        if x == y || x.last() != y.last() || TRAIN.split_whitespace().any(|v| v == a || v == b) {
            return Err("lexical challenge control failed".into());
        }
        names.push([a.to_string(), b.to_string()]);
    }
    build(tok, names, true, false, Some((wf, qf, false)))
}
pub fn gallery(tok: &ByteBpeTokenizer, names: Vec<[String; 2]>) -> Res<Vec<Row>> {
    build(tok, names, true, true, None)
}
fn build(
    tok: &ByteBpeTokenizer,
    pairs: Vec<[String; 2]>,
    dev: bool,
    gallery: bool,
    variant: Option<(usize, usize, bool)>,
) -> Res<Vec<Row>> {
    let proto = DialogueProtocol::literal_roles_v2(tok)?;
    let enc = proto.bind(tok)?;
    let mut rows = Vec::new();
    for (pair, names) in pairs.into_iter().enumerate() {
        let vals = if gallery {
            ["book", "chair"]
        } else {
            VALUES[(pair + if dev { 3 } else { 0 }) % VALUES.len()]
        };
        for form in 0..if dev && variant.is_none() { 2 } else { 1 } {
            for swap in 0..2 {
                for rev in 0..2 {
                    for side in 0..2 {
                        if gallery && (side != 0 || swap != 0) {
                            continue;
                        }
                        let (wf, qf, decoy) = variant.unwrap_or((form, form, false));
                        let mut sentences: Vec<_> = (0..2)
                            .map(|physical| {
                                let k = physical ^ rev;
                                if wf == 0 {
                                    format!("{} carried the {}.", names[k], vals[k ^ swap])
                                } else {
                                    format!("{} was carrying the {}.", names[k], vals[k ^ swap])
                                }
                            })
                            .collect();
                        if decoy {
                            sentences[0] = format!("Near the book, {}", sentences[0]);
                        }
                        let q = if qf == 0 {
                            format!("What did {} carry?", names[side])
                        } else {
                            format!("Which object was {} carrying?", names[side])
                        };
                        let messages = [
                            Message {
                                role: "user",
                                content: &sentences[0],
                            },
                            Message {
                                role: "user",
                                content: &sentences[1],
                            },
                            Message {
                                role: "user",
                                content: &q,
                            },
                        ];
                        let (full, range) = enc.encode_assistant_prefix_with_user_range(&messages);
                        if full.emitted_turns != 3 || full.special_token_occurrences != 0 {
                            return Err("invalid dialogue".into());
                        }
                        let ids: Vec<u16> = full
                            .tokens
                            .into_iter()
                            .map(u16::try_from)
                            .collect::<Result<_, _>>()?;
                        let (mut actor, mut value) = ([0; 2], [0; 2]);
                        for physical in 0..2 {
                            let side = physical ^ rev;
                            let (part, r) =
                                enc.encode_assistant_prefix_with_user_range(&messages[..=physical]);
                            let r = r.ok_or("missing fact range")?;
                            let content = toks(tok, &sentences[physical])?;
                            if ids[r.clone()] != content
                                || part.tokens[..r.end]
                                    .iter()
                                    .copied()
                                    .ne(ids[..r.end].iter().map(|x| u32::from(*x)))
                            {
                                return Err("source prefix drift".into());
                            }
                            let a = toks(tok, &names[side])?;
                            let v = toks(tok, vals[side ^ swap])?;
                            if v.len() != 1 {
                                return Err("multi-piece value".into());
                            }
                            actor[side] = r.start + span(&content, &a)? + a.len() - 1;
                            value[side] = r.start + span(&content, &v)?;
                        }
                        let a = toks(tok, &names[side])?;
                        let r = range.ok_or("missing question range")?;
                        let cue = r.start + span(&ids[r.clone()], &a)? + a.len() - 1;
                        rows.push(Row {
                            names: names.clone(),
                            pair,
                            form,
                            swap,
                            rev,
                            side,
                            ids,
                            actor,
                            value,
                            cue,
                        });
                    }
                }
            }
        }
    }
    Ok(rows)
}
#[derive(Clone)]
pub struct Snap {
    pub carry: Vec<Vec<i32>>,
    pub shifts: Vec<Vec<i32>>,
}
pub struct Stream {
    pub x: Vec<Vec<i32>>,
    pub ids: Vec<u16>,
    pub writes: Vec<usize>,
    pub next: u16,
}
pub struct Case {
    pub row: Row,
    pub s: Stream,
    pub snapshots: [Snap; 3],
}
pub fn observe(p: &ButterflyV4Prepared, r: &Row, patch: Option<(usize, &Snap)>) -> Res<Case> {
    let mut n = p.new_session();
    let mut x = Vec::new();
    let mut snapshots: [Option<Snap>; 3] = [None, None, None];
    let mut next = 0;
    for (i, &id) in r.ids.iter().enumerate() {
        next = p.step_greedy(id, &mut n)?;
        let k = n.kv_last.as_ref().ok_or("missing native KV cache")?;
        if k.step != i {
            return Err("native step drift".into());
        }
        x.push(k.x_trunk.clone());
        for (j, &at) in [r.actor[0], r.actor[1], r.cue].iter().enumerate() {
            if i == at {
                snapshots[j] = Some(Snap {
                    carry: n.carry.clone(),
                    shifts: n.shift_hist.clone(),
                })
            }
        }
        if let Some((at, s)) = patch {
            if at == i {
                n.carry.clone_from(&s.carry);
                n.shift_hist.clone_from(&s.shifts)
            }
        }
    }
    let mem = n.kv_mem;
    let writes = mem.entry_step[mem.start..].to_vec();
    if writes
        .iter()
        .zip(&mem.tokens[mem.start..])
        .any(|(&t, &v)| t == 0 || r.ids[t] != v)
        || !r.value.iter().all(|v| writes.contains(v))
    {
        return Err("native visible entries disagree".into());
    }
    let [a, b, c] = snapshots;
    Ok(Case {
        row: r.clone(),
        s: Stream {
            x,
            ids: r.ids.clone(),
            writes,
            next,
        },
        snapshots: [
            a.ok_or("no state A")?,
            b.ok_or("no state B")?,
            c.ok_or("no question state")?,
        ],
    })
}
