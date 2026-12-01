use std::{env, path::Path};

#[allow(dead_code)]
#[path = "../../../codex-4407/panel/src/grade.rs"]
mod grade;

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [packet, cap, frozen, single, crossed, output] = args.as_slice() else {
        panic!("usage: v4-crossed-fact-grade PACKET CAP FROZEN SINGLE CROSSED NEW_OUTPUT");
    };
    let protocol = grade::Protocol {
        truth_schema: "uor-r4.4408-crossed-facts-truth/1",
        grade_schema: "uor-r4.4408-crossed-facts-grade/1",
        arms: ["frozen", "single", "crossed"],
        families: &["canonical", "training1", "training2", "held1", "held2"],
        rows: 88,
        pairs: 28,
    };
    grade::evaluate(
        &protocol,
        Path::new(packet),
        cap.parse().unwrap(),
        [frozen, single, crossed].map(Path::new),
        Path::new(output),
    );
}
