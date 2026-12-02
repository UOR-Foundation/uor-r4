use super::{
    learn::{observe, Model, Obs},
    readout, Res,
};
use serde::Serialize;
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4FastSession, ButterflyV4Prepared};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Arm {
    Stock,
    Learned,
    Wrong,
    Exchanged,
    OracleCapture,
    OracleAll,
    Instant,
    Unprotected,
}
impl Arm {
    pub const ALL: [Self; 8] = [
        Self::Stock,
        Self::Learned,
        Self::Wrong,
        Self::Exchanged,
        Self::OracleCapture,
        Self::OracleAll,
        Self::Instant,
        Self::Unprotected,
    ];
    pub fn name(self) -> &'static str {
        match self {
            Self::Stock => "stock",
            Self::Learned => "learned",
            Self::Wrong => "wrong",
            Self::Exchanged => "exchanged",
            Self::OracleCapture => "oracle_capture",
            Self::OracleAll => "oracle_all",
            Self::Instant => "instant",
            Self::Unprotected => "unprotected",
        }
    }
    pub fn oracle(self) -> bool {
        matches!(self, Self::OracleAll | Self::OracleCapture)
    }
}
pub struct Timing {
    pub ends: [usize; 3],
    pub values: [usize; 2],
}
type Word = (usize, u64);
#[derive(Default)]
struct Register {
    prev: Option<Obs>,
    actor: Option<(usize, Obs)>,
    pending: Option<Word>,
    keys: Vec<Option<Word>>,
    events: Vec<[i64; 6]>,
    q: Option<u64>,
}
fn origin(k: Option<Word>) -> i64 {
    k.map_or(-1, |v| v.0 as i64)
}
fn code(k: Option<u64>) -> Option<String> {
    k.map(|b| format!("{b:016x}"))
}
impl Register {
    fn advance(
        &mut self,
        m: &Model,
        arm: Arm,
        oracle: Option<&Timing>,
        t: usize,
        n: &[i32],
        scores: &mut [i32],
    ) {
        let x = observe(n);
        if t > 0 {
            self.keys.push(self.pending.take());
        }
        // This frozen original model uses all earlier token entries without eviction on these prompts.
        assert_eq!(self.keys.len(), scores.len());
        let capture = m.capture.fires(&x);
        let protect = m.protect.fires(&x);
        let wants = oracle.map_or(capture && (!protect || arm == Arm::Unprotected), |o| {
            o.ends.iter().any(|e| *e + 1 == t)
        });
        let mut taken = -1;
        if wants && t > 0 && !matches!(arm, Arm::Stock | Arm::Instant) {
            let obs = if arm == Arm::Wrong {
                (t, x)
            } else {
                (t - 1, self.prev.expect("previous native state"))
            };
            taken = obs.0 as i64;
            self.actor = Some(obs);
        }
        let live = if arm == Arm::Instant {
            Some((t, x))
        } else {
            self.actor
        };
        let emit = if arm == Arm::OracleAll {
            oracle.unwrap().values.contains(&(t + 1))
        } else {
            m.emit.fires(&x)
        };
        let basis = if arm == Arm::Exchanged {
            &m.exchanged
        } else {
            &m.basis
        };
        if emit && arm != Arm::Stock {
            self.pending = live.map(|(at, obs)| (at, basis.code(&obs, false)));
        }
        self.q = live.map(|(_, obs)| basis.code(&obs, true));
        if let Some(q) = self.q {
            for (s, k) in scores.iter_mut().zip(&self.keys) {
                if let Some((_, w)) = k {
                    let agreement = 64 - 2 * (q ^ w).count_ones() as i32;
                    *s = s.saturating_add(m.gain * agreement);
                }
            }
        }
        self.events.push([
            t as i64,
            i64::from(capture),
            i64::from(protect),
            taken,
            live.map_or(-1, |o| o.0 as i64),
            i64::from(self.pending.is_some()),
        ]);
        self.prev = Some(x);
    }
}
#[derive(Serialize)]
pub struct Trace {
    pub events: Vec<[i64; 6]>,
    pub memory: Vec<[i64; 7]>,
    pub write_codes: Vec<Option<String>>,
    pub query_code: Option<String>,
    pub gain: i32,
    pub generated: Vec<u16>,
    pub stop: &'static str,
    pub copy_gate: i32,
    pub cursor: Vec<(usize, i32)>,
    pub sparse: Vec<(usize, i32)>,
}
pub fn infer(
    p: &ButterflyV4Prepared,
    m: &Model,
    ids: &[u16],
    arm: Arm,
    timing: Option<&Timing>,
    eos: u16,
    bos: u16,
) -> Res<Trace> {
    if ids.is_empty() || arm.oracle() != timing.is_some() {
        return Err("invalid inference arguments".into());
    }
    let mut s = p.new_session();
    let mut reg = Register::default();
    let step = |token, s: &mut ButterflyV4FastSession, reg: &mut Register| {
        readout::step(p, token, s, |t, n, z| reg.advance(m, arm, timing, t, n, z))
    };
    let mut next = 0;
    let mut saved = None;
    for &id in ids {
        let (out, z) = step(id, &mut s, &mut reg)?;
        next = out;
        saved = Some(z);
    }
    let raw = saved.unwrap();
    let c = s.kv_last.as_ref().ok_or("missing answer read")?;
    let sparse: Vec<_> = c.picked.iter().copied().zip(c.p.iter().copied()).collect();
    let effective = if !c.cursor.is_empty() {
        &c.cursor
    } else {
        &sparse
    };
    let mem = &s.kv_mem;
    let memory = (mem.start..mem.keys.len())
        .map(|e| {
            let j = e - mem.start;
            let mass = |v: &[(usize, i32)]| {
                v.iter()
                    .filter(|(a, _)| *a == e)
                    .map(|(_, w)| i64::from(*w))
                    .sum()
            };
            [
                mem.entry_step[e] as i64,
                i64::from(mem.tokens[e]),
                i64::from(raw.original[j]),
                i64::from(raw.effective[j]),
                mass(&sparse),
                mass(effective),
                origin(reg.keys[j]),
            ]
        })
        .collect();
    let mut tr = Trace {
        memory,
        write_codes: reg.keys.iter().map(|v| code(v.map(|a| a.1))).collect(),
        query_code: code(reg.q),
        gain: m.gain,
        events: std::mem::take(&mut reg.events),
        copy_gate: c.g,
        cursor: c.cursor.clone(),
        sparse,
        generated: Vec::new(),
        stop: "cap",
    };
    for i in 0..8 {
        tr.generated.push(next);
        if next == eos {
            tr.stop = "eos";
            break;
        }
        if next == bos {
            tr.stop = "bos";
            break;
        }
        if i + 1 < 8 {
            next = step(next, &mut s, &mut reg)?.0;
        }
    }
    Ok(tr)
}
