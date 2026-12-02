mod fixture;
mod replay;
mod stage;

use sha2::{Digest, Sha256};
use std::{
    env, fs,
    io::{BufReader, BufWriter, Read, Write},
    path::Path,
};
use uor_r4_integer::{
    discrete_d11::{pack_role_action, IntegerDiscreteModel, RoleActionBinding},
    role_action::{
        instruction::learned::{Learned, Point, HEADS, MAX_PROTOTYPES},
        Turn,
    },
};
use uor_r4_tokenizer::{dialogue::DialogueProtocol, ByteBpeTokenizer};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
const FULL: usize = 8;
const SEED: u64 = 4278;
const TRAIN_SCHEMA: u32 = 1;

struct Source {
    bytes: Vec<u8>,
    model: IntegerDiscreteModel,
    codec: ByteBpeTokenizer,
    roots: Vec<u32>,
    eos: u32,
    period: u32,
    other_sentence_ends: [u32; 2],
    tokenizer_sha256: String,
}

impl Source {
    fn read(path: &Path, codec: &Path) -> Result<Self> {
        let bytes = fs::read(path)?;
        let codec_bytes = fs::read(codec)?;
        let model = IntegerDiscreteModel::from_bytes(&bytes)?;
        let tokenizer_sha256 = sha(&codec_bytes);
        let codec = ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes)
            .ok_or("invalid signed BPE codec")?;
        if model.tokenizer_sha256() != Some(&tokenizer_sha256) {
            return Err("the artifact does not bind the original codec".into());
        }
        let punctuation = |text| {
            let ids = codec.encode(text);
            match ids.as_slice() {
                [id] => Ok(*id),
                _ => Err("punctuation does not have an exact single token"),
            }
        };
        let period = punctuation(".")?;
        let other_sentence_ends = [punctuation("?")?, punctuation("!")?];
        let roots = model.packed_codebook_roots();
        let eos = DialogueProtocol::literal_roles_v2(&codec)?.eos_id;
        Ok(Self {
            bytes,
            model,
            codec,
            roots,
            eos,
            period,
            other_sentence_ends,
            tokenizer_sha256,
        })
    }

    fn turn<'a>(&self, prompt: &'a [u32], start: usize, end: usize) -> Turn<'a> {
        Turn {
            prompt,
            user_content: start..end,
            period: self.period,
            other_sentence_ends: self.other_sentence_ends,
            eos: self.eos,
        }
    }

    fn parent(&self) -> Result<&[u8]> {
        let header_length = u64::from_le_bytes(
            self.bytes
                .get(8..16)
                .ok_or("missing envelope bytes")?
                .try_into()?,
        );
        let header_end = 16usize
            .checked_add(usize::try_from(header_length)?)
            .ok_or("header offset overflow")?;
        let header: serde_json::Value = serde_json::from_slice(
            self.bytes
                .get(16..header_end)
                .ok_or("missing header bytes")?,
        )?;
        let reader_bytes = usize::try_from(
            header["reader_bytes"]
                .as_u64()
                .ok_or("missing reader length")?,
        )?;
        self.bytes
            .get(
                header_end
                    .checked_add(reader_bytes)
                    .ok_or("parent offset overflow")?..,
            )
            .ok_or("truncated parent".into())
    }
}

fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

fn write_word(out: &mut impl Write, value: u32) -> Result<()> {
    out.write_all(&value.to_le_bytes())?;
    Ok(())
}

fn read_word(input: &mut impl Read) -> Result<u32> {
    let mut bytes = [0; 4];
    input.read_exact(&mut bytes)?;
    Ok(u32::from_le_bytes(bytes))
}

fn write_point(output: &mut impl Write, point: &Point) -> Result<()> {
    for coordinate in point.iter().flatten() {
        output.write_all(&coordinate.to_le_bytes())?;
    }
    Ok(())
}

fn read_point(input: &mut impl Read) -> Result<Point> {
    let mut point = [[0; 32]; 3];
    for coordinate in point.iter_mut().flatten() {
        let mut bytes = [0; 2];
        input.read_exact(&mut bytes)?;
        *coordinate = i16::from_le_bytes(bytes);
    }
    Ok(point)
}

fn new_output(path: &Path) -> Result<BufWriter<fs::File>> {
    Ok(BufWriter::new(fs::File::create_new(path)?))
}

#[derive(Clone, Copy)]
struct Observation {
    head: usize,
    family: usize,
    point: Point,
}

fn observations(path: &Path) -> Result<Vec<Observation>> {
    let mut input = BufReader::new(fs::File::open(path)?);
    if read_word(&mut input)? != TRAIN_SCHEMA {
        return Err("unexpected observation schema".into());
    }
    let count = read_word(&mut input)? as usize;
    if count == 0 || count > 4096 {
        return Err("invalid training observation count".into());
    }
    let mut output = Vec::with_capacity(count);
    for _ in 0..count {
        let family = read_word(&mut input)? as usize;
        let head = read_word(&mut input)? as usize;
        if family >= FULL || head >= HEADS {
            return Err("observation outside fold or head range".into());
        }
        output.push(Observation {
            head,
            family,
            point: read_point(&mut input)?,
        });
    }
    if input.read(&mut [0])? != 0 {
        return Err("trailing observation bytes".into());
    }
    Ok(output)
}

fn from_gpu(path: &Path, points: &[Observation]) -> Result<Vec<Learned>> {
    let mut input = BufReader::new(fs::File::open(path)?);
    if read_word(&mut input)? != TRAIN_SCHEMA {
        return Err("unexpected device fit format".into());
    }
    let mut fits = Vec::new();
    for fold in 0..=FULL {
        let mut banks = std::array::from_fn(|_| Vec::new());
        for (head, bank) in banks.iter_mut().enumerate() {
            let n = read_word(&mut input)? as usize;
            if !(1..=MAX_PROTOTYPES).contains(&n) {
                return Err(format!("fold {fold} head {head} has {n} observed prototypes").into());
            }
            for _ in 0..n {
                let index = read_word(&mut input)? as usize;
                let origin = points
                    .get(index)
                    .ok_or("invalid device prototype ordinal")?;
                let device_point = read_point(&mut input)?;
                if origin.family == fold || origin.head != head || origin.point != device_point {
                    return Err(format!(
                        "fold {fold} head {head} violates selected integer provenance"
                    )
                    .into());
                }
                bank.push(device_point);
            }
        }
        fits.push(Learned::new(banks)?);
    }
    if input.read(&mut [0])? != 0 {
        return Err("trailing device fit bytes".into());
    }
    Ok(fits)
}

fn verify_base(input: &Source, common: &Source, parent_sha256: &str, fold: usize) -> Result<()> {
    let reader = input
        .model
        .role_action()
        .ok_or("matched fold missing role reader")?;
    let reference = common
        .model
        .role_action()
        .ok_or("full matched base missing reader")?;
    if reader.rows().len() != 376
        || !reader.to_bytes().starts_with(b"UORACT04")
        || reader.signatures() != reference.signatures()
        || reader.rows() != reference.rows()
        || input.roots != common.roots
        || sha(input.parent()?) != parent_sha256
    {
        return Err(
            format!("fold {fold} differs from the frozen 376-row writer and parent").into(),
        );
    }
    Ok(())
}

fn audit_bases(args: &[String]) -> Result<()> {
    let [root, tokenizer, output] = args else {
        return Err("audit-bases requires MATCHED_BASES CODEC OUTPUT".into());
    };
    let root = Path::new(root);
    let fold_path = |fold| root.join(format!("fold-{fold}/ordered-all.d11"));
    let source = Source::read(&fold_path(FULL), Path::new(tokenizer))?;
    let parent_sha256 = sha(source.parent()?);
    let mut report = new_output(Path::new(output))?;
    for fold in 0..=FULL {
        let input = Source::read(&fold_path(fold), Path::new(tokenizer))?;
        verify_base(&input, &source, &parent_sha256, fold)?;
        let reader_sha256 = input
            .model
            .role_action_sha256()
            .ok_or("matched reader has no identity")?;
        let authority: serde_json::Value =
            serde_json::from_slice(&fs::read(fold_path(fold).with_file_name("manifest.json"))?)?;
        let file_sha256 = sha(&input.bytes);
        if authority["artifact_sha256"].as_str() != Some(&file_sha256)
            || authority["reader_sha256"].as_str() != Some(reader_sha256)
            || authority["preserved_writer_rows"].as_u64() != Some(376)
        {
            return Err(format!("fold {fold} differs from its exact signed authority").into());
        }
        serde_json::to_writer(
            &mut report,
            &serde_json::json!({
                "fold":fold,"artifact_sha256":file_sha256,"reader_sha256":reader_sha256,
                "parent_sha256":parent_sha256,"writer_rows":376,"same_codebook":true
            }),
        )?;
        report.write_all(b"\n")?;
    }
    Ok(())
}

fn pack(args: &[String]) -> Result<()> {
    let [base, tokenizer, train, points, device_fit, fit_config, output] = args else {
        return Err(
            "pack requires MATCHED_BASES CODEC TEACHER POINTS DEVICE_FIT FIT_CONFIG OUTPUT".into(),
        );
    };
    let base = Path::new(base);
    let fold_path = |fold| base.join(format!("fold-{fold}/ordered-all.d11"));
    let source = Source::read(&fold_path(FULL), Path::new(tokenizer))?;
    let parent_sha256 = sha(source.parent()?);
    let train_sha256 = sha(&fs::read(train)?);
    let config_sha256 = sha(&fs::read(fit_config)?);
    let points = observations(Path::new(points))?;
    let fit = from_gpu(Path::new(device_fit), &points)?;
    let root = Path::new(output);
    fs::create_dir(root)?;
    let mut manifest = new_output(&root.join("manifest.jsonl"))?;
    for (fold, learned) in fit.into_iter().enumerate() {
        let input = Source::read(&fold_path(fold), Path::new(tokenizer))?;
        let source_reader = input
            .model
            .role_action()
            .ok_or("matched fold missing role reader")?;
        let original = source_reader.to_bytes();
        let parent = input.parent()?;
        verify_base(&input, &source, &parent_sha256, fold)?;
        let reader = source_reader
            .clone()
            .with_bound_instruction(learned.clone())?
            .to_bytes();
        if !reader.starts_with(b"UORACT05")
            || reader.get(12..12 + original.len()) != Some(original.as_slice())
        {
            return Err("learned carrier changed original model bytes".into());
        }
        let binding = RoleActionBinding {
            train_sha256: train_sha256.clone(),
            fit_config_sha256: config_sha256.clone(),
            seed: SEED,
        };
        let artifact = pack_role_action(parent, &reader, &binding)?;
        let loaded = IntegerDiscreteModel::from_bytes(&artifact)?;
        let checked = loaded
            .role_action()
            .ok_or("round-trip role reader missing")?;
        if checked.to_bytes() != reader
            || checked.bound_instruction() != Some(&learned)
            || loaded.tokenizer_sha256() != Some(&source.tokenizer_sha256)
        {
            return Err(format!("fold {fold} changed integer state on export").into());
        }
        let destination = root.join(format!("fold-{fold}"));
        fs::create_dir(&destination)?;
        new_output(&destination.join("ordered-all.d11"))?.write_all(&artifact)?;
        new_output(&destination.join("ordered-all.reader"))?.write_all(&reader)?;
        serde_json::to_writer(
            &mut manifest,
            &serde_json::json!({
                "fold": fold, "excluded_families": if fold == FULL { vec![] } else { vec![fold] },
                "bytes":artifact.len(), "sha256":sha(&artifact), "reader_sha256":sha(&reader),
                "nested_reader_sha256":sha(&original), "codec_sha256":source.tokenizer_sha256,
                "matched_base_sha256":sha(&input.bytes), "parent_sha256":parent_sha256,
                "teacher_sha256":train_sha256, "config_sha256":config_sha256
            }),
        )?;
        manifest.write_all(b"\n")?;
    }
    Ok(())
}

fn run() -> Result<()> {
    let mut args = env::args().skip(1);
    let command = args.next().ok_or("stage, pack or replay required")?;
    let all = args.collect::<Vec<_>>();
    match command.as_str() {
        "stage" => stage::run(&all),
        "audit-bases" => audit_bases(&all),
        "fixture" => fixture::prepare(&all),
        "fixture-check" => fixture::check(&all),
        "pack" => pack(&all),
        "replay" => replay::run(&all, false),
        "inspect-frozen-candidates" => replay::run(&all, true),
        _ => Err("stage, pack or replay required".into()),
    }
}

fn main() {
    if let Err(error) = run() {
        eprintln!("bound-instruction-fit: {error}");
        std::process::exit(1);
    }
}
