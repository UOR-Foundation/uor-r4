// Host readback of the two sealed physical measurements; no model forward or fitting.
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::{BTreeMap, BTreeSet, HashMap},
    env, fs,
    path::Path,
};
use uor_r4_tokenizer::ByteBpeTokenizer;

fn rows(path: &Path) -> Vec<Value> {
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}
fn num(v: &Value) -> usize {
    v.as_u64().unwrap().try_into().unwrap()
}
fn raw_score(prior: u64, w: &[i16], bfs: &[u8], carry: u16, roots: &[u8]) -> i64 {
    let mut correction = 0i64;
    for b in 0..4 {
        let c = (carry as usize >> (4 * b)) & 15;
        let slot = b * 64 + usize::from(bfs[16 * c + usize::from(roots[b])]);
        correction += i64::from(w[slot]);
    }
    i64::try_from(prior).unwrap() + correction * (1i64 << 32)
}
fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    assert_eq!(args.len(), 8);
    let [export, probe, stage, fit, truth, bfs, tokenizer, out] =
        std::array::from_fn(|i| args[i].as_str());
    let ex = Path::new(export);
    let pr = Path::new(probe);
    let st = Path::new(stage);
    let native = rows(&st.join("probe-rows.jsonl"));
    let idx = rows(&ex.join("rows.jsonl"));
    let index: BTreeMap<_, _> = idx
        .iter()
        .enumerate()
        .map(|(i, r)| ((r["id"].as_str().unwrap(), num(&r["offset"])), i))
        .collect();
    assert_eq!(index.len(), 141);
    assert_eq!(native.len(), 141);
    let priors: Vec<u64> = fs::read(ex.join("prior-q48-le.bin"))
        .unwrap()
        .chunks_exact(8)
        .map(|x| u64::from_le_bytes(x.try_into().unwrap()))
        .collect();
    assert_eq!(priors.len(), 4095 * 141);
    let r = fs::read(ex.join("roots.bin")).unwrap();
    assert_eq!(r.len(), 4 * 4096);
    assert!(r.iter().all(|&v| v < 16));
    let packed = fs::read(st.join("roots.u32")).unwrap();
    for (id, word) in packed.chunks_exact(4).enumerate() {
        let x = u32::from_le_bytes(word.try_into().unwrap());
        for b in 0..4 {
            assert_eq!((x >> (4 * b)) & 15, u32::from(r[id * 4 + b]));
        }
    }
    let m: Vec<u16> = fs::read(pr.join("carry.u16le"))
        .unwrap()
        .chunks_exact(2)
        .map(|x| u16::from_le_bytes(x.try_into().unwrap()))
        .collect();
    assert_eq!(m.len(), 961 * 141);
    let keys: Vec<String> = fs::read_to_string(pr.join("settings.tsv"))
        .unwrap()
        .lines()
        .map(str::to_string)
        .collect();
    assert_eq!(keys.len(), 961);
    let bfs = fs::read(bfs).unwrap();
    assert_eq!(bfs.len(), 256);
    let tok = ByteBpeTokenizer::from_tokenizer_json_bytes(&fs::read(tokenizer).unwrap()).unwrap();
    let pieces: Vec<_> = (0..4096).map(|i| tok.decode_bytes(&[i])).collect();
    let mut all = Vec::new();
    let mut retained_improvements = Vec::<BTreeSet<usize>>::new();
    let mut comparable = BTreeSet::new();
    for seed in ["441600", "441601"] {
        let arm = format!("{seed}-masked");
        let bundle = fs::read(Path::new(fit).join(format!("{arm}.uorpw"))).unwrap();
        assert_eq!(bundle.len(), 66160);
        assert_eq!(bundle[72], 0);
        let weights: Vec<i16> = bundle[65616..66128]
            .chunks_exact(2)
            .map(|a| i16::from_le_bytes(a.try_into().unwrap()))
            .collect();
        let mut teacher: BTreeMap<String, Vec<Value>> = BTreeMap::new();
        for rec in rows(&Path::new(fit).join(format!("{arm}-teacher.jsonl"))) {
            teacher
                .entry(rec["turn_id"].as_str().unwrap().into())
                .or_default()
                .push(rec);
        }
        let mut stats = vec![[0usize; 8]; 961];
        let mut per_turn = BTreeMap::new();
        let mut mismatches = BTreeMap::new();
        for item in rows(Path::new(truth)) {
            let id = item["id"].as_str().unwrap();
            let article = num(&item["pair"]);
            if !index.contains_key(&(id, 0)) {
                continue;
            }
            let target: Vec<u32> = item["target_ids"]
                .as_array()
                .unwrap()
                .iter()
                .map(|v| num(v) as u32)
                .collect();
            let mut first = vec![None; 961];
            let mut prefix_length = vec![target.len(); 961];
            let tape = &teacher[id];
            assert_eq!(tape.len(), target.len());
            assert_eq!(target.last(), Some(&1));
            for (pos, &wanted) in target.iter().enumerate() {
                let oi = index[&(id, pos)];
                let pi = native
                    .iter()
                    .position(|v| v["id"] == id && num(&v["offset"]) == pos)
                    .unwrap();
                let pfx = native[pi]["prefix"].as_array().unwrap();
                let mut digest = Sha256::new();
                for v in pfx {
                    digest.update((num(v) as u16).to_le_bytes());
                }
                assert_eq!(
                    hex::encode(digest.finalize()),
                    idx[oi]["prefix_sha256"].as_str().unwrap()
                );
                assert_eq!(wanted as usize, num(&idx[oi]["target"]));
                assert_eq!(m[pi] as usize, num(&idx[oi]["carry"]));
                let masses = &priors[oi * 4095..oi * 4095 + 4095];
                let remaining = tok.decode_bytes(&target[pos..target.len() - 1]);
                let mut cache = HashMap::new();
                for k in 0..961 {
                    let carry = m[k * 141 + pi];
                    let (winner, score) = *cache.entry(carry).or_insert_with(|| {
                        let mut best = (0usize, i64::MIN);
                        for (i, &prior) in masses.iter().enumerate() {
                            let token = i + 1;
                            let s = raw_score(
                                prior,
                                &weights,
                                &bfs,
                                carry,
                                &r[4 * token..4 * token + 4],
                            );
                            if s > best.1 {
                                best = (token, s);
                            }
                        }
                        best
                    });
                    if k == 0 {
                        assert_eq!(winner, num(&tape[pos]["evaluation"]["token"]));
                        assert_eq!(
                            score,
                            tape[pos]["evaluation"]["score_q48"].as_i64().unwrap()
                        );
                    }
                    stats[k][0] += usize::from(winner == wanted as usize);
                    if first[k].is_none() && winner != wanted as usize {
                        let compatible = winner != 1
                            && !pieces[winner].is_empty()
                            && remaining.starts_with(&pieces[winner]);
                        first[k] = Some((winner, compatible));
                        prefix_length[k] = pos;
                    }
                }
            }
            for k in 0..961 {
                stats[k][1] += prefix_length[k];
                stats[k][2] += usize::from(first[k].is_none());
                stats[k][3] += usize::from(first[k].is_some_and(|x| x.1));
                stats[k][4] += usize::from(prefix_length[k] > prefix_length[0]);
                stats[k][5] += usize::from(prefix_length[k] < prefix_length[0]);
                stats[k][6] += usize::from(prefix_length[k] > 0);
            }
            let best = *prefix_length.iter().max().unwrap();
            let example = prefix_length.iter().position(|&n| n == best).unwrap();
            let describe = |k: usize| {
                first[k].map(|(winner,compatible)| json!({
                "setting":keys[k],"offset":prefix_length[k],"expected":target[prefix_length[k]],
                "winner":winner,"remaining_bytes_start_with_winner":compatible
            }))
            };
            mismatches.insert(
                id.to_string(),
                json!({"unmodified":describe(0),"first_best":describe(example),
                "supported":item["supported"],"variant":item["variant"]}),
            );
            comparable.insert(id.to_string());
            per_turn.insert(id.to_string(), (article, prefix_length, target.len()));
        }
        assert_eq!(per_turn.len(), 8);
        assert_eq!(comparable.len(), 8);
        let mut cases = Vec::new();
        for (id, (article, prefix, length)) in &per_turn {
            let best = *prefix.iter().max().unwrap();
            cases.push(json!({"id":id,"article":article,"first_mismatches":mismatches[id],"target_length_including_eos":length,"baseline_first_wrong_or_length":prefix[0],"best_first_wrong_or_length":best,"best_settings":prefix.iter().filter(|&&v|v==best).count(),"mutations_advancing":prefix.iter().skip(1).filter(|&&v|v>prefix[0]).count()}));
        }
        for k in 0..961 {
            let mut articles: BTreeMap<usize, usize> = BTreeMap::new();
            for (a, p, l) in per_turn.values() {
                *articles.entry(*a).or_default() += usize::from(p[k] == *l);
            }
            stats[k][7] = articles.values().filter(|&&n| n == 4).count();
        }
        retained_improvements.push(
            (1..961)
                .filter(|&k| stats[k][4] > 0 && stats[k][5] == 0)
                .collect(),
        );
        let top = *stats.iter().map(|s| &s[1]).max().unwrap();
        let examples: Vec<_> = stats
            .iter()
            .enumerate()
            .filter(|(_, s)| s[1] == top)
            .take(4)
            .map(|(k, s)| json!({"setting":keys[k],"metrics":s}))
            .collect();
        let maxima: Vec<_> = (0..8)
            .map(|col| stats.iter().map(|s| s[col]).max().unwrap())
            .collect();
        let mut distr = BTreeMap::new();
        for s in &stats[1..] {
            *distr.entry(s[1]).or_insert(0usize) += 1;
        }
        all.push(json!({"arm":arm,"baseline":stats[0],"columnwise_maxima":maxima,"best_prefix_examples":examples,"prefix_sum_distribution_over_960":distr,"no_regression_advancing_settings":stats.iter().skip(1).filter(|s|s[4]>0&&s[5]==0).count(),"turns":cases}));
    }
    let shared: Vec<_> = retained_improvements[0]
        .intersection(&retained_improvements[1])
        .map(|&k| &keys[k])
        .collect();
    let doc = json!({"metric_columns":["all_teacher_correct","sum_canonical_prefix","exact_tapes","first_difference_byte_compatible_unresolved","first_error_later_vs_baseline","first_error_earlier_vs_baseline","correct_openings","complete_four_turn_articles"],"shared_settings":961,"one_edit_settings_advancing_without_regressions_in_both_seeds":shared,"arms":all});
    fs::write(out, serde_json::to_vec_pretty(&doc).unwrap()).unwrap();
}
