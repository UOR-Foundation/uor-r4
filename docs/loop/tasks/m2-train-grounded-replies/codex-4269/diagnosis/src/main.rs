//! Decode the recorded native point origins without training or scoring.
use std::{error::Error, fs, path::Path};

use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use uor_r4_integer::{
    discrete_d11::IntegerDiscreteModel,
    role_action::{window_pair, Turn},
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn index(value: &Value) -> Result<usize> {
    Ok(value
        .as_u64()
        .ok_or("expected unsigned index")?
        .try_into()?)
}

fn read(path: &Path, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if format!("{:x}", Sha256::digest(&bytes)) != expected {
        return Err(format!("unexpected SHA-256 at {}", path.display()).into());
    }
    Ok(bytes)
}

fn main() -> Result<()> {
    let [joint, codec, teacher, order, pair, ending]: [String; 6] = std::env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: window-point-origin JOINT TOKENIZER TRAIN_TEACHER FRAME_ORDER PAIR_ORIGINS ENDING_FIT")?;
    let model = IntegerDiscreteModel::from_bytes(&read(
        Path::new(&joint),
        "0cb1cfa3560f20b5b02a4421dbc125bb15701897ed1cacaa9c1e1549e4743cd1",
    )?)?;
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&read(
        Path::new(&codec),
        "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377",
    )?)
    .ok_or("invalid sealed tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_version(&tokenizer, 2)?;
    let delimiters = [".", "?", "!"].map(|text| tokenizer.encode(text));
    let [[period], [question], [bang]] = delimiters.each_ref().map(Vec::as_slice) else {
        return Err("non-atomic delimiter".into());
    };
    let reader = model.role_action().ok_or("expected signed role reader")?;
    let roots = model.packed_codebook_roots();
    let rows: Vec<Value> = std::str::from_utf8(&read(
        Path::new(&teacher),
        "e415aebd751b7892d2a599ad34a30951506eca3ee9bc0f1b6467e08c1404c559",
    )?)?
    .lines()
    .map(serde_json::from_str)
    .collect::<std::result::Result<_, _>>()?;
    let order: Vec<Value> = serde_json::from_slice(&fs::read(order)?)?;
    if rows.len() != order.len() || rows.iter().zip(&order).any(|(r, o)| r["id"] != o["id"]) {
        return Err("TRAIN teacher and fitted frame order differ".into());
    }
    let pair: Value = serde_json::from_slice(&fs::read(pair)?)?;
    let ending: Value = serde_json::from_slice(&fs::read(ending)?)?;
    let fit_folds = ending.as_array().ok_or("expected fitted ending folds")?;
    let [full] = fit_folds
        .iter()
        .filter(|fold| fold["fold"] == 8)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "expected one full ending fit at fold eight")?;
    let describe = |row_index: usize, slot: usize, width: usize, point: &Value| -> Result<Value> {
        let row = rows.get(row_index).ok_or("TRAIN origin row out of range")?;
        let ids: Vec<u32> = serde_json::from_value(row["prompt_ids"].clone())?;
        let end = index(&row["user_end"])?;
        let turn = Turn {
            prompt: &ids,
            user_content: index(&row["user_start"])?..end,
            period: *period,
            other_sentence_ends: [*question, *bang],
            eos: protocol.eos_id,
        };
        let tape = turn.instruction_ids(reader.signatures())?;
        let start = end
            .checked_sub(tape.len())
            .ok_or("instruction start underflow")?;
        let geometry = turn.instruction_features(&roots, reader.signatures())?;
        let positions = if width == 1 {
            let (found, pair) = window_pair::candidates(geometry.windows(1))
                .find(|(offset, _)| *offset == slot)
                .ok_or("pair origin missed candidate support")?;
            if json!(pair) != point["pair"] {
                return Err("pair origin feature mismatch".into());
            }
            vec![found, found + window_pair::GAP]
        } else {
            if json!(geometry
                .windows(3)
                .get(slot)
                .ok_or("missing ending window")?)
                != point["feature"]
            {
                return Err("ending origin feature mismatch".into());
            }
            vec![slot, slot + 1, slot + 2]
        };
        let pieces = positions
            .into_iter()
            .map(|relative| {
                let id = tape[relative];
                json!({"relative":relative,"address":start+relative,"id":id,"text":tokenizer.decode(&[id])})
            })
            .collect::<Vec<_>>();
        Ok(
            json!({"row":row_index,"id":row["id"],"family":row["family"],"kind":row["kind"],
            "target":point["target"],"votes":point["votes"],"pieces":pieces,
            "local_text":tokenizer.decode(&tape[slot.saturating_sub(5)..(slot+10).min(tape.len())])}),
        )
    };
    let mut pair_points = Vec::new();
    let mut ending_points = Vec::new();
    for i in 0..4 {
        let origin = &pair[0][i];
        pair_points.push(describe(
            index(&origin["row"])?,
            index(&origin["slot"])?,
            1,
            &origin["point"],
        )?);
        let origin = &full["fit_witnesses"][i];
        ending_points.push(describe(
            index(&origin[0])?,
            index(&origin[1])?,
            3,
            &full["banks"][i / 2]["prototypes"][i % 2],
        )?);
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({"entry":pair_points,"ending":ending_points}))?
    );
    Ok(())
}
