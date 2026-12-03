mod learn;
mod panel;
mod readout;
mod run;

use learn::{EpisodeModel, Model};
use panel::Row;
use run::{Arm, Timing, Trace};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs,
    io::{BufWriter, Write},
    path::Path,
};
use uor_r4_native_vector::butterfly_rotor_v4::{ButterflyV4Model, ButterflyV4Prepared};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};
type Res<T> = Result<T, Box<dyn std::error::Error>>;
const ORIGINAL: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
const TOK: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
fn hash(x: &[u8]) -> String {
    format!("{:x}", Sha256::digest(x))
}
fn pinned(path: &str, want: &str) -> Res<Vec<u8>> {
    let x = fs::read(path)?;
    if hash(&x) != want {
        return Err("input hash mismatch".into());
    }
    Ok(x)
}
fn write_new(path: &Path, b: &[u8]) -> Res<()> {
    fs::File::create_new(path)?.write_all(b)?;
    Ok(())
}
struct Engine {
    p: ButterflyV4Prepared,
    tok: ByteBpeTokenizer,
    eos: u16,
    bos: u16,
}
impl Engine {
    fn infer(&self, row: &Row, arm: Arm, m: &Model, joint: Option<&EpisodeModel>) -> Res<Trace> {
        let timing = arm.oracle().then(|| Timing {
            ends: row.actor_end,
            values: row.values,
        });
        run::infer(
            &self.p,
            m,
            joint,
            &row.ids,
            arm,
            timing.as_ref(),
            self.eos,
            self.bos,
        )
    }
    fn counts(row: &Row, tr: &Trace) -> Res<(bool, bool)> {
        let targets = row
            .values
            .map(|v| tr.memory.iter().find(|e| e[0] == v as i64));
        let a = targets[row.target].ok_or("missing target")?;
        let b = targets[1 - row.target].ok_or("missing partner")?;
        Ok((
            a[3] > b[3],
            tr.memory.iter().all(|e| e[0] == a[0] || e[3] < a[3]),
        ))
    }
    fn fit(&self, out: &Path) -> Res<()> {
        let train = learn::examples(&self.p, panel::panel(&self.tok, "train")?)?;
        let mut m = learn::fit(&train)?;
        let dev = panel::panel(&self.tok, "dev")?;
        let mut choice = None;
        let mut results = Vec::new();
        for gain in [4096, 16384, 65536] {
            m.gain = gain;
            let mut groups = BTreeMap::new();
            for r in &dev {
                let tr = self.infer(r, Arm::Learned, &m, None)?;
                let (pair, full) = Self::counts(r, &tr)?;
                let g = groups
                    .entry((r.pair, r.template, r.order, r.assignment))
                    .or_insert((0, 0, 0));
                g.0 += 1;
                g.1 += usize::from(pair);
                g.2 += usize::from(full);
            }
            if groups.values().any(|g| g.0 != 2) {
                return Err("incomplete dev crossing".into());
            }
            let pair = groups.values().filter(|g| g.1 == 2).count();
            let full = groups.values().filter(|g| g.2 == 2).count();
            results.push(json!({"gain":gain,"contexts":groups.len(),"reciprocal_pair":pair,"reciprocal_full":full}));
            let key = (full, pair, std::cmp::Reverse(gain));
            if choice.is_none_or(|best| key > best) {
                choice = Some(key)
            }
        }
        m.gain = choice.ok_or("no DEV choice")?.2 .0;
        let bytes = serde_json::to_vec_pretty(&m)?;
        let loaded: Model = serde_json::from_slice(&bytes)?;
        if loaded != m || serde_json::to_vec_pretty(&loaded)? != bytes {
            return Err("serialized operator changed".into());
        }
        // Same serving operator, independent pre/post-serialization sessions and complete receipts.
        for r in &dev[..2] {
            let a = self.infer(r, Arm::Learned, &m, None)?;
            let b = self.infer(r, Arm::Learned, &loaded, None)?;
            if serde_json::to_vec(&a)? != serde_json::to_vec(&b)? {
                return Err("train/serve replay drift".into());
            }
        }
        write_new(&out.join("model.json"), &bytes)?;
        write_new(
            &out.join("selection.json"),
            &serde_json::to_vec_pretty(
                &json!({"sha256":hash(&bytes),"gain":m.gain,"train_rows":train.len(),"dev_rows":dev.len(),"candidates":results}),
            )?,
        )?;
        Ok(())
    }
    fn record(&self, r: &Row, arm: Arm, tr: Trace, split: &str) -> Res<Value> {
        let expected = r.ids[r.values[r.target]];
        let word = &r.words[r.ask ^ r.assignment];
        let regular = tr
            .generated
            .iter()
            .copied()
            .take_while(|&t| t != self.eos && t != self.bos)
            .map(u32::from)
            .collect::<Vec<_>>();
        let text = self.tok.decode(&regular);
        let strict = tr.generated == [expected, self.eos];
        let trimmed = text.trim();
        let formatted =
            tr.stop == "eos" && trimmed.strip_suffix('.').unwrap_or(trimmed).trim_end() == word;
        let mut v = serde_json::to_value(tr)?;
        let extras = json!({"split":split,"arm":arm.name(),"pair":r.pair,"template":r.template,"order":r.order,
          "assignment":r.assignment,"ask":r.ask,"ids":r.ids,"names":r.names,"words":r.words,"ends":r.actor_end,
          "values":r.values,"target":r.target,"expected_id":expected,"expected_word":word,"eos_id":self.eos,"bos_id":self.bos,
          "decoded_text":text,"strict":strict,"formatted":formatted});
        v.as_object_mut()
            .unwrap()
            .extend(extras.as_object().unwrap().clone());
        Ok(v)
    }
    fn grade(&self, m: &Model, joint: &EpisodeModel, split: &str, out: &Path) -> Res<()> {
        let rows = panel::panel(&self.tok, split)?;
        let mut f = BufWriter::new(fs::File::create_new(out)?);
        for r in rows {
            for arm in Arm::ALL {
                let tr = self.infer(
                    &r,
                    arm,
                    m,
                    if arm == Arm::JointEpisode {
                        Some(joint)
                    } else {
                        None
                    },
                )?;
                Self::counts(&r, &tr)?;
                serde_json::to_writer(&mut f, &self.record(&r, arm, tr, split)?)?;
                writeln!(f)?;
            }
        }
        f.flush()?;
        Ok(())
    }
}
fn main() -> Res<()> {
    let args: Vec<_> = std::env::args().collect();
    if args.len() < 5 {
        return Err("usage: ncq-causal-latch fit TOKENIZER ORIGINAL NEW_DIR | grade TOKENIZER ORIGINAL LOCKED_MODEL SHA SPLIT NEW_JSONL | read TOKENIZER ORIGINAL LOCKED_MODEL SHA TEXT".into());
    }
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&pinned(&args[2], TOK)?)
        .ok_or("invalid tokenizer")?;
    let protocol = DialogueProtocol::literal_roles_v2(&tok)?;
    let p = ButterflyV4Prepared::from_model(&ButterflyV4Model::from_bytes(&pinned(
        &args[3], ORIGINAL,
    )?)?)?;
    let e = Engine {
        p,
        tok,
        eos: u16::try_from(protocol.eos_id)?,
        bos: u16::try_from(protocol.bos_id)?,
    };
    match args[1].as_str() {
        "fit-joint" if args.len() == 6 => {
            let existing = fs::read(&args[4])?;
            if hash(&existing) != args[5] {
                return Err("existing frozen basis model hash mismatch".into());
            }
            let _basis: Model = serde_json::from_slice(&existing)?;
            let train = learn::examples(&e.p, panel::panel(&e.tok, "multi_train")?)?;
            assert_eq!(
                train.len(),
                576,
                "registered original 384 + multi-relation 192 rows"
            );
            let joint = EpisodeModel::fit(&train)?;
            let bytes = serde_json::to_vec_pretty(&joint)?;
            let _: EpisodeModel = serde_json::from_slice(&bytes)?;
            let out = Path::new(
                "docs/loop/tasks/end-to-end-integration/ncq-001s/s34/evidence/JOINT-TRAINED.json",
            );
            write_new(out, &bytes)?;
            println!(
                "{}",
                json!({"schema":"s34-multirelation-model/1","train_rows":train.len(),"model_sha":hash(&bytes),"frozen_basis_sha":hash(&existing)})
            );
            Ok(())
        }
        "fit" if args.len() == 5 => {
            let d = Path::new(&args[4]);
            fs::create_dir(d)?;
            e.fit(d)
        }
        "grade" if args.len() == 8 => {
            let m = serde_json::from_slice(&pinned(&args[4], &args[5])?)?;
            let joint_bytes = fs::read(
                "docs/loop/tasks/end-to-end-integration/ncq-001s/s34/evidence/JOINT-TRAINED.json",
            )?;
            let joint: EpisodeModel = serde_json::from_slice(&joint_bytes)?;
            e.grade(&m, &joint, &args[6], Path::new(&args[7]))
        }
        "read" if args.len() == 7 => {
            let m = serde_json::from_slice(&pinned(&args[4], &args[5])?)?;
            let prompt = protocol
                .bind(&e.tok)?
                .encode_single_user_opening(&args[6])
                .ok_or("invalid message")?;
            let ids = prompt
                .tokens()
                .iter()
                .map(|&v| u16::try_from(v))
                .collect::<Result<Vec<_>, _>>()?;
            let tr = run::infer(&e.p, &m, None, &ids, Arm::Learned, None, e.eos, e.bos)?;
            println!("{}", serde_json::to_string(&tr)?);
            Ok(())
        }
        _ => Err("invalid mode or arguments".into()),
    }
}
