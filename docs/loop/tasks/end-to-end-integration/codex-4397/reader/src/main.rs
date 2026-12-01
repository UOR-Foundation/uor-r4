use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{collections::BTreeSet, fs, io::Write};

#[cfg(feature = "physical")]
mod device;

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const ROWS: usize = 64;
const DIM: usize = 512;
const IDS: [u16; 2] = [677, 924];
const CHECKPOINT: &str = "8c3b7f8fd6488b79e96c3076b1b71d5a9c31f2c463e6e4cd2703127558be414f";

#[derive(Deserialize)]
struct Observations {
    schema: String,
    checkpoint_sha256: String,
    rows: Vec<Observed>,
}

#[derive(Deserialize)]
struct Observed {
    id: usize,
    prefix_u16le_sha256: String,
    h_last_i32: Vec<i32>,
    winner: u16,
    emitted: Vec<u16>,
}

#[derive(Deserialize)]
struct Truth {
    id: usize,
    prefix: Vec<u16>,
    requested_prefix_len: usize,
    requested_position: usize,
    rival_position: usize,
    prior_position: usize,
    both_prefix_len: usize,
    requested_side: usize,
    fact_order: usize,
    distance: usize,
    requested_value: usize,
    rival_value: usize,
    prior_value: usize,
    value_ids: [u16; 2],
    expected: [u16; 2],
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
struct Reading {
    prototypes: Vec<i32>,
    rows: Vec<Prediction>,
}

#[derive(Serialize, Deserialize, PartialEq, Eq, Debug)]
struct Prediction {
    id: usize,
    distances: [u64; 2],
    zero_distance: u64,
    winner: Option<u16>,
    swapped_winner: Option<u16>,
    zero_winner: Option<u16>,
}

#[derive(Serialize, Deserialize)]
struct Blind {
    boundary: String,
    cubin_sha256: String,
    gpu_uuid: String,
    calibration_sha256: String,
    calibration_roster_sha256: String,
    challenge_sha256: String,
    reading: Reading,
}

fn require(ok: bool, message: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(message.into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn pinned(path: &str, expected: &str) -> Result<Vec<u8>> {
    let bytes = fs::read(path)?;
    if sha(&bytes) == expected {
        Ok(bytes)
    } else {
        Err(format!("SHA-256 mismatch for {path}").into())
    }
}

fn output(path: &str, data: &impl Serialize) -> Result<()> {
    let mut bytes = serde_json::to_vec(data)?;
    bytes.push(b'\n');
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(&bytes)?;
    file.sync_all()?;
    Ok(())
}

fn observations(path: &str, hash: &str) -> Result<Observations> {
    let result: Observations = serde_json::from_slice(&pinned(path, hash)?)?;
    require(
        result.schema == "uor-r4.4396-physical-capture/1"
            && result.checkpoint_sha256 == CHECKPOINT
            && result.rows.len() == ROWS
            && result.rows.iter().enumerate().all(|(id, row)| {
                row.id == id
                    && row.h_last_i32.len() == DIM
                    && row.emitted.first() == Some(&row.winner)
                    && row.winner != 0
            }),
        "wrong physical observer schema, checkpoint, row IDs, native winners or word count",
    )?;
    Ok(result)
}

fn roster(path: &str, hash: &str, boundary: &str, data: &Observations) -> Result<Vec<Truth>> {
    let bytes = pinned(path, hash)?;
    let rows: Vec<Truth> = std::str::from_utf8(&bytes)?
        .lines()
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    require(rows.len() == ROWS, "wrong roster length")?;
    for (id, (truth, observed)) in rows.iter().zip(&data.rows).enumerate() {
        let class = (id >> 2) & 1;
        require(
            truth.id == id
                && truth.requested_side == id >> 5
                && truth.fact_order == (id >> 4) & 1
                && truth.distance == (id >> 3) & 1
                && truth.requested_value == class
                && truth.rival_value == (id >> 1) & 1
                && truth.prior_value == id & 1
                && truth.value_ids == IDS
                && truth.expected == [IDS[class], 1]
                && truth.prefix.get(truth.requested_position) == Some(&IDS[class])
                && truth.prefix.get(truth.rival_position) == Some(&IDS[truth.rival_value])
                && truth.prefix.get(truth.prior_position) == Some(&IDS[truth.prior_value])
                && truth.prior_position < truth.requested_position.min(truth.rival_position)
                && (truth.requested_position < truth.rival_position) == (truth.fact_order == 0)
                && truth.requested_position.checked_add(1) == Some(truth.requested_prefix_len)
                && truth.requested_position.max(truth.rival_position) < truth.both_prefix_len
                && truth.requested_prefix_len > 1
                && truth.requested_prefix_len < truth.both_prefix_len
                && truth.both_prefix_len < truth.prefix.len(),
            "roster disagrees with the fixed factorial or boundary encoding",
        )?;
        let len = match boundary {
            "requested" => truth.requested_prefix_len,
            "both" => truth.both_prefix_len,
            "full" => truth.prefix.len(),
            _ => return Err("expected requested, both or full boundary".into()),
        };
        let bytes: Vec<u8> = truth.prefix[..len]
            .iter()
            .flat_map(|id| id.to_le_bytes())
            .collect();
        require(
            sha(&bytes) == observed.prefix_u16le_sha256,
            "observer/roster prefix mismatch",
        )?;
    }
    Ok(rows)
}

fn validate_disjoint(calibration: &Observations, challenge: &Observations) -> Result<()> {
    let hashes: BTreeSet<_> = calibration
        .rows
        .iter()
        .map(|row| &row.prefix_u16le_sha256)
        .collect();
    require(
        challenge
            .rows
            .iter()
            .all(|row| !hashes.contains(&row.prefix_u16le_sha256)),
        "calibration and challenge share an exact boundary prefix",
    )
}

fn fit_input(data: &Observations, truth: &[Truth]) -> Vec<i32> {
    (0..IDS.len())
        .flat_map(|class| {
            data.rows
                .iter()
                .zip(truth)
                .filter(move |(_, row)| row.requested_value == class)
                .flat_map(|(row, _)| row.h_last_i32.iter().copied())
        })
        .collect()
}

fn test_oracle(calibration: &[i32], challenge: &[i32]) -> Reading {
    let prototypes: Vec<i32> = calibration
        .chunks_exact(32 * DIM)
        .flat_map(|category| {
            (0..DIM).map(move |c| {
                let mut words: Vec<_> = category.chunks_exact(DIM).map(|row| row[c]).collect();
                words.sort_unstable();
                words[15]
            })
        })
        .collect();
    let rows = challenge
        .chunks_exact(DIM)
        .enumerate()
        .map(|(id, row)| {
            let distance = |prototype: &[i32]| {
                row.iter()
                    .zip(prototype)
                    .map(|(&a, &b)| u64::from(a.abs_diff(b)))
                    .sum()
            };
            let distances = [distance(&prototypes[..DIM]), distance(&prototypes[DIM..])];
            let pick = |a, b| {
                if a < b {
                    Some(IDS[0])
                } else if a > b {
                    Some(IDS[1])
                } else {
                    None
                }
            };
            Prediction {
                id,
                distances,
                zero_distance: row.iter().map(|word| u64::from(word.unsigned_abs())).sum(),
                winner: pick(distances[0], distances[1]),
                swapped_winner: pick(distances[1], distances[0]),
                zero_winner: None,
            }
        })
        .collect();
    Reading { prototypes, rows }
}

#[cfg(feature = "physical")]
fn execute(cubin: &[u8], uuid: &str, calibration: &[i32], challenge: &[i32]) -> Result<Reading> {
    device::execute(cubin, uuid, calibration, challenge)
}

#[cfg(not(feature = "physical"))]
fn execute(_: &[u8], _: &str, _: &[i32], _: &[i32]) -> Result<Reading> {
    Err("reader was built without its physical feature".into())
}

fn blind(args: &[String]) -> Result<()> {
    let [boundary, cubin_path, cubin_hash, uuid, cal_path, cal_hash, cal_roster, cal_roster_hash, challenge_path, challenge_hash, out] =
        args
    else {
        return Err("wrong blind arguments, see README".into());
    };
    let calibration = observations(cal_path, cal_hash)?;
    let challenge = observations(challenge_path, challenge_hash)?;
    require(
        cal_hash != challenge_hash,
        "calibration and challenge must differ",
    )?;
    validate_disjoint(&calibration, &challenge)?;
    let truth = roster(cal_roster, cal_roster_hash, boundary, &calibration)?;
    let cubin = pinned(cubin_path, cubin_hash)?;
    let fit = fit_input(&calibration, &truth);
    let queries: Vec<i32> = challenge
        .rows
        .iter()
        .flat_map(|row| row.h_last_i32.iter().copied())
        .collect();
    let reading = execute(&cubin, uuid, &fit, &queries)?;
    output(
        out,
        &Blind {
            boundary: boundary.clone(),
            cubin_sha256: cubin_hash.clone(),
            gpu_uuid: uuid.clone(),
            calibration_sha256: cal_hash.clone(),
            calibration_roster_sha256: cal_roster_hash.clone(),
            challenge_sha256: challenge_hash.clone(),
            reading,
        },
    )
}

fn metrics(winners: &[Option<u16>], last: &[Option<u16>]) -> Value {
    let axes = [("requested", 4), ("rival", 2), ("prior", 1)];
    let correct = |id: usize| winners[id] == Some(IDS[(id >> 2) & 1]);
    let rival_conflicts = |id: usize| ((id >> 2) & 1) != ((id >> 1) & 1);
    let prior_conflicts = |id: usize| ((id >> 2) & 1) != (id & 1);
    let agreement = |id: usize| winners[id].is_some() && winners[id] == last[id];
    let mut reports = serde_json::Map::new();
    for (name, axis) in axes {
        let tally = |selection: &dyn Fn(usize, usize) -> bool| {
            let mut total = 0;
            let mut both = 0;
            let mut changed = 0;
            let mut one_or_more_abstained = 0;
            let mut incorrect_changed = 0;
            let mut last_stated_both_agree = 0;
            for a in (0..ROWS).filter(|id| id & axis == 0 && selection(*id, id ^ axis)) {
                let b = a ^ axis;
                total += 1;
                last_stated_both_agree += usize::from(agreement(a) && agreement(b));
                both += usize::from(correct(a) && correct(b));
                changed += usize::from(winners[a] != winners[b]);
                incorrect_changed += usize::from(correct(a) != correct(b));
                one_or_more_abstained += usize::from(winners[a].is_none() || winners[b].is_none());
            }
            json!({"pairs":total,"both_correct":both,"winner_changed":changed,
                "correctness_changed":incorrect_changed,"one_or_more_abstained":one_or_more_abstained,
                "last_stated_both_agree":last_stated_both_agree})
        };
        let stratum = |mask, expected| tally(&|a, _| a & mask == expected);
        let conflict = |test: &dyn Fn(usize) -> bool| {
            json!({
                "neither":tally(&|a,b| !test(a) && !test(b)),
                "exactly_one":tally(&|a,b| test(a) != test(b)),
                "both":tally(&|a,b| test(a) && test(b)),
            })
        };
        reports.insert(
            name.into(),
            json!({
                "all":stratum(0,0), "near":stratum(8,0), "far":stratum(8,8),
                "requested_first":stratum(16,0), "rival_first":stratum(16,16),
                "requested_identity_0":stratum(32,0), "requested_identity_1":stratum(32,32),
                "rival_conflict":conflict(&rival_conflicts),
                "prior_conflict":conflict(&prior_conflicts),
            }),
        );
    }
    let row_counts = |selection: &dyn Fn(usize) -> bool| {
        let ids: Vec<_> = (0..ROWS).filter(|&id| selection(id)).collect();
        json!({
            "rows":ids.len(),
            "correct":ids.iter().filter(|&&id| correct(id)).count(),
            "last_stated_agree":ids.iter().filter(|&&id| agreement(id)).count(),
        })
    };
    json!({"correct":(0..ROWS).filter(|&id| correct(id)).count(),
        "abstained":winners.iter().filter(|w| w.is_none()).count(),
        "last_stated_agree":(0..ROWS).filter(|&id| agreement(id)).count(),
        "rival_conflict":row_counts(&rival_conflicts),
        "rival_match":row_counts(&|id| !rival_conflicts(id)),
        "prior_conflict":row_counts(&prior_conflicts),
        "prior_match":row_counts(&|id| !prior_conflicts(id)),
        "requested_identity_0":row_counts(&|id| id & 32 == 0),
        "requested_identity_1":row_counts(&|id| id & 32 != 0),
        "axes":reports})
}

fn grade(args: &[String]) -> Result<()> {
    let [blind_path, blind_hash, cal_path, cal_hash, cal_roster, cal_roster_hash, challenge_path, challenge_hash, challenge_roster, challenge_roster_hash, out] =
        args
    else {
        return Err("wrong grade arguments, see README".into());
    };
    let blind: Blind = serde_json::from_slice(&pinned(blind_path, blind_hash)?)?;
    require(
        blind.calibration_sha256 == *cal_hash
            && blind.challenge_sha256 == *challenge_hash
            && blind.calibration_roster_sha256 == *cal_roster_hash
            && cal_hash != challenge_hash
            && cal_roster_hash != challenge_roster_hash,
        "grade inputs differ from the sealed blind capture",
    )?;
    let calibration = observations(cal_path, cal_hash)?;
    let challenge = observations(challenge_path, challenge_hash)?;
    validate_disjoint(&calibration, &challenge)?;
    let fit = fit_input(
        &calibration,
        &roster(cal_roster, cal_roster_hash, &blind.boundary, &calibration)?,
    );
    let truth = roster(
        challenge_roster,
        challenge_roster_hash,
        &blind.boundary,
        &challenge,
    )?;
    let queries: Vec<i32> = challenge
        .rows
        .iter()
        .flat_map(|row| row.h_last_i32.iter().copied())
        .collect();
    require(
        blind.reading == test_oracle(&fit, &queries),
        "physical medians, distances, original-ID winners or strict controls disagree with replay",
    )?;
    let rows = &blind.reading.rows;
    let native: Vec<_> = challenge.rows.iter().map(|row| Some(row.winner)).collect();
    let supplied: Vec<_> = truth
        .iter()
        .map(|row| Some(row.prefix[row.requested_position]))
        .collect();
    let last: Vec<_> = truth
        .iter()
        .map(|row| {
            let position = if blind.boundary == "requested" {
                row.requested_position
            } else {
                row.requested_position.max(row.rival_position)
            };
            Some(row.prefix[position])
        })
        .collect();
    let grades = json!({
        "boundary":blind.boundary,
        "blind_sha256":blind_hash,
        "challenge_roster_sha256":challenge_roster_hash,
        "reader":metrics(&rows.iter().map(|row| row.winner).collect::<Vec<_>>(), &last),
        "swapped":metrics(&rows.iter().map(|row| row.swapped_winner).collect::<Vec<_>>(), &last),
        "zero":metrics(&rows.iter().map(|row| row.zero_winner).collect::<Vec<_>>(), &last),
        "native":metrics(&native, &last),
        "supplied":metrics(&supplied, &last),
        "last_stated_policy":metrics(&last, &last),
    });
    output(out, &grades)
}

fn planted_inputs() -> (Vec<i32>, Vec<i32>) {
    let calibration = (0..ROWS)
        .flat_map(|id| {
            let k = (id % 32) as i32;
            [k - 15 + (id / 32) as i32 * 20; DIM]
        })
        .collect();
    let challenge = (0..ROWS)
        .flat_map(|id| {
            let word = match id % 5 {
                0 => i32::MIN,
                1 => 0,
                2 => 10,
                3 => 20,
                _ => i32::MAX,
            };
            [word; DIM]
        })
        .collect();
    (calibration, challenge)
}

fn planted(args: &[String]) -> Result<()> {
    let [path, hash, uuid, out] = args else {
        return Err("wrong planted arguments".into());
    };
    let (calibration, challenge) = planted_inputs();
    let reading = execute(&pinned(path, hash)?, uuid, &calibration, &challenge)?;
    require(
        reading == test_oracle(&calibration, &challenge),
        "planted device results disagree",
    )?;
    output(
        out,
        &json!({"cubin_sha256":hash,"gpu_uuid":uuid,"reading":reading}),
    )
}

fn main() -> Result<()> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.split_first() {
        Some((cmd, rest)) if cmd == "planted" => planted(rest),
        Some((cmd, rest)) if cmd == "blind" => blind(rest),
        Some((cmd, rest)) if cmd == "grade" => grade(rest),
        _ => Err("expected planted, blind or grade, see README".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_median_strict_tie_and_distance_width() {
        let (cal, query) = planted_inputs();
        let r = test_oracle(&cal, &query);
        assert_eq!(r.prototypes, [[0; DIM], [20; DIM]].concat());
        assert_eq!(r.rows[0].distances, [1_099_511_627_776, 1_099_511_638_016]);
        assert_eq!(r.rows[1].winner, Some(677));
        assert_eq!(r.rows[1].swapped_winner, Some(924));
        assert_eq!(r.rows[2].distances, [5120, 5120]);
        assert_eq!(r.rows[2].winner, None);
        assert_eq!(r.rows[2].swapped_winner, None);
        assert_eq!(r.rows[3].winner, Some(924));
        assert_eq!(r.rows[4].zero_winner, None);
    }

    #[test]
    fn crossed_axes_count_strict_pairs() {
        let winners: Vec<_> = (0..ROWS).map(|id| Some(IDS[(id >> 2) & 1])).collect();
        let last: Vec<_> = (0..ROWS)
            .map(|id| {
                Some(
                    IDS[if id & 16 == 0 {
                        (id >> 1) & 1
                    } else {
                        (id >> 2) & 1
                    }],
                )
            })
            .collect();
        let m = metrics(&winners, &last);
        assert_eq!(m["axes"]["requested"]["all"]["both_correct"], 32);
        assert_eq!(m["axes"]["requested"]["far"]["both_correct"], 16);
        assert_eq!(m["axes"]["rival"]["all"]["winner_changed"], 0);
        assert_eq!(m["last_stated_agree"], 48);
        assert_eq!(
            m["axes"]["requested"]["rival_conflict"]["exactly_one"]["both_correct"],
            32
        );
        assert_eq!(metrics(&winners, &winners)["last_stated_agree"], 64);
        let rival: Vec<_> = (0..ROWS).map(|id| Some(IDS[(id >> 1) & 1])).collect();
        let m = metrics(&rival, &last);
        assert_eq!(m["axes"]["requested"]["all"]["both_correct"], 0);
        assert_eq!(m["axes"]["rival"]["all"]["correctness_changed"], 32);
    }
}
