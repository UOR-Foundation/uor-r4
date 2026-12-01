// Static arithmetic on sealed scores and carry projections.
mod product;
#[allow(dead_code)]
#[path = "../../ceiling/src/search.rs"]
mod search;

use product::{minimum_winners, Domains, Witness};
use search::{lexical_delta, permits_next, scalar_winner, Candidate, Roots};
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use std::{array, collections::BTreeMap, env, error::Error, fs, path::Path};
use uor_r4_tokenizer::ByteBpeTokenizer;

const ROWS: usize = 141;
const VOCAB: usize = 4096;
const EDITS_PER_BANK: usize = 240;
const SETTINGS: usize = 4 * EDITS_PER_BANK + 1;
const PRIOR: &str = "codex-4420-full-prior-O9OLfuGj";
const LEGAL: &str = "codex-4420-legal-results.MC6J30G9";
const STAGE: &str = "private-4420-legal.5G5j9v6K";
const FIT: &str = "codex-4418-writer-run-pod63229579-v6";
const ARCHIVE: &str = "private-4419-transport-bound.sdsYnLCM";
include!("../../../codex-4419/transport-bound/bfs.rs");

#[derive(Deserialize)]
struct Prior {
    id: String,
    offset: usize,
    prefix_sha256: String,
    prefix_len: usize,
    target: usize,
    carry: u16,
    prior_winner: usize,
    prior_winner_mass_q48: i64,
    split: String,
}

#[derive(Deserialize)]
struct Probe {
    id: String,
    offset: usize,
    prefix: Vec<u16>,
    carry: u16,
    target: usize,
}

struct Truth {
    article: usize,
    supported: bool,
    variant: String,
    targets: Vec<u32>,
}

fn load_rows<T: serde::de::DeserializeOwned>(path: &Path) -> Result<Vec<T>, Box<dyn Error>> {
    Ok(fs::read_to_string(path)?
        .lines()
        .map(serde_json::from_str)
        .collect::<Result<_, _>>()?)
}

fn slot_settings(text: &str) -> Vec<usize> {
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("0\tbaseline"));
    let mut banks = Vec::new();
    for slot in 0..64 {
        let mut omitted = None;
        let mut supplied = Vec::new();
        for _ in 0..15 {
            let f: Vec<usize> = lines
                .next()
                .unwrap()
                .split('\t')
                .map(|n| n.parse().unwrap())
                .collect();
            assert_eq!(f.len(), 4);
            assert_eq!(f[0], banks.len() + 1);
            assert_eq!(f[1], slot);
            assert!(f[2] < 16 && f[3] < 16);
            assert_eq!(omitted.get_or_insert(f[2]), &f[2]);
            supplied.push(f[3]);
            banks.push(slot / 16);
        }
        assert_eq!(
            supplied,
            (0..16).filter(|n| Some(*n) != omitted).collect::<Vec<_>>()
        );
    }
    assert!(lines.next().is_none());
    assert_eq!(banks.len(), SETTINGS - 1);
    banks
}

fn domains(carries: &[u16], position: usize, bank_for_edit: &[usize]) -> Domains {
    let baseline = carries[position];
    let mut domains: Domains = array::from_fn(|bank| {
        let mut roots = [None; 16];
        roots[usize::from(baseline >> (4 * bank) & 15)] = Some(0);
        roots
    });
    for (setting, &bank) in (1..SETTINGS).zip(bank_for_edit) {
        let carry = carries[ROWS * setting + position];
        let shift = 4 * bank;
        assert_eq!((carry ^ baseline) & !(15 << shift), 0);
        let root = usize::from(carry >> shift & 15);
        domains[bank][root].get_or_insert(setting as u16);
    }
    domains
}

fn witness_json(id: usize, w: Witness) -> serde_json::Value {
    json!({"id": id, "edited_banks": w.cost, "carry": w.carry, "settings": w.settings})
}

// Independent full Cartesian scan for the supported openings on both articles.
fn raw_opening_minima(
    candidates: &[Candidate],
    domain: &Domains,
    words: &[i16; 256],
    bfs: &[u8; 256],
) -> Vec<Option<u8>> {
    let choices: [Vec<_>; 4] = array::from_fn(|bank| {
        domain[bank]
            .iter()
            .enumerate()
            .filter_map(|(root, setting)| setting.map(|s| (16 * root, u8::from(s != 0))))
            .collect()
    });
    let mut minima = vec![None; candidates.len()];
    for &(a, cost_a) in &choices[0] {
        for &(b, cost_b) in &choices[1] {
            for &(c, cost_c) in &choices[2] {
                for &(d, cost_d) in &choices[3] {
                    let mut winner = 0;
                    let mut best = i64::MIN;
                    for (i, candidate) in candidates.iter().enumerate() {
                        let [w, x, y, z] = candidate.roots.map(usize::from);
                        let sum = i64::from(words[usize::from(bfs[a + w])])
                            + i64::from(words[64 + usize::from(bfs[b + x])])
                            + i64::from(words[128 + usize::from(bfs[c + y])])
                            + i64::from(words[192 + usize::from(bfs[d + z])]);
                        let score = candidate.prior + (sum << 32);
                        if score > best {
                            best = score;
                            winner = i;
                        }
                    }
                    let cost = cost_a + cost_b + cost_c + cost_d;
                    if candidates[winner].compatible && minima[winner].is_none_or(|m| m > cost) {
                        minima[winner] = Some(cost);
                    }
                }
            }
        }
    }
    minima
}

fn main() -> Result<(), Box<dyn Error>> {
    let root = env::args_os()
        .nth(1)
        .ok_or("usage: p4-legal-product AUTHENTICATED_INPUT_DIRECTORY")?;
    let root = Path::new(&root);
    let read = |dir: &str, file: &str| fs::read(root.join(dir).join(file));
    let read_text = |dir: &str, file: &str| fs::read_to_string(root.join(dir).join(file));
    let tokenizer = ByteBpeTokenizer::from_tokenizer_json_bytes(&read(
        "20261128-codex-lexical-transfer/portable/inputs",
        "tokenizer.json",
    )?)
    .ok_or("tokenizer is invalid")?;
    assert_eq!(tokenizer.vocab_size(), VOCAB);
    let bfs: [u8; 256] = read(
        "private-4418-source-writer-device-v6.b5dEyES9/objects",
        "lexical-bfs.bin",
    )?
    .try_into()
    .map_err(|_| "wrong BFS size")?;
    assert_eq!(bfs, BFS);
    let pieces: Vec<_> = (0..VOCAB)
        .map(|id| tokenizer.decode_bytes(&[id as u32]))
        .collect();

    let truth: BTreeMap<String, Truth> = read_text(ARCHIVE, "truth.tsv")?
        .lines()
        .map(|line| {
            let f: Vec<_> = line.split('\t').collect();
            assert_eq!(f.len(), 5);
            let targets: Vec<u32> = f[4].split(',').map(|id| id.parse().unwrap()).collect();
            assert_eq!(targets.last(), Some(&1));
            assert!(targets[..targets.len() - 1]
                .iter()
                .all(|&id| (2..VOCAB as u32).contains(&id)));
            (
                f[0].to_owned(),
                Truth {
                    article: f[1].parse().unwrap(),
                    supported: f[2].parse().unwrap(),
                    variant: f[3].to_owned(),
                    targets,
                },
            )
        })
        .collect();
    assert_eq!(truth.len(), 8);
    assert_eq!(truth.values().map(|t| t.targets.len()).sum::<usize>(), ROWS);
    let probes: Vec<Probe> = load_rows(&root.join(STAGE).join("probe-rows.jsonl"))?;
    let probe_index: BTreeMap<_, _> = probes
        .iter()
        .enumerate()
        .map(|(i, p)| ((p.id.as_str(), p.offset), i))
        .collect();
    assert_eq!(probes.len(), ROWS);
    assert_eq!(probe_index.len(), ROWS);
    let priors: Vec<Prior> = load_rows(&root.join(PRIOR).join("rows.jsonl"))?;
    assert_eq!(priors.len(), ROWS);
    let masses = read(PRIOR, "prior-q48-le.bin")?;
    assert_eq!(masses.len(), ROWS * (VOCAB - 1) * 8);
    let roots = read(PRIOR, "roots.bin")?;
    assert_eq!(roots.len(), VOCAB * 4);
    assert!(roots.iter().all(|&r| r < 16));
    let roots: Vec<Roots> = roots
        .chunks_exact(4)
        .map(|b| b.try_into().unwrap())
        .collect();
    let carries = read(LEGAL, "carry.u16le")?;
    assert_eq!(carries.len(), SETTINGS * ROWS * 2);
    let carries: Vec<_> = carries
        .chunks_exact(2)
        .map(|b| u16::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let banks = slot_settings(&read_text(LEGAL, "settings.tsv")?);

    for arm in ["441600-masked", "441601-masked"] {
        let bundle = read(FIT, &format!("{arm}.uorpw"))?;
        assert_eq!(bundle.len(), 66160);
        assert_eq!(&bundle[..8], b"UORPW001");
        assert_eq!(bundle[72], 0);
        let words = array::from_fn(|i| {
            let start = 65616 + i * 2;
            i16::from_le_bytes(bundle[start..start + 2].try_into().unwrap())
        });
        let cells = lexical_delta(&words, &bfs);
        let archived = read_text(ARCHIVE, &format!("{arm}.tsv"))?;
        let mut offsets: BTreeMap<&str, usize> = BTreeMap::new();
        let mut teacher = BTreeMap::new();
        for line in archived.lines() {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 19);
            let offset = offsets.entry(fields[0]).or_default();
            assert!(teacher.insert((fields[0], *offset), fields).is_none());
            *offset += 1;
        }
        assert_eq!(teacher.len(), ROWS);

        for (prior, mass_bytes) in priors.iter().zip(masses.chunks_exact((VOCAB - 1) * 8)) {
            let key = (prior.id.as_str(), prior.offset);
            let probe_index = probe_index[&key];
            let probe = &probes[probe_index];
            let truth = &truth[&prior.id];
            let archived = teacher.remove(&key).unwrap();
            assert_eq!(prior.split, "fit");
            assert_eq!(prior.prefix_len, probe.prefix.len());
            assert_eq!(prior.target, probe.target);
            assert_eq!(prior.target, truth.targets[prior.offset] as usize);
            assert_eq!(prior.target, archived[4].parse::<usize>()?);
            assert_eq!(prior.carry, probe.carry);
            assert_eq!(prior.carry, carries[probe_index]);
            assert_eq!(prior.carry, archived[3].parse::<u16>()?);
            let mut digest = Sha256::new();
            for token in &probe.prefix {
                digest.update(token.to_le_bytes());
            }
            assert_eq!(hex::encode(digest.finalize()), prior.prefix_sha256);
            let remaining = if prior.target == 1 {
                Vec::new()
            } else {
                tokenizer.decode_bytes(&truth.targets[prior.offset..truth.targets.len() - 1])
            };
            let candidates: Vec<_> = (1..VOCAB)
                .zip(mass_bytes.chunks_exact(8))
                .map(|(id, b)| Candidate {
                    id,
                    prior: i64::from_le_bytes(b.try_into().unwrap()),
                    roots: roots[id],
                    compatible: permits_next(id, &pieces[id], &remaining),
                })
                .collect();
            assert!(candidates[prior.target - 1].compatible);
            assert!(candidates.iter().all(|c| (0..=1 << 48).contains(&c.prior)));
            let (mass, std::cmp::Reverse(id)) = candidates
                .iter()
                .map(|c| (c.prior, std::cmp::Reverse(c.id)))
                .max()
                .unwrap();
            assert_eq!(
                (mass, id),
                (prior.prior_winner_mass_q48, prior.prior_winner)
            );
            let domain = domains(&carries, probe_index, &banks);
            let winners = minimum_winners(&candidates, &cells, &domain, prior.carry);
            if truth.supported && prior.offset == 0 {
                assert_eq!(
                    raw_opening_minima(&candidates, &domain, &words, &bfs),
                    winners
                        .iter()
                        .map(|w| w.map(|w| w.cost))
                        .collect::<Vec<_>>()
                );
            }
            let baseline = scalar_winner(&candidates, prior.carry, &cells);
            assert_eq!(baseline.0, archived[14].parse::<i64>()?);
            assert_eq!(baseline.1 .0, archived[12].parse::<usize>()?);

            // Direct scoring over the deduplicated zero-or-one-bank domain checks both minima.
            let mut scalar_one = vec![None; VOCAB - 1];
            scalar_one[baseline.1 .0 - 1] = Some(0);
            for (bank, roots) in domain.iter().enumerate() {
                for &setting in roots.iter().flatten().filter(|&&s| s != 0) {
                    assert_eq!(banks[usize::from(setting) - 1], bank);
                    let carry = carries[usize::from(setting) * ROWS + probe_index];
                    let (_, std::cmp::Reverse(id)) = scalar_winner(&candidates, carry, &cells);
                    scalar_one[id - 1].get_or_insert(1);
                }
            }
            let mut reachable = Vec::new();
            for (i, candidate) in candidates.iter().enumerate().filter(|(_, c)| c.compatible) {
                let winner = winners[i];
                assert_eq!(winner.map(|w| w.cost).filter(|&c| c <= 1), scalar_one[i]);
                if let Some(w) = winner {
                    let carry =
                        w.settings
                            .iter()
                            .enumerate()
                            .fold(prior.carry, |carry, (bank, &s)| {
                                let shift = 4 * bank;
                                let projected = carries[usize::from(s) * ROWS + probe_index];
                                (carry & !(15 << shift)) | (projected & (15 << shift))
                            });
                    assert_eq!(carry, w.carry);
                    assert_eq!(
                        usize::from(w.cost),
                        w.settings.iter().filter(|&&s| s != 0).count()
                    );
                    assert_eq!(scalar_winner(&candidates, carry, &cells).1 .0, candidate.id);
                    reachable.push(witness_json(candidate.id, w));
                }
            }
            let any = winners.iter().flatten().map(|w| w.cost).min();
            println!(
                "{}",
                json!({
                    "arm":arm, "id":prior.id, "article": truth.article, "supported":truth.supported,
                    "variant":truth.variant, "offset":prior.offset, "target":prior.target,
                    "prefix_sha256":prior.prefix_sha256, "canonical_min_edits":winners[prior.target - 1].map(|w| w.cost),
                    "compatible_min_edits":any, "compatible_winners":reachable,
                    "terminal":remaining.is_empty(), "baseline_carry":prior.carry,
                    "bank_domain_sizes":domain.map(|d| d.iter().flatten().count())
                })
            );
        }
        assert!(teacher.is_empty());
    }
    Ok(())
}
