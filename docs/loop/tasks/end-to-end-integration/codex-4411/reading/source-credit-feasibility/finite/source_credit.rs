use std::{env, ops::Range};

type Word = i64;
type Flat = [Word; 5]; // Other bank, then K/V/Q in stock order, then other bank.
type Kvq = [Word; 3]; // One stand-in stock int64_t word per contiguous bank.
type Sites = [usize; 4];
type Selectors = [Option<Sites>; 4];
type Lane = Vec<Kvq>;
type Result<T> = std::result::Result<T, &'static str>;

const KEY: usize = 1;
const VALUE: usize = 2;
const QUERY: usize = 3;
const BASELINE: Flat = [46, 214, 8, 106, -46];
const REQUESTED: Flat = [46, 214, -4, 106, -46];
const RIVAL: Flat = [46, 166, -14, 106, -46];

fn add<const N: usize>(a: [Word; N], b: [Word; N]) -> [Word; N] {
    std::array::from_fn(|i| a[i].wrapping_add(b[i]))
}

fn snapshot_delta(before: Kvq, after: Kvq) -> Kvq {
    // 4410 subtracts unsigned bit patterns around the stock pullbacks.
    std::array::from_fn(|i| (after[i] as u64).wrapping_sub(before[i] as u64) as Word)
}

fn full_gradient(lane: &Lane, sentinels: [Word; 2]) -> Flat {
    let [k, v, q] = lane.iter().copied().fold([0; 3], add);
    [sentinels[0], k, v, q, sentinels[1]]
}

fn reduce(lanes: &[Flat; 4]) -> Flat {
    lanes.iter().copied().fold([0; 5], add)
}

fn validate(lanes: &[Lane; 4], isolated_stock: &[Flat; 4], stock_group: Flat) -> Result<()> {
    for (lane, stock) in lanes.iter().zip(isolated_stock) {
        // Snapshot observer only contains K/V/Q. Check those against the
        // corresponding words of the independent, full per-lane stock read.
        if lane.iter().copied().fold([0; 3], add) != stock[KEY..=QUERY] {
            return Err("isolated stock reference differs");
        }
    }
    if reduce(isolated_stock) != stock_group {
        return Err("four isolated stock gradients do not reconstruct full stock group");
    }
    Ok(())
}

fn omission(
    lanes: &[Lane; 4],
    stock_group: Flat,
    actual: Selectors,
    approved: Selectors,
) -> Result<(Flat, [Word; 2])> {
    if actual != approved {
        return Err("source selector does not match approved absolute positions");
    }
    let mut removed = [0; 2];
    for (lane, selector) in lanes.iter().zip(actual) {
        if let Some(sites) = selector {
            for t in sites {
                let [k, v, _q] = *lane.get(t).ok_or("source time out of bounds")?;
                removed = add(removed, [k, v]);
            }
        }
    }
    let mut updated = stock_group;
    updated[KEY] = updated[KEY].wrapping_sub(removed[0]);
    updated[VALUE] = updated[VALUE].wrapping_sub(removed[1]);
    Ok((updated, removed))
}

fn span(start: usize) -> Sites {
    std::array::from_fn(|i| start + i)
}

fn write_span(lane: &mut Lane, times: Sites, total: [Word; 2]) {
    // Spread nonzero terms across the four actual source positions.
    let [k, v] = total;
    lane[times[0]] = [k.wrapping_sub(3), v.wrapping_sub(3), 1];
    for t in times[1..].iter().copied() {
        lane[t] = [1, 1, 1];
    }
}

fn snapshots(terms: Lane) -> Lane {
    let mut accum = [0; 3];
    let mut tape = vec![[0; 3]; terms.len()];
    // 4410's single-block observer stores deltas at original forward token
    // indices even though CUDA runs the pullbacks in reverse time.
    for (t, words) in terms.into_iter().enumerate().rev() {
        let before = accum;
        accum = add(accum, words);
        tape[t] = snapshot_delta(before, accum);
    }
    tape
}

fn run(a: Sites, b: Sites, time: Range<usize>, asked_slots: [usize; 4]) -> Result<()> {
    if a != span(a[0])
        || b != span(b[0])
        || a[3] >= b[0]
        || b[3] >= time.start
        || time.len() != 6
        || asked_slots != [0, 1, 0, 1]
    {
        return Err("packet premise requires contiguous matched spans and four aligned histories");
    }
    let wrong = span(a[3] + 1);
    if wrong[3] >= b[0] {
        return Err("wrong-site decoy overlaps a true source span");
    }
    let sites = [a, b];
    let asked = asked_slots.map(|slot| Some(sites[slot]));
    let rival = asked_slots.map(|slot| Some(sites[slot ^ 1]));
    let mut tapes: [Lane; 4] = std::array::from_fn(|_| Vec::new());
    for i in 0..4 {
        let mut terms = vec![[0; 3]; time.end + 1];
        terms[0] = [0, 0, 13 + i as Word];
        write_span(
            &mut terms,
            asked[i].unwrap(),
            [[Word::MAX, 9], [1, -2], [-Word::MAX, 6], [-1, -1]][i],
        );
        write_span(
            &mut terms,
            rival[i].unwrap(),
            [[7, 4], [11, 5], [13, 6], [17, 7]][i],
        );
        write_span(&mut terms, wrong, [40 + i as Word, -5 - i as Word]);
        tapes[i] = snapshots(terms);
    }
    // Hand-derived independent stand-ins for physical stock downloads.
    let isolated_stock = [
        [10, Word::MIN + 46, 8, 25, -10],
        [11, 53, -3, 26, -11],
        [12, Word::MIN + 56, 5, 27, -12],
        [13, 59, -2, 28, -13],
    ];
    assert_eq!(
        snapshot_delta([Word::MAX, Word::MIN, -3], [Word::MIN, Word::MAX, 2]),
        [1, -1, 5]
    );
    assert_eq!(add([Word::MAX, 0], [1, 0]), [Word::MIN, 0]);
    validate(&tapes, &isolated_stock, BASELINE)?;
    for (i, tape) in tapes.iter().enumerate() {
        assert_eq!(
            full_gradient(tape, [10 + i as Word, -10 - i as Word]),
            isolated_stock[i]
        );
    }

    let baseline = omission(&tapes, BASELINE, [None; 4], [None; 4])?;
    let requested = omission(&tapes, BASELINE, asked, asked)?;
    let omitted_rival = omission(&tapes, BASELINE, rival, rival)?;
    assert_eq!(baseline, (BASELINE, [0, 0]));
    assert_eq!(requested, (REQUESTED, [0, 12]));
    assert_eq!(omitted_rival, (RIVAL, [48, 22]));
    // Cancellation is qualified by nonzero requested K credit in every lane.
    for (tape, selection) in tapes.iter().zip(asked) {
        let k = selection
            .unwrap()
            .iter()
            .map(|t| tape[*t][0])
            .fold(0, Word::wrapping_add);
        assert_ne!(k, 0);
    }

    let mut wrong_selector = asked;
    wrong_selector[0] = Some(wrong);
    assert_eq!(
        omission(&tapes, BASELINE, wrong_selector, asked),
        Err("source selector does not match approved absolute positions"),
    );
    // Even a mistaken width-only authorizer would get a different witness.
    assert_ne!(
        omission(&tapes, BASELINE, wrong_selector, wrong_selector)?.0,
        REQUESTED
    );
    let mut bad_refs = isolated_stock;
    bad_refs[0][KEY] = bad_refs[0][KEY].wrapping_add(1);
    bad_refs[1][KEY] = bad_refs[1][KEY].wrapping_sub(1);
    assert_eq!(reduce(&bad_refs), BASELINE);
    assert_eq!(
        validate(&tapes, &bad_refs, BASELINE),
        Err("isolated stock reference differs")
    );
    let mut bad_group = BASELINE;
    bad_group[0] += 1;
    assert_eq!(
        validate(&tapes, &isolated_stock, bad_group),
        Err("four isolated stock gradients do not reconstruct full stock group"),
    );
    println!("signed_wrap=PASS four_lane_stock=PASS null=PASS requested=PASS rival=PASS cancellation=PASS");
    println!("same_width_wrong_site=REJECT compensated_bad_lane_reference=REJECT bad_group_other_bank=REJECT");
    println!("flat_baseline={BASELINE:?} omit_requested={REQUESTED:?} omit_rival={RIVAL:?}");
    Ok(())
}

fn main() -> Result<()> {
    // Arguments are the two absolute four-ID spans, first/last loss input
    // times, and the asked source slot for each of the four original lanes.
    let numbers = env::args()
        .skip(1)
        .map(|word| {
            word.parse::<usize>()
                .map_err(|_| "invalid receipt coordinate")
        })
        .collect::<Result<Vec<_>>>()?;
    let [a0, a1, a2, a3, b0, b1, b2, b3, first, last, q0, q1, q2, q3] = numbers[..] else {
        return Err("expected receipt coordinates and four treatment selectors");
    };
    run(
        [a0, a1, a2, a3],
        [b0, b1, b2, b3],
        first..last + 1,
        [q0, q1, q2, q3],
    )
}
