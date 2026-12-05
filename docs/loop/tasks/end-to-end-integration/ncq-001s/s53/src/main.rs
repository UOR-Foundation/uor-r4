//! S53 preregistered original NTP-derived native gate/coarse-head credit against WQWK.
#![recursion_limit = "512"]
//! No training-time source labels enter the next-token loss or optimizer.
mod roster;
use roster::*;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::fs;
use uor_r4_native_vector::{
    butterfly_kvread::{kv_copy_coarse, kv_score, KV_KEY_DIM},
    butterfly_rotor::{loss_and_grad_64, ACT_CLAMP},
    butterfly_rotor_v4::{
        copy_votes, ButterflyV4AdamState, ButterflyV4Grad, ButterflyV4Model, ButterflyV4Prepared,
    },
    prediction_competition::PredictionCreditMode,
};
use uor_r4_tokenizer::{
    dialogue::{DialogueProtocol, Message},
    ByteBpeTokenizer,
};
const D: usize = KV_KEY_DIM;
fn sha(b: &[u8]) -> String {
    format!("{:x}", Sha256::digest(b))
}
fn one(h: &[u16], n: &[u16]) -> usize {
    assert!(!n.is_empty());
    let found: Vec<_> = h
        .windows(n.len())
        .enumerate()
        .filter_map(|(i, x)| (x == n).then_some(i))
        .collect();
    assert_eq!(found.len(), 1, "registered source span must be unique");
    found[0]
}
fn tokenize(tok: &ByteBpeTokenizer, s: &str) -> Vec<u16> {
    tok.encode(s)
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect()
}
#[derive(Clone)]
struct Row {
    article: usize,
    side: usize,
    reverse: bool,
    swap: bool,
    ids: Vec<u16>,
    gold_id: u16,
    other_id: u16,
    gold_step: usize,
    other_step: usize,
    source_end: usize,
}
impl Row {
    fn context(&self) -> Value {
        json!({"article":self.article,"side":self.side,"reverse":self.reverse,
            "swap":self.swap,"gold_id":self.gold_id,"exchanged_id":self.other_id,
            "gold_source_step":self.gold_step,"rival_source_step":self.other_step,
            "source_end":self.source_end,"prefix_len":self.ids.len(),
            "prefix_sha256":sha(&self.ids.iter().flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())})
    }
}
fn sample(tok: &ByteBpeTokenizer, article: usize, side: usize, reverse: bool, swap: bool) -> Row {
    let proto = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = proto.bind(tok).unwrap();
    let text = text(article, side, reverse, swap);
    let e = encoder.encode_assistant_prefix(&[Message {
        role: "user",
        content: &text,
    }]);
    assert_eq!(e.special_token_occurrences, 0);
    let ids = e
        .tokens
        .iter()
        .map(|&x| u16::try_from(x).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
    let source = tokenize(tok, &format!(" {}", passage(article, reverse, swap)));
    let source_end = 4 + source.len();
    assert_eq!(&ids[4..source_end], source);
    let source_id = |j: usize| -> (u16, usize) {
        let name = tokenize(tok, &format!(" {}", ACTORS[2 * article + j]));
        let word = tokenize(
            tok,
            &format!(" {}", VALUES[2 * article + (j ^ usize::from(swap))]),
        );
        assert_eq!(word.len(), 1, "value must be single BPE");
        let actor_pos = 4 + one(&ids[4..source_end], &name);
        let val_pos = 4 + one(&ids[4..source_end], &word);
        assert!(actor_pos + name.len() < val_pos);
        (word[0], val_pos)
    };
    let (gold_id, gold_step) = source_id(side);
    let (other_id, other_step) = source_id(1 - side);
    assert_ne!(gold_id, other_id);
    assert_ne!(gold_step, other_step);
    let a = tokenize(tok, &format!(" {}", ACTORS[2 * article]));
    let b = tokenize(tok, &format!(" {}", ACTORS[2 * article + 1]));
    assert_eq!(
        a.last(),
        b.last(),
        "shared final actor subtoken negative control"
    );
    Row {
        article,
        side,
        reverse,
        swap,
        ids,
        gold_id,
        other_id,
        gold_step,
        other_step,
        source_end,
    }
}
fn corpus(tok: &ByteBpeTokenizer) -> Vec<Row> {
    let mut v = Vec::new();
    for article in 0..2 {
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in 0..2 {
                    v.push(sample(tok, article, side, reverse, swap));
                }
            }
        }
    }
    assert_eq!(v.len(), 16);
    v
}
fn weight_hash(m: &ButterflyV4Model) -> String {
    let k = m.kv.as_ref().unwrap();
    let mut h = Sha256::new();
    for l in [&k.wq, &k.wk] {
        for v in l
            .b_in
            .shears
            .iter()
            .chain(&l.diag_q12)
            .chain(&l.b_out.shears)
        {
            h.update(v.to_le_bytes());
        }
    }
    format!("{:x}", h.finalize())
}
struct Replay {
    score_gold: i32,
    score_other: i32,
    strongest_wrong_score: i32,
    strongest_wrong_entry: usize,
    rank: usize,
    picked: bool,
    sparse_positive: bool,
    predicted: u16,
    source_key_lag: bool,
}
fn replay(prep: &ButterflyV4Prepared, row: &Row) -> Replay {
    let mut sess = prep.new_session();
    let mut history = Vec::new();
    let mut predicted = 0;
    for &id in &row.ids {
        predicted = prep.step_greedy(id, &mut sess).unwrap();
        history.push(sess.kv_last.as_ref().unwrap().clone());
    }
    let h = history.last().unwrap();
    let q: &[i32; D] = h.q_out[..D].try_into().unwrap();
    let mem = &sess.kv_mem;
    let find = |step: usize| {
        (mem.start..mem.keys.len())
            .find(|&i| mem.entry_step[i] == step)
            .unwrap()
    };
    let gold_entry = find(row.gold_step);
    let other_entry = find(row.other_step);
    assert_eq!(mem.tokens[gold_entry], row.gold_id);
    assert_eq!(mem.tokens[other_entry], row.other_id);
    let original: Vec<(usize, i32)> = (mem.start..mem.keys.len())
        .map(|i| (i, kv_score(q, &mem.keys[i])))
        .collect();
    let score_gold = original.iter().find(|&&(j, _)| j == gold_entry).unwrap().1;
    let score_other = original.iter().find(|&&(j, _)| j == other_entry).unwrap().1;
    let &(strongest_wrong_entry, strongest_wrong_score) = original
        .iter()
        .filter(|&&(j, _)| j != gold_entry)
        .max_by_key(|&&(j, score)| (score, -(j as i64)))
        .unwrap();
    let rank = 1 + original
        .iter()
        .filter(|&&(j, s)| s > score_gold || (s == score_gold && j < gold_entry))
        .count();
    let picked = h.picked.contains(&gold_entry);
    let sparse_positive = h
        .picked
        .iter()
        .zip(&h.p)
        .any(|(&i, &w)| i == gold_entry && w > 0);
    let keylag = mem.keys[gold_entry][..D] == history[row.gold_step - 1].c_out[..D]
        && mem.keys[other_entry][..D] == history[row.other_step - 1].c_out[..D];
    assert!(keylag, "genuine original writer previous-key provenance");
    Replay {
        score_gold,
        score_other,
        strongest_wrong_score,
        strongest_wrong_entry,
        rank,
        picked,
        sparse_positive,
        predicted,
        source_key_lag: keylag,
    }
}
fn flat_hash(xs: &[i64]) -> String {
    let bytes = xs.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>();
    sha(&bytes)
}
fn emit(v: Value) {
    println!("{}", v);
}

fn original_ntp_loss(m: &ButterflyV4Model, row: &Row, target: u16) -> u64 {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let mut tokens = row.ids.clone();
    tokens.push(target);
    let mut mask = vec![0u8; tokens.len()];
    *mask.last_mut().unwrap() = 1;
    let (loss, count) = m.accumulate_sequence_grad(&tokens, &mask, &mut g).unwrap();
    assert_eq!(count, 1);
    loss
}
const S53_STEPS: usize = 128;
const S53_ARMS: [&str; 6] = [
    "zero",
    "source_wqwk",
    "gate_only",
    "gate_plus_wqwk",
    "coarse_only",
    "coarse_plus_wqwk",
];
const S53_NOVEL_ARTICLES: [usize; 4] = [2, 3, 4, 5];
const S52_FACTORS: [(i64, i64); 4] = [(0, 1), (1, 2), (1, 1), (2, 1)];
const S53_ORIGINAL_CALIBRATION: [&str; 4] = [
    "A narrow trail curled through the cedar forest",
    "The lantern flickered beside the window",
    "Several birds crossed the morning sky",
    "A wooden boat drifted near the shore",
];
const ORDINARY_HELDOUT: [&str; 4] = [
    "The river flowed beneath the ancient bridge",
    "Soft rain settled across the distant valley",
    "Quiet footsteps echoed along the empty corridor",
    "Bright stars appeared above the mountain ridge",
];

fn gradient_wq_wk_only(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
    reverse: bool,
) -> ButterflyV4Grad {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let k = g.g_kv.as_mut().unwrap();
    let src = source.g_kv.as_ref().unwrap();
    k.wq = src.wq.clone();
    k.wk = src.wk.clone();
    if reverse {
        for l in [&mut k.wq, &mut k.wk] {
            for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
                for x in v.iter_mut() {
                    *x = -*x;
                }
            }
        }
    }
    g
}
fn divide_gradient_four(g: &mut ButterflyV4Grad) {
    let k = g.g_kv.as_mut().unwrap();
    for l in [&mut k.wq, &mut k.wk] {
        for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
            for x in v.iter_mut() {
                *x /= 4;
            }
        }
    }
}
fn flatten_gradient(g: &ButterflyV4Grad) -> Vec<i64> {
    let k = g.g_kv.as_ref().unwrap();
    let mut v = Vec::new();
    for l in [&k.wq, &k.wk] {
        v.extend_from_slice(&l.b_in);
        v.extend_from_slice(&l.diag_q12);
        v.extend_from_slice(&l.b_out);
    }
    v
}
fn gradient_for_rows(m: &ButterflyV4Model, rows: &[&Row]) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    g.g_kv.as_mut().unwrap().trunk = true;
    let mut total = 0u64;
    for row in rows {
        let mut tokens = row.ids.clone();
        tokens.push(row.gold_id);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n, _) = m
            .accumulate_sequence_grad_credit_mode_with_evidence(
                &tokens,
                &mask,
                &mut g,
                PredictionCreditMode::CopyOnly,
            )
            .unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    (g, total)
}
fn identity_free_novel(tok: &ByteBpeTokenizer) -> Vec<(String, Row)> {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let mut out = Vec::new();
    for (index, &article) in S53_NOVEL_ARTICLES.iter().enumerate() {
        for &reverse in &[false, true] {
            for &side in &[0usize, 1usize] {
                // Novel source actors and values are previously exposed S25 TRAIN-fixture tokens,
                // but none belong to article0 TRAIN or article1 original exposed heldout.
                // The fixed surface alternates deterministically and was preregistered
                // before the native original model run.
                let swap = index % 2 == 1;
                let lex = if (index + usize::from(reverse) + side) % 2 == 0 {
                    "What did {} carry?"
                } else {
                    "Which item did {} carry?"
                };
                let passages = passage(article, reverse, swap);
                let name = ACTORS[article * 2 + side];
                let query = lex.replacen("{}", name, 1);
                let text = format!("{passages} {query}");
                let e = encoder.encode_assistant_prefix(&[Message {
                    role: "user",
                    content: &text,
                }]);
                let ids = e
                    .tokens
                    .iter()
                    .map(|&x| u16::try_from(x).unwrap())
                    .collect::<Vec<_>>();
                assert_eq!(&ids[..4], &[0, 55, 2728, 28]);
                let source = tokenize(tok, &format!(" {}", passages));
                let source_end = 4 + source.len();
                assert_eq!(&ids[4..source_end], source);
                let find_word = |which: usize| {
                    let word = tokenize(
                        tok,
                        &format!(" {}", VALUES[2 * article + (which ^ usize::from(swap))]),
                    );
                    assert_eq!(word.len(), 1);
                    let step = 4 + one(&ids[4..source_end], &word);
                    (word[0], step)
                };
                let (gold_id, gold_step) = find_word(side);
                let (other_id, other_step) = find_word(1 - side);
                let row = Row {
                    article,
                    side,
                    reverse,
                    swap,
                    ids,
                    gold_id,
                    other_id,
                    gold_step,
                    other_step,
                    source_end,
                };
                out.push((text, row));
            }
        }
    }
    assert_eq!(out.len(), 16);
    out
}

/// Exact research-only reproduction of the *native original* integer head dot.
/// Mixed outputs below are asserted equal for all 64 coarse + 64 chosen-cell fine.
fn native_head_dot(h: &[i32], row: &[i16]) -> i32 {
    assert_eq!(h.len(), row.len());
    let mut acc = 0i64;
    for (&x, &y) in h.iter().zip(row) {
        acc += i64::from(x) * i64::from(y);
    }
    let shift = ButterflyV4Model::head_dot_shift(h.len());
    (((acc + (1i64 << (shift - 1))) >> shift) as i32).clamp(-ACT_CLAMP, ACT_CLAMP)
}
fn model_prefix_session(
    m: &ButterflyV4Model,
    row: &Row,
) -> uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4Session {
    let mut s = m.new_session();
    for &tok in &row.ids[..row.ids.len() - 1] {
        m.step(tok, &mut s).unwrap();
    }
    s
}
fn diagnostic(
    m: &ButterflyV4Model,
    prep: &ButterflyV4Prepared,
    row: &Row,
    arm: &str,
    panel: &str,
    row_id: usize,
) {
    let mut ms = model_prefix_session(m, row);
    let token = *row.ids.last().unwrap();
    let output = m.step(token, &mut ms).unwrap();
    let mut f = prep.new_session();
    let mut pred = 0u16;
    for &tok in &row.ids {
        pred = prep.step_greedy(tok, &mut f).unwrap();
    }
    assert_eq!(
        output.greedy_token, pred,
        "native model/fast prepared parity"
    );
    let cache = f.kv_last.as_ref().unwrap();
    let original_votes = copy_votes(m.kv.as_ref(), Some(cache), &f.kv_mem, &m.vocab_perm);
    let gold_slot = usize::from(m.vocab_perm[usize::from(row.gold_id)]);
    let rival_slot = usize::from(m.vocab_perm[usize::from(row.other_id)]);
    let target_c = gold_slot / 64;
    let target_f = gold_slot % 64;
    let raw_c: Vec<i32> = (0..64)
        .map(|cell| {
            native_head_dot(
                &output.hidden_coarse_q15,
                &m.coarse_centroids[cell * m.cfg.dim..(cell + 1) * m.cfg.dim],
            )
        })
        .collect();
    let voted_c: Vec<i32> = (0..64)
        .map(|cell| {
            original_votes
                .as_ref()
                .map_or(raw_c[cell], |v| v.mix_coarse(raw_c[cell], cell))
        })
        .collect();
    assert_eq!(
        voted_c, output.coarse_scores,
        "all original coarse score parity"
    );
    let chosen = output.selected_coarse;
    let raw_f_chosen: Vec<i32> = (0..64)
        .map(|fine| {
            let slot = chosen * 64 + fine;
            native_head_dot(
                &output.hidden_fine_q15,
                &m.readout_emb[slot * m.cfg.dim..(slot + 1) * m.cfg.dim],
            )
        })
        .collect();
    let f_copy_chosen = original_votes.as_ref().map(|v| v.fine(chosen));
    let mixed_f_chosen: Vec<i32> = (0..64)
        .map(|fine| match (&original_votes, &f_copy_chosen) {
            (Some(v), Some(fc)) => v.mix_fine(raw_f_chosen[fine], fc, fine),
            _ => raw_f_chosen[fine],
        })
        .collect();
    assert_eq!(
        mixed_f_chosen, output.fine_scores,
        "all original chosen coarse fine score parity"
    );
    let raw_f_target: Vec<i32> = (0..64)
        .map(|fine| {
            let slot = target_c * 64 + fine;
            native_head_dot(
                &output.hidden_fine_q15,
                &m.readout_emb[slot * m.cfg.dim..(slot + 1) * m.cfg.dim],
            )
        })
        .collect();
    let f_copy_target = original_votes.as_ref().map(|v| v.fine(target_c));
    let mixed_f_target: Vec<i32> = (0..64)
        .map(|fine| match (&original_votes, &f_copy_target) {
            (Some(v), Some(fc)) => v.mix_fine(raw_f_target[fine], fc, fine),
            _ => raw_f_target[fine],
        })
        .collect();
    let original_coarse_loss = loss_and_grad_64(&output.coarse_scores, target_c, m.cfg.loss_kind).0;
    let original_fine_loss = loss_and_grad_64(
        &mixed_f_target.clone().try_into().unwrap(),
        target_f,
        m.cfg.loss_kind,
    )
    .0;
    let mut probe_session = model_prefix_session(m, row);
    let original_probe = m
        .research_native_target_loss_probe(token, row.gold_id, &mut probe_session)
        .unwrap();
    let native_ntp = original_ntp_loss(m, row, row.gold_id);
    assert_eq!(native_ntp, original_probe.loss);
    assert_eq!(
        (original_coarse_loss, original_fine_loss),
        (original_probe.coarse_loss, original_probe.fine_loss),
        "exact native coarse/fine parity with copy votes"
    );
    let base_replay = replay(prep, row);
    assert_eq!(base_replay.predicted, output.greedy_token);
    let zero_mass = m
        .target_q48_mass(
            &output.hidden_coarse_q15,
            &output.hidden_fine_q15,
            row.gold_id,
        )
        .unwrap();
    let original_mass = m
        .target_q48_mass_with_votes(
            &output.hidden_coarse_q15,
            &output.hidden_fine_q15,
            row.gold_id,
            original_votes.as_ref(),
        )
        .unwrap();
    let mut ablations = Vec::new();
    for ablation in [
        "gate_zero",
        "slot_weights_zero",
        "all_candidate_slots_removed",
    ] {
        let modified = original_votes.as_ref().map(|v| {
            let mut x = v.clone();
            match ablation {
                "gate_zero" => {
                    x.g = 0;
                    for h in &mut x.extra {
                        h.g = 0;
                    }
                }
                "slot_weights_zero" => {
                    for s in &mut x.slots {
                        s.1 = 0;
                    }
                    for h in &mut x.extra {
                        for s in &mut h.slots {
                            s.1 = 0;
                        }
                    }
                    x.coarse = kv_copy_coarse(&x.slots);
                    for h in &mut x.extra {
                        h.coarse = kv_copy_coarse(&h.slots);
                    }
                }
                "all_candidate_slots_removed" => {
                    x.slots.clear();
                    x.coarse = [0; 64];
                    for h in &mut x.extra {
                        h.slots.clear();
                        h.coarse = [0; 64];
                    }
                }
                _ => unreachable!(),
            }
            x
        });
        let cc: Vec<i32> = (0..64)
            .map(|c| {
                modified
                    .as_ref()
                    .map_or(raw_c[c], |v| v.mix_coarse(raw_c[c], c))
            })
            .collect();
        let fc = modified.as_ref().map(|v| v.fine(target_c));
        let ff: Vec<i32> = (0..64)
            .map(|fine| match (&modified, &fc) {
                (Some(v), Some(fcs)) => v.mix_fine(raw_f_target[fine], fcs, fine),
                _ => raw_f_target[fine],
            })
            .collect();
        let cl = loss_and_grad_64(&cc.try_into().unwrap(), target_c, m.cfg.loss_kind).0;
        let fl = loss_and_grad_64(&ff.try_into().unwrap(), target_f, m.cfg.loss_kind).0;
        let q48 = m
            .target_q48_mass_with_votes(
                &output.hidden_coarse_q15,
                &output.hidden_fine_q15,
                row.gold_id,
                modified.as_ref(),
            )
            .unwrap();
        assert!(q48 > 0);
        ablations.push(json!({"kind":ablation,
            "original_coarse_loss":cl,"original_fine_loss":fl,
            "original_ntp_loss":cl+fl,"target_q48_mass":q48,
            "loss_delta_from_original":(cl+fl) as i64-native_ntp as i64,
            "head0_gate":modified.as_ref().map(|v|v.g),
            "gate_sum":modified.as_ref().map(|v|v.gate_sum())}));
    }
    let votes = original_votes.as_ref();
    let weights = votes.map(|v| v.slots.clone()).unwrap_or_default();
    let weight_target: i64 = weights
        .iter()
        .filter(|&&(slot, _)| slot == gold_slot)
        .map(|&(_, p)| i64::from(p))
        .sum();
    let weight_rival: i64 = weights
        .iter()
        .filter(|&&(slot, _)| slot == rival_slot)
        .map(|&(_, p)| i64::from(p))
        .sum();
    let head0 = cache;
    // All 64 coarse cells are evaluated, not a target-selected or source-selected subset.
    // Only original next-token target is used for *evaluation*, never for choosing a score factor.
    let cells = 64usize;
    let admissible: Vec<bool> = (0..cells)
        .map(|c| {
            (0..64).any(|f| {
                let token = usize::from(m.vocab_inv[c * 64 + f]);
                token < m.cfg.vocab && (m.cfg.vocab == 1 || token != 0)
            })
        })
        .collect();
    assert!(admissible[target_c]);
    let coarse_raw_best = (0..cells)
        .filter(|&c| admissible[c] && c != target_c)
        .max_by_key(|&c| (raw_c[c], -(c as i64)))
        .unwrap();
    let raw_margin = i64::from(raw_c[target_c]) - i64::from(raw_c[coarse_raw_best]);
    let best_mixed = (0..cells)
        .filter(|&c| admissible[c] && c != target_c)
        .max_by_key(|&c| (voted_c[c], -(c as i64)))
        .unwrap();
    let mixed_margin = i64::from(voted_c[target_c]) - i64::from(voted_c[best_mixed]);
    let original_selected = (0..cells)
        .filter(|&c| admissible[c])
        .max_by_key(|&c| (voted_c[c], -(c as i64)))
        .unwrap();
    assert_eq!(original_selected, chosen);
    let all_gates = votes.map(|v| v.gates()).unwrap_or_default();
    let all_votes = votes.map(|v| v.coarse_all()).unwrap_or_default();
    let headcount = all_votes.len();
    assert_eq!(headcount, all_gates.len());
    assert!(headcount > 0);
    let pure_copy = (0..cells)
        .map(|c| all_votes.iter().map(|v| i64::from(v[c])).sum::<i64>())
        .collect::<Vec<_>>();
    let pure_copy_best = (0..cells)
        .filter(|&c| admissible[c] && c != target_c)
        .max_by_key(|&c| (pure_copy[c], -(c as i64)))
        .unwrap();
    let copy_margin = pure_copy[target_c] - pure_copy[pure_copy_best];
    let copy_top_cell = (0..cells)
        .filter(|&c| admissible[c])
        .max_by_key(|&c| (pure_copy[c], -(c as i64)))
        .unwrap();
    let top_copy_tied = (0..cells)
        .filter(|&c| admissible[c] && c != target_c)
        .any(|c| pure_copy[c] == pure_copy[target_c]);
    let mut counterfactual = Vec::new();
    for (num, den) in S52_FACTORS {
        let mut v = original_votes
            .clone()
            .expect("original native copy vote required");
        for sl in &mut v.slots {
            sl.1 = (i64::from(sl.1) * num / den).clamp(0, i64::from(i32::MAX)) as i32;
        }
        v.coarse = kv_copy_coarse(&v.slots);
        for h in &mut v.extra {
            for sl in &mut h.slots {
                sl.1 = (i64::from(sl.1) * num / den).clamp(0, i64::from(i32::MAX)) as i32;
            }
            h.coarse = kv_copy_coarse(&h.slots);
        }
        let cellscores = (0..cells)
            .map(|c| v.mix_coarse(raw_c[c], c))
            .collect::<Vec<_>>();
        let candidate = (0..cells)
            .filter(|&c| admissible[c])
            .max_by_key(|&c| (cellscores[c], -(c as i64)))
            .unwrap();
        let rival = (0..cells)
            .filter(|&c| admissible[c] && c != target_c)
            .max_by_key(|&c| (cellscores[c], -(c as i64)))
            .unwrap();
        let (loss, _) = loss_and_grad_64(
            &cellscores.clone().try_into().unwrap(),
            target_c,
            m.cfg.loss_kind,
        );
        if num == 1 && den == 1 {
            assert_eq!(
                cellscores, output.coarse_scores,
                "factor1 must be exact original native 64-cell mixed scores"
            );
            assert_eq!(candidate, chosen);
            assert_eq!(loss, original_coarse_loss);
        }
        counterfactual.push(json!({"factor_num":num,"factor_den":den,
            "factor":"".to_string()+&format!("{num}/{den}"),
            "selected_coarse":candidate,"target_cell_wins":candidate==target_c,
            "target_margin":i64::from(cellscores[target_c])-i64::from(cellscores[rival]),
            "target_cell_score":cellscores[target_c],
            "best_rival_coarse":rival,"best_rival_score":cellscores[rival],
            "original_native_coarse_loss":loss,
            "coarse_loss_delta":i128::from(loss)-i128::from(original_coarse_loss),
            "mixed_all_64":cellscores,
            "head0_gate_unchanged":v.g==head0.g}));
    }
    let source_to_copy = base_replay.sparse_positive && weight_target > 0;
    let category = if !source_to_copy {
        "source_not_transported"
    } else if copy_top_cell != target_c {
        "copy_cell_not_top1"
    } else if chosen != target_c {
        "copy_top1_raw_mixed_loses"
    } else if output.greedy_token != row.gold_id {
        "correct_coarse_wrong_fine"
    } else {
        "correct_next_token"
    };
    emit(
        json!({"stage":"coarse_margin","arm":arm,"panel":panel,"row_id":row_id,
        "source_context":row.context(),
        "source_key_lag":base_replay.source_key_lag,
        "original_gold_positive":base_replay.sparse_positive,
        "original_gold_copy_vote_positive":weight_target>0,
        "original_greedy_correct":output.greedy_token==row.gold_id,
        "original_full_next_token_loss":native_ntp,
        "original_coarse_loss":original_coarse_loss,
        "original_fine_loss":original_fine_loss,
        "target_coarse_cell":target_c,"selected_coarse_cell":chosen,
        "admissible_64":admissible,
        "raw_all_64":raw_c,"original_mixed_all_64":voted_c,
        "all_copy_heads_coarse_64":all_votes.iter().map(|x|x.to_vec()).collect::<Vec<_>>(),"all_copy_gates":all_gates,
        "copy_sum_all_64":pure_copy,
        "raw_best_rival":coarse_raw_best,
        "copy_best_rival":pure_copy_best,
        "mixed_best_rival":best_mixed,
        "raw_target_minus_rival":raw_margin,
        "copy_target_minus_rival":copy_margin,
        "original_mixed_target_minus_rival":mixed_margin,
        "copy_top1":copy_top_cell==target_c,
        "copy_target_tied_with_other":top_copy_tied,
        "classification":category,
        "whole_vote_factors":counterfactual,
        "exact_factor1_original_all64_parity":true}),
    );
    emit(
        json!({"stage":"readout","arm":arm,"panel":panel,"row_id":row_id,
        "article":row.article,"reverse":row.reverse,"swap":row.swap,
        "queried_side":row.side,"source_position_evaluation_only":true,
        "gold_id":row.gold_id,"rival_id":row.other_id,
        "gold_slot":gold_slot,"rival_slot":rival_slot,
        "target_coarse":target_c,"target_fine":target_f,
        "chosen_coarse":chosen,
        "coarse_choice_matches_target":chosen==target_c,
        "original_greedy":output.greedy_token,
        "greedy_correct":output.greedy_token==row.gold_id,
        "native_full_loss":native_ntp,
        "native_coarse_loss":original_coarse_loss,
        "native_fine_loss":original_fine_loss,
        "raw_target_coarse_score":raw_c[target_c],
        "mixed_target_coarse_score":output.coarse_scores[target_c],
        "raw_target_fine_score":raw_f_target[target_f],
        "mixed_target_fine_score":mixed_f_target[target_f],
        "gold_source_rank1":base_replay.rank==1,
        "gold_source_top8":base_replay.picked,
        "gold_source_positive":base_replay.sparse_positive,
        "gold_minus_rival_source_score":base_replay.score_gold-base_replay.score_other,
        "head0_gate":votes.map(|v|v.g),
        "head0_gate_preclamp":head0.g_pre,
        "all_gate_sum":votes.map(|v|v.gate_sum()),
        "copy_slot_count":weights.len(),
        "gold_target_copy_slot_weight":weight_target,
        "rival_target_copy_slot_weight":weight_rival,
        "source_target_head0_copy_vote_positive":weight_target>0,
        "source_rival_head0_copy_vote_positive":weight_rival>0,
        "copy_head0_selected":head0.picked,
        "copy_head0_q15_weights":head0.p,
        "copy_head0_cursor":head0.cursor,
        "copy_gate_all":votes.map(|v|v.gates()),
        "copy_slots_head0":weights,
        "copy_original_target_q48_mass":original_mass,
        "zero_copy_target_q48_mass":zero_mass,
        "ablations":ablations,
        "exact_all_64_coarse_scores_parity":true,
        "exact_all_64_chosen_fine_scores_parity":true,
        "exact_original_coarse_fine_loss_parity":true,
        "original_fast_prep_greedy_parity":true,
        "source_key_lag":base_replay.source_key_lag,
        "source_context":row.context(),
        "score_gold_minus_strongest":base_replay.score_gold-base_replay.strongest_wrong_score,
        "score_strongest_entry":base_replay.strongest_wrong_entry}),
    );
}

fn ordinary_tokens(tok: &ByteBpeTokenizer) -> Vec<Vec<u16>> {
    ORDINARY_HELDOUT
        .iter()
        .map(|x| {
            let t = tokenize(tok, x);
            assert!(t.len() > 2 && t.len() < 128);
            t
        })
        .collect()
}
fn ordinary_loss(m: &ButterflyV4Model, seqs: &[Vec<u16>]) -> u64 {
    seqs.iter()
        .map(|t| {
            let mut grad = ButterflyV4Grad::zeros_for(m);
            let mut mask = vec![0u8; t.len()];
            *mask.last_mut().unwrap() = 1;
            let (loss, n) = m.accumulate_sequence_grad(t, &mask, &mut grad).unwrap();
            assert_eq!(n, 1);
            loss
        })
        .sum()
}

fn default_ntp_gradient_for_rows(m: &ButterflyV4Model, rows: &[&Row]) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let mut total = 0u64;
    for row in rows {
        let mut tokens = row.ids.clone();
        tokens.push(row.gold_id);
        let mut mask = vec![0u8; tokens.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, count) = m.accumulate_sequence_grad(&tokens, &mask, &mut g).unwrap();
        assert_eq!(count, 1);
        total = total.checked_add(loss).unwrap();
    }
    (g, total)
}
fn original_native_gate_gradient(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
) -> ButterflyV4Grad {
    let mut out = ButterflyV4Grad::zeros_for(m);
    let src = source.g_kv.as_ref().unwrap();
    let dst = out.g_kv.as_mut().unwrap();
    dst.copy_w = src.copy_w.clone();
    dst.copy_b = src.copy_b.clone();
    dst.copy_w_x = src.copy_w_x.clone();
    dst.copy_b_x = src.copy_b_x.clone();
    out
}
fn original_native_coarse_gradient(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
) -> ButterflyV4Grad {
    let mut out = ButterflyV4Grad::zeros_for(m);
    out.g_coarse_centroids = source.g_coarse_centroids.clone();
    out.g_head_proj_coarse = source.g_head_proj_coarse.clone();
    out
}
fn native_grad_normalize_four(g: &mut ButterflyV4Grad) {
    let kv = g.g_kv.as_mut().unwrap();
    for v in [&mut kv.copy_w, &mut kv.copy_b] {
        for x in v.iter_mut() {
            *x /= 4;
        }
    }
    for v in kv.copy_w_x.iter_mut().chain(kv.copy_b_x.iter_mut()) {
        for x in v.iter_mut() {
            *x /= 4;
        }
    }
    for x in &mut g.g_coarse_centroids {
        *x /= 4;
    }
    for v in [
        &mut g.g_head_proj_coarse.b_in,
        &mut g.g_head_proj_coarse.diag_q12,
        &mut g.g_head_proj_coarse.b_out,
    ] {
        for x in v.iter_mut() {
            *x /= 4;
        }
    }
}
fn apply_wqwk_gradient_to(g: &mut ButterflyV4Grad, src: &ButterflyV4Grad) {
    let d = g.g_kv.as_mut().unwrap();
    let s = src.g_kv.as_ref().unwrap();
    d.wq = s.wq.clone();
    d.wk = s.wk.clone();
}
fn gate_flat(g: &ButterflyV4Grad) -> Vec<i64> {
    let kv = g.g_kv.as_ref().unwrap();
    let mut v = kv.copy_w.clone();
    v.extend_from_slice(&kv.copy_b);
    for x in &kv.copy_w_x {
        v.extend_from_slice(x);
    }
    for x in &kv.copy_b_x {
        v.extend_from_slice(x);
    }
    v
}
fn coarse_flat(g: &ButterflyV4Grad) -> Vec<i64> {
    let mut v = g.g_coarse_centroids.clone();
    v.extend_from_slice(&g.g_head_proj_coarse.b_in);
    v.extend_from_slice(&g.g_head_proj_coarse.diag_q12);
    v.extend_from_slice(&g.g_head_proj_coarse.b_out);
    v
}
fn gate_param_flat(m: &ButterflyV4Model) -> Vec<i16> {
    let kv = m.kv.as_ref().unwrap();
    let gate = kv.copy.as_ref().unwrap();
    let mut v = gate.w.clone();
    v.extend_from_slice(&gate.b_q14);
    for h in &gate.extra {
        v.extend_from_slice(&h.w);
        v.extend_from_slice(&h.b_q14);
    }
    v
}
fn coarse_param_flat(m: &ButterflyV4Model) -> Vec<i16> {
    let mut v = m.coarse_centroids.clone();
    v.extend_from_slice(&m.head_proj_coarse.b_in.shears);
    v.extend_from_slice(&m.head_proj_coarse.diag_q12);
    v.extend_from_slice(&m.head_proj_coarse.b_out.shears);
    v
}
fn original_coarse_loss(m: &ButterflyV4Model, rows: &[&Row]) -> u64 {
    rows.iter()
        .map(|row| {
            let mut sess = model_prefix_session(m, row);
            let probe = m
                .research_native_target_loss_probe(*row.ids.last().unwrap(), row.gold_id, &mut sess)
                .unwrap();
            assert_eq!(probe.loss, original_ntp_loss(m, row, row.gold_id));
            probe.coarse_loss
        })
        .sum()
}
fn original_fine_loss(m: &ButterflyV4Model, rows: &[&Row]) -> u64 {
    rows.iter()
        .map(|row| {
            let mut sess = model_prefix_session(m, row);
            let probe = m
                .research_native_target_loss_probe(*row.ids.last().unwrap(), row.gold_id, &mut sess)
                .unwrap();
            probe.fine_loss
        })
        .sum()
}
fn count_diff(x: &[i16], y: &[i16]) -> (usize, u128) {
    assert_eq!(x.len(), y.len());
    (
        x.iter().zip(y).filter(|(a, b)| a != b).count(),
        x.iter()
            .zip(y)
            .map(|(&a, &b)| u128::from((i64::from(a) - i64::from(b)).unsigned_abs()))
            .sum(),
    )
}
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S53 ORIGINAL_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), M);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let rows = corpus(&tok);
    let train8 = rows.iter().filter(|r| r.article == 0).collect::<Vec<_>>();
    let article1 = rows.iter().filter(|r| r.article == 1).collect::<Vec<_>>();
    let novel = identity_free_novel(&tok);
    let nrows = novel.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>();
    let heldout = ordinary_tokens(&tok);
    let calibration = S53_ORIGINAL_CALIBRATION
        .iter()
        .map(|s| tokenize(&tok, s))
        .collect::<Vec<_>>();
    assert_eq!(
        (
            rows.len(),
            nrows.len(),
            train8.len(),
            article1.len(),
            heldout.len(),
            calibration.len()
        ),
        (16, 16, 8, 8, 4, 4)
    );
    for s in S53_ORIGINAL_CALIBRATION {
        assert!(!ORDINARY_HELDOUT.contains(&s));
    }
    emit(
        json!({"stage":"input_seal","schema":"ncq001s53/original-gate-coarse-gradient/1",
        "model_sha256":M,"tokenizer_sha256":T,"s21_test_opened":false,
        "production_native_forward_unchanged":true,"checkpoint_written":false,
        "source_address_training":false,"arms":S53_ARMS,
        "native_steps":S53_STEPS,"optimizer_seed":53,
        "lr_q8":512,"wd_shift":20,"eps":16,
        "source_train8":8,"article1_heldout8":8,"novel16":16,
        "ordinary_heldout4":4,
        "ordinary_heldout_texts":ORDINARY_HELDOUT,
        "ordinary_calibration_texts":S53_ORIGINAL_CALIBRATION,
        "novel_contexts":novel.iter().enumerate().map(|(i,(t,r))|json!({
            "index":i,"text":t,"sha256":sha(&r.ids.iter()
            .flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())})).collect::<Vec<_>>(),
        "source_target_training_only":true,
        "all64_native_coarse_score_parity_required":true}),
    );
    let (raw_copy, raw_copy_loss) = gradient_for_rows(&model, &train8);
    let mut g_source = raw_copy;
    divide_gradient_four(&mut g_source);
    let (raw_default, raw_default_loss) = default_ntp_gradient_for_rows(&model, &train8);
    assert_eq!(raw_copy_loss, raw_default_loss);
    let mut g_gate = original_native_gate_gradient(&model, &raw_default);
    let mut g_coarse = original_native_coarse_gradient(&model, &raw_default);
    native_grad_normalize_four(&mut g_gate);
    native_grad_normalize_four(&mut g_coarse);
    let sg = flatten_gradient(&g_source);
    let gg = gate_flat(&g_gate);
    let cg = coarse_flat(&g_coarse);
    let rawgg = gate_flat(&raw_default);
    let rawcg = coarse_flat(&raw_default);
    let coarse_nz = cg.iter().filter(|&&v| v != 0).count();
    let gate_nz = gg.iter().filter(|&&v| v != 0).count();
    emit(json!({"stage":"gradient_seal",
        "original_default_native_train_loss":raw_default_loss,
        "original_research_copy_train_loss":raw_copy_loss,
        "source_gradient_nonzero":sg.iter().filter(|&&v|v!=0).count(),
        "native_default_gate_gradient_raw_nonzero":rawgg.iter().filter(|&&v|v!=0).count(),
        "native_default_coarse_gradient_raw_nonzero":rawcg.iter().filter(|&&v|v!=0).count(),
        "native_default_gate_gradient_normalized_nonzero":gate_nz,
        "native_default_coarse_gradient_normalized_nonzero":coarse_nz,
        "source_gradient_sha256":flat_hash(&sg),
        "gate_gradient_sha256":flat_hash(&gg),
        "coarse_gradient_sha256":flat_hash(&cg),
        "gradient_divisor":4,"source_address_gradient":false}));
    let mut gate_plus = g_gate.clone();
    apply_wqwk_gradient_to(&mut gate_plus, &g_source);
    let mut coarse_plus = g_coarse.clone();
    apply_wqwk_gradient_to(&mut coarse_plus, &g_source);
    let original_gate_param = gate_param_flat(&model);
    let original_coarse_param = coarse_param_flat(&model);
    for arm in S53_ARMS {
        let mut m = model.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        let grad = match arm {
            "zero" => ButterflyV4Grad::zeros_for(&m),
            "source_wqwk" => gradient_wq_wk_only(&m, &g_source, false),
            "gate_only" => g_gate.clone(),
            "gate_plus_wqwk" => gate_plus.clone(),
            "coarse_only" => g_coarse.clone(),
            "coarse_plus_wqwk" => coarse_plus.clone(),
            _ => unreachable!(),
        };
        for _ in 0..S53_STEPS {
            m.apply_adamw_step(&grad, &mut adam, 512, 20, 16, true, true, 53);
        }
        let train: u64 = train8
            .iter()
            .map(|r| original_ntp_loss(&m, r, r.gold_id))
            .sum();
        let article: u64 = article1
            .iter()
            .map(|r| original_ntp_loss(&m, r, r.gold_id))
            .sum();
        let novel_loss: u64 = nrows
            .iter()
            .map(|r| original_ntp_loss(&m, r, r.gold_id))
            .sum();
        let ordinary = ordinary_loss(&m, &heldout);
        let calibration_loss = ordinary_loss(&m, &calibration);
        let coarse_train = original_coarse_loss(&m, &train8);
        let fine_train = original_fine_loss(&m, &train8);
        assert_eq!(coarse_train + fine_train, train);
        let gchange = count_diff(&original_gate_param, &gate_param_flat(&m));
        let cchange = count_diff(&original_coarse_param, &coarse_param_flat(&m));
        emit(json!({"stage":"trained_model","arm":arm,"steps":S53_STEPS,
            "original_source_train8_ntp":train,
            "original_source_train8_coarse_loss":coarse_train,
            "original_source_train8_fine_loss":fine_train,
            "article1_heldout_ntp":article,
            "novel16_heldout_ntp":novel_loss,
            "ordinary_heldout_ntp":ordinary,
            "ordinary_calibration_secondary_ntp":calibration_loss,
            "copy_gate_parameter_changed_count_vs_original":gchange.0,
            "copy_gate_parameter_l1_vs_original":gchange.1.to_string(),
            "coarse_readout_parameter_changed_count_vs_original":cchange.0,
            "coarse_readout_parameter_l1_vs_original":cchange.1.to_string(),
            "original_wqwk_sha256":weight_hash(&m)}));
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        for (panel, rs) in [("s25_exposed", &rows), ("novel_unseen_context", &nrows)] {
            for (id, row) in rs.iter().enumerate() {
                diagnostic(&m, &prep, row, arm, panel, id);
            }
        }
        eprintln!("S53: original native gate/coarse credit arm {arm} complete");
    }
    emit(json!({"stage":"integrity_gate",
        "native_arms_completed":6,"native_steps_per_arm":128,
        "original_readout_observations":6*32,
        "source_address_gradient":false,"s21_test_opened":false,
        "default_gate_gradient_nonzero":gate_nz,
        "default_coarse_gradient_nonzero":coarse_nz,
        "original_full_native_loss_parity_required":true}));
}
fn main() {
    run();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn six_real_native_arms() {
        assert_eq!(S53_ARMS.len(), 6);
        assert_eq!(S53_STEPS, 128);
    }
    #[test]
    fn native_integer_head_zero() {
        assert_eq!(native_head_dot(&[0; 64], &[0; 64]), 0);
    }
}
