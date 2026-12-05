//! Generator A (written by this unit) and the panel-B line parser.
use crate::model::*;
use serde::Deserialize;

#[derive(Clone, Debug)]
pub struct Fact {
    pub name: u16,
    pub home: bool,
    pub value: u16, // full id
}

#[derive(Clone, Debug)]
pub struct Election {
    pub tokens: Vec<u16>,
    pub clauses: Vec<Option<Fact>>,
    pub asked_name: u16,
    pub asked_home: bool,
    pub gold_clause: Option<usize>,
    pub answer: Option<u16>,
    pub kind: u8, // 0 real, 1 nosrc a, 2 nosrc b
    pub order: u8,
    pub family: String,
}

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = splitmix(self.0);
        self.0
    }
    pub fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum Split {
    Train,
    Heldout,
}

fn ranges(s: Split) -> ((u16, u16), (u16, u16), (u16, u16)) {
    match s {
        Split::Train => ((0, 1536), (0, 192), (0, 192)),
        Split::Heldout => ((1536, 2048), (192, 256), (192, 256)),
    }
}

fn pick(r: &mut Rng, lo: u16, hi: u16) -> u16 {
    lo + r.below((hi - lo) as usize) as u16
}

fn nonempty_subset(r: &mut Rng, ids: &[u16]) -> Vec<u16> {
    loop {
        let m = r.below(1 << ids.len());
        if m != 0 {
            return ids.iter().enumerate().filter(|(i, _)| m >> i & 1 == 1).map(|(_, &t)| t).collect();
        }
    }
}

fn shuffle<T>(r: &mut Rng, v: &mut Vec<T>) {
    for i in (1..v.len()).rev() {
        let j = r.below(i + 1);
        v.swap(i, j);
    }
}

fn with_filler(r: &mut Rng, mut toks: Vec<u16>) -> Vec<u16> {
    if r.below(3) == 0 {
        let f = FILL0 + r.below((NF as u16 - FILL0) as usize) as u16;
        let pos = r.below(toks.len() + 1);
        toks.insert(pos, f);
    }
    toks
}

fn write_clause(r: &mut Rng, f: &Fact) -> Vec<u16> {
    let cues = if f.home { nonempty_subset(r, &[LIVES, IN]) } else { nonempty_subset(r, &[WORKS, AS]) };
    let mut t = vec![NAME_BASE + f.name, f.value];
    t.extend(cues);
    shuffle(r, &mut t);
    with_filler(r, t)
}

fn question(r: &mut Rng, name: u16, home: bool) -> Vec<u16> {
    let mut t = if home { nonempty_subset(r, &[WHERE, LIVE]) } else { nonempty_subset(r, &[WHAT, DO, WORK]) };
    if r.below(2) == 0 {
        t.push(DOES);
    }
    t.push(NAME_BASE + name);
    shuffle(r, &mut t);
    let mut t = with_filler(r, t);
    t.push(QMARK);
    t
}

/// kind 0 real, 1 nosrc a (name never written), 2 nosrc b (other role only).
pub fn gen_a(r: &mut Rng, sp: Split, kind: u8, order: u8) -> Election {
    let ((nlo, nhi), (jlo, jhi), (hlo, hhi)) = ranges(sp);
    let e = 3 + r.below(3);
    let mut names: Vec<u16> = Vec::new();
    while names.len() < e + 1 {
        let n = pick(r, nlo, nhi);
        if !names.contains(&n) {
            names.push(n);
        }
    }
    let asked = names[0];
    let unwritten = names[e];
    let asked_home = r.below(2) == 0;
    let mut facts: Vec<Fact> = Vec::new();
    // asked entity
    let mut asked_facts = Vec::new();
    for home in [false, true] {
        if kind == 2 && home == asked_home {
            continue; // the asked role is not written
        }
        let v = if home { HOME_BASE + pick(r, hlo, hhi) } else { JOB_BASE + pick(r, jlo, jhi) };
        asked_facts.push(Fact { name: asked, home, value: v });
    }
    let others: Vec<u16> = if kind == 1 { names[1..e].to_vec() } else { names[1..e].to_vec() };
    let mut body: Vec<Fact> = Vec::new();
    for &n in &others {
        for home in [false, true] {
            let v = if home { HOME_BASE + pick(r, hlo, hhi) } else { JOB_BASE + pick(r, jlo, jhi) };
            body.push(Fact { name: n, home, value: v });
        }
    }
    if kind == 1 {
        // the asked name is the unwritten one
    } else {
        body.extend(asked_facts.clone());
    }
    shuffle(r, &mut body);
    if kind == 0 {
        // enforce fact order of the asked entity
        let i_asked = body.iter().position(|f| f.name == asked && f.home == asked_home).unwrap();
        let i_other = body.iter().position(|f| f.name == asked && f.home != asked_home).unwrap();
        let precedes = i_asked < i_other;
        if precedes != (order == 0) {
            body.swap(i_asked, i_other);
        }
    }
    facts.extend(body);
    let ask_name = if kind == 1 { unwritten } else { asked };
    // assemble clauses with filler-only clauses inserted
    let mut tokens: Vec<u16> = Vec::new();
    let mut clauses: Vec<Option<Fact>> = Vec::new();
    let mut fill_left = r.below(3);
    let mut gold_clause = None;
    for f in &facts {
        while fill_left > 0 && r.below(2) == 0 {
            tokens.push(FILL0 + r.below((NF as u16 - FILL0) as usize) as u16);
            tokens.push(DOT);
            clauses.push(None);
            fill_left -= 1;
        }
        if kind == 0 && f.name == asked && f.home == asked_home {
            gold_clause = Some(clauses.len());
        }
        tokens.extend(write_clause(r, f));
        tokens.push(DOT);
        clauses.push(Some(f.clone()));
    }
    tokens.extend(question(r, ask_name, asked_home));
    let answer = gold_clause.map(|g| clauses[g].as_ref().unwrap().value);
    Election {
        tokens,
        clauses,
        asked_name: ask_name,
        asked_home,
        gold_clause,
        answer,
        kind,
        order: if kind == 0 { order } else { 0 },
        family: "A".into(),
    }
}

#[derive(Deserialize)]
struct PClause {
    name: u16,
    role: String,
    value: u16,
}
#[derive(Deserialize)]
struct PLine {
    family: String,
    kind: String,
    order: u8,
    tokens: Vec<u16>,
    clauses: Vec<Option<PClause>>,
    asked_name: u16,
    asked_role: String,
    gold_clause: Option<usize>,
    answer: Option<u16>,
}

pub fn from_panel_line(l: &str) -> Election {
    let p: PLine = serde_json::from_str(l).expect("panel line");
    Election {
        tokens: p.tokens,
        clauses: p
            .clauses
            .into_iter()
            .map(|c| c.map(|c| { let home = c.role == "home"; Fact { name: c.name, home, value: c.value + if home { HOME_BASE } else { JOB_BASE } } }))
            .collect(),
        asked_name: p.asked_name,
        asked_home: p.asked_role == "home",
        gold_clause: p.gold_clause,
        answer: p.answer.map(|v| v + if p.asked_role == "home" { HOME_BASE } else { JOB_BASE }),
        kind: match p.kind.as_str() {
            "real" => 0,
            "nosrc_a" => 1,
            _ => 2,
        },
        order: p.order,
        family: p.family,
    }
}
