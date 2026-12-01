//! Join measured cold opening decisions to the sealed, unpruned integer vote stream.
#![forbid(unsafe_code)]
use std::{
    cmp::Ordering,
    env,
    error::Error,
    fs::{self, File},
    io::{BufReader, Read, Seek, SeekFrom},
    path::Path,
};
type Res<T> = Result<T, Box<dyn Error>>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
struct Tier {
    order: usize,
    start: u64,
    count: u64,
    width: u64,
}

fn layout(path: &Path, bytes: u64) -> Res<Vec<Tier>> {
    let mut tiers = Vec::new();
    let mut start = 0u64;
    for line in fs::read_to_string(path)?.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        if fields.len() != 3 {
            return Err("expected order, votes and unique cells".into());
        }
        let order: usize = fields[0].parse()?;
        let votes = fields[1].parse::<u64>()?;
        let count = fields[2].parse::<u64>()?;
        if ORDERS.get(tiers.len()) != Some(&order) || votes < count {
            return Err("invalid ordered tier layout".into());
        }
        let width = (11 + 2 * order) as u64;
        tiers.push(Tier {
            order,
            start,
            count,
            width,
        });
        start = start
            .checked_add(width.checked_mul(count).ok_or("tier length overflow")?)
            .ok_or("byte offset overflow")?;
    }
    if start != bytes || tiers.len() != ORDERS.len() {
        return Err("global cell stream length mismatch".into());
    }
    Ok(tiers)
}

#[derive(Debug, PartialEq, Eq)]
struct Vote {
    order: usize,
    id: u16,
    count: u64,
    gold_count: u64,
}

fn compare(buf: &[u8], suffix: &[u16]) -> Res<Ordering> {
    if usize::from(buf[0]) != suffix.len() {
        return Err("cell has unexpected order".into());
    }
    Ok(buf[1..1 + suffix.len() * 2]
        .chunks_exact(2)
        .map(|x| u16::from_le_bytes([x[0], x[1]]))
        .cmp(suffix.iter().copied()))
}

fn lookup(file: &mut File, tier: &Tier, suffix: &[u16], gold: u16) -> Res<Option<Vote>> {
    if suffix.len() != tier.order {
        return Err("invalid suffix length".into());
    }
    let mut bytes = [0; 139];
    let record = &mut bytes[..usize::try_from(tier.width)?];
    let (mut lo, mut hi) = (0, tier.count);
    while lo < hi {
        let mid = lo + (hi - lo) / 2;
        file.seek(SeekFrom::Start(tier.start + mid * tier.width))?;
        file.read_exact(record)?;
        if compare(record, suffix)? == Ordering::Less {
            lo = mid + 1;
        } else {
            hi = mid;
        }
    }
    file.seek(SeekFrom::Start(tier.start + lo * tier.width))?;
    let mut stream = BufReader::new(&mut *file);
    let mut winner = None;
    let mut previous = None;
    let mut gold_count = 0;
    for _ in lo..tier.count {
        stream.read_exact(record)?;
        if compare(record, suffix)? != Ordering::Equal {
            break;
        }
        let at = 1 + suffix.len() * 2;
        let id = u16::from_le_bytes(record[at..at + 2].try_into()?);
        let count = u64::from_le_bytes(record[at + 2..].try_into()?);
        if count == 0 || previous.is_some_and(|p| p >= id) {
            return Err("invalid sorted candidate set".into());
        }
        previous = Some(id);
        if id == gold {
            gold_count = count;
        }
        if winner.is_none_or(|(_, best)| count > best) {
            winner = Some((id, count));
        }
    }
    Ok(winner.map(|(id, count)| Vote {
        order: tier.order,
        id,
        count,
        gold_count,
    }))
}

fn run(cells: &Path, mass: &Path, queries: &Path) -> Res<()> {
    let mut file = File::open(cells)?;
    let tiers = layout(mass, file.metadata()?.len())?;
    println!("id\tpair\tside\tgold\tserved_order\tserved_id\tserved_count\tfull_order\tfull_id\tfull_count\tfull_gold_count\tclass");
    for row in fs::read_to_string(queries)?.lines() {
        let cols: Vec<_> = row.split('\t').collect();
        let [id, pair, side, gold, order, served, support, prefix] = cols.as_slice() else {
            return Err("invalid query columns".into());
        };
        let gold: u16 = gold.parse()?;
        let order: usize = order.parse()?;
        let served: u16 = served.parse()?;
        let support: u64 = support.parse()?;
        let ids = prefix
            .split(',')
            .map(str::parse::<u16>)
            .collect::<Result<Vec<_>, _>>()?;
        let mut longest = None;
        let mut validated = false;
        for tier in tiers
            .iter()
            .rev()
            .filter(|t| t.order <= ids.len() && t.order >= order)
        {
            if let Some(vote) = lookup(&mut file, tier, &ids[ids.len() - tier.order..], gold)? {
                if tier.order == order {
                    if (served, support) != (vote.id, vote.count) {
                        return Err(format!(
                            "serving disagrees with raw winner at retained order on {id}"
                        )
                        .into());
                    }
                    validated = true;
                }
                if longest.is_none() {
                    longest = Some(vote);
                }
            }
        }
        if !validated {
            return Err("served suffix missing from raw fit".into());
        }
        let top = longest.ok_or("no raw suffix")?;
        let class = match (served == gold, top.id == gold) {
            (true, true) => "both_correct",
            (false, true) => "lost_after_retention",
            (true, false) => "recovered_by_backoff",
            (false, false) => "wrong_with_and_without_retention",
        };
        println!(
            "{id}\t{pair}\t{side}\t{gold}\t{order}\t{served}\t{support}\t{}\t{}\t{}\t{}\t{class}",
            top.order, top.id, top.count, top.gold_count
        );
    }
    Ok(())
}
fn main() -> Res<()> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    let [f, m, q] = args.as_slice() else {
        return Err("usage: retention GLOBAL.cells MASS.tsv QUERIES.tsv".into());
    };
    run(f.as_ref(), m.as_ref(), q.as_ref())
}
