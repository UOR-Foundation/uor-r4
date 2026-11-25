use std::env;
use std::fs;

const MAGIC: u32 = 0x3141_4352;
const HEADER: usize = 8;
const ROW: usize = 40;
const CASE: usize = 49;
const GEOMETRY: usize = 64 * 8 + 16 * 8;

fn main() {
    let mut arguments = env::args().skip(1);
    let bytes = fs::read(arguments.next().expect("fit.request")).expect("read fit packet");
    let teacher = fs::read_to_string(arguments.next().expect("teacher TSV")).expect("read teacher");
    let words: Vec<u32> = bytes
        .chunks_exact(4)
        .map(|word| u32::from_le_bytes(word.try_into().expect("word width")))
        .collect();
    let [magic, mode, rows, cases, tapes, cap, roots, signatures] =
        words[..HEADER].try_into().expect("header");
    assert_eq!((magic, mode, cap), (MAGIC, 1, 1));
    let (rows, cases, tapes, roots, signatures) = (
        rows as usize,
        cases as usize,
        tapes as usize,
        roots as usize,
        signatures as usize,
    );
    let case_start = HEADER + rows * ROW;
    let tape_start = case_start + cases * CASE;
    assert_eq!(
        bytes.len(),
        4 * (tape_start + tapes + roots + 2 * signatures + GEOMETRY)
    );
    println!("{{\"rows\":{rows},\"cases\":{cases}}}");
    for row in words[HEADER..case_start].chunks_exact(ROW) {
        assert_eq!(row[38..], [0, 0]);
        emit("row", row, &row[35..38]);
    }
    let mut teacher_cases = teacher.lines();
    let mut next_offset = 0;
    for case in words[case_start..tape_start].chunks_exact(CASE) {
        let mut expected = teacher_cases
            .next()
            .expect("teacher ended before the packet")
            .split_ascii_whitespace()
            .map(|word| word.parse::<u32>().expect("teacher TSV integer"));
        let offset = case[35] as usize;
        let length = case[36] as usize;
        assert_eq!(offset, next_offset);
        assert!(offset + length <= tapes);
        assert!(case[37..49].iter().copied().eq(expected.by_ref().take(12)));
        assert!(words[tape_start + offset..tape_start + offset + length]
            .iter()
            .copied()
            .eq(expected));
        next_offset += length;
        emit("case", case, &case[43..46]);
    }
    assert_eq!(next_offset, tapes);
    assert!(
        teacher_cases.next().is_none(),
        "packet ended before teacher"
    );
}

fn emit(kind: &str, words: &[u32], action: &[u32]) {
    let coordinates: Vec<i16> = words[..32]
        .iter()
        .map(|&word| i16::try_from(word as i32).expect("signed instruction coordinate"))
        .collect();
    println!(
        "{{\"kind\":\"{kind}\",\"instruction\":{coordinates:?},\"completed\":{},\"recent\":{:?},\"action\":{action:?}}}",
        words[32], &words[33..35]
    );
}
