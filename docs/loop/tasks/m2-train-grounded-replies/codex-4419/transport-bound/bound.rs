use std::{array, collections::BTreeMap, fs, path::Path};

include!("bfs.rs");

const UNIT: i64 = 1 << 32;
const ARMS: [&str; 4] = [
    "441600-exposed",
    "441600-masked",
    "441601-exposed",
    "441601-masked",
];
type Roots = [usize; 4];
type Words = [i16; 256];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Token {
    id: usize,
    prior: i64,
    roots: Roots,
}

#[derive(Clone, Copy)]
struct Observation {
    gold: Token,
    rival: Token,
    tape_step: usize,
    prefix_len: usize,
    carry: usize,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Truth {
    article: usize,
    supported: bool,
    variant: String,
    targets: Vec<usize>,
}

fn slot(bank: usize, carry_root: usize, token_root: usize) -> usize {
    bank * 64 + usize::from(BFS[16 * carry_root + token_root])
}

fn carry_root(carry: usize, bank: usize) -> usize {
    (carry >> (bank * 4)) & 15
}

fn score(words: &Words, carry: usize, token: Token) -> i64 {
    token.prior
        + UNIT
            * (0..4)
                .map(|bank| {
                    i64::from(words[slot(bank, carry_root(carry, bank), token.roots[bank])])
                })
                .sum::<i64>()
}

fn recorded_token(
    fields: &[&str],
    carry: usize,
    words: &Words,
    roots_seen: &mut BTreeMap<usize, Roots>,
) -> Token {
    let id = number(fields[0]);
    assert!((1..4096).contains(&id));
    let prior = number(fields[1]);
    assert!((0..=1 << 48).contains(&prior));
    let saved_score: i64 = number(fields[2]);
    let slots: Vec<usize> = fields[3].split(',').map(number).collect();
    assert_eq!(slots.len(), 4);
    let roots = array::from_fn(|bank| {
        let row = carry_root(carry, bank);
        let candidates: Vec<_> = (0..16)
            .filter(|&root| slot(bank, row, root) == slots[bank])
            .collect();
        assert_eq!(candidates.len(), 1, "ambiguous or missing root for ID {id}");
        candidates[0]
    });
    assert_eq!(roots_seen.entry(id).or_insert(roots), &roots);
    let token = Token { id, prior, roots };
    assert_eq!(score(words, carry, token), saved_score);
    token
}

fn bound(words: &Words, gold: Token, rival: Token) -> (i64, usize) {
    let mut maximizer = 0;
    let mut margin = gold.prior - rival.prior;
    for bank in 0..4 {
        let (root, difference) = (0..16)
            .map(|root| {
                let gold = i64::from(words[slot(bank, root, gold.roots[bank])]);
                let rival = i64::from(words[slot(bank, root, rival.roots[bank])]);
                (root, gold - rival)
            })
            .max_by_key(|&(_, difference)| difference)
            .unwrap();
        maximizer |= root << (bank * 4);
        margin += UNIT * difference;
    }
    assert_eq!(
        score(words, maximizer, gold) - score(words, maximizer, rival),
        margin
    );
    (margin, maximizer)
}

fn min_winning_margin(gold: Token, rival: Token) -> i64 {
    i64::from(gold.id > rival.id)
}

fn number<T: std::str::FromStr>(text: &str) -> T
where
    T::Err: std::fmt::Debug,
{
    text.parse().unwrap()
}

fn fixture() {
    for row in BFS.chunks_exact(16) {
        let mut sorted = row.to_vec();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(sorted.len(), 16);
        assert!(sorted.iter().all(|&slot| slot < 64));
    }
    let words = array::from_fn(|index| ((index as i32 * 313 % 197) - 98) as i16);
    let rival = Token {
        id: 2,
        prior: 1000 * UNIT,
        roots: [6, 10, 1, 5],
    };
    for (prior, should_win) in [(1000 * UNIT, true), (0, false)] {
        let gold = Token {
            id: 1,
            prior,
            roots: [12, 13, 11, 9],
        };
        let (closed, carry) = bound(&words, gold, rival);
        let enumerated = (0..=u16::MAX as usize)
            .map(|index| score(&words, index, gold) - score(&words, index, rival))
            .max()
            .unwrap();
        assert_eq!(closed, enumerated);
        assert_eq!(closed >= min_winning_margin(gold, rival), should_win);
        println!("fixture\t{should_win}\t{closed}\t{carry}\t65536");
    }
    let low = Token {
        id: 7,
        prior: 0,
        roots: [0; 4],
    };
    let high = Token { id: 8, ..low };
    assert_eq!(bound(&[0; 256], low, high).0, min_winning_margin(low, high));
    assert!(bound(&[0; 256], high, low).0 < min_winning_margin(high, low));
}

fn main() {
    fixture();
    let args: Vec<_> = std::env::args().collect();
    let fit = Path::new(&args[1]);
    let stage = Path::new(&args[2]);
    assert_eq!(fs::read(&args[3]).unwrap(), BFS);
    println!("pinned_cuda_bfs_matches_all_bytes\t{}", BFS.len());
    let words: [Words; 4] = ARMS.map(|arm| {
        let bytes = fs::read(fit.join(format!("{arm}.uorpw"))).unwrap();
        assert_eq!(bytes.len(), 66160);
        assert_eq!(&bytes[..8], b"UORPW001");
        assert_eq!(bytes[72], u8::from(arm.ends_with("-exposed")));
        array::from_fn(|index| {
            let offset = 65616 + 2 * index;
            i16::from_le_bytes([bytes[offset], bytes[offset + 1]])
        })
    });

    let truth: BTreeMap<_, _> = fs::read_to_string(stage.join("truth.tsv"))
        .unwrap()
        .lines()
        .map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 5);
            let truth = Truth {
                article: number(fields[1]),
                supported: number(fields[2]),
                variant: fields[3].to_string(),
                targets: fields[4].split(',').map(number).collect(),
            };
            assert_eq!(truth.targets.last(), Some(&1));
            assert_eq!(truth.targets.iter().filter(|&&id| id == 1).count(), 1);
            (fields[0].to_string(), truth)
        })
        .collect();
    assert_eq!(truth.len(), 8);
    let mut teacher_rows: BTreeMap<_, [_; 4]> = BTreeMap::new();
    let mut seen_roots = BTreeMap::new();
    let mut verified_fit_scores = 0;
    let mut openings = BTreeMap::new();
    for (arm_index, arm) in ARMS.iter().enumerate() {
        let mut offsets = BTreeMap::new();
        let mut last_step = None;
        for line in fs::read_to_string(stage.join(format!("{arm}.tsv")))
            .unwrap()
            .lines()
        {
            let fields: Vec<_> = line.split('\t').collect();
            assert_eq!(fields.len(), 19);
            let id = fields[0];
            let step: usize = number(fields[1]);
            assert!(last_step.is_none_or(|previous| previous < step));
            last_step = Some(step);
            let offset = offsets.entry(id.to_string()).or_insert(0);
            let prefix_len: usize = number(fields[2]);
            let opening = openings
                .entry((arm_index, id.to_string()))
                .or_insert(prefix_len);
            assert_eq!(prefix_len, *opening + *offset);
            let carry: usize = number(fields[3]);
            assert!(carry <= u16::MAX as usize);
            let gold = recorded_token(&fields[4..8], carry, &words[arm_index], &mut seen_roots);
            let rival = recorded_token(&fields[8..12], carry, &words[arm_index], &mut seen_roots);
            let winner = recorded_token(&fields[12..16], carry, &words[arm_index], &mut seen_roots);
            verified_fit_scores += 3;
            assert_eq!(truth[id].targets[*offset], gold.id);
            assert_ne!(gold.id, rival.id);
            let gold_wins = score(&words[arm_index], carry, gold)
                - score(&words[arm_index], carry, rival)
                >= min_winning_margin(gold, rival);
            assert_eq!(winner, if gold_wins { gold } else { rival });
            let ranks = (number::<usize>(fields[16]), number::<usize>(fields[17]));
            assert_eq!(ranks.0 == 1, gold_wins);
            assert!((1..4096).contains(&ranks.1));
            let frozen_winner: usize = number(fields[18]);
            assert_eq!(frozen_winner == gold.id, ranks.1 == 1);
            let row = teacher_rows
                .entry((id.to_string(), *offset))
                .or_insert([None; 4]);
            assert!(row[arm_index]
                .replace(Observation {
                    gold,
                    rival,
                    tape_step: step,
                    prefix_len,
                    carry,
                })
                .is_none());
            *offset += 1;
        }
        assert_eq!(offsets.len(), truth.len());
        for (id, count) in offsets {
            assert_eq!(count, truth[&id].targets.len());
        }
    }

    println!("teacher_columns\tarm\tarticle\tid\toffset\tboundary\tgold\trival_count\twitness_rival\tmax_margin_q48\tmin_win_margin\tmaximizing_carry\tone_rival_blocks\tcommon_winning_carries\tfirst_common_carry\tblocked\tsingle_nibble_wins\tminimum_changes");
    let mut turn_blocks = BTreeMap::<(usize, String), Vec<usize>>::new();
    let mut bound_counts = [0; 4];
    for ((id, offset), row) in teacher_rows {
        let rows = row.map(Option::unwrap);
        let gold = rows[0].gold;
        let mut rivals = BTreeMap::new();
        for row in rows {
            assert_eq!(row.gold, gold);
            assert_eq!(row.tape_step, rows[0].tape_step);
            assert_eq!(row.prefix_len, rows[0].prefix_len);
            assert_eq!(rivals.entry(row.rival.id).or_insert(row.rival), &row.rival);
        }
        let boundary = match (offset, gold.id) {
            (0, _) => "opening",
            (_, 1) => "eos",
            _ => "body",
        };
        for (arm_index, arm) in ARMS.iter().enumerate() {
            let (min_headroom, rival, margin, carry, threshold) = rivals
                .values()
                .map(|&rival| {
                    let (margin, carry) = bound(&words[arm_index], gold, rival);
                    let threshold = min_winning_margin(gold, rival);
                    (margin - threshold, rival.id, margin, carry, threshold)
                })
                .min()
                .unwrap();
            let one_rival_blocks = min_headroom < 0;
            let mut common_count = 0;
            let mut first_common = None;
            let mut local_count = 0;
            let mut minimum_changes = 5;
            let observed_carry = rows[arm_index].carry;
            if !one_rival_blocks {
                for possible_carry in 0..=u16::MAX as usize {
                    let gold_score = score(&words[arm_index], possible_carry, gold);
                    if rivals.values().all(|&rival| {
                        gold_score - score(&words[arm_index], possible_carry, rival)
                            >= min_winning_margin(gold, rival)
                    }) {
                        common_count += 1;
                        first_common.get_or_insert(possible_carry);
                        let changes = changed_roots(observed_carry, possible_carry);
                        local_count += usize::from(changes <= 1);
                        minimum_changes = minimum_changes.min(changes);
                    }
                }
            }
            let blocked = common_count == 0;
            bound_counts[arm_index] += rivals.len();
            if blocked {
                turn_blocks
                    .entry((arm_index, id.clone()))
                    .or_default()
                    .push(offset);
            }
            let witness = first_common.map_or("-".to_string(), |value| value.to_string());
            println!("teacher\t{arm}\t{}\t{id}\t{offset}\t{boundary}\t{}\t{}\t{rival}\t{margin}\t{threshold}\t{carry}\t{one_rival_blocks}\t{common_count}\t{witness}\t{blocked}\t{local_count}\t{minimum_changes}", truth[&id].article, gold.id, rivals.len());
        }
    }
    println!("verified_fit_scores\t{verified_fit_scores}");
    println!("teacher_pair_bounds\t{bound_counts:?}");
    for (arm_index, arm) in ARMS.iter().enumerate() {
        let mut blocked_by_article = BTreeMap::new();
        for (id, turn) in &truth {
            let offsets = turn_blocks.get(&(arm_index, id.clone()));
            let blocked = offsets.is_some();
            *blocked_by_article.entry(turn.article).or_insert(0) += usize::from(blocked);
            let first = offsets
                .and_then(|values| values.first())
                .map_or("-".to_string(), usize::to_string);
            let total = offsets.map_or(0, Vec::len);
            let opening_blocked = offsets.is_some_and(|values| values.contains(&0));
            let eos_blocked =
                offsets.is_some_and(|values| values.contains(&(turn.targets.len() - 1)));
            println!("turn\t{arm}\t{}\t{id}\t{}\t{}\t{}\t{first}\t{total}\t{opening_blocked}\t{eos_blocked}",
                turn.article, turn.supported, turn.variant, turn.targets.len());
        }
        for (article, blocked_turns) in blocked_by_article {
            println!(
                "article\t{arm}\t{article}\t{blocked_turns}\t{}",
                blocked_turns == 0
            );
        }
    }

    let mut held_tokens = BTreeMap::new();
    let mut held_observations = BTreeMap::new();
    let mut held_prefix = None;
    let mut prior_799 = None;
    let internal_openings = fs::read_to_string(stage.join("internal-opening.tsv")).unwrap();
    for line in internal_openings.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        assert_eq!(fields.len(), 10);
        assert_eq!(held_prefix.get_or_insert(fields[2]), &fields[2]);
        let carry = number(fields[3]);
        let writer = if fields[1] == "frozen" {
            &[0; 256]
        } else {
            let arm = format!("{}-{}", fields[0], fields[1]);
            &words[ARMS.iter().position(|&name| name == arm).unwrap()]
        };
        let winner = recorded_token(&fields[4..8], carry, writer, &mut seen_roots);
        assert_eq!(held_tokens.entry(winner.id).or_insert(winner), &winner);
        assert_eq!(fields[8], "799");
        let baseline = number::<i64>(fields[9]);
        assert_eq!(prior_799.get_or_insert(baseline), &baseline);
        assert!(held_observations
            .insert((fields[0], fields[1]), (carry, winner.id))
            .is_none());
    }
    assert_eq!(held_observations.len(), 5);
    assert_eq!(held_tokens.len(), 2);
    let gold = held_tokens[&287];
    let rival = held_tokens[&799];
    assert_eq!(rival.prior, prior_799.unwrap());
    for (index, arm) in ARMS.iter().enumerate() {
        let (seed, mode) = arm.split_once('-').unwrap();
        let (actual_carry, diagonal_winner) = held_observations[&(seed, mode)];
        let (margin, carry) = bound(&words[index], gold, rival);
        let threshold = min_winning_margin(gold, rival);
        let current_margin =
            score(&words[index], actual_carry, gold) - score(&words[index], actual_carry, rival);
        assert_eq!(current_margin >= threshold, diagonal_winner == gold.id);
        let mut winning_count = 0;
        let mut local_count = 0;
        let mut minimum_changes = 5;
        let mut enumerated_max = i64::MIN;
        for effective_carry in 0..=u16::MAX as usize {
            let difference = score(&words[index], effective_carry, gold)
                - score(&words[index], effective_carry, rival);
            enumerated_max = enumerated_max.max(difference);
            if difference >= threshold {
                winning_count += 1;
                let changes = changed_roots(actual_carry, effective_carry);
                local_count += usize::from(changes <= 1);
                minimum_changes = minimum_changes.min(changes);
            }
        }
        assert_eq!(margin, enumerated_max);
        println!("internal_opening\t{arm}\t15\t{}\t{}\t{}\t{}\t{actual_carry}\t{diagonal_winner}\t{current_margin}\t{margin}\t{threshold}\t{carry}\t{}\t{winning_count}\t{local_count}\t{minimum_changes}",
            gold.id, rival.id, gold.prior, rival.prior, margin < threshold);
    }
    println!("verified_internal_scores\t{}", held_observations.len());
    println!("distinct_token_roots\t{}", seen_roots.len());
}

fn changed_roots(a: usize, b: usize) -> usize {
    (0..4)
        .filter(|&bank| carry_root(a, bank) != carry_root(b, bank))
        .count()
}
