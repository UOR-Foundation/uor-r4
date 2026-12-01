mod search;

use search::{lexical_delta, permits_next, reachable_ids, scalar_winner, score, Candidate, Roots};
use serde::Deserialize;
use serde_json::json;
use std::{array, cmp::Reverse, collections::BTreeMap, env, error::Error, fs, io, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

const ARMS: [&str; 4] = [
    "441600-exposed",
    "441600-masked",
    "441601-exposed",
    "441601-masked",
];
const VOCAB: usize = 4096;
const WRITER_OFFSET: usize = 65616;
include!("../../../codex-4419/transport-bound/bfs.rs");

#[derive(Deserialize)]
struct PriorRow {
    id: String,
    offset: usize,
    prefix_sha256: String,
    fit_step: usize,
    prefix_len: usize,
    prior_ties: usize,
    prior_winner_mass_q48: i64,
    target: usize,
    prior_winner: usize,
    split: String,
}

struct Truth {
    article: usize,
    support: bool,
    variant: String,
    targets: Vec<u32>,
}

#[derive(Default)]
struct Frontier {
    first_canonical_block: Option<usize>,
    first_alternate: Option<usize>,
    first_visible_block: Option<usize>,
    past_canonical_block: bool,
}

impl Frontier {
    fn update(&mut self, offset: usize, canonical: bool, alternate: bool) {
        if !canonical {
            self.first_canonical_block.get_or_insert(offset);
        }
        if !canonical && !alternate {
            self.first_visible_block.get_or_insert(offset);
        }
        if alternate && !self.past_canonical_block {
            self.first_alternate.get_or_insert(offset);
        }
        self.past_canonical_block |= !canonical;
    }
}

fn number<T: std::str::FromStr>(text: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    text.parse().unwrap()
}

fn lines(path: &Path) -> Result<String, io::Error> {
    fs::read_to_string(path)
}

fn writer(path: &Path, arm: &str) -> Result<[i16; 256], io::Error> {
    let bundle = fs::read(path.join(format!("{arm}.uorpw")))?;
    assert_eq!(bundle.len(), 66160);
    assert_eq!(&bundle[..8], b"UORPW001");
    assert_eq!(bundle[72], u8::from(arm.ends_with("-exposed")));
    Ok(array::from_fn(|slot| {
        let start = WRITER_OFFSET + 2 * slot;
        i16::from_le_bytes(bundle[start..start + 2].try_into().unwrap())
    }))
}

fn validate_record(
    fields: &[&str],
    carry: u16,
    candidates: &[Candidate],
    cells: &[[[i64; 16]; 16]; 4],
    bfs: &[u8; 256],
) -> usize {
    let id: usize = number(fields[0]);
    let entry = candidates[id - 1];
    assert_eq!(entry.id, id);
    assert_eq!(entry.prior, number::<i64>(fields[1]));
    assert_eq!(score(entry, carry, cells).0, number::<i64>(fields[2]));
    let addresses: Vec<usize> = fields[3].split(',').map(number).collect();
    let derived: [usize; 4] = array::from_fn(|bank| {
        let row = usize::from((carry >> (4 * bank)) & 15);
        bank * 64 + usize::from(bfs[16 * row + usize::from(entry.roots[bank])])
    });
    assert_eq!(addresses, derived);
    id
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = env::args_os().skip(1).collect();
    if args.len() != 5 {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "usage: p4-visible-ceiling PRIORS FIT ARCHIVED_4419_PROJECTIONS TOKENIZER PHYSICAL_BFS",
        )
        .into());
    }
    let prior_dir = Path::new(&args[0]);
    let fit = Path::new(&args[1]);
    let archive = Path::new(&args[2]);
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(&args[3])?)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "cannot decode tokenizer"))?;
    let bfs: [u8; 256] = fs::read(&args[4])?
        .try_into()
        .expect("256 physical BFS bytes");
    assert_eq!(bfs, BFS);
    assert_eq!(tokenizer.vocab_size(), VOCAB);
    let pieces: Vec<_> = (0..VOCAB)
        .map(|id| tokenizer.decode_bytes(&[id as u32]))
        .collect();
    assert!(pieces[2..].iter().all(|piece| !piece.is_empty()));

    let mut truth = BTreeMap::new();
    let truth_text = lines(&archive.join("truth.tsv"))?;
    for line in truth_text.lines() {
        let f: Vec<_> = line.split('\t').collect();
        assert_eq!(f.len(), 5);
        let targets: Vec<u32> = f[4].split(',').map(number).collect();
        assert_eq!(targets.last(), Some(&1));
        assert!(targets[..targets.len() - 1]
            .iter()
            .all(|&id| (2..VOCAB as u32).contains(&id)));
        assert!(truth
            .insert(
                f[0],
                Truth {
                    article: number(f[1]),
                    support: number(f[2]),
                    variant: f[3].to_owned(),
                    targets
                }
            )
            .is_none());
    }
    assert_eq!(truth.len(), 8);
    let row_count = truth.values().map(|turn| turn.targets.len()).sum::<usize>();
    assert_eq!(row_count, 141);

    let rows: Vec<PriorRow> = lines(&prior_dir.join("rows.jsonl"))?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?;
    let mass_bytes = fs::read(prior_dir.join("prior-q48-le.bin"))?;
    let roots = fs::read(prior_dir.join("roots.bin"))?;
    assert_eq!(roots.len(), 4 * VOCAB);
    assert!(roots.iter().all(|&root| root < 16));
    let roots: Vec<Roots> = roots
        .chunks_exact(4)
        .map(|bytes| bytes.try_into().unwrap())
        .collect();
    let masses: Vec<_> = mass_bytes
        .chunks_exact(8)
        .map(|bytes| i64::from_le_bytes(bytes.try_into().unwrap()))
        .collect();
    assert_eq!(rows.len(), row_count);
    assert_eq!(mass_bytes.len(), 8 * row_count * (VOCAB - 1));
    assert!(masses.iter().all(|&mass| (0..=1 << 48).contains(&mass)));

    for arm in ARMS {
        let writer = writer(fit, arm)?;
        let cells = lexical_delta(&writer, &bfs);
        let observations = lines(&archive.join(format!("{arm}.tsv")))?;
        let mut offsets = BTreeMap::new();
        let mut teacher = BTreeMap::new();
        for line in observations.lines() {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 19);
            let offset = offsets.entry(f[0]).or_insert(0);
            assert!(teacher.insert((f[0], *offset), f).is_none());
            *offset += 1;
        }
        assert_eq!(teacher.len(), row_count);
        let mut frontier = BTreeMap::<&str, Frontier>::new();
        let mut prior_offsets = BTreeMap::<&str, usize>::new();
        let mut scalar_checks = 0;
        for (row, priors) in rows.iter().zip(masses.chunks_exact(VOCAB - 1)) {
            let id = row.id.as_str();
            let next_offset = prior_offsets.entry(id).or_default();
            assert_eq!(row.offset, *next_offset);
            *next_offset += 1;
            assert_eq!(row.split, "fit");
            assert_eq!(row.prefix_sha256.len(), 64);
            assert!(row
                .prefix_sha256
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit()));
            let f = teacher
                .remove(&(id, row.offset))
                .expect("opened teacher prefix");
            let turn = &truth[id];
            assert_eq!(row.fit_step, number::<usize>(f[1]));
            assert_eq!(row.prefix_len, number::<usize>(f[2]));
            assert_eq!(row.target, turn.targets[row.offset] as usize);
            let remaining = if row.target == 1 {
                Vec::new()
            } else {
                tokenizer.decode_bytes(&turn.targets[row.offset..turn.targets.len() - 1])
            };
            let candidates: Vec<_> = (1..VOCAB)
                .map(|id| Candidate {
                    id,
                    prior: priors[id - 1],
                    roots: roots[id],
                    compatible: permits_next(id, &pieces[id], &remaining),
                })
                .collect();
            assert!(candidates[row.target - 1].compatible);
            let prior_winner = candidates
                .iter()
                .map(|c| (c.prior, Reverse(c.id)))
                .max()
                .unwrap()
                .1
                 .0;
            assert_eq!(prior_winner, row.prior_winner);
            assert_eq!(prior_winner, number::<usize>(f[18]));
            let gold_prior = (priors[row.target - 1], Reverse(row.target));
            let prior_rank = candidates
                .iter()
                .filter(|c| (c.prior, Reverse(c.id)) > gold_prior)
                .count();
            assert_eq!(prior_rank + 1, number::<usize>(f[17]));
            let top_prior = priors[prior_winner - 1];
            assert_eq!(top_prior, row.prior_winner_mass_q48);
            assert_eq!(
                priors.iter().filter(|&&mass| mass == top_prior).count(),
                row.prior_ties
            );
            let carry = number(f[3]);
            assert_eq!(
                validate_record(&f[4..8], carry, &candidates, &cells, &bfs),
                row.target
            );
            let rival_id = validate_record(&f[8..12], carry, &candidates, &cells, &bfs);
            let winner = validate_record(&f[12..16], carry, &candidates, &cells, &bfs);
            assert_eq!(scalar_winner(&candidates, carry, &cells).1, Reverse(winner));
            let gold_rank = score(candidates[row.target - 1], carry, &cells);
            let rival_rank = candidates
                .iter()
                .filter(|c| c.id != row.target)
                .map(|&c| score(c, carry, &cells))
                .max()
                .unwrap();
            assert_eq!(rival_rank.1, Reverse(rival_id));
            let gold_rank_count = candidates
                .iter()
                .filter(|&&c| score(c, carry, &cells) > gold_rank)
                .count();
            assert_eq!(1 + gold_rank_count, number::<usize>(f[16]));
            let witnesses = reachable_ids(&candidates, &cells, carry);
            if turn.article == 2
                && turn.support
                && turn.variant == "constructed_edit"
                && row.offset == 9
            {
                assert_eq!(row.target, 68);
                let direct = search::raw_scalar_reachable(&candidates, &writer, &bfs);
                assert!(direct
                    .into_iter()
                    .zip(&witnesses)
                    .all(|(raw, witness)| raw == witness.is_some()));
                scalar_checks += 1;
            }
            let compatible_ids: Vec<_> = candidates
                .iter()
                .filter(|c| c.compatible)
                .map(|c| c.id)
                .collect();
            let reachable: Vec<_> = candidates
                .iter()
                .zip(&witnesses)
                .filter_map(|(c, &w)| {
                    w.map(|witness| {
                        assert_eq!(scalar_winner(&candidates, witness, &cells).1, Reverse(c.id));
                        (c.id, witness)
                    })
                })
                .collect();
            let canonical = witnesses[row.target - 1].is_some();
            let alternate = reachable.iter().any(|&(id, _)| id != row.target);
            if turn.article == 7 && turn.support && row.offset == 0 && arm.starts_with("441601") {
                let rivals: Vec<_> = compatible_ids
                    .iter()
                    .map(|&id| {
                        let (rival, raw_gap, adjusted_gap) = search::strongest_uniform_rival(
                            candidates[id - 1],
                            &candidates,
                            &cells,
                        );
                        let scalar = (0..=u16::MAX)
                            .map(|carry| {
                                score(candidates[rival - 1], carry, &cells).0
                                    - score(candidates[id - 1], carry, &cells).0
                            })
                            .min()
                            .unwrap();
                        assert_eq!(raw_gap, scalar);
                        json!({"compatible_id": id, "piece": String::from_utf8_lossy(&pieces[id]),
                        "rival_id": rival, "rival_piece": String::from_utf8_lossy(&pieces[rival]),
                        "minimum_rival_minus_compatible_q48": raw_gap,
                        "minimum_tie_adjusted_rival_minus_compatible_q48": adjusted_gap,
                        "uniform_blocker": adjusted_gap >= 0})
                    })
                    .collect();
                println!(
                    "{}",
                    json!({"kind": "article_7_uniform_rivals", "arm": arm,
                    "variant": turn.variant, "reference_first_piece": String::from_utf8_lossy(&pieces[row.target]),
                    "reference_start": String::from_utf8_lossy(&remaining).chars().take(24).collect::<String>(),
                    "rivals": rivals})
                );
            }
            frontier
                .entry(id)
                .or_default()
                .update(row.offset, canonical, alternate);
            println!(
                "{}",
                json!({
                    "kind": "prefix", "arm": arm, "article": turn.article, "supported": turn.support,
                    "variant": turn.variant, "id": id, "offset": row.offset, "prefix_sha256": row.prefix_sha256,
                    "target": row.target, "compatible_ids": compatible_ids, "reachable_id_witnesses": reachable,
                    "canonical_reachable": canonical, "alternate_reachable": alternate,
                    "canonical_terminal": remaining.is_empty(), "archived_carry": carry, "archived_winner": winner
                })
            );
        }
        assert!(teacher.is_empty());
        assert_eq!(scalar_checks, 1);
        for (id, item) in frontier {
            let turn = &truth[id];
            assert_eq!(prior_offsets[id], turn.targets.len());
            println!(
                "{}",
                json!({
                    "kind": "turn", "arm": arm, "article": turn.article, "supported": turn.support,
                    "variant": turn.variant, "id": id,
                    "first_canonical_block": item.first_canonical_block,
                    "first_reachable_alternate_before_or_at_block": item.first_alternate,
                    "first_canonical_prefix_with_no_compatible_winner": item.first_visible_block,
                    "exact_tape_relaxed_feasible": item.first_canonical_block.is_none(),
                    "exact_text_relaxed_upper": item.first_canonical_block.is_none() || item.first_alternate.is_some()
                })
            );
        }
    }
    Ok(())
}
