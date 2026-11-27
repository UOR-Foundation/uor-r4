//! Lloyd versus an e-means-style mini-batch EMA optimiser at the readout's own shape:
//! 8,192 table rows, 384 dimensions, 256 cells, 8 passes.
//!
//! Both minimise the same objective (mean squared displacement to the nearest centroid) and return
//! the same kind of output, so this measures the only thing that differs here: wall time and the
//! loss reached at a fixed number of passes. Batch size and step size follow the paper's scaling
//! laws for n = 8,192, k = 256, T = 8.
//!
//! Run: `cargo run --release -p uor-r4-core --example kmeans_probe`

use std::time::Instant;

fn data(n: usize, d: usize) -> Vec<f32> {
    // A deterministic pseudo-random table with a little block structure, so the clusters are not a
    // uniform cloud (the trained table is not one either).
    let mut out = Vec::with_capacity(n * d);
    let mut state = 0x2545_F491_4F6C_DD1Du64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state as f32 / u64::MAX as f32) * 2.0 - 1.0
    };
    for i in 0..n {
        let block = (i % 32) as f32;
        for _ in 0..d {
            out.push(next() * 0.1 + block * 0.03);
        }
    }
    out
}

fn sq_dist(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum()
}

fn assign(points: &[f32], cent: &[f32], n: usize, d: usize, k: usize, idx: &mut [usize]) -> f64 {
    let mut inertia = 0.0f64;
    for i in 0..n {
        let row = &points[i * d..(i + 1) * d];
        let mut best = 0usize;
        let mut best_d = f32::INFINITY;
        for c in 0..k {
            let d2 = sq_dist(row, &cent[c * d..(c + 1) * d]);
            if d2 < best_d {
                best_d = d2;
                best = c;
            }
        }
        idx[i] = best;
        inertia += f64::from(best_d);
    }
    inertia / n as f64
}

fn lloyd(points: &[f32], n: usize, d: usize, k: usize, epochs: usize) -> (f64, f64) {
    let start = Instant::now();
    let mut cent = vec![0.0f32; k * d];
    for c in 0..k {
        cent[c * d..(c + 1) * d].copy_from_slice(&points[(c * (n / k)) * d..(c * (n / k) + 1) * d]);
    }
    let mut idx = vec![0usize; n];
    let mut sum = vec![0.0f32; k * d];
    let mut count = vec![0usize; k];
    for _ in 0..epochs {
        assign(points, &cent, n, d, k, &mut idx);
        sum.fill(0.0);
        count.fill(0);
        for i in 0..n {
            let c = idx[i];
            count[c] += 1;
            for (s, v) in sum[c * d..(c + 1) * d].iter_mut().zip(&points[i * d..(i + 1) * d]) {
                *s += v;
            }
        }
        for c in 0..k {
            if count[c] > 0 {
                let n_c = count[c] as f32;
                for s in sum[c * d..(c + 1) * d].iter_mut() {
                    *s /= n_c;
                }
                cent[c * d..(c + 1) * d].copy_from_slice(&sum[c * d..(c + 1) * d]);
            }
        }
    }
    let inertia = assign(points, &cent, n, d, k, &mut idx);
    (inertia, start.elapsed().as_secs_f64())
}

fn e_means(points: &[f32], n: usize, d: usize, k: usize, epochs: usize) -> (f64, f64) {
    let start = Instant::now();
    // The paper's default batch law, rounded to a power of two, and its step law.
    let batch = (0.035 * (k as f64).powf(0.13) * (n as f64).powf(0.88)
        * (epochs as f64).powf(0.81))
    .log2()
    .round();
    let batch = 1usize << (batch.clamp(4.0, 15.0) as u32);
    let alpha = (0.824
        * (k as f64).powf(-0.46)
        * (batch as f64).powf(0.90)
        * (n as f64).powf(-0.45)
        * (epochs as f64).powf(-0.11))
    .min(1.0);
    let mut cent = vec![0.0f32; k * d];
    for c in 0..k {
        cent[c * d..(c + 1) * d].copy_from_slice(&points[(c * (n / k)) * d..(c * (n / k) + 1) * d]);
    }
    let mut sum = vec![0.0f32; k * d];
    let mut count = vec![0usize; k];
    let mut idx = vec![0usize; n];
    let mut state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        state as usize
    };
    for _ in 0..epochs {
        // One shuffled pass in mini-batches; centroids move by an EMA step after each batch.
        let mut order: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = next() % (i + 1);
            order.swap(i, j);
        }
        for chunk in order.chunks(batch) {
            sum.fill(0.0);
            count.fill(0);
            for &i in chunk {
                let row = &points[i * d..(i + 1) * d];
                let mut best = 0usize;
                let mut best_d = f32::INFINITY;
                for c in 0..k {
                    let d2 = sq_dist(row, &cent[c * d..(c + 1) * d]);
                    if d2 < best_d {
                        best_d = d2;
                        best = c;
                    }
                }
                idx[i] = best;
                count[best] += 1;
                for (s, v) in sum[best * d..(best + 1) * d].iter_mut().zip(row) {
                    *s += v;
                }
            }
            for c in 0..k {
                if count[c] > 0 {
                    let n_c = count[c] as f32;
                    for w in 0..d {
                        // EMA toward this batch's mean: c <- (1 - alpha) c + alpha * mean.
                        let mean = sum[c * d + w] / n_c;
                        cent[c * d + w] += alpha as f32 * (mean - cent[c * d + w]);
                    }
                }
            }
        }
    }
    let inertia = assign(points, &cent, n, d, k, &mut idx);
    (inertia, start.elapsed().as_secs_f64())
}

fn main() {
    let (n, d, k) = (8_192usize, 384usize, 256usize);
    let points = data(n, d);
    for epochs in [2usize, 8] {
        let (l_loss, l_s) = lloyd(&points, n, d, k, epochs);
        let (e_loss, e_s) = e_means(&points, n, d, k, epochs);
        println!(
            "epochs {epochs:2}: lloyd {l_loss:8.5} in {l_s:6.3}s | e-means {e_loss:8.5} in {e_s:6.3}s"
        );
    }
}
