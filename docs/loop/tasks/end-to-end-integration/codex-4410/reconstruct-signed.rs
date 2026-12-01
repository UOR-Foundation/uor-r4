//! Independent readback of the signed layer-index-4 parameter tapes.
//! The dispatcher uses the stock CUDA optimizer. This tool checks the tensors it consumes.
use std::{
    env, fs,
    io::{self, BufRead, BufWriter, Write},
    path::Path,
};

const BANK: usize = 6144;
const WIDTH: usize = 3 * BANK;
const TOKEN_BYTES: usize = WIDTH * size_of::<i64>();
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

fn require(ok: bool, reason: &str) -> Result<()> {
    if !ok {
        return Err(reason.into());
    }
    Ok(())
}

fn numbers(field: &str) -> Result<Vec<usize>> {
    Ok(field
        .split(',')
        .map(str::parse)
        .collect::<std::result::Result<Vec<_>, _>>()?)
}

struct Reconstruction {
    full: Vec<i128>,
    a: Vec<i128>,
    b: Vec<i128>,
}

impl Reconstruction {
    fn zeros() -> Self {
        Self {
            full: vec![0; WIDTH],
            a: vec![0; WIDTH],
            b: vec![0; WIDTH],
        }
    }

    fn add_to_batch(&self, batch: &mut Self, requested_a: bool) {
        let (asked, rival) = if requested_a {
            (&self.a, &self.b)
        } else {
            (&self.b, &self.a)
        };
        for i in 0..WIDTH {
            batch.full[i] += self.full[i];
            batch.a[i] += asked[i];
            batch.b[i] += rival[i];
        }
    }

    fn emit(&self, output: &mut impl Write) -> Result<()> {
        for i in 0..WIDTH {
            let full = self.full[i];
            let a = self.a[i];
            let b = self.b[i];
            for word in [full, a, b, full - a, full - b] {
                output.write_all(&i64::try_from(word)?.to_le_bytes())?;
            }
        }
        Ok(())
    }
}

fn nonzero(words: &[i128]) -> Vec<usize> {
    words
        .chunks_exact(BANK)
        .map(|bank| bank.iter().filter(|&&word| word != 0).count())
        .collect()
}

fn main() -> Result<()> {
    let path = env::args_os()
        .nth(1)
        .ok_or("expected restored trace directory")?;
    let mut output = BufWriter::new(io::stdout().lock());
    let mut batch = Reconstruction::zeros();
    let mut count = 0;
    for (expected_row, line) in io::stdin().lock().lines().enumerate() {
        let line = line?;
        let fields: Vec<_> = line.split('\t').collect();
        let [index, len, a, b, requested, expected_a, expected_b, params_path, adj_path] =
            fields.as_slice()
        else {
            return Err("invalid signed-readback index row".into());
        };
        let index = index.parse::<usize>()?;
        let len = len.parse::<usize>()?;
        require(
            index == expected_row
                && (4..=512).contains(&len)
                && *params_path == format!("probe-{index:04}.params.i64le")
                && *adj_path == format!("probe-{index:04}.adj.i32le"),
            "invalid token count or trace filename",
        )?;
        let a = numbers(a)?;
        let b = numbers(b)?;
        require(
            [&a, &b].into_iter().all(|span| {
                span.iter().all(|p| (1..len - 1).contains(p))
                    && span.windows(2).all(|w| w[0] + 1 == w[1])
            }) && a.iter().all(|p| !b.contains(p)),
            "invalid or overlapping source indices",
        )?;
        let raw = fs::read(Path::new(&path).join(params_path))?;
        require(
            raw.len() == len * TOKEN_BYTES,
            "parameter tape width mismatch",
        )?;
        let adj = fs::read(Path::new(&path).join(adj_path))?;
        require(
            adj.len() == len * 10 * 1024 * size_of::<i32>(),
            "adjoint tape width mismatch",
        )?;
        let mut row = Reconstruction::zeros();
        for (token, frame) in raw.chunks_exact(TOKEN_BYTES).enumerate() {
            let in_a = a.contains(&token);
            let in_b = b.contains(&token);
            for (i, bytes) in frame.chunks_exact(8).enumerate() {
                let word = i128::from(i64::from_le_bytes(bytes.try_into()?));
                row.full[i] += word;
                if in_a {
                    row.a[i] += word;
                }
                if in_b {
                    row.b[i] += word;
                }
            }
        }
        require(
            nonzero(&row.a) == numbers(expected_a)? && nonzero(&row.b) == numbers(expected_b)?,
            "signed span reconstruction disagrees with the optimizer receipt",
        )?;
        row.emit(&mut output)?;
        let requested_a = match *requested {
            "a" => true,
            "b" => false,
            _ => return Err("invalid requested slot".into()),
        };
        row.add_to_batch(&mut batch, requested_a);
        count += 1;
    }
    require(count > 0, "no signed-readback rows")?;
    batch.emit(&mut output)?;
    output.flush()?;
    Ok(())
}
