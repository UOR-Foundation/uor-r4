use std::{collections::BTreeSet, env, fs};

use serde_json::{json, Value};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Keys = BTreeSet<[u32; 2]>;

fn read(path: &str) -> Result<Value> {
    Ok(serde_json::from_slice(&fs::read(path)?)?)
}

fn keys(tokens: &[u32]) -> impl Iterator<Item = [u32; 2]> + '_ {
    tokens.windows(2).map(|pair| [pair[0], pair[1]])
}

fn main() -> Result<()> {
    let args = env::args().skip(1).collect::<Vec<_>>();
    let [diffs, dispatch, bank] = args.as_slice() else {
        return Err("usage: verify-bank HISTORICAL_DIFF HISTORICAL_DISPATCH PROTOTYPES".into());
    };
    let diffs = read(diffs)?;
    let dispatch = read(dispatch)?;
    let bank = read(bank)?;
    let mut stop = Keys::new();
    let mut home = Keys::new();
    let mut background = Keys::new();
    let mut pairs = 0;
    for pair in diffs.as_array().ok_or("diff array")? {
        let history = serde_json::from_value::<usize>(pair["history_tokens"].clone())?;
        pairs += 1;
        for (column, set) in [("stop", &mut stop), ("continue", &mut home)] {
            let diff = &pair[column];
            let id = &diff["id"];
            let row = dispatch["rows"]
                .as_array()
                .ok_or("dispatch rows")?
                .iter()
                .find(|row| row["id"] == *id)
                .ok_or("historical row missing")?;
            let prompt: Vec<u32> = serde_json::from_value(row["prompt"].clone())?;
            let [start, end]: [usize; 2] =
                serde_json::from_value(diff["prompt_token_range"].clone())?;
            let declared: Vec<u32> = serde_json::from_value(diff["token_ids"].clone())?;
            let before = history.checked_add(4).ok_or("prefix overflow")?;
            let after = prompt.len().checked_sub(6).ok_or("missing suffix")?;
            if !(before <= start && start <= end && end <= after)
                || prompt[history..before] != [201, 55, 2728, 28]
                || prompt[after..] != [201, 35, 560, 652, 714, 28]
                || prompt[start..end] != declared
                || !prompt.iter().all(|&t| t < (1 << 12))
            {
                return Err(format!(
                    "historical tape or role mismatch {} {column}",
                    pair["pair_id"]
                )
                .into());
            }
            set.extend(keys(&prompt[start..end]));
            background.extend(keys(&prompt[before..start]));
            background.extend(keys(&prompt[end..after]));
        }
    }
    for (stored_key, own, rival) in [("stop", &stop, &home), ("home", &home, &stop)] {
        let output = own
            .difference(rival)
            .copied()
            .filter(|key| !background.contains(key))
            .collect::<Keys>();
        let stored: Vec<[u32; 2]> = serde_json::from_value(bank[stored_key].clone())?;
        if output.is_empty()
            || output.len() != stored.len()
            || !output.into_iter().eq(stored.into_iter().collect::<Keys>())
        {
            return Err(format!("{stored_key} prototype bank disagreement").into());
        }
        println!(
            "{}",
            json!({"verified_pairs":pairs,"class":stored_key,"raw":own.len(),"shared_between_classes":own.intersection(rival).count(),"shared_with_background":own.intersection(&background).count(),"retained":bank[stored_key].as_array().map(Vec::len)})
        );
    }
    Ok(())
}
