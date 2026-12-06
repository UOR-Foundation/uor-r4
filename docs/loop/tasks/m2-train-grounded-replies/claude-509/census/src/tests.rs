use super::*;

const C: u64 = 1_000_000_000;

/// Tokens below 100 are common (count 10^9 each), every other id has count 1.
fn counts() -> Vec<u64> {
    (0..VOCAB).map(|i| if i < 100 { C } else { 1 }).collect()
}
fn uniform() -> Vec<u64> {
    vec![1 << SCALE_BITS; VOCAB]
}
fn tmp(tag: &str) -> String {
    let d = std::env::temp_dir().join(format!("c509-test-{tag}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&d);
    fs::create_dir_all(&d).unwrap();
    d.to_str().unwrap().to_string()
}
fn ev(ids: &[u16], tb: &[u64]) -> Vec<(usize, usize, usize)> {
    repeat_events(ids, tb).iter().map(|e| (e.t, e.len, e.p)).collect()
}

// ---- ORDER check 1
#[test]
fn planted_repeat_found_with_length_and_p() {
    assert_eq!(ev(&[10, 11, 12, 13, 99, 10, 11, 12], &uniform()), vec![(5, 1, 0), (6, 2, 1), (7, 3, 2)]);
}
#[test]
fn p_is_the_latest_earlier_end() {
    assert_eq!(ev(&[5, 6, 9, 5, 6, 8, 5, 6], &uniform()).last(), Some(&(7, 2, 4)));
}
#[test]
fn run_capped_at_eight() {
    let s: Vec<u16> = (1..=10).chain(1..=10).collect();
    assert_eq!(ev(&s, &uniform()).last(), Some(&(19, 8, 9)));
    assert!(repeat_events(&s, &uniform()).iter().all(|e| e.len <= MAX_RUN));
}
#[test]
fn no_repeat_no_event() {
    let s: Vec<u16> = (100..200).collect();
    assert!(repeat_events(&s, &uniform()).is_empty());
}
#[test]
fn ties_go_to_the_later_event() {
    // five single-token repeats with equal surprisal, p = 0..4; K = 4 keeps the four later ones
    let s = [1, 2, 3, 4, 5, 50, 1, 51, 2, 52, 3, 53, 4, 54, 5];
    let e = repeat_events(&s, &uniform());
    assert_eq!(e.len(), 5);
    let a: Vec<usize> = anchors(&e, s.len() - 1, 0).iter().map(|x| x.p).collect();
    assert_eq!(a, vec![4, 3, 2, 1]);
}
#[test]
fn same_p_counted_once() {
    let s = [1, 2, 3, 9, 2, 3, 8, 1, 2, 3];
    let e = repeat_events(&s, &uniform());
    let a: Vec<(usize, usize)> = anchors(&e, 9, 0).iter().map(|x| (x.t, x.p)).collect();
    assert_eq!(a, vec![(9, 2), (8, 1), (7, 0)]);
    assert_eq!(candidates(&anchors(&e, 9, 0), 9), (1..=9).collect::<Vec<_>>());
}
#[test]
fn surprisal_table_hand_values() {
    let total = 1u64 << 10;
    let mut c = vec![0u64; VOCAB];
    c[1] = total / 2; // half
    c[2] = 1;
    c[5] = total / 2 - 1;
    let t = surprisal_table(&c).unwrap();
    assert_eq!(t[1], 1 << 20);
    assert_eq!(t[2], 10 << 20);
    assert_eq!(t[3], 10 << 20, "unseen token gets the count-1 value");
    assert_eq!(log2_ratio_scaled(total, total), 0, "count = total");
    assert_eq!(log2_ratio_scaled(3, 1), 1_661_953); // floor(2^20 log2 3) = 1661953.639..
    assert_eq!(log2_ratio_scaled(10, 1), 3_483_294); // floor(2^20 log2 10) = 3483294.074..
    assert_eq!(log2_ratio_scaled(u64::MAX, 1), (63 << 20) + (1 << 20) - 1);
}
#[test]
fn wilson_known_values() {
    // reference: (k + z^2/2 - z sqrt(k(n-k)/n + z^2/4)) / (n + z^2), z = 1.96, by bc -l
    assert_eq!(wilson_lb_ppm(29, 30), 833_292); // .833292486
    assert_eq!(wilson_lb_ppm(1110, 1200), 908_703); // .908703121
    assert_eq!(wilson_lb_ppm(0, 24), 0);
    assert_eq!(wilson_lb_ppm(0, 0), 0);
    assert_eq!(point_ppm(1110, 1200), 925_000);
}

// ---- hand-built extractor rows (3 items) and θ
const DOT: u16 = 16;
fn fixture(tag: &str) -> (String, String, String) {
    let d = tmp(tag);
    // A: real, asked the first-written actor; its passage copy has no leading space (3001), the
    //    question's copy does (3003), so only the final token 3002 repeats.
    let a = r#"{"id":"A","kind":"real","ids":[1,7,8,9,3001,3002,20,3100,16,3011,3012,20,3101,16,21,20,3003,3002,22,2,3],"len":21,"qm":18,"last":20,"facts":[{"name":"Ab","value":"x","name_pos":4,"name_len":2,"value_step":7,"value_tok":3100},{"name":"Cd","value":"y","name_pos":9,"name_len":2,"value_step":12,"value_tok":3101}],"asked_fact":0,"answer":"x","order":0,"pair":"p1","twin":"A2","frame_offset":0}"#;
    // B: real, asked the later actor, whose final token 3022 is shared with the other actor
    let b = r#"{"id":"B","kind":"real","ids":[1,7,8,9,3021,3022,20,3110,16,3031,3022,20,3111,16,21,20,3031,3022,22,2,3],"len":21,"qm":18,"last":20,"facts":[{"name":"Ef","value":"x","name_pos":4,"name_len":2,"value_step":7,"value_tok":3110},{"name":"Gf","value":"y","name_pos":9,"name_len":2,"value_step":12,"value_tok":3111}],"asked_fact":1,"answer":"y","order":1,"pair":"p2","twin":"B2","frame_offset":18}"#;
    // C: no-source, the asked name is not in the passage
    let c = r#"{"id":"C","kind":"nosrc","ids":[1,7,8,9,3041,3042,20,3120,16,21,20,3051,3052,22,2,3],"len":16,"qm":13,"last":15,"facts":[{"name":"Hi","value":"z","name_pos":4,"name_len":2,"value_step":7,"value_tok":3120}],"asked_fact":null,"answer":null,"order":0,"pair":"p3","twin":"C2","frame_offset":36}"#;
    fs::write(format!("{d}/rows.jsonl"), format!("{a}\n{b}\n{c}\n")).unwrap();
    fs::write(format!("{d}/manifest.json"), format!("{{\"dot_id\":{DOT}}}")).unwrap();
    let uni = format!("{d}/uni.u64");
    fs::write(&uni, unigram_bytes(&counts())).unwrap();
    let fz = format!("{d}/frozen.json");
    let (v, ok) = fit_theta(&d, &uni, &fz).unwrap();
    assert!(ok);
    assert_eq!(v["theta"], json!(36u64 << 20), "A's anchor is one rare token (~36.5 bits): 36 is the largest grid value");
    (d, uni, fz)
}

#[test]
fn fit_theta_refuses_to_overwrite() {
    let (d, uni, fz) = fixture("refit");
    assert!(fit_theta(&d, &uni, &fz).unwrap_err().contains("never refitted"));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn rows_r1_r2_r3_on_hand_fixture() {
    let (d, uni, fz) = fixture("rows");
    let out = format!("{d}/val.json");
    let v = rows(&d, &uni, &fz, &out).unwrap();
    let kn = |p: &str| (v.pointer(&format!("{p}/k")).cloned(), v.pointer(&format!("{p}/n")).cloned());
    let s = |k: u64, n: u64| (Some(json!(k)), Some(json!(n)));
    assert_eq!(kn("/r1_anchor_recall/all"), s(2, 2));
    assert_eq!(kn("/r1_anchor_recall/asked_first_written"), s(1, 1));
    assert_eq!(kn("/r1_anchor_recall/final_token_shared_with_other_actor"), s(1, 1));
    assert_eq!(kn("/r2_value_coverage/all"), s(2, 2));
    assert_eq!(v["r2_value_coverage"]["items_with_another_actors_value_in_set"], json!(2)); // A: 3..=10 holds 9; B: the shared 3022 repeats inside the passage (p=2), 3..=10 holds 4
    assert_eq!(v["r2_value_coverage"]["set_size_max"], json!(13)); // B: 3..=15
    assert_eq!(v["r2_value_coverage"]["set_size_median_lower"], json!(8)); // A: 3..=10
    assert_eq!(kn("/r3_silence/nosrc_no_anchor_at_T"), s(1, 1));
    assert_eq!(kn("/r3_silence/real_no_anchor_at_T"), s(0, 2));
    assert_eq!(v["check3"]["asked_name_not_found_exactly_once_in_passage_at_facts_span"], json!([]));
    assert_eq!(v["check3"]["asked_name_not_exactly_once_in_question_segment"], json!({"count": 1, "ids": ["A"]})); // A asks "Ab" but the question copy has a leading-space token; B asks "Gf", found once
    assert_eq!(v["r1_anchor_recall"]["hits_whose_anchor_t_ge_qstart"], json!(2));
    assert_eq!(v["r2_value_coverage"]["items_with_another_actors_value_in_set_and_gold_in_set"], json!(2));
    assert_eq!(v["r2_value_coverage"]["items_with_gold_in_set"], json!(2));
    assert_eq!(v["inputs"][&fz], json!(sha256_hex(&fs::read(&fz).unwrap())));
    assert_eq!(v["constants"]["theta_bits"], json!(36));
    assert!(rows(&d, &uni, &fz, &out).unwrap_err().contains("never overwritten"));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn check3_lists_a_name_written_twice() {
    let ids = [1u16, 3001, 3002, 20, 3001, 3002, 16, 21, 3001, 3002, 22];
    assert_eq!(find_seq(&ids[..7], &ids[1..3]), vec![1, 4]);
}

#[test]
fn missing_input_is_an_error_not_a_panic() {
    let e = rows("/nonexistent-c509", "/nonexistent-u", "/nonexistent-f", "/tmp/never").unwrap_err();
    assert!(e.contains("cannot read"), "{e}");
}

// ---- Amendment 1 item 1: events only inside the user content
#[test]
fn header_like_run_outside_content_forms_no_event() {
    // positions 0..=3 are role-protocol tokens, repeated after the question mark (qm = 6)
    let ids = [5u16, 6, 7, 8, 100, 101, 22, 5, 6, 7, 8];
    assert!(!repeat_events(&ids, &uniform()).is_empty(), "without the window the header repeats");
    assert!(item_events(&ids, 6, &uniform()).is_empty());
    // a repeat whose later copy lies after qm is not an event either
    let ids = [5u16, 6, 7, 8, 100, 101, 102, 22, 100, 101];
    assert!(item_events(&ids, 7, &uniform()).is_empty());
}
#[test]
fn run_is_cut_at_position_four() {
    let ids = [50u16, 51, 52, 53, 54, 55, 99, 50, 51, 52, 53, 54, 55];
    let e: Vec<_> = item_events(&ids, 12, &uniform()).iter().map(|e| (e.t, e.len, e.p)).collect();
    assert_eq!(e, vec![(11, 1, 4), (12, 2, 5)], "the run 50..55 matches left of 4 and is cut to 54,55");
    assert_eq!(ev(&ids, &uniform()).last(), Some(&(12, 6, 5)));
}
#[test]
fn spans_bound_runs_for_r4() {
    let ids = [100u16, 101, 102, 103, 100, 101, 102, 103];
    let seg = [Some(0), Some(0), Some(1), Some(1), Some(1), Some(1), Some(1), Some(1)];
    let e: Vec<_> = repeat_events_seg(&ids, &uniform(), &seg).iter().map(|e| (e.t, e.len, e.p)).collect();
    assert_eq!(e, vec![(4, 1, 0), (5, 2, 1), (6, 1, 2), (7, 2, 3)]);
    // a position outside every span ends the run
    let seg = [Some(0), Some(0), None, Some(1), Some(1), Some(1), Some(1), Some(1)];
    let e: Vec<_> = repeat_events_seg(&ids, &uniform(), &seg).iter().map(|e| (e.t, e.len, e.p)).collect();
    assert_eq!(e, vec![(4, 1, 0), (5, 2, 1), (7, 1, 3)]);
}

// ---- Amendment 1 item 3: refusals
#[test]
fn rows_refuses_a_real_item_with_one_fact() {
    let (d, uni, fz) = fixture("onefact");
    let one = r#"{"id":"D","kind":"real","ids":[1,7,8,9,3001,3002,20,3100,16,21,20,3003,3002,22,2,3],"qm":13,"facts":[{"name":"Ab","value":"x","name_pos":4,"name_len":2,"value_step":7,"value_tok":3100}],"asked_fact":0,"order":0}"#;
    fs::write(format!("{d}/rows.jsonl"), format!("{one}\n")).unwrap();
    let e = rows(&d, &uni, &fz, &format!("{d}/o.json")).unwrap_err();
    assert!(e.contains("fewer than two facts"), "{e}");
    fs::remove_dir_all(&d).unwrap();
}
#[test]
fn rows_errors_on_a_value_token_mismatch() {
    let (d, uni, fz) = fixture("mismatch");
    let rj = fs::read_to_string(format!("{d}/rows.jsonl")).unwrap().replacen("\"value_tok\":3100", "\"value_tok\":3999", 1);
    fs::write(format!("{d}/rows.jsonl"), rj).unwrap();
    let e = rows(&d, &uni, &fz, &format!("{d}/o.json")).unwrap_err();
    assert!(e.contains("value token mismatch"), "{e}");
    fs::remove_dir_all(&d).unwrap();
}
#[test]
fn rows_first_written_uses_the_order_field() {
    let (d, uni, fz) = fixture("order");
    // B says order 0 although asked_fact is 1: the order field decides
    let rj = fs::read_to_string(format!("{d}/rows.jsonl")).unwrap().replacen("\"order\":1", "\"order\":0", 1);
    fs::write(format!("{d}/rows.jsonl"), rj).unwrap();
    let v = rows(&d, &uni, &fz, &format!("{d}/o.json")).unwrap();
    assert_eq!(v["r1_anchor_recall"]["asked_first_written"]["n"], json!(2));
    assert_eq!(v["r1_anchor_recall"]["asked_later"]["n"], json!(0));
    fs::remove_dir_all(&d).unwrap();
}
#[test]
fn fit_theta_reports_anchor_positions() {
    let (d, _uni, fz) = fixture("fitpos");
    let g = &serde_json::from_slice::<Value>(&fs::read(&fz).unwrap()).unwrap()["grid"];
    let g36 = g.as_array().unwrap().iter().find(|x| x["theta_bits"] == json!(36)).unwrap();
    assert_eq!((g36["anchors_in_passage_t_lt_qstart"].clone(), g36["anchors_in_question_t_ge_qstart"].clone()), (json!(2), json!(3)));
    fs::remove_dir_all(&d).unwrap();
}

// ---- R4 planted conversation
#[test]
fn told_r4_planted() {
    let (d, uni, fz) = fixture("told");
    let mut ids: Vec<u16> = vec![0, 5, 3001, 3002, 30, 3100];
    ids.extend(50..=60);
    ids.extend([39, 40, 41, 42, 3001, 3002, 22]); // user ends at 24
    ids.extend([3100, 39, 40, 41, 42]); // reply 24..29
    assert_eq!(ids.len(), 29);
    let conv = format!("{d}/conv.jsonl");
    fs::write(&conv, format!("{}\n", json!({"ids": ids, "user_spans": [[0, 24]], "reply_spans": [[24, 29]]}))).unwrap();
    let v = told(&conv, &uni, &fz, &format!("{d}/told.json")).unwrap();
    let r = &v["r4_told_tokens"];
    assert_eq!(r["eligible"], json!(5));
    assert_eq!(r["candidate_set"]["k"], json!(1)); // 3100 at p=5, inside 3..=10
    assert_eq!(r["lookback"]["k"], json!(2)); // 41 after "39 40", 42 after "40 41"
    assert_eq!(r["either"]["k"], json!(3));
    assert_eq!(r["both"]["k"], json!(0));
    assert_eq!(r["neither"]["k"], json!(2)); // 39, 40
    fs::remove_dir_all(&d).unwrap();
}

// ---- R5 planted stream
#[test]
fn base_r5_planted() {
    let d = tmp("base");
    let s: Vec<u16> = vec![0, 10, 11, 12, 10, 11, 12, 0, 10, 11];
    let p = format!("{d}/s.u16");
    fs::write(&p, s.iter().flat_map(|x| x.to_le_bytes()).collect::<Vec<u8>>()).unwrap();
    let v = base(&p, &format!("{d}/base.json")).unwrap();
    assert_eq!(v["positions_with_a_next_token"], json!(9));
    let o = &v["r5_lookback_by_order"];
    assert_eq!((o[0]["fires"]["k"].clone(), o[0]["token_equals_next"]["k"].clone()), (json!(1), json!(1)));
    assert_eq!((o[1]["fires"]["k"].clone(), o[1]["token_equals_next"]["k"].clone()), (json!(1), json!(0)));
    assert_eq!(o[2]["fires"]["k"], json!(0));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn unigram_counts_and_round_trip() {
    let c = unigram_counts(&[0, 7, 7, 4095]).unwrap();
    assert_eq!((c[0], c[7], c[4095], c.iter().sum::<u64>()), (1, 2, 1, 4));
    assert_eq!(parse_unigram(&unigram_bytes(&c), "x").unwrap(), c);
    assert!(unigram_counts(&[4096]).is_err());
}

// ---- decide, one fixture per branch
fn set(k1: u64, k2: u64, k3: u64) -> Value {
    json!({"subcommand": "rows", "frozen_sha256": "ab",
        "r1_anchor_recall": {"all": {"k": k1, "n": 1200}}, "r2_value_coverage": {"all": {"k": k2, "n": 1200}},
        "r3_silence": {"nosrc_no_anchor_at_T": {"k": k3, "n": 150}}})
}
#[test]
fn decide_clears() {
    let (v, _) = decide_values(&[("val", &set(1190, 1150, 150)), ("a3j", &set(1185, 1140, 149))]).unwrap();
    assert_eq!(v, Verdict::Clears);
}
#[test]
fn decide_fails() {
    // R2 point 800/1200 = 66.7% < 70% on a3j
    let (v, _) = decide_values(&[("val", &set(1190, 1150, 150)), ("a3j", &set(1185, 800, 149))]).unwrap();
    assert_eq!(v, Verdict::Fails);
}
#[test]
fn decide_partial() {
    // R1 92% on val: not under 90% (no FAIL), lower bound under 95% (no CLEAR)
    let (v, _) = decide_values(&[("val", &set(1104, 1150, 150)), ("a3j", &set(1185, 1140, 149))]).unwrap();
    assert_eq!(v, Verdict::Partial);
}
#[test]
fn decide_refuses_mixed_frozen() {
    let mut b = set(1185, 1140, 149);
    b["frozen_sha256"] = json!("cd");
    assert!(decide_values(&[("val", &set(1190, 1150, 150)), ("a3j", &b)]).is_err());
}

// ---- decide thresholds, at and just beside each boundary
fn setn(r1: (u64, u64), r2: (u64, u64), r3: (u64, u64)) -> Value {
    json!({"subcommand": "rows", "frozen_sha256": "ab",
        "r1_anchor_recall": {"all": {"k": r1.0, "n": r1.1}}, "r2_value_coverage": {"all": {"k": r2.0, "n": r2.1}},
        "r3_silence": {"nosrc_no_anchor_at_T": {"k": r3.0, "n": r3.1}}})
}
const GOOD: ((u64, u64), (u64, u64), (u64, u64)) = ((1190, 1200), (1190, 1200), (3000, 3000));
fn verdict_of(s: Value) -> Verdict {
    decide_values(&[("val", &s), ("a3j", &setn(GOOD.0, GOOD.1, GOOD.2))]).unwrap().0
}
/// Least k with Wilson lower bound >= thr at n (the bound itself is pinned by `wilson_known_values`).
fn least_k(n: u64, thr: u64) -> u64 {
    (0..=n).find(|&k| wilson_lb_ppm(k, n) >= thr).unwrap()
}
#[test]
fn decide_r1_clear_boundary_is_95_percent_lower_bound() {
    let k = least_k(1200, 950_000);
    assert!(wilson_lb_ppm(k - 1, 1200) >= 940_000 && wilson_lb_ppm(k, 1200) < 951_000);
    assert_eq!(verdict_of(setn((k, 1200), GOOD.1, GOOD.2)), Verdict::Clears);
    assert_eq!(verdict_of(setn((k - 1, 1200), GOOD.1, GOOD.2)), Verdict::Partial);
}
#[test]
fn decide_r2_clear_boundary_is_90_percent_lower_bound() {
    let k = least_k(1200, 900_000);
    assert_eq!(verdict_of(setn(GOOD.0, (k, 1200), GOOD.2)), Verdict::Clears);
    assert_eq!(verdict_of(setn(GOOD.0, (k - 1, 1200), GOOD.2)), Verdict::Partial);
}
#[test]
fn decide_r3_clear_boundary_is_95_percent_lower_bound() {
    let k = least_k(3000, 950_000);
    assert!(wilson_lb_ppm(k - 1, 3000) >= 940_000 && wilson_lb_ppm(k, 3000) < 951_000);
    assert_eq!(verdict_of(setn(GOOD.0, GOOD.1, (k, 3000))), Verdict::Clears);
    assert_eq!(verdict_of(setn(GOOD.0, GOOD.1, (k - 1, 3000))), Verdict::Partial);
}
#[test]
fn decide_r1_fails_only_below_90_percent_point() {
    assert_eq!(verdict_of(setn((1080, 1200), GOOD.1, GOOD.2)), Verdict::Partial, "exactly 90% is not a FAIL");
    assert_eq!(verdict_of(setn((1079, 1200), GOOD.1, GOOD.2)), Verdict::Fails);
}
#[test]
fn decide_r2_fails_only_below_70_percent_point() {
    assert_eq!(verdict_of(setn(GOOD.0, (840, 1200), GOOD.2)), Verdict::Partial, "exactly 70% is not a FAIL");
    assert_eq!(verdict_of(setn(GOOD.0, (839, 1200), GOOD.2)), Verdict::Fails);
}
#[test]
fn decide_empty_sets() {
    assert_eq!(verdict_of(setn((0, 0), GOOD.1, GOOD.2)), Verdict::Fails);
    assert_eq!(verdict_of(setn(GOOD.0, (0, 0), GOOD.2)), Verdict::Fails);
    assert_eq!(verdict_of(setn(GOOD.0, GOOD.1, (0, 0))), Verdict::Partial, "no no-source items can at best be PARTIAL");
}

// ---- claude-510: question-only anchors (variant Q) and diag
#[test]
fn anchors_from_drops_events_before_min_t() {
    let ev = [Event { t: 5, len: 1, p: 2, surprisal: 90 }, Event { t: 9, len: 1, p: 4, surprisal: 50 }];
    assert_eq!(anchors(&ev, 10, 0).len(), 2);
    let q = anchors_from(&ev, 10, 0, 6);
    assert_eq!(q, vec![ev[1]], "only the event at t >= 6 may be an anchor");
    assert_eq!(anchors_from(&ev, 10, 0, 0), anchors(&ev, 10, 0));
    assert_eq!(anchors_from(&ev, 10, 0, 5).len(), 2, "an event exactly at min_t is kept");
    assert_eq!(anchors_from(&ev, 10, 0, 9), vec![ev[1]]);
    assert!(anchors_from(&ev, 10, 0, 10).is_empty());
}
#[test]
fn fit_theta_q_marks_the_source_and_rows_follows_it() {
    let (d, uni, _fz) = fixture("q");
    let fzq = format!("{d}/frozen-q.json");
    let (v, ok) = fit_theta_src(&d, &uni, &fzq, true).unwrap();
    assert!(ok);
    assert_eq!(v["anchor_source"], json!("question"));
    for g in v["grid"].as_array().unwrap() {
        assert_eq!(g["anchors_in_passage_t_lt_qstart"], json!(0), "no anchor from the passage in variant Q");
    }
    let r = rows(&d, &uni, &fzq, &format!("{d}/q.json")).unwrap();
    assert_eq!(r["anchor_source"], json!("question"));
    assert_eq!(r["r1_anchor_recall"]["hits"], r["r1_anchor_recall"]["hits_whose_anchor_t_ge_qstart"]);
    let fz = format!("{d}/frozen.json");
    let all = rows(&d, &uni, &fz, &format!("{d}/all.json")).unwrap();
    assert_eq!(all["anchor_source"], json!("all"));
    // B's passage-side repeat (the shared 3022) holds an anchor only in the all-source count
    assert_eq!(all["r2_value_coverage"]["set_size_max"], json!(13));
    assert_ne!(r["r2_value_coverage"]["set_size_max"], json!(13), "rows must drop passage-side anchors under a question-only frozen file");
    assert!(told(&format!("{d}/none.jsonl"), &uni, &fzq, &format!("{d}/t.json")).unwrap_err().contains("only anchor_source all"));
    fs::remove_dir_all(&d).unwrap();
}
#[test]
fn diag_counts_add_up() {
    let (d, uni, _fz) = fixture("diag");
    let v = diag(&d, &uni, &format!("{d}/diag.json")).unwrap();
    let m = &v["misses"];
    let miss: u64 = ["event_in_question_crowded_out", "event_in_passage_only", "name_in_question_but_event_points_elsewhere", "name_tokens_not_in_question"]
        .iter().map(|k| m[*k].as_u64().unwrap()).sum();
    assert_eq!(v["real_items"], json!(2));
    assert_eq!(v["hits_all_sources"].as_u64().unwrap() + miss, 2);
    assert_eq!(v["hits_all_sources"], json!(2));
    assert_eq!(v["hits_variant_q_question_only"], json!(2));
    fs::remove_dir_all(&d).unwrap();
}

#[test]
fn diag_classes_a_miss() {
    let (d, uni, _fz) = fixture("diagmiss");
    // A's question copy no longer shares any token with the asked name: no event can point at it
    let rows_path = format!("{d}/rows.jsonl");
    let text = fs::read_to_string(&rows_path).unwrap();
    assert!(text.contains("3003,3002,22"));
    fs::write(&rows_path, text.replace("3003,3002,22", "3003,3004,22")).unwrap();
    let v = diag(&d, &uni, &format!("{d}/diag.json")).unwrap();
    assert_eq!(v["hits_all_sources"], json!(1));
    assert_eq!(v["hits_variant_q_question_only"], json!(1));
    assert_eq!(v["misses"]["name_tokens_not_in_question"], json!(1));
    assert_eq!(v["misses"]["event_in_question_crowded_out"], json!(0));
    assert_eq!(v["misses"]["asked_first_written"], json!(1));
    assert_eq!(v["examples_first_12_misses"][0]["id"], json!("A"));
    fs::remove_dir_all(&d).unwrap();
}
