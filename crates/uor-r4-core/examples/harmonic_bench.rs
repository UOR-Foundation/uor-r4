//! What one harmonic-mix step costs on the host at the training shape.
//!
//! batch 24 x lanes 384 sequences of 512 points is one step's worth of mixing for a width-384 model
//! with context 512. If this is small next to the 222 ms step, a host implementation is viable for the
//! arm-D experiment and no kernel is needed; if it is large, D needs a device-side butterfly.

use std::time::Instant;
use uor_r4_core::harmonic_mix::HarmonicFilter;

fn main() {
    let (batch, lanes, time) = (24usize, 384usize, 512usize);
    let filter = HarmonicFilter::real_from_band(
        time,
        &(0..time / 2 + 1)
            .map(|k| if k < 64 { 1.0 } else { 0.25 })
            .collect::<Vec<_>>(),
    );
    let mut signal: Vec<f64> = (0..time)
        .map(|t| (t as f64 * 0.01).sin() + 0.5 * (t as f64 * 0.03).cos())
        .collect();
    let mixes = batch * lanes;

    let start = Instant::now();
    let mut total = 0.0;
    for _ in 0..mixes {
        assert!(filter.mix(&mut signal));
        total += signal[0];
    }
    let elapsed = start.elapsed();
    let per_step_ms = elapsed.as_secs_f64() * 1000.0;
    let one = {
        let mut s = signal.clone();
        let t0 = Instant::now();
        let _ = filter.mix(&mut s);
        t0.elapsed().as_secs_f64() * 1e6
    };
    println!(
        "{mixes} mixes of {time} points: {per_step_ms:.1} ms per training step ({one:.1} us each), checksum {total:.3}"
    );
    println!("step budget is 222 ms; a host mix is {:.1}% of it", per_step_ms / 222.0 * 100.0);
}
