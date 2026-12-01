use serde_json::{Value, json};
use std::{
    collections::BTreeSet,
    fs,
    io::{BufRead, BufReader},
    path::Path,
};

const BANKS: usize = 4;
const BANK_WORDS: usize = 64;
const WORDS: usize = BANKS * BANK_WORDS;
const Q: i64 = 1 << 32;
const ARMS: [&str; 4] = [
    "441600-masked",
    "441600-exposed",
    "441601-masked",
    "441601-exposed",
];

fn number(row: &Value, key: &str) -> i64 {
    row[key]
        .as_i64()
        .unwrap_or_else(|| panic!("missing integer {key}"))
}

fn addresses(row: &Value, key: &str) -> [usize; BANKS] {
    let indices: [usize; BANKS] = row[key]
        .as_array()
        .unwrap()
        .iter()
        .map(|value| usize::try_from(value.as_u64().unwrap()).unwrap())
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    for (bank, &index) in indices.iter().enumerate() {
        assert_eq!(index / BANK_WORDS, bank, "address outside its bank");
    }
    indices
}

fn word_sum(words: &[i16; WORDS], indices: [usize; BANKS]) -> i64 {
    indices.into_iter().map(|i| i64::from(words[i])).sum()
}

fn max_pair_offset(gold: [usize; BANKS], rival: [usize; BANKS], low: i64, high: i64) -> i64 {
    let differing_banks = gold.into_iter().zip(rival).filter(|(a, b)| a != b).count() as i64;
    // Each bank has its own words. Shared addresses cancel. For each differing
    // bank the high gold word and low rival word can be chosen independently.
    differing_banks * (high - low)
}

fn outranks(margin: i64, gold: i64, rival: i64) -> bool {
    margin > 0 || margin == 0 && gold < rival
}

#[derive(Default)]
struct Metrics {
    rows: usize,
    prior_correct: usize,
    final_correct: usize,
    prior_wins_lost: usize,
    prior_misses_recovered: usize,
    differing_banks: [usize; BANKS + 1],
    alias_blocked: usize,
    exact_pair_at_ceiling: usize,
    failed_pair_at_ceiling: usize,
    infeasible_recorded_pair: usize,
    infeasible_recorded_pair_distinct: usize,
    infeasible_alias_or_recorded_pair: usize,
    known_impossible_steps: Vec<i64>,
    min_best_pair_margin_q48: Option<i64>,
    min_failed_pair_headroom_q48: Option<i64>,
    max_failed_pair_headroom_q48: Option<i64>,
}

struct Row {
    step: i64,
    correct: bool,
    prior_correct: bool,
    different: usize,
    alias_blocked: bool,
    pair_feasible: bool,
    max_margin: i64,
    current_margin: i64,
}

impl Metrics {
    fn add(&mut self, row: &Row) {
        self.rows += 1;
        self.prior_correct += usize::from(row.prior_correct);
        self.final_correct += usize::from(row.correct);
        self.prior_wins_lost += usize::from(row.prior_correct && !row.correct);
        self.prior_misses_recovered += usize::from(!row.prior_correct && row.correct);
        self.differing_banks[row.different] += 1;
        self.alias_blocked += usize::from(row.alias_blocked);
        self.exact_pair_at_ceiling += usize::from(row.current_margin == row.max_margin);
        self.infeasible_recorded_pair += usize::from(!row.pair_feasible);
        self.infeasible_recorded_pair_distinct +=
            usize::from(!row.pair_feasible && row.different != 0);
        let known_impossible = row.alias_blocked || !row.pair_feasible;
        self.infeasible_alias_or_recorded_pair += usize::from(known_impossible);
        if known_impossible {
            self.known_impossible_steps.push(row.step);
        }
        let best = self.min_best_pair_margin_q48.get_or_insert(row.max_margin);
        *best = (*best).min(row.max_margin);
        if !row.correct {
            let headroom = row.max_margin - row.current_margin;
            let min = self.min_failed_pair_headroom_q48.get_or_insert(headroom);
            *min = (*min).min(headroom);
            let max = self.max_failed_pair_headroom_q48.get_or_insert(headroom);
            *max = (*max).max(headroom);
            self.failed_pair_at_ceiling += usize::from(headroom == 0);
        }
    }

    fn json(&self) -> Value {
        json!({
            "rows": self.rows, "prior_correct": self.prior_correct,
            "final_correct": self.final_correct, "differing_banks": self.differing_banks,
            "prior_wins_lost": self.prior_wins_lost,
            "prior_misses_recovered": self.prior_misses_recovered,
            "alias_blocked": self.alias_blocked,
            "pair_at_ceiling": self.exact_pair_at_ceiling,
            "missed_with_pair_at_ceiling": self.failed_pair_at_ceiling,
            "recorded_pair_impossible": self.infeasible_recorded_pair,
            "recorded_pair_impossible_despite_distinct_slots": self.infeasible_recorded_pair_distinct,
            "known_impossible_alias_or_recorded_pair": self.infeasible_alias_or_recorded_pair,
            "known_impossible_zero_based_fit_steps": self.known_impossible_steps,
            "minimum_best_pair_margin_q48": self.min_best_pair_margin_q48,
            "minimum_missed_pair_headroom_q48": self.min_failed_pair_headroom_q48,
            "maximum_missed_pair_headroom_q48": self.max_failed_pair_headroom_q48
        })
    }
}

fn arm(fit: &Path, arm: &str, ledger: &Value, reachable: &BTreeSet<usize>) -> Value {
    let bytes = fs::read(fit.join(format!("{arm}.uorpw"))).unwrap();
    assert_eq!(bytes.len(), 66160);
    assert_eq!(&bytes[..8], b"UORPW001");
    assert_eq!(bytes[72], u8::from(arm.ends_with("-exposed")));
    let words: [i16; WORDS] = bytes[65616..66128]
        .chunks_exact(2)
        .map(|pair| i16::from_le_bytes([pair[0], pair[1]]))
        .collect::<Vec<_>>()
        .try_into()
        .unwrap();
    let in_bfs = |index: usize| reachable.contains(&(index % BANK_WORDS));
    assert!(words.iter().enumerate().all(|(i, &x)| in_bfs(i) || x == 0));
    let nonzero = words.iter().filter(|&&word| word != 0).count();
    assert_eq!(number(ledger, "nonzero_words"), nonzero as i64);
    let epochs = ledger["epochs"].as_array().unwrap();
    assert_eq!(epochs.len(), 8);
    assert!(epochs.iter().all(|epoch| number(epoch, "rows") == 670));
    let epoch_sum = |key| epochs.iter().map(|epoch| number(epoch, key)).sum::<i64>();
    let word_counts: Vec<Value> = words
        .chunks_exact(BANK_WORDS)
        .map(|bank| {
            json!({
                "nonzero": bank.iter().filter(|&&word| word != 0).count(),
                "i16_min": bank.iter().filter(|&&word| word == i16::MIN).count(),
                "i16_max": bank.iter().filter(|&&word| word == i16::MAX).count(),
            })
        })
        .collect();

    let rows: Vec<Value> =
        BufReader::new(fs::File::open(fit.join(format!("{arm}-teacher.jsonl"))).unwrap())
            .lines()
            .map(|line| serde_json::from_str(&line.unwrap()).unwrap())
            .collect();
    assert_eq!(rows.len(), 670);
    let mut all = Metrics::default();
    let mut first = Metrics::default();
    let mut eos = Metrics::default();
    let mut last_text = Metrics::default();
    let mut non_eos = Metrics::default();
    let mut remaining = Metrics::default();
    let mut gold_slots: [BTreeSet<usize>; BANKS] = std::array::from_fn(|_| BTreeSet::new());
    let mut rival_slots = gold_slots.clone();
    for (step, raw) in rows.iter().enumerate() {
        assert_eq!(number(raw, "step"), step as i64);
        let gold_id = number(raw, "target");
        let e = &raw["evaluation"];
        let rival_id = number(e, "rival");
        assert!(
            (1..4096).contains(&gold_id) && (1..4096).contains(&rival_id) && gold_id != rival_id
        );
        let gold = addresses(e, "gold_addresses");
        let rival = addresses(e, "rival_addresses");
        for bank in 0..BANKS {
            assert!(in_bfs(gold[bank]) && in_bfs(rival[bank]));
            gold_slots[bank].insert(gold[bank]);
            rival_slots[bank].insert(rival[bank]);
        }
        let gold_prior = number(e, "gold_prior_q48");
        let rival_prior = number(e, "rival_prior_q48");
        assert!((0..=1 << 48).contains(&gold_prior) && (0..=1 << 48).contains(&rival_prior));
        let gold_score = gold_prior + word_sum(&words, gold) * Q;
        let rival_score = rival_prior + word_sum(&words, rival) * Q;
        assert_eq!(gold_score, number(e, "gold_score_q48"));
        assert_eq!(rival_score, number(e, "rival_score_q48"));
        let current_margin = gold_score - rival_score;
        let correct = outranks(current_margin, gold_id, rival_id);
        assert_eq!(correct, number(e, "gold_rank") == 1);
        assert_eq!(number(e, "token"), if correct { gold_id } else { rival_id });
        let alias_blocked = number(e, "alias_blocked") == 1;
        assert!(!alias_blocked || !correct);
        let different = gold.into_iter().zip(rival).filter(|(a, b)| a != b).count();
        let max_margin = gold_prior - rival_prior
            + max_pair_offset(gold, rival, i64::from(i16::MIN), i64::from(i16::MAX)) * Q;
        assert!(max_margin >= current_margin);
        let row = Row {
            step: step as i64,
            correct,
            prior_correct: number(e, "gold_prior_rank") == 1,
            different,
            alias_blocked,
            pair_feasible: outranks(max_margin, gold_id, rival_id),
            max_margin,
            current_margin,
        };
        let turn = number(raw, "turn");
        let is_first = step == 0 || number(&rows[step - 1], "turn") != turn;
        let is_final = step + 1 == rows.len() || number(&rows[step + 1], "turn") != turn;
        assert_eq!(gold_id == 1, is_final, "sole terminal EOS");
        let is_last_text = !is_final && number(&rows[step + 1], "target") == 1;
        all.add(&row);
        if is_first {
            first.add(&row);
        }
        if is_final {
            eos.add(&row);
        } else {
            non_eos.add(&row);
        }
        if is_last_text {
            last_text.add(&row);
        }
        if !is_first && !is_final && !is_last_text {
            remaining.add(&row);
        }
    }
    assert_eq!([first.rows, eos.rows, last_text.rows], [36; 3]);
    json!({
        "arm": arm, "word_counts_by_bank": word_counts,
        "nonzero_words": nonzero,
        "i16_min_words": words.iter().filter(|&&word| word == i16::MIN).count(),
        "i16_max_words": words.iter().filter(|&&word| word == i16::MAX).count(),
        "minimum_word": words.iter().min().unwrap(), "maximum_word": words.iter().max().unwrap(),
        "fit_epoch_sums": {
            "updates": epoch_sum("updates"), "clip_events": epoch_sum("clipped_words"),
            "failed_current_pair_margin_after_update": epoch_sum("failed_margin"),
            "blocked_alias_events": epoch_sum("blocked_alias"),
        },
        "observed_gold_slots_by_bank": gold_slots.each_ref().map(BTreeSet::len),
        "observed_rival_slots_by_bank": rival_slots.each_ref().map(BTreeSet::len),
        "observed_gold_or_rival_slots_by_bank": std::array::from_fn::<_, BANKS, _>(|b| gold_slots[b].union(&rival_slots[b]).count()),
        "all": all.json(), "first_token": first.json(), "eos": eos.json(),
        "last_non_eos": last_text.json(), "non_eos": non_eos.json(), "interior": remaining.json()
    })
}

fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    assert_eq!(
        args.len(),
        3,
        "usage: diagnose FIT_DIRECTORY PINNED_BFS_FILE"
    );
    let bfs = fs::read(&args[2]).unwrap();
    assert_eq!(bfs.len(), 256);
    let reachable: BTreeSet<usize> = bfs.iter().map(|&x| usize::from(x)).collect();
    assert!(reachable.iter().all(|&i| i < BANK_WORDS));
    assert!((0..16).all(|root| bfs[17 * root] == 0));
    let per_carry: Vec<usize> = bfs
        .chunks_exact(16)
        .map(|row| row.iter().copied().collect::<BTreeSet<_>>().len())
        .collect();
    let fit = Path::new(&args[1]);
    let ledger: Value = serde_json::from_slice(&fs::read(fit.join("fit.json")).unwrap()).unwrap();
    let ledgers = ledger["arms"].as_array().unwrap();
    assert_eq!(ledgers.len(), ARMS.len());
    let arms: Vec<_> = ARMS
        .iter()
        .map(|label| {
            let bundle = format!("{label}.uorpw");
            let ledger = ledgers.iter().find(|row| row["bundle"] == bundle).unwrap();
            arm(fit, label, ledger, &reachable)
        })
        .collect();
    println!("{}", serde_json::to_string_pretty(&json!({
        "schema": "uor-r4.4418-writer-capacity-static/1",
        "fit_manifest_sha256": "e9af64fa9d0fe89dcf05312a4aeff8ccd7dff1890d92d246ca5a8978cffe1f07",
        "bfs_sha256": "a25ab88a801890618d5e61c892ff8aaf778606ef4f7f43cd288a70d65243fc51",
        "score_units_per_word_q48": Q, "allocated_words": WORDS,
        "allocated_writer_bytes": WORDS * 2,
        "reachable_slots_per_bank": reachable, "reachable_words": BANKS * reachable.len(),
        "reachable_writer_bytes": BANKS * reachable.len() * 2,
        "maximum_ranking_slot_contrasts": BANKS * (reachable.len() - 1),
        "distinct_slots_by_single_carry_root": per_carry, "arms": arms,
    })).unwrap());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exhaustive_small_domain_checks_cancellation() {
        let gold = [0, 64, 128, 192];
        let rival = [1, 64, 129, 192];
        let mut observed = i64::MIN;
        let indices = [0, 1, 64, 128, 129, 192];
        for code in 0..4i16.pow(indices.len() as u32) {
            let mut remaining = code;
            let mut words = [0; WORDS];
            for index in indices {
                words[index] = remaining % 4 - 2;
                remaining /= 4;
            }
            observed = observed.max(word_sum(&words, gold) - word_sum(&words, rival));
        }
        assert_eq!(observed, 6);
        assert_eq!(observed, max_pair_offset(gold, rival, -2, 1));
        assert_eq!(max_pair_offset(gold, gold, -32768, 32767), 0);
    }

    #[test]
    fn exact_i16_bounds_and_device_tie_rule() {
        let gold = [0, 64, 128, 192];
        let rival = [1, 64, 128, 192];
        let upper = max_pair_offset(gold, rival, -32768, 32767) * Q;
        assert_eq!(upper, (1 << 48) - (1 << 32));
        assert!(!outranks(upper - (1 << 48), 1, 2));
        assert!(outranks(upper - upper, 1, 2));
        assert!(!outranks(upper - upper, 2, 1));
        assert!(outranks(1, 2, 1));
    }
}
