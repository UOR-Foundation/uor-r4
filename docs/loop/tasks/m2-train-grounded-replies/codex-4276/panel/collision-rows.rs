//! Map equality of the sealed, served-width-one ordered-window sets to literal quartet ordinals.
use std::{collections::BTreeSet, env, fs, io};

type Error = Box<dyn std::error::Error>;
type Query<'a> = BTreeSet<(&'a [u8], &'a [u8])>;

fn take<'a>(input: &mut &'a [u8], count: usize) -> Result<&'a [u8], Error> {
    let (head, tail) = input.split_at_checked(count).ok_or("truncated frame")?;
    *input = tail;
    Ok(head)
}

fn word(input: &mut &[u8]) -> Result<u32, Error> {
    Ok(u32::from_le_bytes(take(input, 4)?.try_into()?))
}

fn main() -> Result<(), Error> {
    let [path, groups]: [String; 2] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: collision-rows PAIR.bin groups.tsv")?;
    let buffer = fs::read(path)?;
    let mut input = buffer.as_slice();
    let n = word(&mut input)?;
    let mut rows: Vec<(u32, u32, Query<'_>)> = Vec::new();
    for _ in 0..n {
        let family = word(&mut input)?;
        let admission = word(&mut input)?;
        let _role = word(&mut input)?;
        let length = word(&mut input)? as usize;
        if length > 128 {
            return Err("width-one projection exceeds its native bound".into());
        }
        let windows: Vec<_> = take(&mut input, 64 * length)?.chunks_exact(64).collect();
        let starts = length.saturating_sub(4);
        let count = starts.min(32);
        let points = (0..count)
            .map(|index| {
                let slot = index * starts / count;
                (windows[slot], windows[slot + 4])
            })
            .collect();
        rows.push((family, admission, points));
    }
    if !input.is_empty() || rows.len() != 4096 {
        return Err("incorrect original row census".into());
    }
    println!("group\tfamily\twrapper\tplacement\tdefer\ttake");
    let mut members = BTreeSet::new();
    for (group, line) in fs::read_to_string(groups)?.lines().enumerate() {
        let fields: Vec<usize> = line.split('\t').map(str::parse).collect::<Result<_, _>>()?;
        let [family, wrapper, before0, before1, after0, after1] = fields[..] else {
            return Err("invalid quartet fields".into());
        };
        for (position, (left, right)) in [(before0, before1), (after0, after1)]
            .into_iter()
            .enumerate()
        {
            let a = rows.get(left).ok_or("unknown original ordinal")?;
            let b = rows.get(right).ok_or("unknown original ordinal")?;
            if a.0 != family as u32
                || b.0 != a.0
                || a.1 != 0
                || b.1 != 1
                || !members.insert(left)
                || !members.insert(right)
            {
                return Err(
                    io::Error::other("mismatched physical family, label or ordinal").into(),
                );
            }
            if a.2 == b.2 {
                println!("{group}\t{family}\t{wrapper}\t{position}\t{left}\t{right}");
            }
        }
    }
    if members.len() != rows.len() {
        return Err("incomplete row coverage".into());
    }
    Ok(())
}
