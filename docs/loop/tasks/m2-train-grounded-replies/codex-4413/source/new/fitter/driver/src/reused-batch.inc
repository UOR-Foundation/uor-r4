#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Group {
    group_id: String,
    lanes: [Lane; 4],
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Lane {
    id: usize,
    input_ids: Vec<u16>,
    response_mask: Vec<u8>,
}

struct Batch {
    tokens: Vec<u16>,
    mask: Vec<u8>,
    lens: Vec<u32>,
    stride: usize,
    supervised: usize,
}
impl Batch {
    fn pack(group: &Group) -> Result<Self> {
        let stride = group.lanes.iter().map(|l| l.input_ids.len()).max().unwrap();
        ensure((3..=2048).contains(&stride), "invalid group length")?;
        let mut b = Self {
            tokens: vec![0; 4 * stride],
            mask: vec![0; 4 * stride],
            lens: Vec::new(),
            stride,
            supervised: 0,
        };
        for (i, lane) in group.lanes.iter().enumerate() {
            let t = &lane.input_ids;
            let m = &lane.response_mask;
            ensure(
                t.len() >= 3
                    && t.len() == m.len()
                    && t[0] == 0
                    && t.last() == Some(&1)
                    && t[1..t.len() - 1].iter().all(|x| (2..4096).contains(x)),
                "invalid conversation IDs or EOS",
            )?;
            let start = m.iter().position(|x| *x != 0).ok_or("empty answer")?;
            ensure(
                start > 0
                    && (2..=32).contains(&(m.len() - start))
                    && m[start..].iter().all(|x| *x == 1),
                "invalid answer mask",
            )?;
            let dest = i * stride..i * stride + t.len();
            b.tokens[dest.clone()].copy_from_slice(t);
            b.mask[dest].copy_from_slice(m);
            b.lens.push(t.len() as u32);
            b.supervised += t.len() - start;
        }
        Ok(b)
    }
}
