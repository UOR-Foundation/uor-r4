#![forbid(unsafe_code)]

use native_source_rank_grade::grade_paired;
use std::path::Path;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [original_packet, original_ranks, new_packet, packet_pin, output] = args.as_slice() else {
        return Err("usage: paired-source-credit-grade VERIFIED_4383_PACKET HISTORICAL_RANKS NEW_FIT_PACKET NEW_FIT_PACKET_SHA256 FRESH_OUTPUT".into());
    };
    grade_paired(
        Path::new(original_packet),
        Path::new(original_ranks),
        Path::new(new_packet),
        packet_pin,
        Path::new(output),
    )
}
