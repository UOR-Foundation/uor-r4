//! Readback of fixed fits from their original in-fold member projections.
use super::*;
use std::collections::BTreeMap;

type Key = [usize; 4]; // fold, head, class, candidate
type Origin = [usize; 2]; // original row, served slot

#[derive(Clone, Copy, Eq, Ord, PartialEq, PartialOrd)]
struct Point(Feature, Option<Feature>);

fn projected(rows: &[Row], head: usize, origin: Origin) -> Option<Point> {
    let [row, slot] = origin;
    let row = rows.get(row)?;
    if head < 2 {
        window_pair::candidates(&row.first)
            .find(|(candidate, _)| *candidate == slot)
            .map(|(_, p)| Point(p.first, Some(p.second)))
    } else {
        row.third.get(slot).map(|p| Point(*p, None))
    }
}

fn stored(fold: &Fold, head: usize, class: usize) -> (Point, u32, u32) {
    if head < 2 {
        let bank = if head == 0 {
            &fold.entry.admission
        } else {
            &fold.entry.role
        };
        let p = &bank.points[class];
        (Point(p.pair.first, Some(p.pair.second)), p.votes, p.target)
    } else {
        let p = &fold.ending.banks[head - 2].prototypes[class];
        (Point(p.feature, None), p.votes, p.target)
    }
}

fn pool_counts(
    path: &Path,
    counts: &[[[usize; 2]; HEADS]; FAMILIES + 1],
    rows: &[Row],
    pairs: &[Contrast],
    issues: &mut impl Write,
) -> Result<(BTreeMap<Key, Origin>, usize)> {
    let mut pools = BTreeMap::new();
    let mut failures = 0;
    let mut vectors = BTreeMap::<[usize; 3], BTreeSet<Point>>::new();
    let mut families = BTreeMap::<[usize; 4], usize>::new();
    for line in fs::read_to_string(path)?.lines() {
        let [f, h, c, i, row, slot] = fields::<6>(line)?.map(|w| w as usize);
        let key = [f, h, c, i];
        let basic_shape = f <= FAMILIES && h < HEADS && c < 2 && i < counts[f][h][c];
        if !basic_shape {
            writeln!(issues, "pool_key\t{f}\t{h}\t{c}\t{i}\t{row}\t{slot}")?;
            failures += 1;
            continue;
        }
        if pools.insert(key, [row, slot]).is_some() {
            writeln!(issues, "pool_repeat\t{f}\t{h}\t{c}\t{i}\t{row}\t{slot}")?;
            failures += 1;
        }
        let eligible = rows.get(row).is_some_and(|data| {
            data.family != f
                && pairs
                    .iter()
                    .any(|p| p.head == h && p.ordinals[c] == row && p.available == [true; 2])
        });
        if !eligible {
            writeln!(issues, "pool_ineligible\t{f}\t{h}\t{c}\t{i}\t{row}\t{slot}")?;
            failures += 1;
        }
        let unique = projected(rows, h, [row, slot])
            .is_some_and(|p| vectors.entry([f, h, c]).or_default().insert(p));
        if !unique {
            writeln!(
                issues,
                "pool_duplicate_or_absent_bits\t{f}\t{h}\t{c}\t{i}\t{row}\t{slot}"
            )?;
            failures += 1;
        }
        if let Some(data) = rows.get(row) {
            let count = families.entry([f, h, c, data.family]).or_default();
            *count += 1;
            if *count > 16 {
                writeln!(
                    issues,
                    "pool_family_budget\t{f}\t{h}\t{c}\t{i}\t{row}\t{slot}"
                )?;
                failures += 1;
            }
        }
    }
    for (f, fold) in counts.iter().enumerate() {
        for (h, head) in fold.iter().enumerate() {
            for (c, &count) in head.iter().enumerate() {
                let mut previous = None;
                for i in 0..count {
                    let current = pools.get(&[f, h, c, i]).copied();
                    if current.is_none() || current <= previous {
                        writeln!(issues, "pool_missing_or_disordered\t{f}\t{h}\t{c}\t{i}")?;
                        failures += 1;
                    }
                    previous = current;
                }
            }
        }
    }
    Ok((pools, failures))
}

fn claim_rows(path: &Path) -> Result<Vec<[i64; 32]>> {
    let mut result = Vec::new();
    for line in fs::read_to_string(path)?.lines() {
        let words = line
            .split('\t')
            .map(str::parse)
            .collect::<std::result::Result<Vec<i64>, _>>()?;
        let fixed: [i64; 32] = words
            .try_into()
            .map_err(|_| "invalid objective row length")?;
        let row = result.len();
        if [fixed[0], fixed[1]] != [(row / HEADS) as i64, (row % HEADS) as i64] {
            return Err("invalid objective fold/head order".into());
        }
        result.push(fixed);
    }
    if result.len() != (FAMILIES + 1) * HEADS {
        return Err("missing or extra objective rows".into());
    }
    Ok(result)
}

fn origins(path: &Path) -> Result<BTreeMap<[usize; 3], Origin>> {
    let mut origins = BTreeMap::new();
    for line in fs::read_to_string(path)?.lines() {
        let [f, h, c, row, slot] = fields::<5>(line)?.map(|w| w as usize);
        if origins.insert([f, h, c], [row, slot]).is_some() {
            return Err("duplicate selected origin".into());
        }
    }
    Ok(origins)
}

#[derive(Default)]
struct Achieved {
    eligible: [i64; FAMILIES],
    expected: [i64; FAMILIES],
    wins: i64,
    clipped_sum: i64,
    independent_difference: [i64; 2],
    abstaining_pairs: u32,
    abstaining_sides: u32,
    missing_pairs: u32,
    sign_disagreements: u32,
}

fn achieved(rows: &[Row], pairs: &[Contrast], bank: &Fold, fold: usize, head: usize) -> Achieved {
    let mut out = Achieved::default();
    let targets = TARGETS[head];
    for pair in pairs.iter().filter(|p| p.head == head) {
        let [a, b] = pair.ordinals.map(|i| &rows[i]);
        if a.family == fold {
            continue;
        }
        out.expected[a.family] += 1;
        if pair.available != [true; 2] {
            continue;
        }
        out.eligible[a.family] += 1;

        let [s0, s1] = [served(bank, a, head), served(bank, b, head)];
        let abstentions = u32::from(s0[0] == MISSING) + u32::from(s1[0] == MISSING);
        out.abstaining_pairs += u32::from(abstentions > 0);
        out.abstaining_sides += abstentions;
        let [d00, d01, d10, d11] = [s0[1], s0[3], s1[1], s1[3]];
        if [d00, d01, d10, d11].contains(&MISSING) {
            out.missing_pairs += 1;
            continue;
        }
        let m0 = i64::from(d01) - i64::from(d00);
        let m1 = i64::from(d10) - i64::from(d11);
        if (m0 > 0) != (s0[0] == targets[0])
            || (m1 > 0) != (s1[0] == targets[1])
            || (m0 == 0) != (s0[0] == MISSING)
            || (m1 == 0) != (s1[0] == MISSING)
        {
            out.sign_disagreements += 1;
        }
        out.wins += i64::from(m0 > 0 && m1 > 0);
        out.clipped_sum += m0.min(m1).clamp(-64, 64);
        out.independent_difference[0] += i64::from(d00) - i64::from(d10);
        out.independent_difference[1] += i64::from(d11) - i64::from(d01);
    }
    out
}

fn optional(x: Option<Origin>) -> String {
    x.map_or_else(|| "NA\tNA".into(), |[row, slot]| format!("{row}\t{slot}"))
}

pub(super) fn run(entry: &Path, ending: &Path, pairs: &Path, fit: &Path, out: &Path) -> Result<()> {
    fs::create_dir(out)?;
    let mut issues = create(&out.join("issues.tsv"))?;
    let result = execute(entry, ending, pairs, fit, out, &mut issues);
    if let Err(e) = &result {
        writeln!(issues, "audit_failed\t{e}")?;
    }
    issues.flush()?;
    result
}

fn execute(
    entry: &Path,
    ending: &Path,
    pairs: &Path,
    fit: &Path,
    out: &Path,
    issues: &mut impl Write,
) -> Result<()> {
    let rows = rows(&fs::read(entry)?, &fs::read(ending)?)?;
    let pairs = contrasts(&fs::read_to_string(pairs)?, &rows)?;
    let claims = claim_rows(&fit.join("objectives.tsv"))?;
    let mut counts = [[[0; 2]; HEADS]; FAMILIES + 1];
    for (i, claim) in claims.iter().enumerate() {
        for c in 0..2 {
            let count = claim[4 + c];
            if !(1..=128).contains(&count) {
                return Err("invalid claimed pool size".into());
            }
            counts[i / HEADS][i % HEADS][c] = count as usize;
        }
    }
    let (pools, mut failures) = pool_counts(
        &fit.join("candidate-pools.tsv"),
        &counts,
        &rows,
        &pairs,
        issues,
    )?;
    let mut selected = create(&out.join("selected-points.tsv"))?;
    writeln!(selected, "arm\tfold\thead\tclass\tclaimed_index\tpool_row\tpool_slot\tbank_row\tbank_slot\tbits_equal\tstatus")?;
    let mut summary = create(&out.join("objective-receipt.tsv"))?;
    writeln!(summary, "arm\tfold\thead\tclaimed_support\tactual_support\tclaimed_unavailable\tactual_unavailable\tclaimed_double_wins\tactual_double_wins\tclaimed_clip_sum\tactual_clip_sum\tabstaining_pairs\tabstaining_sides\tmissing_available_pairs\tsign_disagreements\tclaimed_independent_cost0\tactual_independent_cost0\tclaimed_independent_cost1\tactual_independent_cost1\tclaimed_family_support\tactual_family_support\tclaimed_family_expected\tactual_family_expected\tstatus")?;

    for (arm_i, arm) in ["joint", "independent"].into_iter().enumerate() {
        let path = fit.join(arm);
        let origins = origins(&path.join("origins.tsv"))?;
        let folds = load_folds(&path, &rows, &pairs)?;
        for (i, claim) in claims.iter().enumerate() {
            let fold = i / HEADS;
            let head = i % HEADS;
            let base = 6 + 4 * arm_i;
            let bank = &folds[fold];
            let actual = achieved(&rows, &pairs, bank, fold, head);
            let n = actual.eligible.iter().sum::<i64>();
            let unavailable = actual.expected.iter().sum::<i64>() - n;
            for class in 0..2 {
                let index = claim[base + class];
                let bank_origin = origins.get(&[fold, head, class]).copied();
                let pool_origin = usize::try_from(index)
                    .ok()
                    .and_then(|i| pools.get(&[fold, head, class, i]))
                    .copied();
                let (bits, support, target) = stored(bank, head, class);
                let bits_equal =
                    pool_origin.and_then(|origin| projected(&rows, head, origin)) == Some(bits);
                let pass = pool_origin.is_some()
                    && bank_origin == pool_origin
                    && bits_equal
                    && i64::from(support) == n
                    && target == TARGETS[head][class];
                failures += usize::from(!pass);
                let status = if pass { "PASS" } else { "FAIL" };
                writeln!(
                    selected,
                    "{arm}\t{fold}\t{head}\t{class}\t{index}\t{}\t{}\t{bits_equal}\t{status}",
                    optional(pool_origin),
                    optional(bank_origin)
                )?;
            }
            let independent_matches = arm_i == 0 || claim[14..16] == actual.independent_difference;
            let pass = claim[2] == n
                && claim[3] == unavailable
                && claim[base + 2] == actual.wins
                && claim[base + 3] == actual.clipped_sum
                && claim[16..24] == actual.eligible
                && claim[24..32] == actual.expected
                && actual.missing_pairs == 0
                && actual.sign_disagreements == 0
                && independent_matches;
            failures += usize::from(!pass);
            let [c0, c1] = if arm_i == 0 {
                ["NA".into(), "NA".into()]
            } else {
                [claim[14].to_string(), claim[15].to_string()]
            };
            let csv = |ns: &[i64]| ns.iter().map(i64::to_string).collect::<Vec<_>>().join(",");
            writeln!(summary,
                "{arm}\t{fold}\t{head}\t{}\t{n}\t{}\t{unavailable}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{c0}\t{}\t{c1}\t{}\t{}\t{}\t{}\t{}\t{}",
                claim[2], claim[3], claim[base + 2], actual.wins,
                claim[base + 3], actual.clipped_sum, actual.abstaining_pairs,
                actual.abstaining_sides, actual.missing_pairs, actual.sign_disagreements,
                actual.independent_difference[0], actual.independent_difference[1],
                csv(&claim[16..24]), csv(&actual.eligible), csv(&claim[24..32]), csv(&actual.expected),
                if pass { "PASS" } else { "FAIL" })?;
        }
    }
    selected.flush()?;
    summary.flush()?;
    if failures != 0 {
        return Err(format!("{failures} mismatching pool, point, or objective checks").into());
    }
    println!(
        "PASS: {} emitted pool candidates, {} fixed prototypes, {} achieved fold/head objectives",
        pools.len(),
        claims.len() * 4,
        claims.len() * 2
    );
    Ok(())
}
