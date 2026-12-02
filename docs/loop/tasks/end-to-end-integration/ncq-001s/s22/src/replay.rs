// S21b causal tokenization, key provenance, and native forward parity checks.
use super::*;
fn locate(hay: &[u16], needle: &[u16]) -> usize {
    assert!(!needle.is_empty());
    let hits: Vec<_> = hay
        .windows(needle.len())
        .enumerate()
        .filter(|(_, v)| *v == needle)
        .map(|(i, _)| i)
        .collect();
    assert_eq!(hits.len(), 1, "source answer occurrence must be unique");
    hits[0]
}
#[derive(Clone)]
pub(super) struct Record {
    pub(super) article: usize,
    pub(super) side: usize,
    pub(super) reversed: bool,
    pub(super) tokens: Vec<u16>,
    pub(super) source_end: usize,
    pub(super) gold_step: usize,
    pub(super) partner_step: usize,
}
fn tokenized(tok: &ByteBpeTokenizer, i: usize, side: usize, reversed: bool) -> Record {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let enc = proto.bind(tok).unwrap();
    let z = text(i, side, reversed);
    let out = enc.encode_assistant_prefix(&[Message {
        role: "user",
        content: &z,
    }]);
    assert_eq!(out.special_token_occurrences, 0);
    let tokens: Vec<u16> = out
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect();
    assert_eq!(&tokens[..4], &[0, 55, 2728, 28]);
    let source: Vec<u16> = tok
        .encode(&format!(" {}", passage(i, reversed)))
        .into_iter()
        .map(|x| u16::try_from(x).unwrap())
        .collect();
    let source_end = source.len() + 4;
    assert_eq!(&tokens[4..source_end], source);
    let answer = |word: &str| {
        let needle: Vec<u16> = tok
            .encode(&format!(" {word}"))
            .into_iter()
            .map(|x| u16::try_from(x).unwrap())
            .collect();
        assert_eq!(
            needle.len(),
            1,
            "S21 source values must be single BPE tokens"
        );
        4 + locate(&tokens[4..source_end], &needle)
    };
    let gold_step = answer(VALUES[2 * i + side]);
    let partner_step = answer(VALUES[2 * i + 1 - side]);
    assert_ne!(gold_step, partner_step);
    Record {
        article: i,
        side,
        reversed,
        tokens,
        source_end,
        gold_step,
        partner_step,
    }
}
#[derive(Clone)]
pub(super) struct Trace {
    pub(super) mem: uor_r4_native_vector::butterfly_kvread::KvMemory,
    pub(super) history: Vec<KvStepCache>,
    pub(super) source_entries: Vec<usize>,
    pub(super) gold: usize,
    pub(super) partner: usize,
}
pub(super) fn replay(prep: &ButterflyV4Prepared, r: &Record) -> Trace {
    let mut s = prep.new_session();
    let mut history = vec![];
    for &id in &r.tokens {
        prep.step_greedy(id, &mut s).unwrap();
        history.push(s.kv_last.as_ref().unwrap().clone());
    }
    let query = history.last().unwrap();
    let q: &[i32; D] = query.q_out[..D].try_into().unwrap();
    let scores: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .map(|j| kv_score(q, &s.kv_mem.keys[j]))
        .collect();
    let selected = kv_top_k(&scores);
    assert_eq!(
        selected
            .iter()
            .map(|&(j, _)| j + s.kv_mem.start)
            .collect::<Vec<_>>(),
        query.picked
    );
    assert_eq!(
        selected.iter().map(|&(_, z)| z).collect::<Vec<_>>(),
        query.z
    );
    assert_eq!(kv_sparsemax(&query.z).0, query.p);
    let source_entries: Vec<_> = (s.kv_mem.start..s.kv_mem.keys.len())
        .filter(|&e| {
            let t = s.kv_mem.entry_step[e];
            t >= 4 && t < r.source_end
        })
        .collect();
    let get = |step| {
        source_entries
            .iter()
            .copied()
            .find(|&e| s.kv_mem.entry_step[e] == step)
            .unwrap()
    };
    let gold = get(r.gold_step);
    let partner = get(r.partner_step);
    assert_eq!(s.kv_mem.tokens[gold], r.tokens[r.gold_step]);
    assert_eq!(s.kv_mem.tokens[partner], r.tokens[r.partner_step]);
    for &e in &source_entries {
        let t = s.kv_mem.entry_step[e];
        assert_eq!(&s.kv_mem.keys[e][..], &history[t - 1].c_out[..D]);
    }
    Trace {
        mem: s.kv_mem,
        history,
        source_entries,
        gold,
        partner,
    }
}
pub(super) fn population(tok: &ByteBpeTokenizer, start: usize, end: usize) -> Vec<Record> {
    let mut out = Vec::new();
    for article in start..end {
        for reversed in [false, true] {
            for side in [0, 1] {
                out.push(tokenized(tok, article, side, reversed));
            }
        }
    }
    out
}
