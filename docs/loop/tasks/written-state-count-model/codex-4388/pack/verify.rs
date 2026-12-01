// Independent cold audit of the two retained prefixes of the global winner ranking.
use std::{
    env,
    error::Error,
    fs::File,
    io::{BufReader, Read},
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;
const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
const DEFAULT: [usize; 9] = [1, 4068, 182102, 141635, 98055, 60700, 43956, 34451, 36595];
const EXACT: [usize; 9] = [1, 4068, 182102, 141634, 98056, 60700, 43956, 34451, 36595];
const OBSERVED: [usize; 9] = [1, 4068, 364205, 283271, 196111, 121402, 87912, 68904, 36949];

#[derive(Clone, Debug, Eq, PartialEq)]
struct Row {
    key: [u16; 64],
    id: u16,
    votes: u64,
}

impl Row {
    fn outranks(&self, other: &Self) -> bool {
        self.votes > other.votes || (self.votes == other.votes && self.key < other.key)
    }

    fn read(input: &mut impl Read, order: usize) -> Result<Self> {
        let mut bytes = [0; 138];
        input.read_exact(&mut bytes[..2 * order + 10])?;
        let mut key = [0; 64];
        for (id, pair) in key.iter_mut().zip(bytes[..2 * order].chunks_exact(2)) {
            *id = u16::from_le_bytes([pair[0], pair[1]]);
        }
        let mut support = [0; 8];
        support.copy_from_slice(&bytes[2 * order + 2..2 * order + 10]);
        let votes = u64::from_le_bytes(support);
        if votes == 0 {
            return Err("zero support".into());
        }
        Ok(Self {
            key,
            id: u16::from_le_bytes([bytes[2 * order], bytes[2 * order + 1]]),
            votes,
        })
    }
}

struct Tier {
    rows: Vec<Row>,
    weakest: Row,
    matched: usize,
}

impl Tier {
    fn new(rows: Vec<Row>) -> Result<Self> {
        if rows.windows(2).any(|pair| pair[0].key >= pair[1].key) {
            return Err("cold table keys are out of order or duplicated".into());
        }
        let weakest = rows
            .iter()
            .reduce(|a, b| if a.outranks(b) { b } else { a })
            .ok_or("empty retained tier")?
            .clone();
        Ok(Self {
            rows,
            weakest,
            matched: 0,
        })
    }

    fn check_winner(&mut self, winner: &Row) -> Result<()> {
        if winner.outranks(&self.weakest) || winner.key == self.weakest.key {
            let index = self
                .rows
                .binary_search_by_key(&winner.key, |row| row.key)
                .map_err(|_| "a global winner above the rank boundary was omitted")?;
            if &self.rows[index] != winner {
                return Err("cold winner ID or support differs from the global election".into());
            }
            self.matched += 1;
        }
        Ok(())
    }

    fn complete(&self) -> Result<()> {
        if self.matched != self.rows.len() {
            return Err("cold table includes an unverified retained winner".into());
        }
        Ok(())
    }
}

fn read_table(path: &str, counts: [usize; 9], bytes: u64) -> Result<Vec<Tier>> {
    let file = File::open(path)?;
    if file.metadata()?.len() != bytes {
        return Err("cold table length differs from the frozen size".into());
    }
    let mut input = BufReader::new(file);
    let mut magic = [0; 8];
    input.read_exact(&mut magic)?;
    if &magic != b"UORESC01" {
        return Err("invalid cold table magic".into());
    }
    for count in counts {
        let mut packed = [0; 8];
        input.read_exact(&mut packed)?;
        if u64::from_le_bytes(packed) != count as u64 {
            return Err("cold table row vector differs from the frozen allocation".into());
        }
    }
    ORDERS
        .into_iter()
        .zip(counts)
        .map(|(order, count)| {
            let rows = (0..count)
                .map(|_| Row::read(&mut input, order))
                .collect::<Result<_>>()?;
            Tier::new(rows)
        })
        .collect()
}

fn verify_relationship(default: &Tier, exact: &Tier, order: usize) -> Result<()> {
    let (larger, smaller) = if order == 8 {
        (exact, default)
    } else {
        (default, exact)
    };
    let mut smaller_rows = smaller.rows.iter();
    for row in &larger.rows {
        if matches!(order, 4 | 8) && row == &larger.weakest {
            continue;
        }
        if smaller_rows.next() != Some(row) {
            return Err("cold tables differ outside the specified rank boundary".into());
        }
    }
    if smaller_rows.next().is_some() {
        return Err("unexpected row in the smaller cold tier".into());
    }
    Ok(())
}

fn candidate_wins(candidate: &Row, winner: &Row) -> bool {
    candidate.votes > winner.votes || (candidate.votes == winner.votes && candidate.id < winner.id)
}

fn verify(global: &str, default: &str, exact: &str) -> Result<()> {
    let mut default = read_table(default, DEFAULT, 20395526)?;
    let mut exact = read_table(exact, EXACT, 20395534)?;
    let mut supply = [0; 9];
    let mut tape = BufReader::with_capacity(1024 * 1024, File::open(global)?);
    let mut current: Option<(usize, Row)> = None;
    let mut previous_id = 0;
    let mut finish = |tier: usize, winner: &Row| -> Result<()> {
        default[tier].check_winner(winner)?;
        exact[tier].check_winner(winner)?;
        supply[tier] += 1;
        Ok(())
    };
    let mut tag = [0; 1];
    while tape.read(&mut tag)? != 0 {
        let order = usize::from(tag[0]);
        let tier = ORDERS
            .binary_search(&order)
            .map_err(|_| "invalid global order")?;
        let row = Row::read(&mut tape, order)?;
        if let Some((current_tier, winner)) = current.as_mut() {
            match (tier, row.key).cmp(&(*current_tier, winner.key)) {
                std::cmp::Ordering::Less => return Err("out-of-order global suffix".into()),
                std::cmp::Ordering::Equal => {
                    if row.id <= previous_id {
                        return Err("duplicate or out-of-order global successor".into());
                    }
                    previous_id = row.id;
                    if candidate_wins(&row, winner) {
                        *winner = row;
                    }
                    continue;
                }
                std::cmp::Ordering::Greater => finish(*current_tier, winner)?,
            }
        }
        previous_id = row.id;
        current = Some((tier, row));
    }
    if let Some((tier, winner)) = current {
        finish(tier, &winner)?;
    }
    for (tier, order) in ORDERS.into_iter().enumerate() {
        if (tier < 2 && supply[tier] != OBSERVED[tier]) || supply[tier] < OBSERVED[tier] {
            return Err("global winner supply differs from the frozen context census".into());
        }
        default[tier].complete()?;
        exact[tier].complete()?;
        verify_relationship(&default[tier], &exact[tier], order)?;
        println!(
            "order={order} winners={} default_rows={} exact_rows={} default_boundary={:?} exact_boundary={:?}",
            supply[tier],
            DEFAULT[tier],
            EXACT[tier],
            (&default[tier].weakest.key[..order], default[tier].weakest.id, default[tier].weakest.votes),
            (&exact[tier].weakest.key[..order], exact[tier].weakest.id, exact[tier].weakest.votes),
        );
    }
    Ok(())
}

fn finite() -> Result<()> {
    let row = |key, id, votes| {
        let mut ids = [0; 64];
        ids[0] = key;
        Row {
            key: ids,
            id,
            votes,
        }
    };
    let strongest = row(10, 8, 5);
    let tied_earlier = row(20, 11, 4);
    let tied_later = row(30, 11, 4);
    let weak = row(1, 2, 1);
    let mut larger = Tier::new(vec![strongest.clone(), tied_earlier.clone()])?;
    let mut smaller = Tier::new(vec![strongest.clone()])?;
    verify_relationship(&larger, &smaller, 4)?;
    verify_relationship(&smaller, &larger, 8)?;
    assert!(verify_relationship(&larger, &smaller, 2).is_err());
    for winner in [&weak, &strongest, &tied_earlier, &tied_later] {
        larger.check_winner(winner)?;
        smaller.check_winner(winner)?;
    }
    larger.complete()?;
    smaller.complete()?;
    assert!(candidate_wins(&row(20, 7, 4), &tied_earlier));
    assert!(!candidate_wins(&row(20, 12, 4), &tied_earlier));
    let mut wrong_tie = Tier::new(vec![strongest.clone(), tied_later])?;
    assert!(wrong_tie.check_winner(&tied_earlier).is_err());
    let mut wrong_id = Tier::new(vec![strongest.clone(), row(20, 12, 4)])?;
    assert!(wrong_id.check_winner(&tied_earlier).is_err());
    let mut wrong_support = Tier::new(vec![strongest.clone(), row(20, 11, 3)])?;
    assert!(wrong_support.check_winner(&tied_earlier).is_err());
    let wrong_exchange = Tier::new(vec![tied_earlier.clone()])?;
    assert!(verify_relationship(&larger, &wrong_exchange, 4).is_err());
    assert!(verify_relationship(&wrong_exchange, &larger, 8).is_err());
    assert!(Tier::new(vec![strongest.clone(), strongest]).is_err());
    assert!(Tier::new(vec![tied_earlier]).unwrap().complete().is_err());
    println!("finite pack verifier controls PASS");
    Ok(())
}

fn main() -> Result<()> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--finite" => finite(),
        [global, default, exact] => verify(global, default, exact),
        _ => Err("usage: verify-pack GLOBAL.cells DEFAULT.bin EXACT.bin | --finite".into()),
    }
}
