//! claude-531: a turn read over stored training dialogue.
//!
//! The decoder's own prediction sees four tokens, so at the start of a reply it cannot depend on
//! the prompt. This subcommand gives the prompt a second path to the output: one bounded integer
//! dot per stored record picks the stored dialogues whose first user turn is nearest to the
//! prompt's, their tokens are placed before the prompt, and the claude-530 decoder (model plus copy
//! read, constants unchanged) writes the reply. Nothing is trained.
use super::*;

const USER: [u16; 3] = [55, 2728, 28];
const MARK: [u16; 6] = [201, 35, 560, 652, 714, 28];

fn find(hay: &[u16], needle: &[u16]) -> Option<usize> {
    hay.windows(needle.len()).position(|w| w == needle)
}

/// The first user turn of a record `[BOS, User:, turn.., \nAssistant:, ..]`, at most `cap` tokens.
pub(crate) fn first_turn(rec: &[u16], cap: usize) -> Option<&[u16]> {
    if rec.len() < 4 || rec[0] != BOS || rec[1..4] != USER {
        return None;
    }
    let end = find(&rec[4..], &MARK)?;
    if end == 0 {
        return None;
    }
    Some(&rec[4..4 + end.min(cap)])
}

/// The last user turn of a prompt prefix that ends with the assistant marker.
pub(crate) fn last_turn(prefix: &[u16]) -> Option<&[u16]> {
    let body = prefix.strip_suffix(&MARK)?;
    let start = (0..body.len().saturating_sub(USER.len() - 1)).rev().find(|&i| body[i..i + USER.len()] == USER)? + USER.len();
    (start < body.len()).then(|| &body[start..])
}

/// Integer weight of a token: floor(log2(turns / turns holding it)), at least 0. Counted.
pub(crate) fn weights(df: &[u32], turns: u32) -> Vec<i64> {
    df.iter().map(|&c| if c == 0 { 0 } else { i64::from((turns / c).max(1).ilog2()) }).collect()
}

/// 8-bit turn vector: unit of the weighted sum of the read's own-token rows over the turn's
/// distinct tokens. Order-free by construction.
pub(crate) fn turn_vec(r: &ReadI, w: &[i64], turn: &[u16], acc: &mut [i64], out: &mut [i8]) {
    acc.fill(0);
    let mut seen: Vec<u16> = turn.to_vec();
    seen.sort_unstable();
    seen.dedup();
    for t in seen {
        let wt = w[usize::from(t)];
        if wt != 0 {
            for (a, &b) in acc.iter_mut().zip(r.kr(0, t)) {
                *a += wt * i64::from(b);
            }
        }
    }
    unit_i8(acc, out);
}

/// Instrument only (token matching, not a mechanism): weighted share of the query's distinct
/// tokens found in the turn, in parts per thousand.
fn overlap(w: &[i64], q: &[u16], turn: &[u16]) -> i64 {
    let set: HashSet<u16> = turn.iter().copied().collect();
    let qs: HashSet<u16> = q.iter().copied().collect();
    let all: i64 = qs.iter().map(|&t| w[usize::from(t)]).sum();
    let hit: i64 = qs.iter().filter(|t| set.contains(t)).map(|&t| w[usize::from(t)]).sum();
    let extra = set.len().saturating_sub(qs.len()) as i64;
    if all == 0 {
        0
    } else {
        1000 * hit / all - extra.min(200)
    }
}

/// Indices of the `k` largest scores, best first; ties to the lower index.
pub(crate) fn top(scores: &[i64], k: usize) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..scores.len()).collect();
    idx.sort_by(|&a, &b| scores[b].cmp(&scores[a]).then(a.cmp(&b)));
    idx.truncate(k);
    idx
}

pub(crate) fn cmd_recall(a: &Args) -> R<()> {
    let cap: usize = a.num("cap", 48)?;
    let k: usize = a.num("k", 3)?;
    let rec_cap: usize = a.num("record-tokens", 600)?;
    let turn_cap: usize = a.num("turn-tokens", 256)?;
    let (model, model_sha) = load_model(a.get("model")?)?;
    let prep = ButterflyV4Prepared::from_model(&model).map_err(er)?;
    let h = Head::new(&model, &prep);
    let (rf, read_sha) = load_read(a.get("read")?)?;
    let ri = ReadI::from_float(&rf);
    let (tables, weights_sha) = load_tables(a.get("weights")?)?;
    let tok_bytes = read_file(a.get("tokenizer")?)?;
    let tokenizer = uor_r4_tokenizer::ByteBpeTokenizer::from_tokenizer_json_bytes(&tok_bytes).ok_or("not a byte-level BPE tokenizer")?;
    let show = |ids: &[u16]| String::from_utf8_lossy(&tokenizer.decode_bytes(&ids.iter().map(|&t| u32::from(t)).collect::<Vec<_>>())).into_owned();
    let conv = String::from_utf8(read_file(a.get("conversations")?)?).map_err(er)?;
    let want: Vec<&str> = a.get("ids")?.split(',').collect();
    let keys = Keys::I(&ri);

    // The store: every record of the stream that opens with a user turn.
    let (stream, first, count) = read_uort_tail(a.get("stream")?, a.num("tail-tokens", usize::MAX)?)?;
    let recs = records(&stream);
    let mut store: Vec<(usize, usize, usize)> = Vec::new(); // start, end, turn length
    let mut ends_eos = 0usize;
    for &(s, e) in &recs {
        if let Some(t) = first_turn(&stream[s..e], turn_cap) {
            store.push((s, e, t.len()));
            ends_eos += usize::from(stream[e - 1] == EOS);
        }
    }
    if store.is_empty() {
        return Err("no record of the stream opens with a user turn".into());
    }
    let turn = |i: usize| &stream[store[i].0 + 4..store[i].0 + 4 + store[i].2];
    let mut df = vec![0u32; VOCAB];
    for i in 0..store.len() {
        let mut seen = turn(i).to_vec();
        seen.sort_unstable();
        seen.dedup();
        for t in seen {
            df[usize::from(t)] += 1;
        }
    }
    let w = weights(&df, store.len() as u32);
    let d = ri.d;
    let mut acc = vec![0i64; d];
    let mut vecs = vec![0i8; store.len() * d];
    for i in 0..store.len() {
        turn_vec(&ri, &w, turn(i), &mut acc, &mut vecs[i * d..(i + 1) * d]);
    }
    let mut text = format!(
        "claude-531 recall. model sha256 {model_sha}; read sha256 {read_sha}; weights sha256 {weights_sha}; tokenizer sha256 {}.\n\
         Stream tokens [{first}, {count}): {} records, {} open with a user turn (the store), {} of those end with the end token.\n\
         k={k}, {rec_cap} tokens kept per stored record, {cap}-token cap, greedy. One {d}-wide 8-bit integer dot per stored record.\n\
         Arms: turn+D and turn+ED = the claude-530 decoder with the k nearest stored records placed before the prompt;\n\
         far+D = the same with the k records at fixed far positions of the store (control); none+D = no stored records, same constants.\n\
         [..] marks tokens the decoder took from the copy read.\n",
        sha256_hex(&tok_bytes),
        recs.len(),
        store.len(),
        ends_eos
    );
    let mut trace = Vec::new();
    for (pi, id) in want.iter().enumerate() {
        let line = conv
            .lines()
            .map(|l| serde_json::from_str::<serde_json::Value>(l).map_err(er))
            .collect::<R<Vec<_>>>()?
            .into_iter()
            .find(|v| v["id"].as_str() == Some(*id))
            .ok_or_else(|| format!("no conversation {id}"))?;
        let prefix: Vec<u16> = line["prefix"]
            .as_array()
            .ok_or("conversation without prefix ids")?
            .iter()
            .map(|x| x.as_u64().and_then(|x| u16::try_from(x).ok()).ok_or("bad prefix id".to_string()))
            .collect::<R<_>>()?;
        let q = last_turn(&prefix).ok_or_else(|| format!("{id}: prefix has no closing user turn"))?;
        let mut qv = vec![0i8; d];
        turn_vec(&ri, &w, q, &mut acc, &mut qv);
        let dots: Vec<i64> = (0..store.len()).map(|i| i64::from(dot_i8(&qv, &vecs[i * d..(i + 1) * d]))).collect();
        let near = top(&dots, k.max(5));
        let exact = (0..store.len()).filter(|&i| turn(i) == q).count();
        let laps: Vec<i64> = (0..store.len()).map(|i| overlap(&w, q, turn(i))).collect();
        let lap_top = top(&laps, 3);
        text += &format!("=== {id}\nPROMPT (messages): {}\nQUERY TURN: {}\nstored turns equal to the query turn: {exact}\n", line["messages"], show(q));
        let card = |i: usize| -> String {
            let (s, e, tl) = store[i];
            let body = &stream[s + 4 + tl..e.min(s + 4 + tl + 70)];
            format!("record at token {}: TURN: {} || THEN: {}", first + s, show(turn(i)).replace('\n', "\\n"), show(body).replace('\n', "\\n"))
        };
        for (r, &i) in near.iter().enumerate() {
            text += &format!("NEAR {} dot={} {}\n", r + 1, dots[i], card(i));
        }
        for (r, &i) in lap_top.iter().enumerate() {
            text += &format!("INSTRUMENT (token overlap, not a mechanism) {} score={} dot={} {}\n", r + 1, laps[i], dots[i], card(i));
        }
        // Context: nearest record last, so it sits next to the prompt.
        let build = |pick: &[usize]| -> Vec<u16> {
            let mut ctx = Vec::new();
            for &i in pick.iter().rev() {
                let (s, e, _) = store[i];
                ctx.extend_from_slice(&stream[s..e.min(s + rec_cap)]);
            }
            ctx.extend_from_slice(&prefix);
            ctx
        };
        let far: Vec<usize> = (0..k).map(|j| ((store.len() / (k + 1)) * (j + 1) + pi) % store.len()).collect();
        let arms: [(&str, Vec<u16>, Option<&Table>); 4] = [
            ("turn+D", build(&near[..k]), Some(&tables[0])),
            ("turn+ED", build(&near[..k]), Some(&tables[1])),
            ("far+D", build(&far), Some(&tables[0])),
            ("none+D", prefix.clone(), Some(&tables[0])),
        ];
        for (name, ctx, table) in arms {
            let r = reply(&h, &keys, table, &ctx, cap)?;
            let plain = show(&r.ids);
            let mut marked = String::new();
            for (i, &t) in r.ids.iter().enumerate() {
                let piece = show(&[t]);
                if r.source[i] != 0 {
                    marked += &format!("[{piece}]");
                } else {
                    marked += &piece;
                }
            }
            let copied = r.source.iter().filter(|&&s| s != 0).count();
            text += &format!("ARM {name}: context={} stop={} tokens={} taken_from_read={copied}\nREPLY:\n{plain}\n<<END>>\nMARKED:\n{marked}\n<<END>>\n", ctx.len(), r.stop, r.ids.len());
            trace.push(serde_json::json!({"id": id, "arm": name, "stop": r.stop, "ids": r.ids, "source": r.source, "reply": plain, "context_tokens": ctx.len()}));
        }
    }
    std::fs::write(a.get("out")?, &text).map_err(er)?;
    if let Some(p) = a.opt("trace") {
        let lines: Vec<String> = trace.iter().map(|t| t.to_string()).collect();
        std::fs::write(p, lines.join("\n") + "\n").map_err(er)?;
    }
    print!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_are_cut_at_the_markers() {
        let mut rec = vec![BOS, 55, 2728, 28, 9, 8, 7];
        rec.extend(MARK);
        rec.extend([40, 41]);
        assert_eq!(first_turn(&rec, 256), Some(&[9u16, 8, 7][..]));
        assert_eq!(first_turn(&rec, 2), Some(&[9u16, 8][..]));
        assert_eq!(first_turn(&rec[1..], 256), None);
        let mut p = vec![BOS, 55, 2728, 28, 5];
        p.extend(MARK);
        p.extend([6]);
        p.extend([201, 55, 2728, 28, 11, 12]);
        p.extend(MARK);
        assert_eq!(last_turn(&p), Some(&[11u16, 12][..]));
        assert_eq!(last_turn(&p[..p.len() - 1]), None);
    }

    #[test]
    fn the_nearest_stored_turn_is_the_one_sharing_the_rare_tokens() {
        let mut s = 7u64;
        let mut nx = || {
            s = s.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (s >> 33) as u32
        };
        let d = 64;
        let r = ReadI { d, w: 0, k: (0..VOCAB * d).map(|_| (nx() % 2001) as i32 - 1000).collect(), q: Vec::new() };
        // Token 5 is in every turn (weight 0); the others are rare.
        let turns: Vec<Vec<u16>> = (0..200u16).map(|i| vec![5, 100 + i, 400 + i, 700 + (i % 7)]).collect();
        let mut df = vec![0u32; VOCAB];
        for t in &turns {
            for &x in t {
                df[usize::from(x)] += 1;
            }
        }
        let w = weights(&df, 200);
        assert_eq!(w[5], 0);
        assert!(w[100] > w[700]);
        let mut acc = vec![0i64; d];
        let vecs: Vec<Vec<i8>> = turns
            .iter()
            .map(|t| {
                let mut v = vec![0i8; d];
                turn_vec(&r, &w, t, &mut acc, &mut v);
                v
            })
            .collect();
        let mut hits = 0;
        for i in 0..200usize {
            // The query shares the two rare tokens, in another order, with one stranger added.
            let q = [400 + i as u16, 3000, 5, 100 + i as u16];
            let mut qv = vec![0i8; d];
            turn_vec(&r, &w, &q, &mut acc, &mut qv);
            let dots: Vec<i64> = vecs.iter().map(|v| i64::from(dot_i8(&qv, v))).collect();
            hits += usize::from(top(&dots, 1)[0] == i);
        }
        assert!(hits >= 190, "{hits}");
    }
}
