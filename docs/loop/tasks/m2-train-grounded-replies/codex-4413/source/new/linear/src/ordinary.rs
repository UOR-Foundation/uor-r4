use crate::{require, sha, Result};
use serde_json::Value;

const CAP: usize = 32;
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";

pub struct Boundary {
    pub consumed: usize,
    pub expected: Option<u16>,
    pub carry: String,
    pub shift: String,
}
pub struct Playback {
    pub row: usize,
    pub history: Vec<u16>,
    pub boundaries: Vec<Boundary>,
    pub stop: String,
}
pub fn ids_sha(ids: &[u16]) -> String {
    sha(&ids
        .iter()
        .flat_map(|id| id.to_le_bytes())
        .collect::<Vec<_>>())
}
pub fn words_sha(words: &[i32]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for w in words {
        hash.update(w.to_le_bytes());
    }
    format!("{:x}", hash.finalize())
}
fn digest(v: &Value) -> Result<String> {
    let s = v.as_str().ok_or("missing boundary digest")?;
    require(
        s.len() == 64
            && s.bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "bad boundary digest",
    )?;
    Ok(s.into())
}
fn id_array(v: &Value) -> Result<Vec<u16>> {
    v.as_array()
        .ok_or("missing ID array")?
        .iter()
        .map(|id| Ok(u16::try_from(id.as_u64().ok_or("missing integer ID")?)?))
        .collect()
}
pub fn row_plan(prompt: &Value, row: &Value, i: usize) -> Result<Playback> {
    let prefix = id_array(&prompt["prefix"])?;
    require(
        prefix.first() == Some(&0)
            && prefix.len() + CAP < 4096
            && prefix[1..].iter().all(|id| (1..4096).contains(id))
            && prompt["id"] == i
            && row["id"] == i
            && row["prefix_u16le_sha256"] == ids_sha(&prefix),
        "literal original-ID row binding differs",
    )?;
    let emitted = id_array(&row["emitted"])?;
    let content = emitted.iter().take_while(|id| **id > 1).count();
    let stop = match emitted.get(content) {
        Some(1) => "eos",
        Some(0) => "invalid_bos",
        _ => "cap",
    };
    require(
        row["stop"] == stop
            && emitted.iter().all(|&id| id < 4096)
            && emitted.len() <= CAP
            && emitted.len() == content + usize::from(stop != "cap")
            && (stop != "cap" || content == CAP),
        "EOS, original IDs, or cap malformed",
    )?;
    let states = row["state_boundaries"]
        .as_array()
        .ok_or("missing ordinary boundaries")?;
    require(
        states.len() == content + 1,
        "ordinary endpoint count differs",
    )?;
    let mut boundaries = Vec::new();
    for (j, s) in states.iter().enumerate() {
        let consumed = prefix.len() + j;
        require(
            s["tokens_seen"] == consumed,
            "ordinary consumed offset differs",
        )?;
        boundaries.push(Boundary {
            consumed,
            expected: emitted.get(j).copied(),
            carry: digest(&s["carry_i32le_sha256"])?,
            shift: digest(&s["shift_hist_i32le_sha256"])?,
        });
    }
    let history = prefix
        .into_iter()
        .chain(emitted[..content].iter().copied())
        .collect();
    Ok(Playback {
        row: i,
        history,
        boundaries,
        stop: stop.into(),
    })
}
pub fn parse(proj: &[u8], capture: &[u8]) -> Result<Vec<Playback>> {
    let p: Value = serde_json::from_slice(proj)?;
    require(
        p["schema"] == "uor-r4.4402-natural-prefixes/1" && p["tokenizer_sha256"] == TOK,
        "projection identity differs",
    )?;
    let prompts = p["rows"].as_array().ok_or("missing prompts")?;
    let captures = std::str::from_utf8(capture)?
        .lines()
        .map(serde_json::from_str::<Value>)
        .collect::<std::result::Result<Vec<_>, _>>()?;
    require(
        prompts.len() == 12 && captures.len() == 12,
        "incomplete twelve-history roster",
    )?;
    prompts
        .iter()
        .zip(&captures)
        .enumerate()
        .map(|(i, (p, r))| row_plan(p, r, i))
        .collect()
}
pub fn matched(b: &Boundary, seen: usize, winner: u16, carry: &[i32], shift: &[i32]) -> Result<()> {
    require(
        b.consumed == seen
            && b.expected.is_none_or(|id| id == winner)
            && b.carry == words_sha(carry)
            && b.shift == words_sha(shift),
        &format!("ordinary chosen ID/carry/shift differs at consumed boundary {seen}"),
    )
}
#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn planted(ids: Vec<u16>, stop: &str, steps: usize) -> (Value, Value) {
        let prefix = [0, 18, 19];
        (
            json!({"id":0,"prefix":prefix}),
            json!({"id":0,"prefix_u16le_sha256":ids_sha(&prefix),"emitted":ids,"stop":stop,
          "state_boundaries":(0..steps).map(|i|json!({"tokens_seen":3+i,"carry_i32le_sha256":words_sha(&[5]),"shift_hist_i32le_sha256":words_sha(&[6])})).collect::<Vec<_>>()}),
        )
    }
    #[test]
    fn eos_cap_and_incomplete_or_off_by_one() {
        let (p, mut r) = planted(vec![1], "eos", 1);
        let x = row_plan(&p, &r, 0).unwrap();
        assert_eq!(x.history, [0, 18, 19]);
        assert!(matched(&x.boundaries[0], 3, 1, &[5], &[6]).is_ok());
        assert!(matched(&x.boundaries[0], 4, 1, &[5], &[6]).is_err());
        assert!(matched(&x.boundaries[0], 3, 2, &[5], &[6]).is_err());
        assert!(matched(&x.boundaries[0], 3, 1, &[5], &[7]).is_err());
        r["emitted"] = json!([1, 9]);
        assert!(row_plan(&p, &r, 0).is_err());
        let (p, mut r) = planted(vec![44; 32], "cap", 33);
        let x = row_plan(&p, &r, 0).unwrap();
        assert_eq!(x.history.len(), 35);
        assert!(x.boundaries.last().unwrap().expected.is_none());
        r["state_boundaries"].as_array_mut().unwrap().pop();
        assert!(row_plan(&p, &r, 0).is_err());
        let (p, r) = planted(vec![44; 31], "cap", 32);
        assert!(row_plan(&p, &r, 0).is_err());
    }
    #[test]
    fn wrong_pkm_read_address_is_detected_at_exact_coordinate() {
        let mut expected = vec![0; crate::ROUTE];
        let mut actual = expected.clone();
        let pos = (2 * crate::H + 3) * 48 + 12 + 1;
        expected[pos] = 1024;
        actual[pos] = 1152;
        assert!(
            crate::exact("pkm address", &expected, &actual, crate::ROUTE, 7)
                .unwrap_err()
                .to_string()
                .contains(&format!("step 7 pkm address[{pos}]"))
        );
    }
}
