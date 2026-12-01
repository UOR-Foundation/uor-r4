use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{self, Write},
    path::Path,
};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
const ROWS: &str = "e940567a2f62a62b0e0b461db5cf4cb6e8e27e522250c641557660db4d4f24e0";
const MEMBERS: &str = "da32842570930d568c26a83349baf61d96001840583041dd0adbb3de722f95a5";
const STOCK: &str = "35d05ee3cda65075c2c96a82e976ea25f5c28a589973380fcef98ec2a5a12b47";
const CAP: usize = 32;

fn check(ok: bool, err: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(err.into())
    }
}
fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn hex(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn pinned(path: impl AsRef<Path>, expect: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    check(sha(&bytes) == expect, "file digest mismatch")?;
    Ok(bytes)
}
fn jsonl<T: serde::de::DeserializeOwned>(data: &[u8]) -> Result<Vec<T>> {
    Ok(std::str::from_utf8(data)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?)
}
fn ids_sha(ids: &[u16]) -> String {
    sha(&ids.iter().flat_map(|n| n.to_le_bytes()).collect::<Vec<_>>())
}

#[derive(Deserialize)]
struct Natural {
    id: usize,
    prompt: Prompt,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Turn {
    role: String,
    content: String,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Prompt {
    id: usize,
    prefix: Vec<u16>,
    messages: [Turn; 1],
}
#[derive(Deserialize)]
struct Projection {
    schema: String,
    tokenizer_sha256: String,
    rows: Vec<Prompt>,
}
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(deny_unknown_fields)]
struct Request {
    id: usize,
    prefix: Vec<u16>,
}
#[derive(Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "snake_case")]
enum Stop {
    Eos,
    InvalidBos,
    Cap,
}
#[derive(Deserialize, Serialize)]
struct Capture {
    id: usize,
    prefix_u16le_sha256: String,
    emitted: Vec<u16>,
    stop: Stop,
    state_boundaries: Vec<Boundary>,
}
#[derive(Deserialize, Serialize)]
struct Boundary {
    tokens_seen: usize,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
}

fn validate_prompts(prompts: &[Prompt], n: usize) -> Result<()> {
    check(
        prompts.len() == n
            && prompts.iter().enumerate().all(|(i, p)| {
                p.id == i
                    && p.messages[0].role == "user"
                    && !p.messages[0].content.is_empty()
                    && p.prefix.first() == Some(&0)
                    && p.prefix.len() + CAP <= 4096
                    && p.prefix[1..].iter().all(|&n| (1..4096).contains(&n))
            }),
        "prompt roster differs",
    )
}
fn projection(path: &str) -> Result<Vec<Prompt>> {
    let dir = Path::new(path);
    pinned(dir.join("members.sha256"), MEMBERS)?;
    let rows: Vec<Natural> = jsonl(&pinned(dir.join("unique-histories.jsonl"), ROWS)?)?;
    check(
        rows.iter().all(|r| r.id == r.prompt.id),
        "source row identity differs",
    )?;
    let prompts = rows.into_iter().map(|r| r.prompt).collect::<Vec<_>>();
    validate_prompts(&prompts, 12)?;
    Ok(prompts)
}
fn load_projection(data: &[u8]) -> Result<Vec<Prompt>> {
    let p: Projection = serde_json::from_slice(data)?;
    check(
        p.schema == "uor-r4.4402-natural-prefixes/1" && p.tokenizer_sha256 == TOK,
        "projection identity differs",
    )?;
    validate_prompts(&p.rows, 12)?;
    Ok(p.rows)
}
fn requests(prompts: &[Prompt], captures: &[Capture]) -> Result<Vec<Request>> {
    check(prompts.len() == captures.len(), "capture roster differs")?;
    let mut requests = Vec::new();
    for (p, c) in prompts.iter().zip(captures) {
        let content = c.emitted.iter().take_while(|&&id| id > 1).count();
        let stop = match c.emitted.get(content) {
            Some(1) => Stop::Eos,
            Some(0) => Stop::InvalidBos,
            _ => Stop::Cap,
        };
        check(
            c.id == p.id
                && c.prefix_u16le_sha256 == ids_sha(&p.prefix)
                && c.stop == stop
                && c.emitted.iter().all(|&id| id < 4096)
                && c.emitted.len() <= CAP
                && c.emitted.len() == content + usize::from(stop != Stop::Cap)
                && (stop != Stop::Cap || content == CAP)
                && c.state_boundaries.len() == content + 1
                && c.state_boundaries.iter().enumerate().all(|(i, b)| {
                    b.tokens_seen == p.prefix.len() + i
                        && hex(&b.carry_i32le_sha256)
                        && hex(&b.shift_hist_i32le_sha256)
                }),
            "ordinary capture stop, IDs or boundaries differ",
        )?;
        let history = p
            .prefix
            .iter()
            .chain(&c.emitted[..content])
            .copied()
            .collect::<Vec<_>>();
        for consumed in 1..=history.len() {
            requests.push(Request {
                id: requests.len(),
                prefix: history[..consumed].to_vec(),
            });
        }
    }
    Ok(requests)
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Route {
    slots: [i32; 4],
    raw_q15: [i32; 4],
    weights_q15: [i32; 4],
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Tail {
    query: Vec<i32>,
    rotor: Vec<i32>,
    ffn: Vec<i32>,
    read: Vec<i32>,
    before_norm: Vec<i32>,
    h_coarse: Vec<i32>,
    h_fine: Vec<i32>,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Observed {
    id: usize,
    prefix_u16le_sha256: String,
    winner: u16,
    carry_i32le_sha256: String,
    shift_hist_i32le_sha256: String,
    routes: Vec<Vec<Route>>,
    tail: Tail,
}

fn join(
    prompts: &[Prompt],
    captures: &[Capture],
    req: &[Request],
    observed: &[Observed],
) -> Result<usize> {
    check(req.len() == observed.len(), "observed roster incomplete")?;
    for (p, r) in req.iter().zip(observed) {
        let t = &r.tail;
        check(
            p.id == r.id
                && ids_sha(&p.prefix) == r.prefix_u16le_sha256
                && r.winner < 4096
                && hex(&r.carry_i32le_sha256)
                && hex(&r.shift_hist_i32le_sha256)
                && r.routes.len() == 6
                && r.routes.iter().all(|l| l.len() == 8)
                && [
                    &t.query,
                    &t.rotor,
                    &t.ffn,
                    &t.read,
                    &t.before_norm,
                    &t.h_coarse,
                    &t.h_fine,
                ]
                .iter()
                .all(|v| v.len() == 1024),
            "observed prefix identity or field shape differs",
        )?;
    }
    let mut at = 0;
    let mut checked = 0;
    for (prompt, capture) in prompts.iter().zip(captures) {
        at += prompt.prefix.len() - 1;
        for (i, b) in capture.state_boundaries.iter().enumerate() {
            let r = &observed[at];
            check(
                b.carry_i32le_sha256 == r.carry_i32le_sha256
                    && b.shift_hist_i32le_sha256 == r.shift_hist_i32le_sha256
                    && capture.emitted.get(i).is_none_or(|&id| id == r.winner),
                &format!(
                    "ordinary/observed boundary mismatch at prompt {} boundary {}",
                    prompt.id, i
                ),
            )?;
            checked += 1;
            at += 1;
        }
    }
    check(at == req.len(), "request join did not close")?;
    Ok(checked)
}

fn receipt(v: &Value, fields: &[(&str, Value)]) -> Result<()> {
    check(
        fields.iter().all(|(k, expected)| v[k] == *expected),
        "upstream parity receipt differs",
    )
}
fn verify(args: &[String]) -> Result<()> {
    let [projection, proj, capture, capt, requests_path, req, device, dev, free, free_pin, portable, portable_pin, cp] =
        args
    else {
        return Err("verify PROJECTION SHA CAPTURE SHA REQUESTS SHA DEVICE SHA FREE SHA PORTABLE SHA CHECKPOINT_SHA".into());
    };
    check(hex(cp), "bad checkpoint digest")?;
    let prompts = load_projection(&pinned(projection, proj)?)?;
    let captures = jsonl::<Capture>(&pinned(capture, capt)?)?;
    let planned = requests(&prompts, &captures)?;
    let submitted = jsonl::<Request>(&pinned(requests_path, req)?)?;
    check(
        planned == submitted,
        "request list differs from exact sourced/self-fed plan",
    )?;
    let checked = join(
        &prompts,
        &captures,
        &planned,
        &jsonl(&pinned(device, dev)?)?,
    )?;
    receipt(
        &serde_json::from_slice(&pinned(free, free_pin)?)?,
        &[
            ("rows", json!(12)),
            ("state_boundaries", json!(checked)),
            ("checkpoint_sha256", json!(cp)),
            ("projection_sha256", json!(proj)),
            ("ordinary_capture_sha256", json!(capt)),
            ("stock_cubin_sha256", json!(STOCK)),
            ("stock_self_fed_cuda_matches", json!(true)),
        ],
    )?;
    let n = planned.len();
    receipt(
        &serde_json::from_slice(&pinned(portable, portable_pin)?)?,
        &[
            ("schema", json!("uor-r4.4409-tail-pkm-parity/1")),
            ("checkpoint_sha256", json!(cp)),
            ("requests_sha256", json!(req)),
            ("physical_sha256", json!(dev)),
            ("rows", json!(n)),
            ("route_slot_score_weight_comparisons", json!(n * 6 * 8 * 12)),
            ("tail_word_comparisons", json!(n * 1024 * 7)),
            ("original_id_carry_shift_match", json!(true)),
        ],
    )?;
    println!(
        "{}",
        json!({"schema":"uor-r4.kv-ordinary-replay/1","checkpoint_sha256":cp,
        "projection_sha256":proj,"ordinary_capture_sha256":capt,"requests_sha256":req,"device_sha256":dev,
        "free_parity_sha256":free_pin,"portable_parity_sha256":portable_pin,"rows":12,
        "cold_prefix_replays":n,"ordinary_state_boundaries":checked,"observed_subset_matches":true,
        "full_native_parity_qualified":false})
    );
    Ok(())
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    match args.as_slice() {
        [mode, packet] if mode == "projection" => println!(
            "{}",
            json!({"schema":"uor-r4.4402-natural-prefixes/1",
            "tokenizer_sha256":TOK,"rows":projection(packet)?})
        ),
        [mode, p, pp, c, cp] if mode == "requests" => {
            let mut out = io::BufWriter::new(io::stdout().lock());
            for request in requests(&load_projection(&pinned(p, pp)?)?, &jsonl(&pinned(c, cp)?)?)? {
                serde_json::to_writer(&mut out, &request)?;
                writeln!(out)?;
            }
            out.flush()?;
        }
        [mode, tail @ ..] if mode == "verify" => verify(tail)?,
        _ => {
            return Err(
                "expected projection PACKET | requests PROJECTION SHA CAPTURE SHA | verify ..."
                    .into(),
            )
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn digest(n: u8) -> String {
        sha(&[n])
    }
    fn fixture() -> (Vec<Prompt>, Vec<Capture>, Vec<Observed>) {
        let p = Prompt {
            id: 0,
            prefix: vec![0, 42],
            messages: [Turn {
                role: "user".into(),
                content: "test".into(),
            }],
        };
        let c = Capture {
            id: 0,
            prefix_u16le_sha256: ids_sha(&p.prefix),
            emitted: vec![9, 1],
            stop: Stop::Eos,
            state_boundaries: (2..=3)
                .map(|n| Boundary {
                    tokens_seen: n,
                    carry_i32le_sha256: digest(1),
                    shift_hist_i32le_sha256: digest(2),
                })
                .collect(),
        };
        let p = vec![p];
        let c = vec![c];
        let r = requests(&p, &c)
            .unwrap()
            .into_iter()
            .map(|r| Observed {
                id: r.id,
                prefix_u16le_sha256: ids_sha(&r.prefix),
                winner: [42, 9, 1][r.id],
                carry_i32le_sha256: digest(1),
                shift_hist_i32le_sha256: digest(2),
                routes: (0..6)
                    .map(|_| {
                        (0..8)
                            .map(|_| Route {
                                slots: [0; 4],
                                raw_q15: [0; 4],
                                weights_q15: [0; 4],
                            })
                            .collect()
                    })
                    .collect(),
                tail: Tail {
                    query: vec![0; 1024],
                    rotor: vec![0; 1024],
                    ffn: vec![0; 1024],
                    read: vec![0; 1024],
                    before_norm: vec![0; 1024],
                    h_coarse: vec![0; 1024],
                    h_fine: vec![0; 1024],
                },
            })
            .collect();
        (p, c, r)
    }
    #[test]
    fn cold_order_stop_and_corruptions() {
        let (p, mut c, mut observed) = fixture();
        let r = requests(&p, &c).unwrap();
        assert_eq!(
            r.iter().map(|r| r.prefix.len()).collect::<Vec<_>>(),
            [1, 2, 3]
        );
        assert_eq!(join(&p, &c, &r, &observed).unwrap(), 2);
        observed[2].winner = 2;
        assert!(join(&p, &c, &r, &observed).is_err());
        observed[2].winner = 1;
        for field in [&mut c[0].state_boundaries[1].carry_i32le_sha256] {
            *field = digest(3);
        }
        assert!(join(&p, &c, &r, &observed).is_err());
        c[0].state_boundaries[1].carry_i32le_sha256 = digest(1);
        c[0].state_boundaries[1].shift_hist_i32le_sha256 = digest(3);
        assert!(join(&p, &c, &r, &observed).is_err());
        c[0].state_boundaries[1].shift_hist_i32le_sha256 = digest(2);
        observed[0].routes.pop();
        assert!(join(&p, &c, &r, &observed).is_err());
        c[0].emitted.push(7);
        assert!(requests(&p, &c).is_err());
        c[0].emitted.pop();
        observed[1].prefix_u16le_sha256 = digest(0);
        assert!(join(&p, &c, &r, &observed).is_err());
        assert!(receipt(
            &json!({"requests_sha256":"wrong"}),
            &[("requests_sha256", json!("right"))]
        )
        .is_err());
    }

    #[test]
    fn cap_has_committed_final_state_without_an_extra_choice() {
        let (p, mut c, _) = fixture();
        c[0].emitted = vec![9; CAP];
        c[0].stop = Stop::Cap;
        c[0].state_boundaries = (0..=CAP)
            .map(|i| Boundary {
                tokens_seen: i + 2,
                carry_i32le_sha256: digest(1),
                shift_hist_i32le_sha256: digest(2),
            })
            .collect();
        let r = requests(&p, &c).unwrap();
        assert_eq!(r.last().unwrap().prefix.len(), CAP + 2);
        c[0].state_boundaries.pop();
        assert!(requests(&p, &c).is_err());
    }
}
