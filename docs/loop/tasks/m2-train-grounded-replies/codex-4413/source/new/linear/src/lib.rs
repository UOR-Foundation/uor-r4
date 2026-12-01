use sha2::{Digest, Sha256};
use uor_r4_native_vector::butterfly_rotor_v4::{
    ButterflyV4FastSession, ButterflyV4Prepared, PkmV4Observation,
};

pub type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
pub const D: usize = 1024;
pub const L: usize = 6;
pub const H: usize = 8;
pub const S: usize = 16;
pub const CARRY: usize = D * L;
pub const SHIFT: usize = CARRY * 7;
pub const ROUTE: usize = L * H * 48;
pub const READ: usize = L * D;
pub const GATE: usize = L * D / 4;
pub const TAIL: usize = 7 * D;
pub const HEAD: usize = 131;
const MISSING: i32 = i32::MIN;

pub fn require(ok: bool, reason: &str) -> Result<()> {
    if ok {
        Ok(())
    } else {
        Err(reason.into())
    }
}
pub fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone)]
pub struct Trace {
    pub route: Vec<i32>,
    pub read: Vec<i32>,
    pub gate: Vec<i32>,
    pub tail: Vec<i32>,
    pub head: Vec<i32>,
}
impl Trace {
    pub fn new() -> Self {
        Self {
            route: vec![MISSING; ROUTE],
            read: vec![MISSING; READ],
            gate: vec![MISSING; GATE],
            tail: vec![MISSING; TAIL],
            head: vec![MISSING; HEAD],
        }
    }
    fn observe(&mut self, ev: PkmV4Observation<'_>) {
        let at = |l, h| (l * H + h) * 48;
        match ev {
            PkmV4Observation::Route(l, h, slots, raw, w) => {
                let i = at(l, h);
                self.route[i..i + 4].copy_from_slice(&slots.map(|v| v as i32));
                self.route[i + 4..i + 8].copy_from_slice(&raw);
                self.route[i + 8..i + 12].copy_from_slice(&w);
            }
            PkmV4Observation::ValueOffset(l, h, k, off) => {
                self.route[at(l, h) + 12 + k] = off as i32
            }
            PkmV4Observation::Candidates(l, h, k, a, b) => {
                self.route[at(l, h) + 16 + k] = a;
                self.route[at(l, h) + 16 + S + k] = b;
            }
            PkmV4Observation::Gate(l, q, g) => self.gate[l * (D / 4) + q] = g,
            PkmV4Observation::LayerRead(l, read) => {
                self.read[l * D..(l + 1) * D].copy_from_slice(read)
            }
            PkmV4Observation::Tail(q, r, f, p) => {
                for (i, v) in [q, r, f, p].into_iter().enumerate() {
                    self.tail[i * D..(i + 1) * D].copy_from_slice(v);
                }
            }
            PkmV4Observation::BeforeNorm(x) => self.tail[4 * D..5 * D].copy_from_slice(x),
            PkmV4Observation::Heads(c, f) => {
                self.tail[5 * D..6 * D].copy_from_slice(c);
                self.tail[6 * D..7 * D].copy_from_slice(f);
            }
            PkmV4Observation::ReadoutScore(fine, i, score) => {
                self.head[3 + 64 * usize::from(fine) + i] = score
            }
            PkmV4Observation::ReadoutChoice(slot, c, f) => {
                self.head[..3].copy_from_slice(&[slot as i32, c as i32, f as i32]);
            }
        }
    }
    pub fn step(
        &mut self,
        model: &ButterflyV4Prepared,
        state: &mut ButterflyV4FastSession,
        id: u16,
    ) -> Result<u16> {
        *self = Self::new();
        Ok(model.step_greedy_with_pkm_observer(id, state, |event| self.observe(event))?)
    }
    pub fn fields(&self) -> [(&'static str, &[i32], usize); 5] {
        [
            ("pkm_routes", &self.route, ROUTE),
            ("pkm_reads", &self.read, READ),
            ("gates", &self.gate, GATE),
            ("tail", &self.tail, TAIL),
            ("head", &self.head, HEAD),
        ]
    }
}

pub fn exact(field: &str, want: &[i32], got: &[i32], width: usize, at: usize) -> Result<()> {
    require(
        want.len() == width && got.len() == width,
        &format!("step {at} {field} wrong shape"),
    )?;
    if let Some(i) = want
        .iter()
        .zip(got)
        .position(|(&a, &b)| a == MISSING || a != b)
    {
        return Err(format!("step {at} {field}[{i}] expected {} got {}", want[i], got[i]).into());
    }
    Ok(())
}

pub fn heads(want: &[i32], got: &[i32], inverse: &[u16], at: usize) -> Result<()> {
    require(
        inverse.len() == 4096 && want.len() == HEAD && got.len() == HEAD,
        "head shape differs",
    )?;
    exact("head choices", &want[..3], &got[..3], 3, at)?;
    let cell = usize::try_from(want[1])?;
    require(
        cell < 64 && (0..64).contains(&want[2]),
        "invalid output slots",
    )?;
    exact("coarse scores", &want[3..67], &got[3..67], 64, at)?;
    for i in 0..64 {
        if inverse[64 * cell + i] == 0 {
            require(
                want[67 + i] == MISSING && got[67 + i] != MISSING,
                "masked fine candidate differs",
            )?;
        } else {
            exact(
                "fine score",
                &want[67 + i..68 + i],
                &got[67 + i..68 + i],
                1,
                at,
            )?;
        }
    }
    Ok(())
}

pub fn words(state: &ButterflyV4FastSession) -> (Vec<i32>, Vec<i32>) {
    (
        state.carry.iter().flatten().copied().collect(),
        state.shift_hist.iter().flatten().copied().collect(),
    )
}

pub fn histories(warmup: &[u16], continuation: &[u16]) -> Result<Vec<u16>> {
    require(
        warmup.first() == Some(&0)
            && warmup.len() > 1
            && !continuation.is_empty()
            && warmup[1..]
                .iter()
                .chain(continuation)
                .all(|id| (2..4096).contains(id)),
        "warmup/continuation must be a literal cold BOS then nonterminal IDs",
    )?;
    Ok(warmup.iter().chain(continuation).copied().collect())
}

#[cfg(feature = "cuda")]
pub mod gpu;

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn exact_words_missing_and_mismatch() {
        assert!(exact("route", &[1, 2], &[1, 2], 2, 9).is_ok());
        assert!(exact("route", &[1, 2], &[1, 3], 2, 9)
            .unwrap_err()
            .to_string()
            .contains("step 9 route[1]"));
        assert!(exact("route", &[1, 2], &[1], 2, 9).is_err());
        assert!(exact("route", &[1, MISSING], &[1, MISSING], 2, 9).is_err());
    }
    #[test]
    fn masks_only_the_real_bos_and_refuses_bad_warmups() {
        let mut got = vec![0; HEAD];
        let mut want = got.clone();
        let inv = (0..4096).collect::<Vec<_>>();
        want[67] = MISSING;
        assert!(heads(&want, &got, &inv, 1).is_ok());
        got[68] = 4;
        assert!(heads(&want, &got, &inv, 1).is_err());
        assert_eq!(histories(&[0, 2], &[3, 4]).unwrap(), [0, 2, 3, 4]);
        assert!(histories(&[0, 2], &[0, 4]).is_err());
        assert!(histories(&[0, 2], &[1, 4]).is_err());
    }
}

pub mod ordinary;
