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
    let a = r#"{"id":"A","kind":"real","ids":[1,3001,3002,20,3100,16,3011,3012,20,3101,16,21,20,3003,3002,22,2,3],"len":18,"qm":15,"last":17,"facts":[{"name":"Ab","value":"x","name_pos":1,"name_len":2,"value_step":4,"value_tok":3100},{"name":"Cd","value":"y","name_pos":6,"name_len":2,"value_step":9,"value_tok":3101}],"asked_fact":0,"answer":"x","order":0,"pair":"p1","twin":"A2","frame_offset":0}"#;
    // B: real, asked the later actor, whose final token 3022 is shared with the other actor
    let b = r#"{"id":"B","kind":"real","ids":[1,3021,3022,20,3110,16,3031,3022,20,3111,16,21,20,3031,3022,22,2,3],"len":18,"qm":15,"last":17,"facts":[{"name":"Ef","value":"x","name_pos":1,"name_len":2,"value_step":4,"value_tok":3110},{"name":"Gf","value":"y","name_pos":6,"name_len":2,"value_step":9,"value_tok":3111}],"asked_fact":1,"answer":"y","order":1,"pair":"p2","twin":"B2","frame_offset":18}"#;
    // C: no-source, the asked name is not in the passage
    let c = r#"{"id":"C","kind":"nosrc","ids":[1,3041,3042,20,3120,16,21,20,3051,3052,22,2,3],"len":13,"qm":10,"last":12,"facts":[{"name":"Hi","value":"z","name_pos":1,"name_len":2,"value_step":4,"value_tok":3120}],"asked_fact":null,"answer":null,"order":0,"pair":"p3","twin":"C2","frame_offset":36}"#;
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
    assert_eq!(v["check3"]["value_tok_mismatch"], json!([]));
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
