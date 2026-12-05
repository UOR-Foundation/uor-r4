//! S51 preregistered original native coarse-cell copying and ordinary-text credit Pareto.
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
const S51_STEPS: usize = 128;
const S51_ARMS: [&str; 6] = [
    "zero",
    "source_only",
    "source_plus_ordinary_quarter",
    "source_plus_ordinary_equal",
    "ordinary_only",
    "source_reverse",
];
const S51_NOVEL_ARTICLES: [usize; 4] = [2, 3, 4, 5];
const ORDINARY_CALIBRATION: [&str; 4] = [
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
    for (index, &article) in S51_NOVEL_ARTICLES.iter().enumerate() {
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

fn ordinary_copy_gradient(m: &ButterflyV4Model, seqs: &[Vec<u16>]) -> (ButterflyV4Grad, u64) {
    let mut grad = ButterflyV4Grad::zeros_for(m);
    grad.g_kv.as_mut().unwrap().trunk = true;
    let mut total = 0u64;
    for seq in seqs {
        assert!(seq.len() > 2 && seq.len() < 128);
        let mut mask = vec![0u8; seq.len()];
        *mask.last_mut().unwrap() = 1;
        let (loss, n, _) = m
            .accumulate_sequence_grad_credit_mode_with_evidence(
                seq,
                &mask,
                &mut grad,
                PredictionCreditMode::CopyOnly,
            )
            .unwrap();
        assert_eq!(n, 1);
        total += loss;
    }
    (grad, total)
}
fn combine_wqwk(
    m: &ButterflyV4Model,
    source: &ButterflyV4Grad,
    ordinary: &ButterflyV4Grad,
    ordinary_divisor: i64,
) -> ButterflyV4Grad {
    assert!(ordinary_divisor == 1 || ordinary_divisor == 4);
    let mut result = gradient_wq_wk_only(m, source, false);
    let rk = result.g_kv.as_mut().unwrap();
    let ok = ordinary.g_kv.as_ref().unwrap();
    for (r, o) in [(&mut rk.wq, &ok.wq), (&mut rk.wk, &ok.wk)] {
        for (rs, os) in [
            (&mut r.b_in, &o.b_in),
            (&mut r.diag_q12, &o.diag_q12),
            (&mut r.b_out, &o.b_out),
        ] {
            assert_eq!(rs.len(), os.len());
            for (x, &y) in rs.iter_mut().zip(os) {
                *x = x
                    .checked_add(y / ordinary_divisor)
                    .expect("checked integer S51 gradient mix");
            }
        }
    }
    result
}

fn run() {
    let args: Vec<String> = std::env::args().collect();
    assert_eq!(args.len(), 3, "S51 ORIGINAL_CHECKPOINT TOKENIZER");
    let mb = fs::read(&args[1]).unwrap();
    let tb = fs::read(&args[2]).unwrap();
    const M_SHA: &str = "672d5f377e30943fea68277b8f37ad6841151a1bcabf973d4d0cc2c4c1f38e1e";
    const T_SHA: &str = "a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377";
    assert_eq!(sha(&mb), M_SHA);
    assert_eq!(sha(&tb), T_SHA);
    let model = ButterflyV4Model::from_bytes(&mb).unwrap();
    assert_eq!(sha(&model.to_bytes()), M_SHA);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&tb).unwrap();
    let rows = corpus(&tok);
    let train8 = rows.iter().filter(|r| r.article == 0).collect::<Vec<_>>();
    let article1 = rows.iter().filter(|r| r.article == 1).collect::<Vec<_>>();
    let novel = identity_free_novel(&tok);
    let novel_rows = novel.iter().map(|(_, r)| r.clone()).collect::<Vec<_>>();
    let heldout = ordinary_tokens(&tok);
    let calibration = ORDINARY_CALIBRATION
        .iter()
        .map(|s| tokenize(&tok, s))
        .collect::<Vec<_>>();
    assert_eq!(
        (
            rows.len(),
            novel_rows.len(),
            train8.len(),
            article1.len(),
            heldout.len(),
            calibration.len()
        ),
        (16, 16, 8, 8, 4, 4)
    );
    for sentence in ORDINARY_CALIBRATION {
        assert!(!ORDINARY_HELDOUT.contains(&sentence));
    }
    emit(
        json!({"stage":"input_seal","schema":"ncq001s51/coarse-source-ordinary-pareto/1",
        "model_sha256":M_SHA,"tokenizer_sha256":T_SHA,
        "s21_test_opened":false,"source_address_gradient":false,
        "original_forward_untouched":true,"checkpoint_promoted":false,
        "arms":S51_ARMS,"original_optimizer_steps":S51_STEPS,
        "adam_seed":51,"lr_q8":512,"wd_shift":20,"eps":16,
        "original_source_train8":8,"original_article1_eval8":8,
        "novel_contexts":novel.iter().enumerate().map(|(i,(t,r))|json!({
            "index":i,"text":t,"sha256":sha(&r.ids.iter()
            .flat_map(|x|x.to_le_bytes()).collect::<Vec<_>>())})).collect::<Vec<_>>(),
        "ordinary_training_texts":ORDINARY_CALIBRATION,
        "ordinary_independent_heldout_texts":ORDINARY_HELDOUT,
        "ordinary_copy_gradient_divisor":4,
        "mixed_ordinary_coefficients":["0","1/4","1"],
        "readout_panels":["s25_exposed","novel_unseen_context"],
        "readout_ablations":["gate_zero","slot_weights_zero","all_candidate_slots_removed"]}),
    );
    let (src_raw, src_loss) = gradient_for_rows(&model, &train8);
    let mut src = src_raw;
    divide_gradient_four(&mut src);
    let (ord_raw, ord_loss) = ordinary_copy_gradient(&model, &calibration);
    let mut ord = ord_raw;
    divide_gradient_four(&mut ord);
    let source_vec = flatten_gradient(&src);
    let ordinary_vec = flatten_gradient(&ord);
    let quarter = combine_wqwk(&model, &src, &ord, 4);
    let equal = combine_wqwk(&model, &src, &ord, 1);
    emit(json!({"stage":"gradient_seal","source_train_loss":src_loss,
        "ordinary_calibration_train_loss":ord_loss,
        "source_nz":source_vec.iter().filter(|&&x|x!=0).count(),
        "ordinary_nz":ordinary_vec.iter().filter(|&&x|x!=0).count(),
        "source_sha256":flat_hash(&source_vec),
        "ordinary_sha256":flat_hash(&ordinary_vec),
        "quarter_sha256":flat_hash(&flatten_gradient(&quarter)),
        "equal_sha256":flat_hash(&flatten_gradient(&equal)),
        "source_divisor":4,"ordinary_divisor":4,
        "ordinary_quarter_divisor":4,
        "original_target_only":true}));
    for arm in S51_ARMS {
        let mut m = model.clone();
        let mut state = ButterflyV4AdamState::zeros_for(&m);
        let grad = match arm {
            "zero" => ButterflyV4Grad::zeros_for(&m),
            "source_only" => gradient_wq_wk_only(&m, &src, false),
            "source_plus_ordinary_quarter" => quarter.clone(),
            "source_plus_ordinary_equal" => equal.clone(),
            "ordinary_only" => gradient_wq_wk_only(&m, &ord, false),
            "source_reverse" => gradient_wq_wk_only(&m, &src, true),
            _ => unreachable!(),
        };
        for _ in 0..S51_STEPS {
            m.apply_adamw_step(&grad, &mut state, 512, 20, 16, true, true, 51);
        }
        let train: u64 = train8
            .iter()
            .map(|r| original_ntp_loss(&m, r, r.gold_id))
            .sum();
        let article: u64 = article1
            .iter()
            .map(|r| original_ntp_loss(&m, r, r.gold_id))
            .sum();
        let novel_loss: u64 = novel_rows
            .iter()
            .map(|r| original_ntp_loss(&m, r, r.gold_id))
            .sum();
        let heldout_loss = ordinary_loss(&m, &heldout);
        let calibration_loss = ordinary_loss(&m, &calibration);
        let prep = ButterflyV4Prepared::from_model(&m).unwrap();
        emit(json!({"stage":"trained_model","arm":arm,"steps":S51_STEPS,
            "source_train8_original_loss":train,
            "article1_heldout_original_loss":article,
            "novel_original_loss":novel_loss,
            "ordinary_calibration_in_sample_loss":calibration_loss,
            "ordinary_heldout_original_loss":heldout_loss,
            "wq_wk_hash":weight_hash(&m)}));
        for (panel, rs) in [
            ("s25_exposed", &rows),
            ("novel_unseen_context", &novel_rows),
        ] {
            for (id, row) in rs.iter().enumerate() {
                diagnostic(&m, &prep, row, arm, panel, id);
            }
        }
        eprintln!("S51: native original source/ordinary coarse Pareto arm {arm} complete");
    }
    emit(json!({"stage":"integrity_gate","completed_arms":6,
        "original_native_adamw_steps_per_arm":128,
        "readout_observations":6*32,
        "original_source_train_rows":8,
        "calibration_ordinary_train_rows":4,
        "independent_ordinary_heldout_rows":4,
        "original_forward_parity_required":true,
        "source_memory_address_training":false,
        "s21_test_opened":false}));
}
fn main() {
    run();
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preregistered_sample_design() {
        assert_eq!(S51_ARMS.len(), 6);
        assert_eq!(S51_STEPS, 128);
        assert!(ORDINARY_CALIBRATION
            .iter()
            .all(|x| !ORDINARY_HELDOUT.contains(x)));
    }
    #[test]
    fn original_head_dot_zero() {
        assert_eq!(native_head_dot(&[0; 64], &[0; 64]), 0);
    }
}
