mod audit;
mod data;
mod encoder;
use data::{Case, Row, Stream};
use encoder::{bind, code, unbind, Encoder, Read};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::ByteBpeTokenizer;
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const MODEL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn log(out: &mut impl Write, v: Value) -> Res<()> {
    writeln!(out, "{}", v)?;
    Ok(())
}
fn rowid(r: &Row) -> String {
    format!("{}-{}-{}-{}-{}", r.pair, r.form, r.swap, r.rev, r.side)
}
fn score(r: &Read, c: &Case) -> Res<Value> {
    let index = |step| {
        c.s.writes
            .iter()
            .position(|&v| v == step)
            .ok_or("gold measurement position absent")
    };
    let gold = c.row.value[c.row.side];
    let other = c.row.value[1 - c.row.side];
    let k = r.keys[index(gold)?];
    let p = r.keys[index(other)?];
    let sim = |key: u64| 64 - (r.q ^ key).count_ones() as i32;
    let rival = r
        .keys
        .iter()
        .zip(&c.s.writes)
        .filter(|(_, t)| **t != gold)
        .map(|(&k, _)| sim(k))
        .max()
        .ok_or("no rival")?;
    let test = code(1337);
    if (unbind(r.q, bind(k, test)) ^ test).count_ones() != (r.q ^ k).count_ones() || !r.action_check
    {
        return Err("orthogonal action mismatch".into());
    }
    Ok(
        json!({"q":format!("{:016x}",r.q),"gold_key":format!("{k:016x}"),"partner_key":format!("{p:016x}"),"keys_sha":sha(&r.keys.iter().flat_map(|v|v.to_le_bytes()).collect::<Vec<_>>()),"gold_sim":sim(k),"partner_sim":sim(p),"pair_margin":sim(k)-sim(p),"full_margin":sim(k)-rival,"best_step":r.best_step,"entry_ties":r.ties,"gold_step":gold,"visible":r.keys.len(),"gold_id":c.s.ids[gold],"decoded":r.decoded,"decode_ties":r.decoded_ties,"unique_decode":r.decoded==c.s.ids[gold]&&r.decoded_ties==1,"ordinary_first_id":c.s.next}),
    )
}
fn main() -> Res<()> {
    let a: Vec<_> = std::env::args().collect();
    if a.len() != 4 {
        return Err("usage: ncq-state-keys TOKENIZER ORIGINAL NEW_DIRECTORY".into());
    }
    let tb = fs::read(&a[1])?;
    let raw = fs::read(&a[2])?;
    if sha(&tb) != TOK || sha(&raw) != MODEL {
        return Err("input pin mismatch".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).ok_or("invalid tokenizer")?;
    let m = ButterflyV4Model::from_bytes(&raw)?;
    let p = ButterflyV4Prepared::from_model(&m)?;
    let root = Path::new(&a[3]);
    fs::create_dir(root)?;
    let mut out = BufWriter::new(fs::File::create_new(root.join("observations.jsonl"))?);
    let collect = |rows: Vec<Row>| {
        rows.iter()
            .map(|r| data::observe(&p, r, None))
            .collect::<Res<Vec<_>>>()
    };
    let train = collect(data::make(&tok, false)?)?;
    let mut encoders = vec![
        ("constant", Encoder { bits: vec![] }),
        ("frozen", Encoder::frozen(m.cfg.dim)),
    ];
    for (name, hist, swap) in [
        ("direct", false, false),
        ("direct_exchanged", false, true),
        ("tapped", true, false),
        ("tapped_exchanged", true, true),
    ] {
        encoders.push((name, encoder::fit(&train, hist, swap)?));
    }
    let mut endpoints = Vec::new();
    for (name, e) in encoders {
        let path = root.join(format!("{name}.json"));
        let bytes = serde_json::to_vec(&e)?;
        fs::write(&path, &bytes)?;
        let loaded: Encoder = serde_json::from_slice(&fs::read(path)?)?;
        if e != loaded || serde_json::to_vec(&loaded)? != bytes {
            return Err("key artifact serialization mismatch".into());
        }
        endpoints.push((name, e, loaded));
        log(
            &mut out,
            json!({"event":"endpoint","name":name,"sha":sha(&bytes),"train_rows":train.len()}),
        )?;
    }
    // No observations from the development names enter the fit or feature selection.
    let dev = collect(data::make(&tok, true)?)?;
    let vocab = (0..tok.vocab_size())
        .map(|i| {
            let id = u16::try_from(i)?;
            Ok((id, code(id)))
        })
        .collect::<Res<Vec<_>>>()?;
    let dim = m.cfg.dim;
    for (split, cases) in [("train", &train), ("dev", &dev)] {
        for c in cases {
            let ids =
                c.s.ids
                    .iter()
                    .flat_map(|x| x.to_le_bytes())
                    .collect::<Vec<_>>();
            log(
                &mut out,
                json!({"event":"case","split":split,"id":rowid(&c.row),"names":c.row.names,"value_steps":c.row.value,"actor_steps":c.row.actor,"cue":c.row.cue,"prefix":sha(&ids),"prompt_tokens":c.s.ids.len(),"token_ids":c.s.ids}),
            )?;
            for (name, e, reloaded) in &endpoints {
                let obs = encoder::read(e, &c.s, &vocab)?;
                let again = encoder::read(reloaded, &c.s, &vocab)?;
                let a = score(&obs, c)?;
                if a != score(&again, c)? || obs.keys != again.keys {
                    return Err("reloaded key/read mismatch".into());
                }
                log(
                    &mut out,
                    json!({"event":"read","split":split,"id":rowid(&c.row),"encoder":name,"read":a}),
                )?;
            }
        }
    }
    audit::run(&p, &tok, &dev, &endpoints, &vocab, &mut out)?;
    if sha(&fs::read(&a[2])?) != MODEL || sha(&fs::read(&a[1])?) != TOK {
        return Err("original changed".into());
    }
    log(
        &mut out,
        json!({"event":"complete","train":train.len(),"dev":dev.len(),"dimension":dim,"vocab":vocab.len(),"original":MODEL,"tokenizer":TOK}),
    )?;
    out.flush()?;
    Ok(())
}
