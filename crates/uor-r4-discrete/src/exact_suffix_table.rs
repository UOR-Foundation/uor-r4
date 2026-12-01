//! Shared packed original-ID suffix table and bounded history.

use std::io;

pub const ORDERS: [usize; 9] = [0, 1, 2, 4, 8, 16, 24, 32, 64];
pub const MAX_ORDER: usize = 64;
pub const MAGIC: &[u8; 8] = b"UORESC01";
pub const HEADER_BYTES: usize = MAGIC.len() + 8 * ORDERS.len();
type Result<T> = io::Result<T>;
pub type Winner = (u16, u64);

pub(crate) fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

pub struct History {
    ids: [u16; MAX_ORDER],
    pub(crate) len: usize,
}

impl History {
    pub fn new() -> Self {
        Self {
            ids: [0; MAX_ORDER],
            len: 0,
        }
    }

    pub fn push(&mut self, id: u16) {
        if self.len == MAX_ORDER {
            self.ids.copy_within(1.., 0);
            self.len -= 1;
        }
        self.ids[self.len] = id;
        self.len += 1;
    }

    pub(crate) fn suffix(&self, order: usize) -> &[u16] {
        &self.ids[self.len - order..self.len]
    }
}

pub const fn width(order: usize) -> usize {
    2 * order + 10
}

// These decoders only receive header fields or records whose bounds were
// checked by Table::open. All record arithmetic is local to a validated tier.
fn word(bytes: &[u8], at: usize) -> u16 {
    u16::from_le_bytes([bytes[at], bytes[at + 1]])
}

fn number(bytes: &[u8], at: usize) -> u64 {
    u64::from_le_bytes([
        bytes[at],
        bytes[at + 1],
        bytes[at + 2],
        bytes[at + 3],
        bytes[at + 4],
        bytes[at + 5],
        bytes[at + 6],
        bytes[at + 7],
    ])
}

pub(crate) fn ids(key: &[u8]) -> impl Iterator<Item = u16> + '_ {
    key.chunks_exact(2).map(|bytes| word(bytes, 0))
}

pub(crate) fn winner(record: &[u8], order: usize) -> Winner {
    (word(record, 2 * order), number(record, 2 * order + 2))
}

pub struct Table<'a> {
    pub(crate) tiers: [&'a [u8]; ORDERS.len()],
}

impl<'a> Table<'a> {
    pub fn open(bytes: &'a [u8], vocabulary: Option<usize>) -> Result<Self> {
        if bytes.len() < HEADER_BYTES || !bytes.starts_with(MAGIC) {
            return Err(invalid("invalid table header"));
        }
        let mut tiers = [&[][..]; ORDERS.len()];
        let mut offset = HEADER_BYTES;
        let zero_rows = number(bytes, MAGIC.len());
        if zero_rows > 1 {
            return Err(invalid("duplicate unconditional record"));
        }
        for (index, (&order, tier)) in ORDERS.iter().zip(&mut tiers).enumerate() {
            let rows = usize::try_from(number(bytes, MAGIC.len() + 8 * index))
                .map_err(|_| invalid("tier length out of range"))?;
            if zero_rows == 0 && rows != 0 {
                return Err(invalid("nonempty table lacks unconditional record"));
            }
            let end = rows
                .checked_mul(width(order))
                .and_then(|len| offset.checked_add(len))
                .filter(|&end| end <= bytes.len())
                .ok_or_else(|| invalid("truncated or oversized table tier"))?;
            *tier = &bytes[offset..end];
            let mut previous = None;
            for record in tier.chunks_exact(width(order)) {
                let key = &record[..2 * order];
                if let Some(prior) = previous {
                    if ids(prior).cmp(ids(key)).is_ge() {
                        return Err(invalid("unsorted or duplicate table key"));
                    }
                }
                let (id, support) = winner(record, order);
                if vocabulary.is_some_and(|size| {
                    usize::from(id) >= size || ids(key).any(|token| usize::from(token) >= size)
                }) {
                    return Err(invalid("table token outside the bound vocabulary"));
                }
                if support == 0 {
                    return Err(invalid("zero winner count"));
                }
                previous = Some(key);
            }
            offset = end;
        }
        if offset != bytes.len() {
            return Err(invalid("extra bytes after table tiers"));
        }
        Ok(Self { tiers })
    }

    pub fn lookup(&self, history: &History) -> Option<(usize, Winner)> {
        for (&order, tier) in ORDERS.iter().zip(self.tiers).rev() {
            if order > history.len {
                continue;
            }
            let key = history.suffix(order);
            let width = width(order);
            let mut start = 0;
            let mut end = tier.len() / width;
            while start < end {
                let middle = start + (end - start) / 2;
                let record = &tier[middle * width..(middle + 1) * width];
                match ids(&record[..2 * order]).cmp(key.iter().copied()) {
                    std::cmp::Ordering::Less => start = middle + 1,
                    std::cmp::Ordering::Greater => end = middle,
                    std::cmp::Ordering::Equal => return Some((order, winner(record, order))),
                }
            }
        }
        None
    }
}
