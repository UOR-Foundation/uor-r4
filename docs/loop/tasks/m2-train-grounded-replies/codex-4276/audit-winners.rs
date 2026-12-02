//! Independently read immutable native words for the device's selected points, including diagnosis-only points.
use std::{collections::BTreeMap, env, error::Error, fs, path::Path};
type Result<T> = std::result::Result<T, Box<dyn Error>>;
type Feature = [i16; 32];
type Origin = (usize, usize);
type Selection = (usize, String, String);
type Group = [usize; 6];

fn take<const N: usize>(cursor: &mut &[u8]) -> Result<[u8; N]> {
    let (bytes, tail) = cursor.split_at_checked(N).ok_or("truncated frame")?;
    *cursor = tail;
    Ok(bytes.try_into()?)
}
fn word(cursor: &mut &[u8]) -> Result<usize> {
    Ok(u32::from_le_bytes(take(cursor)?) as usize)
}
struct Row {
    family: usize,
    label: usize,
    windows: Vec<Feature>,
    starts: Vec<usize>,
}

fn frames(mut data: &[u8]) -> Result<Vec<Row>> {
    let n = word(&mut data)?;
    let mut rows = Vec::with_capacity(n);
    for _ in 0..n {
        let family = word(&mut data)?;
        let label = word(&mut data)?;
        let _role = word(&mut data)?;
        let len = word(&mut data)?;
        if len > 128 || len < 5 || family >= 8 || label > 1 {
            return Err("invalid frame".into());
        }
        let mut windows = Vec::with_capacity(len);
        for _ in 0..len {
            let mut f = [0; 32];
            for v in &mut f {
                *v = i16::from_le_bytes(take(&mut data)?);
            }
            windows.push(f);
        }
        let starts = (0..32.min(len - 4))
            .map(|k| k * (len - 4) / 32.min(len - 4))
            .collect();
        rows.push(Row {
            family,
            label,
            windows,
            starts,
        });
    }
    if n != 4096 || !data.is_empty() {
        return Err("wrong physical enrollment".into());
    }
    Ok(rows)
}

fn distance(a: &Feature, b: &Feature) -> i32 {
    a.iter()
        .zip(b)
        .map(|(u, v)| i32::from(u.abs_diff(*v)))
        .sum()
}

fn counts(
    rows: &[Row],
    groups: &[Group],
    winner: [Origin; 2],
    fold: usize,
    held: bool,
    wrapper: usize,
) -> Result<[i32; 10]> {
    for (target, (origin, start)) in winner.iter().copied().enumerate() {
        let row = rows.get(origin).ok_or("absent source")?;
        if row.family == fold || row.label != target || !row.starts.contains(&start) {
            return Err("selected source outside in-fold class points".into());
        }
    }
    let mut cache = BTreeMap::<usize, i32>::new();
    let mut result = [0; 10];
    for g in groups
        .iter()
        .filter(|g| (g[0] == fold) == held && g[1] == wrapper)
    {
        let mut margins = [0; 4];
        for (i, &r) in g[2..].iter().enumerate() {
            if rows[r].family != g[0] || rows[r].label != i % 2 {
                return Err("wrong group coordinates".into());
            }
            let delta = *cache.entry(r).or_insert_with(|| {
                let distances = winner.map(|(origin, start)| {
                    let p = &rows[origin].windows;
                    rows[r]
                        .starts
                        .iter()
                        .map(|&s| {
                            distance(&rows[r].windows[s], &p[start])
                                + distance(&rows[r].windows[s + 4], &p[start + 4])
                        })
                        .min()
                        .expect("nonempty validated row")
                });
                distances[1] - distances[0]
            });
            margins[i] = if i % 2 == 0 { delta } else { -delta };
            result[4 + i] += i32::from(margins[i] > 0);
            result[8] += i32::from(margins[i] == 0);
        }
        result[0] += 1;
        result[1] += i32::from(margins.iter().all(|&m| m > 0));
        result[2] += i32::from(margins[0] > 0 && margins[1] > 0);
        result[3] += i32::from(margins[2] > 0 && margins[3] > 0);
        result[9] += margins.iter().copied().min().unwrap().clamp(-64, 64);
    }
    Ok(result)
}

fn main() -> Result<()> {
    let [packet, groupfile, previous, fit]: [String; 4] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: audit-winners PAIR.bin GROUPS.tsv PRIOR_ORIGINS.tsv FIT")?;
    let rows = frames(&fs::read(packet)?)?;
    let mut groups = Vec::new();
    for line in fs::read_to_string(groupfile)?.lines() {
        let words = line
            .split('\t')
            .map(str::parse)
            .collect::<std::result::Result<Vec<usize>, _>>()?;
        groups.push(Group::try_from(words).map_err(|_| "invalid group width")?);
    }
    let fit = Path::new(&fit);
    let mut winners = BTreeMap::<Selection, [Origin; 2]>::new();
    for line in fs::read_to_string(previous)?.lines() {
        let v = line
            .split('\t')
            .map(str::parse)
            .collect::<std::result::Result<Vec<usize>, _>>()?;
        if let [fold, 0, target, row, slot] = v[..] {
            winners
                .entry((fold, "prior-joint".into(), "selected".into()))
                .or_insert([(usize::MAX, 0); 2])[target] = (row, slot);
        }
    }
    let mut objectives = Vec::new();
    for filename in ["fit-objectives.tsv", "oracle-objectives.tsv"] {
        let table = fs::read_to_string(fit.join(filename))?;
        for line in table.lines().skip(1) {
            let oracle = line
                .split('\t')
                .nth(3)
                .is_some_and(|v| v.starts_with("oracle-"));
            if (filename == "oracle-objectives.tsv") != oracle {
                return Err("diagnostic origin escaped its own table".into());
            }
            objectives.push(line.to_owned());
        }
    }
    for line in objectives {
        let v: Vec<_> = line.split('\t').collect();
        if v.len() != 23 {
            return Err("invalid objective columns".into());
        }
        let coordinates = [
            (v[16].parse()?, v[17].parse()?),
            (v[18].parse()?, v[19].parse()?),
        ];
        if winners
            .insert((v[0].parse()?, v[1].into(), v[3].into()), coordinates)
            .is_some()
        {
            return Err("duplicate objective origins".into());
        }
    }
    let mut checks = 0;
    for line in fs::read_to_string(fit.join("metrics.tsv"))?.lines().skip(1) {
        let v: Vec<_> = line.split('\t').collect();
        if v.len() != 15 {
            return Err("invalid metric columns".into());
        }
        let fold = v[0].parse()?;
        let key = (fold, v[1].into(), v[3].into());
        let observed = counts(
            &rows,
            &groups,
            *winners.get(&key).ok_or("absent winner")?,
            fold,
            v[2] == "held",
            v[4].parse()?,
        )?;
        let stored = v[5..]
            .iter()
            .map(|s| s.parse())
            .collect::<std::result::Result<Vec<i32>, _>>()?;
        if stored != observed {
            return Err(format!(
                "metrics {:?} disagree: {:?} vs {:?}",
                &v[..5],
                stored,
                observed
            )
            .into());
        }
        checks += 1;
    }
    if checks != 182 || winners.len() != 75 {
        return Err(format!(
            "unexpected coverage: {checks} strata and {} winning pairs",
            winners.len()
        )
        .into());
    }
    println!("{{\"strata\":{checks},\"selected_origin_pairs\":{},\"integer_stats_per_stratum\":10,\"raw_matches\":true}}",winners.len());
    Ok(())
}
