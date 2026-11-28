mod device {
    // Reuse the reviewed driver ABI, state and native score helpers verbatim.
    #![allow(dead_code)]
    include!("../../../codex-4360/runner/src/bin/device.rs");
    include!("opening.rs");
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag, input] if flag == "--check-input" => device::check_input(input),
        [input, cubin, active, output] => device::factorial(input, cubin, active, output),
        _ => Err("usage: factorial-reader OPENINGS.jsonl SERVING.sm89.cubin ACTIVE.uorbfy03 NEW_OUTPUT_DIR".into()),
    }
}
