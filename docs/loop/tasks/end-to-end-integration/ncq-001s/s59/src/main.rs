//! S58 preregistered native fixed physical source key query-margin experiment.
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
const S59_STEPS: usize = 128;
const S59_ARMS: [&str; 4] = [
    "zero",
    "balanced_source",
    "second_source",
    "second_plus_readout_ordinary",
];
const S59_TRAIN_ARTICLES: [usize; 3] = [0, 2, 3];
const S59_HELDOUT_ARTICLES: [usize; 3] = [1, 4, 5];
const S59_EXTRA_ARTICLE: usize = 6;
const S52_FACTORS: [(i64, i64); 4] = [(0, 1), (1, 2), (1, 1), (2, 1)];
const S59_ORIGINAL_CALIBRATION: [&str; 4] = [
    "A narrow trail curled through the cedar forest",
    "The lantern flickered beside the window",
    "Several birds crossed the morning sky",
    "A wooden boat drifted near the shore",
];
const S59_EXTRA_ORDINARY: [&str; 12] = [
    "Evening shadows stretched across the quiet garden",
    "A silver train passed through the station",
    "Several clouds drifted beyond the ridge",
    "The small orchard bloomed after winter",
    "Warm sunlight reached the kitchen floor",
    "An old notebook rested on the desk",
    "The distant harbor welcomed the fishing boats",
    "Fresh snow covered the narrow village road",
    "A careful artist mixed colors beside the window",
    "Beneath the bridge a clear stream flowed",
    "A gentle breeze moved the tall grasses",
    "Many travelers crossed the stone courtyard",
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

fn identity_panel(tok: &ByteBpeTokenizer, articles: &[usize], rephrase: bool) -> Vec<Row> {
    let protocol = DialogueProtocol::literal_roles_v2(tok).unwrap();
    let encoder = protocol.bind(tok).unwrap();
    let mut rows = Vec::new();
    for &article in articles {
        assert!(article < ARTICLES);
        for reverse in [false, true] {
            for swap in [false, true] {
                for side in 0..2 {
                    if !rephrase {
                        rows.push(sample(tok, article, side, reverse, swap));
                        continue;
                    }
                    let source = passage(article, reverse, swap);
                    let actor = ACTORS[article * 2 + side];
                    let text = format!("{} Which item did {} carry?", source, actor);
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
                    let passage_ids = tokenize(tok, &format!(" {}", source));
                    let source_end = 4 + passage_ids.len();
                    assert_eq!(&ids[4..source_end], passage_ids);
                    let src_id = |which: usize| {
                        let actor = tokenize(tok, &format!(" {}", ACTORS[article * 2 + which]));
                        let val = tokenize(
                            tok,
                            &format!(" {}", VALUES[article * 2 + (which ^ usize::from(swap))]),
                        );
                        assert_eq!(val.len(), 1);
                        let actor_pos = 4 + one(&ids[4..source_end], &actor);
                        let val_pos = 4 + one(&ids[4..source_end], &val);
                        assert!(actor_pos + actor.len() < val_pos);
                        (val[0], val_pos)
                    };
                    let (gold_id, gold_step) = src_id(side);
                    let (other_id, other_step) = src_id(1 - side);
                    assert_ne!(gold_id, other_id);
                    let a = tokenize(tok, &format!(" {}", ACTORS[article * 2]));
                    let b = tokenize(tok, &format!(" {}", ACTORS[article * 2 + 1]));
                    assert_eq!(a.last(), b.last());
                    rows.push(Row {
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
                    });
                }
            }
        }
    }
    assert_eq!(rows.len(), 8 * articles.len());
    rows
}
fn original_coarse_fine_loss(m: &ButterflyV4Model, rows: &[Row]) -> (u64, u64, u64) {
    let mut coarse = 0u64;
    let mut fine = 0u64;
    let mut total = 0u64;
    for row in rows {
        let mut sess = model_prefix_session(m, row);
        let r = m
            .research_native_target_loss_probe(*row.ids.last().unwrap(), row.gold_id, &mut sess)
            .unwrap();
        assert_eq!(r.loss, r.coarse_loss + r.fine_loss);
        let ntp = original_ntp_loss(m, row, row.gold_id);
        assert_eq!(ntp, r.loss);
        coarse += r.coarse_loss;
        fine += r.fine_loss;
        total += r.loss;
    }
    assert_eq!(total, coarse + fine);
    (total, coarse, fine)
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
fn original_native_coarse_gradient(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
) -> ButterflyV4Grad {
    let mut out = ButterflyV4Grad::zeros_for(m);
    out.g_coarse_centroids = source.g_coarse_centroids.clone();
    out.g_head_proj_coarse = source.g_head_proj_coarse.clone();
    out
}
fn coarse_flat(g: &ButterflyV4Grad) -> Vec<i64> {
    let mut v = g.g_coarse_centroids.clone();
    v.extend_from_slice(&g.g_head_proj_coarse.b_in);
    v.extend_from_slice(&g.g_head_proj_coarse.diag_q12);
    v.extend_from_slice(&g.g_head_proj_coarse.b_out);
    v
}
fn original_native_fine_gradient(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
) -> ButterflyV4Grad {
    let mut out = ButterflyV4Grad::zeros_for(m);
    out.g_readout_emb = source.g_readout_emb.clone();
    out.g_head_proj_fine = source.g_head_proj_fine.clone();
    out
}
fn fine_flat(g: &ButterflyV4Grad) -> Vec<i64> {
    let mut v = g.g_readout_emb.clone();
    v.extend_from_slice(&g.g_head_proj_fine.b_in);
    v.extend_from_slice(&g.g_head_proj_fine.diag_q12);
    v.extend_from_slice(&g.g_head_proj_fine.b_out);
    v
}
fn original_calibration_gradient(
    m: &ButterflyV4Model,
    seqs: &[Vec<u16>],
) -> (ButterflyV4Grad, u64) {
    let mut g = ButterflyV4Grad::zeros_for(m);
    let mut total = 0u64;
    for seq in seqs {
        assert!(seq.len() > 2 && seq.len() < 128);
        let mut mask = vec![0u8; seq.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n) = m.accumulate_sequence_grad(seq, &mask, &mut g).unwrap();
        assert_eq!(n, 1);
        total = total.checked_add(loss).unwrap();
    }
    (g, total)
}
fn compose_fine(g: &mut ButterflyV4Grad, source: &ButterflyV4Grad, quarter: bool) {
    assert_eq!(g.g_readout_emb.len(), source.g_readout_emb.len());
    let d = if quarter { 4 } else { 1 };
    for (a, &b) in g.g_readout_emb.iter_mut().zip(&source.g_readout_emb) {
        *a = a
            .checked_add(b / d)
            .expect("checked original fine-head gradient mix");
    }
    for (dst, src) in [
        (&mut g.g_head_proj_fine.b_in, &source.g_head_proj_fine.b_in),
        (
            &mut g.g_head_proj_fine.diag_q12,
            &source.g_head_proj_fine.diag_q12,
        ),
        (
            &mut g.g_head_proj_fine.b_out,
            &source.g_head_proj_fine.b_out,
        ),
    ] {
        assert_eq!(dst.len(), src.len());
        for (a, &b) in dst.iter_mut().zip(src) {
            *a = a
                .checked_add(b / d)
                .expect("checked original fine-head projection mix");
        }
    }
}
fn compose_coarse(g: &mut ButterflyV4Grad, src: &ButterflyV4Grad) {
    g.g_coarse_centroids = src.g_coarse_centroids.clone();
    g.g_head_proj_coarse = src.g_head_proj_coarse.clone();
}

fn divide_source(g: &mut ButterflyV4Grad, divisor: i64) {
    let kv = g.g_kv.as_mut().unwrap();
    for l in [&mut kv.wq, &mut kv.wk] {
        for v in [&mut l.b_in, &mut l.diag_q12, &mut l.b_out] {
            for x in v.iter_mut() {
                *x /= divisor;
            }
        }
    }
}
fn dot_grad(x: &[i64], y: &[i64]) -> i128 {
    assert_eq!(x.len(), y.len());
    x.iter()
        .zip(y)
        .map(|(&a, &b)| i128::from(a) * i128::from(b))
        .sum()
}
fn normalized_wqwk(m: &ButterflyV4Model, rows: &[&Row], divisor: i64) -> (ButterflyV4Grad, u64) {
    let (mut g, loss) = gradient_for_rows(m, rows);
    divide_source(&mut g, divisor);
    (g, loss)
}
fn balanced_pair_source(
    m: &ButterflyV4Model,
    first: &ButterflyV4Grad,
    second: &ButterflyV4Grad,
) -> ButterflyV4Grad {
    let mut g = gradient_wq_wk_only(m, first, false);
    let out = g.g_kv.as_mut().unwrap();
    let x = second.g_kv.as_ref().unwrap();
    for (dst, src) in [(&mut out.wq, &x.wq), (&mut out.wk, &x.wk)] {
        for (a, b) in [
            (&mut dst.b_in, &src.b_in),
            (&mut dst.diag_q12, &src.diag_q12),
            (&mut dst.b_out, &src.b_out),
        ] {
            assert_eq!(a.len(), b.len());
            for (v, &w) in a.iter_mut().zip(b) {
                *v = v.checked_add(w).expect("balanced gradient checked sum") / 2;
            }
        }
    }
    g
}
fn scale_coarse(g: &mut ButterflyV4Grad, div: i64) {
    for v in [
        &mut g.g_coarse_centroids,
        &mut g.g_head_proj_coarse.b_in,
        &mut g.g_head_proj_coarse.diag_q12,
        &mut g.g_head_proj_coarse.b_out,
    ] {
        for x in v.iter_mut() {
            *x /= div;
        }
    }
}
fn scale_fine(g: &mut ButterflyV4Grad, div: i64) {
    for x in &mut g.g_readout_emb {
        *x /= div;
    }
    for v in [
        &mut g.g_head_proj_fine.b_in,
        &mut g.g_head_proj_fine.diag_q12,
        &mut g.g_head_proj_fine.b_out,
    ] {
        for x in v.iter_mut() {
            *x /= div;
        }
    }
}

#[derive(Clone)]
struct QueryPath {
    article: usize,
    reverse: bool,
    swap: bool,
    side: usize,
    actor_ids: Vec<u16>,
    passage_sha: String,
    last_actor_q: Vec<i32>,
    final_q: Vec<i32>,
    source_margin: i64,
    source_positive: bool,
    first_key: [i32; D],
    second_key: [i32; D],
    first_entry: usize,
    second_entry: usize,
    first_writer_step: usize,
    second_writer_step: usize,
    first_token: u16,
    second_token: u16,
    first_source_score: i32,
    second_source_score: i32,
    first_weight: i32,
    second_weight: i32,
}
fn state_hash(q: &[i32]) -> String {
    sha(&q.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<_>>())
}
fn emit_query_path(
    prep: &ButterflyV4Prepared,
    tok: &ByteBpeTokenizer,
    row: &Row,
    arm: &str,
    panel: &str,
    row_id: usize,
) -> QueryPath {
    let actor_ids = tokenize(tok, &format!(" {}", ACTORS[row.article * 2 + row.side]));
    assert!(actor_ids.len() >= 2);
    let actor_start = row.source_end + one(&row.ids[row.source_end..], &actor_ids);
    let actor_end = actor_start + actor_ids.len();
    assert!(actor_end <= row.ids.len());
    let passage_sha = sha(&row.ids[4..row.source_end]
        .iter()
        .flat_map(|x| x.to_le_bytes())
        .collect::<Vec<_>>());
    let mut session = prep.new_session();
    let mut actor_steps = Vec::new();
    for (i, &id) in row.ids.iter().enumerate() {
        prep.step_greedy(id, &mut session).unwrap();
        if (actor_start..actor_end).contains(&i) {
            let q = session.kv_last.as_ref().unwrap().q_out[..D].to_vec();
            actor_steps.push(json!({"query_position":i,"actor_bpe_id":id,
                "query64_sha256":state_hash(&q),
                "query64_squared_norm":dot_q(&q,&q).to_string(),
                "query64":q}));
        }
    }
    assert_eq!(actor_steps.len(), actor_ids.len());
    let final_q = session.kv_last.as_ref().unwrap().q_out[..D].to_vec();
    let last_q = actor_steps.last().unwrap()["query64"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_i64().unwrap() as i32)
        .collect::<Vec<_>>();

    let source = find_source_scores(&session, row);
    let mem = &session.kv_mem;
    let source0_step = if row.reverse {
        row.other_step.min(row.gold_step)
    } else {
        row.gold_step.min(row.other_step)
    };
    // Physical source keys are identified exclusively by their actual
    // provenance/write steps, never used in any optimizer gradient.
    let source1_step = row.gold_step.max(row.other_step);
    let source0_step = source0_step.min(source1_step);
    let first_entry = (mem.start..mem.keys.len())
        .find(|&i| mem.entry_step[i] == source0_step)
        .unwrap();
    let second_entry = (mem.start..mem.keys.len())
        .find(|&i| mem.entry_step[i] == source1_step)
        .unwrap();
    assert_ne!(first_entry, second_entry);
    let kfirst = mem.keys[first_entry];
    let ksecond = mem.keys[second_entry];
    let q: &[i32; D] = final_q.as_slice().try_into().unwrap();
    let sf = kv_score(q, &kfirst);
    let ss = kv_score(q, &ksecond);
    let cache = session.kv_last.as_ref().unwrap();
    let first_pos_weight = cache
        .picked
        .iter()
        .zip(&cache.p)
        .find(|&(&e, _)| e == first_entry)
        .map_or(0, |(_, &w)| w);
    let second_pos_weight = cache
        .picked
        .iter()
        .zip(&cache.p)
        .find(|&(&e, _)| e == second_entry)
        .map_or(0, |(_, &w)| w);
    let first_rank = 1
        + (mem.start..mem.keys.len())
            .filter(|&i| {
                let score = kv_score(q, &mem.keys[i]);
                score > sf || (score == sf && i < first_entry)
            })
            .count();
    let second_rank = 1
        + (mem.start..mem.keys.len())
            .filter(|&i| {
                let score = kv_score(q, &mem.keys[i]);
                score > ss || (score == ss && i < second_entry)
            })
            .count();
    let first_winner = sf > ss;
    let second_winner = ss > sf;
    let kn_first = dot_q(&kfirst, &kfirst);
    let kn_second = dot_q(&ksecond, &ksecond);
    let qn = dot_q(q, q);
    let raw_first = dot_q(q, &kfirst);
    let raw_second = dot_q(q, &ksecond);
    let valid_norms = kn_first > 0 && kn_second > 0 && qn > 0;
    let angular_first = if valid_norms {
        Some(raw_first as f64 / ((kn_first as f64 * qn as f64).sqrt()))
    } else {
        None
    };
    let angular_second = if valid_norms {
        Some(raw_second as f64 / ((kn_second as f64 * qn as f64).sqrt()))
    } else {
        None
    };
    let equal_norm_first = if valid_norms {
        Some(
            (raw_first as f64 / (kn_first as f64).sqrt())
                > (raw_second as f64 / (kn_second as f64).sqrt()),
        )
    } else {
        None
    };
    let key_cosine = if kn_first > 0 && kn_second > 0 {
        Some((dot_q(&kfirst, &ksecond) as f64) / ((kn_first as f64 * kn_second as f64).sqrt()))
    } else {
        None
    };
    let physical_margin = i64::from(sf) - i64::from(ss);
    emit(
        json!({"stage":"physical_source","arm":arm,"panel":panel,"row_id":row_id,
        "source_context":row.context(),
        "first_entry":first_entry,"second_entry":second_entry,
        "first_writer_step":source0_step,"second_writer_step":source1_step,
        "first_source_token":mem.tokens[first_entry],
        "second_source_token":mem.tokens[second_entry],
        "first_key64":kfirst.to_vec(),"second_key64":ksecond.to_vec(),
        "first_key_sha256":state_hash(&kfirst),
        "second_key_sha256":state_hash(&ksecond),
        "first_score":sf,"second_score":ss,
        "first_minus_second_score":physical_margin,
        "physical_first_strict_winner":first_winner,
        "physical_second_strict_winner":second_winner,
        "physical_source_score_tie":sf==ss,
        "first_sparse_weight":first_pos_weight,
        "second_sparse_weight":second_pos_weight,
        "first_source_rank":first_rank,"second_source_rank":second_rank,
        "query_final_sha256":state_hash(&final_q),
        "source_election_gold_positive":source.1,
        "source_election_gold_minus_other":source.0,
         "first_key_norm2":kn_first.to_string(),"second_key_norm2":kn_second.to_string(),
        "q_norm2":qn.to_string(),
        "first_raw_query_key_dot":raw_first.to_string(),
        "second_raw_query_key_dot":raw_second.to_string(),
        "first_key_norm_greater":kn_first>kn_second,
        "second_key_norm_greater":kn_second>kn_first,
        "key_cosine":key_cosine,
        "first_query_key_cosine":angular_first,
        "second_query_key_cosine":angular_second,
        "equal_norm_angular_first_preferred":equal_norm_first,
        "key_norm_nonzero":valid_norms,
        "counterfactual_not_original_serving":true,
        "exact_physical_native_kv_score":true}),
    );
    emit(
        json!({"stage":"query_path","arm":arm,"panel":panel,"row_id":row_id,
        "source_context":row.context(),"actor_bpe":actor_ids,
        "actor_start":actor_start,"actor_end_exclusive":actor_end,
        "source_passage_sha256":passage_sha,
        "actor_query_trace":actor_steps,"actor_suffix_q64":last_q,
        "prediction_q64":final_q,
        "prediction_q_sha256":state_hash(&final_q),
        "prediction_q_squared_norm":dot_q(&final_q,&final_q).to_string(),
        "source_gold_margin":source.0,"gold_source_positive":source.1}),
    );
    QueryPath {
        article: row.article,
        reverse: row.reverse,
        swap: row.swap,
        side: row.side,
        actor_ids,
        passage_sha,
        last_actor_q: last_q,
        final_q,
        source_margin: source.0,
        source_positive: source.1,
        first_key: kfirst,
        second_key: ksecond,
        first_entry,
        second_entry,
        first_writer_step: source0_step,
        second_writer_step: source1_step,
        first_token: mem.tokens[first_entry],
        second_token: mem.tokens[second_entry],
        first_source_score: sf,
        second_source_score: ss,
        first_weight: first_pos_weight,
        second_weight: second_pos_weight,
    }
}
fn dot_q(a: &[i32], b: &[i32]) -> i128 {
    a.iter()
        .zip(b)
        .map(|(&x, &y)| i128::from(x) * i128::from(y))
        .sum()
}
fn find_source_scores(
    s: &uor_r4_native_vector::butterfly_rotor_v4::ButterflyV4FastSession,
    row: &Row,
) -> (i64, bool) {
    let mem = &s.kv_mem;
    let gold = (mem.start..mem.keys.len())
        .find(|&i| mem.entry_step[i] == row.gold_step)
        .unwrap();
    let rival = (mem.start..mem.keys.len())
        .find(|&i| mem.entry_step[i] == row.other_step)
        .unwrap();
    assert_eq!(mem.tokens[gold], row.gold_id);
    assert_eq!(mem.tokens[rival], row.other_id);
    let cache = s.kv_last.as_ref().unwrap();
    let q: &[i32; D] = cache.q_out[..D].try_into().unwrap();
    let margin = i64::from(kv_score(q, &mem.keys[gold])) - i64::from(kv_score(q, &mem.keys[rival]));
    let positive = cache
        .picked
        .iter()
        .zip(&cache.p)
        .any(|(&e, &w)| e == gold && w > 0);
    (margin, positive)
}
fn emit_actor_pair(a: &QueryPath, b: &QueryPath, arm: &str, panel: &str, index: usize) {
    assert_eq!(
        (a.article, a.reverse, a.swap),
        (b.article, b.reverse, b.swap)
    );
    assert_eq!((a.side, b.side), (0, 1));
    assert_eq!(a.passage_sha, b.passage_sha);
    assert_ne!(a.actor_ids, b.actor_ids);
    assert_eq!(a.actor_ids.last(), b.actor_ids.last());
    assert_eq!(a.first_key, b.first_key, "physical first key unchanged");
    assert_eq!(a.second_key, b.second_key, "physical second key unchanged");
    assert_eq!(a.first_writer_step, b.first_writer_step);
    assert_eq!(a.second_writer_step, b.second_writer_step);
    assert_eq!(
        (a.first_entry, a.second_entry),
        (b.first_entry, b.second_entry)
    );
    assert_eq!(
        (a.first_token, a.second_token),
        (b.first_token, b.second_token)
    );
    let first0 = a.first_source_score;
    let second0 = a.second_source_score;
    let first1 = b.first_source_score;
    let second1 = b.second_source_score;
    let physical_m0 = i64::from(first0) - i64::from(second0);
    let physical_m1 = i64::from(first1) - i64::from(second1);
    let first_winner0 = physical_m0 > 0;
    let second_winner0 = physical_m0 < 0;
    let first_winner1 = physical_m1 > 0;
    let second_winner1 = physical_m1 < 0;
    let winner_switch = (first_winner0 && second_winner1) || (second_winner0 && first_winner1);
    let mid = std::array::from_fn::<i32, D, _>(|i| {
        ((i64::from(a.final_q[i]) + i64::from(b.final_q[i])) / 2) as i32
    });
    let midpoint_first = kv_score(&mid, &a.first_key);
    let midpoint_second = kv_score(&mid, &a.second_key);
    let raw_dot = (0..D)
        .map(|i| {
            (i128::from(b.final_q[i]) - i128::from(a.final_q[i]))
                * (i128::from(a.first_key[i]) - i128::from(a.second_key[i]))
        })
        .sum::<i128>();

    let diff_actor = a
        .last_actor_q
        .iter()
        .zip(&b.last_actor_q)
        .filter(|(x, y)| x != y)
        .count();
    let diff_final = a
        .final_q
        .iter()
        .zip(&b.final_q)
        .filter(|(x, y)| x != y)
        .count();
    let actor_l1 = a
        .last_actor_q
        .iter()
        .zip(&b.last_actor_q)
        .map(|(&x, &y)| u128::from((i64::from(x) - i64::from(y)).unsigned_abs()))
        .sum::<u128>();
    let final_l1 = a
        .final_q
        .iter()
        .zip(&b.final_q)
        .map(|(&x, &y)| u128::from((i64::from(x) - i64::from(y)).unsigned_abs()))
        .sum::<u128>();
    let dot = dot_q(&a.final_q, &b.final_q);
    let aa = dot_q(&a.final_q, &a.final_q);
    let bb = dot_q(&b.final_q, &b.final_q);
    let cosine = if aa > 0 && bb > 0 {
        Some(dot as f64 / ((aa as f64 * bb as f64).sqrt()))
    } else {
        None
    };
    emit(
        json!({"stage":"query_pair","arm":arm,"panel":panel,"pair_id":index,
        "article":a.article,"reverse":a.reverse,"swap":a.swap,
        "actor0_bpe":a.actor_ids,"actor1_bpe":b.actor_ids,
        "same_source_passage":true,"different_actor_bpe":true,
        "shared_last_actor_bpe":true,
        "after_shared_suffix_q_different_coords":diff_actor,
        "after_shared_suffix_q_l1":actor_l1.to_string(),
        "prediction_q_different_coords":diff_final,
        "prediction_q_l1":final_l1.to_string(),
        "prediction_q_dot":dot.to_string(),
        "prediction_q0_norm2":aa.to_string(),
        "prediction_q1_norm2":bb.to_string(),
        "prediction_q_cosine":cosine,
        "q0_sha256":state_hash(&a.final_q),"q1_sha256":state_hash(&b.final_q),
        "actor0_gold_source_margin":a.source_margin,
        "actor1_gold_source_margin":b.source_margin,
        "original_source_score_sign_flip":(a.source_margin>0)!=(b.source_margin>0),
        "actor0_gold_source_positive":a.source_positive,
        "actor1_gold_source_positive":b.source_positive,
        "first_key_identical_between_queries":true,
        "second_key_identical_between_queries":true,
        "first_entry":a.first_entry,"second_entry":a.second_entry,
        "first_writer_step":a.first_writer_step,"second_writer_step":a.second_writer_step,
        "first_token":a.first_token,"second_token":a.second_token,
        "first_key_sha256":state_hash(&a.first_key),
        "second_key_sha256":state_hash(&a.second_key),
        "actor0_first_score":first0,"actor0_second_score":second0,
        "actor1_first_score":first1,"actor1_second_score":second1,
        "actor0_physical_first_minus_second":physical_m0,
        "actor1_physical_first_minus_second":physical_m1,
        "query_swap_physical_margin_delta":physical_m1-physical_m0,
        "physical_source_winner_switch":winner_switch,
        "first_source_winner_actor0":first_winner0,
        "second_source_winner_actor0":second_winner0,
        "first_source_winner_actor1":first_winner1,
        "second_source_winner_actor1":second_winner1,
        "actor0_first_sparse_weight":a.first_weight,
        "actor0_second_sparse_weight":a.second_weight,
        "actor1_first_sparse_weight":b.first_weight,
        "actor1_second_sparse_weight":b.second_weight,
        "query_midpoint64":mid.to_vec(),
        "midpoint_first_score":midpoint_first,
        "midpoint_second_score":midpoint_second,
        "midpoint_first_minus_second":i64::from(midpoint_first)-i64::from(midpoint_second),
        "raw_query_difference_dot_key_difference":raw_dot.to_string(),
        "physical_source_order_unchanged":true}),
    );
}

fn reorder_source_pair(a: &QueryPath, b: &QueryPath, arm: &str, panel: &str, pair_id: usize) {
    assert_eq!((a.article, a.side, a.swap), (b.article, b.side, b.swap));
    assert!(!a.reverse && b.reverse);
    assert_ne!(a.passage_sha, b.passage_sha);
    assert_eq!(a.first_token, b.second_token);
    assert_eq!(a.second_token, b.first_token);
    let side0_norm_normal = dot_q(&a.first_key, &a.first_key);
    let side0_norm_reverse = dot_q(&b.second_key, &b.second_key);
    let side1_norm_normal = dot_q(&a.second_key, &a.second_key);
    let side1_norm_reverse = dot_q(&b.first_key, &b.first_key);
    emit(
        json!({"stage":"reorder_pair","arm":arm,"panel":panel,"pair_id":pair_id,
        "article":a.article,"queried_side":a.side,"swap":a.swap,
        "normal_reverse":a.reverse,"reordered_reverse":b.reverse,
        "same_actor_value_tokens_across_reversal":true,
        "passage_context_changes":true,
        "normal_source_passage_sha256":a.passage_sha,
        "reverse_source_passage_sha256":b.passage_sha,
        "side0_value_token":a.first_token,"side1_value_token":a.second_token,
        "side0_normal_writer_step":a.first_writer_step,
        "side0_reverse_writer_step":b.second_writer_step,
        "side1_normal_writer_step":a.second_writer_step,
        "side1_reverse_writer_step":b.first_writer_step,
        "side0_norm2_normal":side0_norm_normal.to_string(),
        "side0_norm2_reverse":side0_norm_reverse.to_string(),
        "side1_norm2_normal":side1_norm_normal.to_string(),
        "side1_norm2_reverse":side1_norm_reverse.to_string(),
        "side0_score_normal":a.first_source_score,
        "side0_score_reverse":b.second_source_score,
        "side1_score_normal":a.second_source_score,
        "side1_score_reverse":b.first_source_score,
        "side0_key_norm_changes_with_order":side0_norm_normal!=side0_norm_reverse,
        "side1_key_norm_changes_with_order":side1_norm_normal!=side1_norm_reverse,
        "original_order_physical_first_margin":
            i64::from(a.first_source_score)-i64::from(a.second_source_score),
        "reversed_order_physical_first_margin":
            i64::from(b.first_source_score)-i64::from(b.second_source_score),
        "both_query_and_key_contexts_change_under_reordering":true}),
    );
}
fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S56 ORIGINAL_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    const M: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&mb), M);
    assert_eq!(sha(&tb), T);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), M);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let train = identity_panel(&tok, &S59_TRAIN_ARTICLES, false);
    let heldout = identity_panel(&tok, &S59_HELDOUT_ARTICLES, false);
    let extra = identity_panel(&tok, &[S59_EXTRA_ARTICLE], false);
    let lexical = identity_panel(&tok, &[1, 4, 5, 6], true);
    let ordinary4 = ordinary_tokens(&tok);
    let mut ordinary16 = ordinary4.clone();
    for sentence in S59_EXTRA_ORDINARY {
        let ts = tokenize(&tok, sentence);
        assert!(ts.len() > 2 && ts.len() < 128);
        ordinary16.push(ts);
    }
    let calibration = S59_ORIGINAL_CALIBRATION
        .iter()
        .map(|s| tokenize(&tok, s))
        .collect::<Vec<_>>();
    assert_eq!(
        (
            train.len(),
            heldout.len(),
            extra.len(),
            lexical.len(),
            ordinary4.len(),
            ordinary16.len(),
            calibration.len()
        ),
        (24, 24, 8, 32, 4, 16, 4)
    );
    assert!(S59_ORIGINAL_CALIBRATION
        .iter()
        .all(|s| !ORDINARY_HELDOUT.contains(s) && !S59_EXTRA_ORDINARY.contains(s)));
    let first = train
        .iter()
        .filter(|r| r.side == usize::from(r.reverse))
        .collect::<Vec<_>>();
    let second = train
        .iter()
        .filter(|r| r.side != usize::from(r.reverse))
        .collect::<Vec<_>>();
    assert_eq!((first.len(), second.len()), (12, 12));
    for i in 0..12 {
        assert_eq!(
            (first[i].article, first[i].reverse, first[i].swap),
            (second[i].article, second[i].reverse, second[i].swap)
        );
        assert_ne!(first[i].side, second[i].side);
        assert_eq!(
            &first[i].ids[4..first[i].source_end],
            &second[i].ids[4..second[i].source_end]
        );
    }
    let training_actor_names = S59_TRAIN_ARTICLES
        .iter()
        .flat_map(|&i| [ACTORS[2 * i], ACTORS[2 * i + 1]])
        .collect::<Vec<_>>();
    let heldout_actor_names = S59_HELDOUT_ARTICLES
        .iter()
        .flat_map(|&i| [ACTORS[2 * i], ACTORS[2 * i + 1]])
        .collect::<Vec<_>>();
    assert!(training_actor_names
        .iter()
        .all(|x| !heldout_actor_names.contains(x)));
    let training_values = S59_TRAIN_ARTICLES
        .iter()
        .flat_map(|&i| [VALUES[2 * i], VALUES[2 * i + 1]])
        .collect::<Vec<_>>();
    let heldout_values = S59_HELDOUT_ARTICLES
        .iter()
        .flat_map(|&i| [VALUES[2 * i], VALUES[2 * i + 1]])
        .collect::<Vec<_>>();
    assert!(training_values.iter().all(|x| !heldout_values.contains(x)));
    let seal = |rows: &[Row]| {
        rows.iter()
            .map(|r| {
                json!({"article":r.article,
        "side":r.side,"reverse":r.reverse,"swap":r.swap,
        "target":r.gold_id,"prefix_sha256":sha(&r.ids.iter()
        .flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())})
            })
            .collect::<Vec<_>>()
    };
    emit(
        json!({"stage":"input_seal","schema":"ncq001s59/keynorm-writer-position/1",
            "model_sha256":M,"tokenizer_sha256":T,
            "s21_test_opened":false,"production_forward_unchanged":true,
            "source_address_training":false,"checkpoint_written":false,
            "arms":S59_ARMS,"native_steps":S59_STEPS,"lr_q8":512,"wd_shift":20,"eps":16,"seed":59,
            "train_articles":S59_TRAIN_ARTICLES,"heldout_articles":S59_HELDOUT_ARTICLES,
            "extra_article":S59_EXTRA_ARTICLE,"train_rows":24,
            "strict_heldout_rows":24,"extra_rows":8,"lexical_heldout_rows":32,
            "training_actor_names":training_actor_names,
            "strict_heldout_actor_names":heldout_actor_names,
            "training_values":training_values,"strict_heldout_values":heldout_values,
            "ordinary_calibration_texts":S59_ORIGINAL_CALIBRATION,
            "original_ordinary_heldout_texts":ORDINARY_HELDOUT,
            "extra_ordinary_heldout_texts":S59_EXTRA_ORDINARY,
            "train_contexts":seal(&train),
            "strict_heldout_contexts":seal(&heldout),
            "extra_identity_contexts":seal(&extra),
            "lexical_heldout_contexts":seal(&lexical),
            "first_presented_train_rows":12,"second_presented_train_rows":12
        }),
    );
    let both = train.iter().collect::<Vec<_>>();
    let (g_historical, loss_historical) = normalized_wqwk(&model, &both, 12);
    let (g_first, loss_first) = normalized_wqwk(&model, &first, 6);
    let (g_second, loss_second) = normalized_wqwk(&model, &second, 6);
    assert_eq!(loss_historical, loss_first + loss_second);
    let g_balanced = balanced_pair_source(&model, &g_first, &g_second);
    let vfirst = flatten_gradient(&g_first);
    let vsecond = flatten_gradient(&g_second);
    let vbal = flatten_gradient(&g_balanced);
    let vhist = flatten_gradient(&g_historical);
    let nfirst = dot_grad(&vfirst, &vfirst);
    let nsecond = dot_grad(&vsecond, &vsecond);
    let cross = dot_grad(&vfirst, &vsecond);
    let nbal = dot_grad(&vbal, &vbal);
    let cosine = cross as f64 / ((nfirst as f64 * nsecond as f64).sqrt());
    let norm_ratio = (nbal as f64).sqrt() / ((nfirst as f64).sqrt() + (nsecond as f64).sqrt());
    let mismatch = vbal.iter().zip(&vhist).filter(|(a, b)| a != b).count();
    let mut per_pair = Vec::new();
    for i in 0..12 {
        let (a, la) = normalized_wqwk(&model, &[first[i]], 1);
        let (b, lb) = normalized_wqwk(&model, &[second[i]], 1);
        let va = flatten_gradient(&a);
        let vb = flatten_gradient(&b);
        per_pair.push(json!({"index":i,"article":first[i].article,
            "reverse":first[i].reverse,"swap":first[i].swap,
            "first_loss":la,"second_loss":lb,
            "first_sha256":flat_hash(&va),"second_sha256":flat_hash(&vb),
            "first_squared_norm":dot_grad(&va,&va).to_string(),
            "second_squared_norm":dot_grad(&vb,&vb).to_string(),
            "paired_dot":dot_grad(&va,&vb).to_string()}));
    }
    let (raw_default, default_loss) = default_ntp_gradient_for_rows(&model, &both);
    assert_eq!(default_loss, loss_historical);
    let mut coarse = original_native_coarse_gradient(&model, &raw_default);
    let mut fine = original_native_fine_gradient(&model, &raw_default);
    scale_coarse(&mut coarse, 12);
    scale_fine(&mut fine, 12);
    let (ordinary_raw, ordinary_calibration_gradient_loss) =
        original_calibration_gradient(&model, &calibration);
    let mut ordinary_fine = original_native_fine_gradient(&model, &ordinary_raw);
    scale_fine(&mut ordinary_fine, 4);
    let coarse_vec = coarse_flat(&coarse);
    let fine_vec = fine_flat(&fine);
    let ordinary_vec = fine_flat(&ordinary_fine);
    emit(json!({"stage":"gradient_seal",
        "source_train24_original_loss":loss_historical,
        "first_subset12_original_loss":loss_first,
        "second_subset12_original_loss":loss_second,
        "ordinary_calibration_original_loss":ordinary_calibration_gradient_loss,
        "source_divisor":12,"subset_divisor":6,"balanced_halving_divisor":2,
        "original_source_wqwk_nonzero":vhist.iter().filter(|&&x|x!=0).count(),
        "first_source_nonzero":vfirst.iter().filter(|&&x|x!=0).count(),
        "second_source_nonzero":vsecond.iter().filter(|&&x|x!=0).count(),
         "balanced_source_nonzero":vbal.iter().filter(|&&x|x!=0).count(),





        "original_source_sha256":flat_hash(&vhist),
        "first_source_sha256":flat_hash(&vfirst),
        "second_source_sha256":flat_hash(&vsecond),
        "balanced_source_sha256":flat_hash(&vbal),
        "first_squared_norm":nfirst.to_string(),
        "second_squared_norm":nsecond.to_string(),
        "cross_dot":cross.to_string(),"balanced_squared_norm":nbal.to_string(),
        "cross_cosine":cosine,"balanced_norm_ratio":norm_ratio,
        "balanced_historical_rounding_mismatch_count":mismatch,
        "paired_first_second_original_gradients":per_pair,
        "coarse_nonzero":coarse_vec.iter().filter(|&&x|x!=0).count(),
        "fine_nonzero":fine_vec.iter().filter(|&&x|x!=0).count(),
        "ordinary_fine_nonzero":ordinary_vec.iter().filter(|&&x|x!=0).count(),
        "coarse_sha256":flat_hash(&coarse_vec),"fine_sha256":flat_hash(&fine_vec),
        "ordinary_fine_sha256":flat_hash(&ordinary_vec),
        "source_address_gradient":false}));
    let mut g_second_readout = gradient_wq_wk_only(&model, &g_second, false);
    compose_coarse(&mut g_second_readout, &coarse);
    compose_fine(&mut g_second_readout, &fine, false);
    compose_fine(&mut g_second_readout, &ordinary_fine, true);
    for arm in S59_ARMS {
        let mut m = model.clone();
        let mut adam = ButterflyV4AdamState::zeros_for(&m);
        let grad = match arm {
            "zero" => ButterflyV4Grad::zeros_for(&m),
            "balanced_source" => g_balanced.clone(),
            "second_source" => gradient_wq_wk_only(&m, &g_second, false),
            "second_plus_readout_ordinary" => g_second_readout.clone(),
            _ => unreachable!(),
        };
        for _ in 0..S59_STEPS {
            m.apply_adamw_step(&grad, &mut adam, 512, 20, 16, true, true, 59);
        }
        let trainloss = original_coarse_fine_loss(&m, &train);
        let heldoutloss = original_coarse_fine_loss(&m, &heldout);
        let extraloss = original_coarse_fine_loss(&m, &extra);
        let lexicalloss = original_coarse_fine_loss(&m, &lexical);
        let heldout4 = ordinary_loss(&m, &ordinary4);
        let heldout16 = ordinary_loss(&m, &ordinary16);
        let calibration_loss = ordinary_loss(&m, &calibration);
        emit(json!({"stage":"trained_model","arm":arm,"steps":S59_STEPS,
            "source_train24_total":trainloss.0,"source_train24_coarse":trainloss.1,
            "source_train24_fine":trainloss.2,
            "strict_heldout24_total":heldoutloss.0,"strict_heldout24_coarse":heldoutloss.1,
            "strict_heldout24_fine":heldoutloss.2,
            "extra_identity8_total":extraloss.0,"extra_identity8_coarse":extraloss.1,
            "extra_identity8_fine":extraloss.2,
            "lexical_heldout32_total":lexicalloss.0,
            "lexical_heldout32_coarse":lexicalloss.1,
            "lexical_heldout32_fine":lexicalloss.2,
            "original_ordinary4_heldout_ntp":heldout4,
            "extended_ordinary16_heldout_ntp":heldout16,
            "ordinary_calibration_train_ntp":calibration_loss,
            "wqwk_sha256":weight_hash(&m)}));
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        for (panel, rows) in [
            ("source_train24", &train),
            ("strict_heldout24", &heldout),
            ("extra_identity8", &extra),
            ("lexical_heldout32", &lexical),
        ] {
            let mut snaps = Vec::new();
            for (id, row) in rows.iter().enumerate() {
                diagnostic(&m, &prep, row, arm, panel, id);
                snaps.push(emit_query_path(&prep, &tok, row, arm, panel, id));
            }
            for (i, pair) in snaps.chunks_exact(2).enumerate() {
                emit_actor_pair(&pair[0], &pair[1], arm, panel, i);
            }
            for (article_index, group) in snaps.chunks_exact(8).enumerate() {
                for j in 0..4 {
                    reorder_source_pair(
                        &group[j],
                        &group[j + 4],
                        arm,
                        panel,
                        article_index * 4 + j,
                    );
                }
            }
        }
        eprintln!("S59: original native key-norm/writer-position arm {arm} complete");
    }
    emit(json!({"stage":"integrity_gate","native_arms_completed":4,
        "native_steps_per_arm":128,"original_model_readouts":4*88,
        "strict_heldout_identity_count":3,"train_identity_count":3,
        "original_ordinary_heldout4":4,"ordinary_extended_heldout16":16,
         "query_pair_gradient_count":12,
        "query_path_rows":352,"query_pair_rows":176,"physical_source_rows":352,"reorder_pair_rows":176,
        "source_address_training":false,"s21_test_opened":false}));
}
fn main() {
    run();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn four_registered_arms_and_data_split() {
        assert_eq!(S59_ARMS.len(), 4);
        assert_eq!(S59_STEPS, 128);
        for x in S59_TRAIN_ARTICLES {
            assert!(!S59_HELDOUT_ARTICLES.contains(&x));
        }
    }
    #[test]
    fn original_native_integer_dot_zero() {
        assert_eq!(native_head_dot(&[0; 64], &[0; 64]), 0);
    }
}
