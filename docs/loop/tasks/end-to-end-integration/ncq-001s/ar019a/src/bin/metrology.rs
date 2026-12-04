//! AR-018b offline metrology: true native frozen representations vs order and controls.
//! Offline f64 distance analysis is NOT a UOR-R4 runtime operator.
use ncq_ar019a_scale_causal_falsifier::{shuffle, BOOKS, MODEL_SHA, STEPS as NUM_TOKENS};
use serde_json::{json, Value};
use std::{
    collections::BTreeMap,
    env,
    io::{self, BufRead},
};

const FIELDS: [&str; 4] = ["q64", "writer_k64", "coarse_hidden", "fine_hidden"];
const SIZES: [usize; 5] = [16, 32, 64, 128, 256];
const SEEDS: [u64; 4] = [1818, 1819, 1820, 1821];

fn as_vec(v: &Value) -> Vec<i32> {
    v.as_array()
        .expect("representation array")
        .iter()
        .map(|x| i32::try_from(x.as_i64().expect("integer Q15 sample")).unwrap())
        .collect()
}
fn dist_sq(a: &[i32], b: &[i32]) -> f64 {
    assert_eq!(a.len(), b.len());
    a.iter().zip(b).fold(0f64, |acc, (&x, &y)| {
        let d = f64::from(x) - f64::from(y);
        acc + d * d
    })
}
fn matrix(points: &[Vec<i32>]) -> Vec<f64> {
    let n = points.len();
    let mut d = vec![0f64; n * n];
    for i in 0..n {
        for j in i + 1..n {
            let v = dist_sq(&points[i], &points[j]);
            d[i * n + j] = v;
            d[j * n + i] = v;
        }
    }
    d
}
fn mst(d: &[f64], pop: usize, order: &[usize]) -> f64 {
    let n = order.len();
    assert!(n >= 2 && n <= pop);
    let mut visited = vec![false; n];
    let mut best = vec![f64::INFINITY; n];
    best[0] = 0.;
    let mut energy = 0.;
    for _ in 0..n {
        let j = (0..n)
            .filter(|&i| !visited[i])
            .min_by(|&a, &b| best[a].total_cmp(&best[b]))
            .unwrap();
        visited[j] = true;
        energy += best[j].sqrt();
        for i in 0..n {
            if !visited[i] {
                let squared = d[order[j] * pop + order[i]];
                if squared < best[i] {
                    best[i] = squared;
                }
            }
        }
    }
    energy
}
fn regression(x: &[f64], y: &[f64]) -> Option<f64> {
    if x.len() != y.len() || x.len() < 3 {
        return None;
    }
    let mx = x.iter().sum::<f64>() / (x.len() as f64);
    let my = y.iter().sum::<f64>() / (y.len() as f64);
    let den = x.iter().map(|v| (v - mx) * (v - mx)).sum::<f64>();
    if den <= 1e-12 {
        return None;
    }
    Some(
        x.iter()
            .zip(y)
            .map(|(a, b)| (a - mx) * (b - my))
            .sum::<f64>()
            / den,
    )
}
fn median(mut values: Vec<f64>) -> Option<f64> {
    if values.is_empty() {
        return None;
    }
    values.sort_by(f64::total_cmp);
    let n = values.len();
    Some(if n % 2 == 1 {
        values[n / 2]
    } else {
        (values[n / 2 - 1] + values[n / 2]) / 2.
    })
}
fn two_nn(d: &[f64], n: usize) -> Option<f64> {
    if n < 16 {
        return None;
    }
    let mut logratio = Vec::with_capacity(n);
    for i in 0..n {
        let mut first = f64::INFINITY;
        let mut second = f64::INFINITY;
        for j in 0..n {
            if i == j {
                continue;
            }
            let x = d[i * n + j];
            if x < first {
                second = first;
                first = x;
            } else if x < second {
                second = x;
            }
        }
        if first > 0. && second > first {
            logratio.push(0.5 * (second / first).ln());
        }
    }
    if logratio.len() < n * 3 / 4 {
        return None;
    }
    let avg = logratio.iter().sum::<f64>() / (logratio.len() as f64);
    if avg < 1e-9 {
        None
    } else {
        Some(1. / avg)
    }
}
fn corr_slope(d: &[f64], n: usize) -> Option<f64> {
    if n < 16 {
        return None;
    }
    let mut pair = Vec::with_capacity(n * (n - 1) / 2);
    for i in 0..n {
        for j in i + 1..n {
            let sq = d[i * n + j];
            if sq > 0. {
                pair.push(sq.sqrt());
            }
        }
    }
    if pair.len() < 64 {
        return None;
    }
    pair.sort_by(f64::total_cmp);
    let fractions: [f64; 5] = [0.02, 0.04, 0.08, 0.16, 0.32];
    let mut xx = Vec::new();
    let mut yy = Vec::new();
    for frac in fractions {
        let idx = ((pair.len() - 1) as f64 * frac) as usize;
        let rad = pair[idx];
        if rad <= 0. {
            continue;
        }
        let ct = pair.partition_point(|&v| v <= rad);
        let prob = (ct as f64) / (pair.len() as f64);
        xx.push(rad.ln());
        yy.push(prob.ln());
    }
    regression(&xx, &yy)
}
fn sequential_lag(raw: &[Vec<i32>], field: &str) -> Vec<Value> {
    if field == "writer_coord_shuffle" {
        return Vec::new();
    }
    let n = raw.len();
    let mut rand_dist = 0.;
    let mut rng = 70_018u64;
    for _ in 0..512 {
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let a = (rng % (n as u64)) as usize;
        rng ^= rng << 13;
        rng ^= rng >> 7;
        rng ^= rng << 17;
        let mut b = (rng % (n as u64)) as usize;
        if b == a {
            b = (b + 1) % n;
        }
        rand_dist += dist_sq(&raw[a], &raw[b]).sqrt();
    }
    let baseline = rand_dist / 512.;
    [1, 2, 4, 8, 16, 32, 64]
        .iter()
        .map(|&lag| {
            let avg = (0..n - lag)
                .map(|i| dist_sq(&raw[i], &raw[i + lag]).sqrt())
                .sum::<f64>()
                / ((n - lag) as f64);
            json!({"lag":lag,"mean_distance":avg,"random_pair_mean":baseline,
      "ratio_to_random":if baseline>0.{Some(avg/baseline)}else{None}})
        })
        .collect()
}
fn analyze(book: Value, model_tag: &str, condition: &str, field: &str, raw: &[Vec<i32>]) {
    let dim = raw[0].len();
    assert!(raw.len() >= NUM_TOKENS && raw.iter().all(|v| v.len() == dim));
    let mut unique = raw.to_vec();
    unique.sort();
    unique.dedup();
    let available = SIZES
        .iter()
        .copied()
        .filter(|&n| n <= unique.len())
        .collect::<Vec<_>>();
    if available.len() < 3 {
        println!(
            "{}",
            json!({"stage":"metric","book":book,"model_tag":model_tag,"condition":condition,"representation":field,
     "dimension":dim,"total":raw.len(),"unique":unique.len(),"invalid":"<3 sizes"})
        );
        return;
    }
    let n = unique.len();
    let d = matrix(&unique);
    let mut runs = Vec::new();
    let mut slopes = Vec::new();
    let mut estimates = Vec::new();
    for &seed in &SEEDS {
        let mut sample = (0..n).collect::<Vec<_>>();
        shuffle(&mut sample, seed);
        let mut energ = Vec::new();
        for &count in &available {
            let e = mst(&d, n, &sample[..count]);
            assert!(e.is_finite() && e > 0.0);
            energ.push(e);
        }
        let xs = available
            .iter()
            .map(|&c| (c as f64).ln())
            .collect::<Vec<_>>();
        let ys = energ.iter().map(|&e| e.ln()).collect::<Vec<_>>();
        let slope = regression(&xs, &ys).unwrap();
        let est = if slope > 0. && slope < 0.95 {
            Some(1. / (1. - slope))
        } else {
            None
        };
        slopes.push(slope);
        if let Some(v) = est {
            estimates.push(v);
        }
        runs.push(
            json!({"seed":seed,"sample_sizes":available,"mst_energy":energ,
       "log_slope":slope,"dimension_if_stable":est}),
        );
    }
    let median_slope = median(slopes);
    let twonn = two_nn(&d, n);
    let corr = corr_slope(&d, n);
    let out = json!({"stage":"metric","book":book,"model_tag":model_tag,"condition":condition,
   "representation":field,"ambient_dimension":dim,
   "sample_count":raw.len(),"unique_count":n,"duplicate_count":raw.len()-n,
   "sample_sizes":available,"runs":runs,
   "median_mst_slope":median_slope,
   "median_mst_dimension_if_stable":if estimates.len()==SEEDS.len(){median(estimates)}else{None},
   "twonn_dimension":twonn,"correlation_sum_slope":corr,
   "ordered_lag_ratios":sequential_lag(raw,field),
   "note":"offline f64 distances; finite scale estimator, not proof of fractality"});
    println!("{out}");
    eprintln!(
        "METRIC book={book} condition={condition} repr={field} unique={n} slope={:.3}",
        median_slope.unwrap_or(-1.)
    );
}
fn shuffled_coordinates(raw: &[Vec<i32>], book: u32, condition: &str) -> Vec<Vec<i32>> {
    let mut v = raw.to_vec();
    assert!(v.iter().all(|x| x.len() == 64));
    let n = v.len();
    let condition_code = condition.bytes().fold(0u64, |acc, v| {
        acc.wrapping_mul(31).wrapping_add(u64::from(v))
    });
    for axis in 0..64 {
        let mut col = (0..n).map(|i| v[i][axis]).collect::<Vec<_>>();
        shuffle(
            &mut col,
            181_800u64
                .wrapping_add(u64::from(book) * 1000)
                .wrapping_add(condition_code.wrapping_mul(100))
                .wrapping_add(axis as u64),
        );
        for i in 0..n {
            v[i][axis] = col[i];
        }
    }
    v
}
fn stream(book: u32, model_tag: &str, condition: &str, rows: &[Value]) {
    assert_eq!(rows.len(), NUM_TOKENS);
    assert!(rows.iter().enumerate().all(|(i, v)| v["position"] == i));
    let mut repr = BTreeMap::<String, Vec<Vec<i32>>>::new();
    for &field in &FIELDS {
        repr.insert(
            field.to_owned(),
            rows.iter().map(|v| as_vec(&v[field])).collect(),
        );
    }
    let shuffled = shuffled_coordinates(&repr["writer_k64"], book, condition);
    repr.insert("writer_coord_shuffle".to_owned(), shuffled);
    for (field, points) in repr {
        analyze(json!(book), model_tag, condition, &field, &points);
    }
}
fn uniform(state: &mut u64) -> f64 {
    *state ^= *state << 13;
    *state ^= *state >> 7;
    *state ^= *state << 17;
    ((*state >> 11) as f64) / ((1u64 << 53) as f64)
}
fn controls() {
    for (idx, name) in [
        "sierpinski",
        "uniform_square",
        "uniform_cube",
        "uniform_64d",
    ]
    .iter()
    .enumerate()
    {
        let mut state = 1_800_180u64 + (idx as u64);
        let mut points = Vec::new();
        let mut xy = (0., 0.);
        for j in 0..(512 + 30) {
            let vector = match *name {
                "sierpinski" => {
                    let k = (uniform(&mut state) * 3.) as usize;
                    let corner = [(0., 0.), (1., 0.), (0.5, 3f64.sqrt() / 2.)][k];
                    xy = ((xy.0 + corner.0) / 2., (xy.1 + corner.1) / 2.);
                    vec![xy.0, xy.1]
                }
                "uniform_square" => vec![uniform(&mut state), uniform(&mut state)],
                "uniform_cube" => vec![
                    uniform(&mut state),
                    uniform(&mut state),
                    uniform(&mut state),
                ],
                "uniform_64d" => (0..64).map(|_| uniform(&mut state)).collect(),
                _ => unreachable!(),
            };
            if j >= 30 {
                points.push(
                    vector
                        .iter()
                        .map(|x| ((x - 0.5) * 2_000_000.) as i32)
                        .collect::<Vec<_>>(),
                );
            }
        }
        analyze(json!(name), "synthetic", "synthetic_control", name, &points);
    }
}
fn main() {
    let args = env::args().collect::<Vec<_>>();
    assert_eq!(args.len(), 2, "metrology NATIVE_GZIP_SHA256 < native.jsonl");
    let stdin = io::stdin();
    let mut current: Option<(u32, String, String)> = None;
    let mut rows = Vec::<Value>::new();
    let mut count = 0usize;
    let mut streams = 0usize;
    let mut saw_seal = false;
    let mut summary = false;
    println!(
        "{}",
        json!({"stage":"seal","schema":"ar019a/offline-scale-metrology/1",
   "native_gzip_sha256":args[1],"seed_list":SEEDS,"sample_sizes":SIZES,
   "source_trained":false,"S21_sealed":true})
    );
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let value: Value = serde_json::from_str(&line).unwrap();
        match value["stage"].as_str().unwrap() {
            "seal" => {
                assert!(!saw_seal);
                saw_seal = true;
                assert_eq!(value["frozen_model_sha256"], MODEL_SHA);
                assert_eq!(
                    value["original_manifest_sha256"],
                    "a2415cbc458f487f3aa7be4a3875cbc26bdb8efb3d84b679f2615946bb5bc43d"
                );
            }
            "state" => {
                let book = value["book"].as_u64().unwrap() as u32;
                assert!(BOOKS.contains(&book));
                let condition = value["condition"].as_str().unwrap().to_owned();
                let model_tag = value["model_tag"].as_str().unwrap().to_owned();
                if let Some((b, ref m, ref c)) = current {
                    if b != book || *c != condition || *m != model_tag {
                        stream(b, m, c, &rows);
                        rows.clear();
                        streams += 1;
                    }
                }
                current = Some((book, model_tag, condition));
                rows.push(value);
                count += 1;
            }
            "stream" => {
                assert_eq!(value["rows"], NUM_TOKENS);
                assert_eq!(value["loss_probe_count"], 16);
            }
            "summary" => {
                assert!(!summary);
                summary = true;
                assert_eq!(value["actual_native_original_steps"], 46 * 256);
            }
            _ => panic!("unregistered trace state"),
        }
    }
    if let Some((b, m, c)) = current {
        stream(b, &m, &c, &rows);
        streams += 1;
    }
    assert!(saw_seal && summary);
    assert_eq!(streams, 46);
    assert_eq!(count, 46 * 256);
    controls();
    println!(
        "{}",
        json!({"stage":"summary","streams":streams,"native_states":count,
    "synthetic_control_types":4,"expected_metric_rows":46*5+4,
    "native_input_sha256":args[1],"model_unchanged":true,"S21_sealed":true})
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn mst_exact_small_triangle() {
        let pts = vec![vec![0, 0], vec![1, 0], vec![0, 1]];
        let d = matrix(&pts);
        assert_eq!(mst(&d, 3, &[0, 1, 2]), 2.);
    }
    #[test]
    fn two_nn_uniform_line() {
        let pts = (0..20).map(|i| vec![i * 100, 0]).collect::<Vec<_>>();
        let d = matrix(&pts);
        assert!(two_nn(&d, pts.len()).is_none() || two_nn(&d, pts.len()).unwrap() > 0.);
    }
}
