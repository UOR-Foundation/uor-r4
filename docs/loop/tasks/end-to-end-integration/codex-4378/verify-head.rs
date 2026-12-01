// Independent readback of signed integer prototypes from a frozen CUDA fit.
// Inputs: model digest, externally verified TRAIN digest, TRAIN TSV, saved head.
use std::{collections::BTreeSet, env, fs};

fn digest(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn main() {
    let args: Vec<_> = env::args().skip(1).collect();
    let [model_pin, train_pin, tape, artifact] = args.as_slice() else {
        panic!("expected MODEL_SHA256 TRAIN_SHA256 TRAIN.tsv HEAD.bin")
    };
    let head = fs::read(artifact).expect("read serialized head");
    let tape = fs::read_to_string(tape).expect("read fitting tape");
    assert_eq!(head.len(), 4188);
    assert_eq!(&head[..8], b"UORREL01");
    let word = |i| i32::from_le_bytes(head[i..i + 4].try_into().unwrap());
    assert_eq!((word(8), word(12), word(16)), (1, 512, 3422));
    assert_eq!(&digest(&head[20..52]), model_pin);
    assert_eq!(&digest(&head[52..84]), train_pin);
    let mut sums = [[0i64; 512]; 2];
    let mut counts = [0i32; 2];
    let mut ids = BTreeSet::new();
    for row in tape.lines() {
        let mut fields = row.split_ascii_whitespace();
        let id: u64 = fields.next().unwrap().parse().unwrap();
        assert!(ids.insert(id), "duplicate case ID {id}");
        let label: usize = fields.next().unwrap().parse().unwrap();
        counts[label] += 1;
        for sum in &mut sums[label] {
            let x: i32 = fields.next().unwrap().parse().unwrap();
            assert!((-4_194_304..=4_194_304).contains(&x));
            *sum += i64::from(x);
        }
        assert!(fields.next().is_none());
    }
    for (class, prototype) in sums.iter().enumerate() {
        assert!(counts[class] > 0);
        assert_eq!(word(84 + 4 * class), counts[class]);
        for (j, sum) in prototype.iter().enumerate() {
            let saved = word(92 + 4 * (class * 512 + j));
            assert_eq!(
                i64::from(saved),
                sum / i64::from(counts[class]),
                "class {class} coordinate {j}"
            );
        }
    }
    println!(
        "verified {} TRAIN IDs, class counts {:?}, all 1024 signed prototype words",
        ids.len(),
        counts
    );
}
