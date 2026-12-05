use serde_json::json;
use sha2::{Digest, Sha256};
use std::{env, fs};
use uor_r4_tokenizer::ByteBpeTokenizer;
fn sha(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn main() {
    let a: Vec<_> = env::args().collect();
    let tb = fs::read(&a[2]).unwrap();
    assert_eq!(
        sha(&tb),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377"
    );
    let t = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let mut docs = vec![];
    for id in [11u64, 84, 98, 345] {
        let raw = fs::read(format!("{}/{}.txt", a[1], id)).unwrap();
        let normalized = String::from_utf8(raw.clone())
            .unwrap()
            .replace("\r\n", "\n")
            .replace("\r", "\n");
        let start = normalized.find("*** START OF").unwrap();
        let body = &normalized[start + normalized[start..].find("\n").unwrap() + 1..];
        let body = &body[..body.find("*** END OF").unwrap()];
        let mut offset = body.len() / 5;
        while !body.is_char_boundary(offset) {
            offset += 1;
        }
        offset += body[offset..].find("\n\n").unwrap() + 2;
        while body.as_bytes()[offset] == 10 {
            offset += 1;
        }
        let mut end = (offset + 16000).min(body.len());
        while !body.is_char_boundary(end) {
            end -= 1;
        }
        let sample = &body[offset..end];
        let ids = t.encode(sample);
        assert!(ids.len() > 1024);
        let x = &ids[..1024];
        let bytes = t.decode_bytes(x);
        assert!(sample.as_bytes().starts_with(&bytes));
        let mut ends = vec![0];
        for &v in x {
            ends.push(ends.last().unwrap() + t.decode_bytes(&[v]).len());
        }
        let mut p = vec![];
        let mut q = vec![];
        for i in 1..bytes.len() {
            if bytes[i - 1] == 10 && bytes[i] == 10 && (i + 1 == bytes.len() || bytes[i + 1] != 10)
            {
                p.push(i + 1);
            }
            if b".!?".contains(&bytes[i - 1]) {
                let mut j = i;
                while j < bytes.len()
                    && (b"\"\x27)]".contains(&bytes[j])
                        || bytes[j..].starts_with(&[226, 128, 157])
                        || bytes[j..].starts_with(&[226, 128, 153]))
                {
                    j += if bytes[j] == 226 { 3 } else { 1 };
                }
                if j < bytes.len() && bytes[j].is_ascii_whitespace() {
                    q.push(j);
                }
            }
        }
        let snap = |cuts: Vec<usize>| {
            let mut out = vec![];
            for c in cuts {
                let k = ends.partition_point(|&e| e < c);
                if k > 0 && k < 1024 && !out.iter().any(|v: &(usize, usize, usize)| v.1 == k) {
                    out.push((c, k, ends[k] - c));
                }
            }
            out
        };
        let p = snap(p);
        let q = snap(q);
        let eligible = p.len() >= 4 && q.len() >= 8;
        let perm = |cuts: &[(usize, usize, usize)], fixed: bool| {
            let mut bounds = vec![0];
            bounds.extend(cuts.iter().map(|v| v.1));
            bounds.push(1024);
            let mut groups: Vec<_> = bounds.windows(2).map(|w| (w[0], w[1])).collect();
            let n = groups.len() - usize::from(fixed);
            groups[..n].reverse();
            groups
        };
        let mut variants = vec![];
        if eligible {
            let mut order: Vec<usize> = (0..1024).collect();
            let mut seed = 19019019 + id;
            for i in (1..1024).rev() {
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                order.swap(i, (seed % (i as u64 + 1)) as usize);
            }
            for (name, groups) in [
                ("ordered", vec![(0, 1024)]),
                ("paragraph_reversed", perm(&p, true)),
                ("sentence_reversed", perm(&q, false)),
                (
                    "block32_reversed",
                    (0..32).rev().map(|i| (i * 32, (i + 1) * 32)).collect(),
                ),
                (
                    "token_shuffled",
                    order.iter().map(|&i| (i, i + 1)).collect(),
                ),
            ] {
                let y: Vec<u32> = groups
                    .iter()
                    .flat_map(|&(l, r)| x[l..r].iter().copied())
                    .collect();
                let mut z = y.clone();
                z.sort();
                let mut orig = x.to_vec();
                orig.sort();
                assert_eq!(z, orig);
                variants.push(json!({"condition":name,"groups":groups,"tokens":y,"sha256":sha(&y.iter().flat_map(|&v|(v as u16).to_le_bytes()).collect::<Vec<_>>())}));
            }
        }
        eprintln!(
            "book={id} complete_paragraphs={} sentence_boundaries={} eligible={eligible}",
            p.len(),
            q.len()
        );
        docs.push(json!({"book":id,"source_sha256":sha(&raw),"offset_normalized_body_bytes":offset,"decoded_sha256":sha(&bytes),"paragraph_cuts":p,"sentence_cuts":q,"eligible":eligible,"variants":variants}));
    }
    fs::write(
        &a[3],
        serde_json::to_vec(
            &json!({"schema":"ar019b/corpus/1","tokenizer_sha256":sha(&tb),"documents":docs}),
        )
        .unwrap(),
    )
    .unwrap();
}
