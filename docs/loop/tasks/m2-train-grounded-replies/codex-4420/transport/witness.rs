// Finite transform witness for two codebook IDs; no model or device invocation.
include!("orbit.rs");
include!("frames.rs");

use std::{env, fs};

fn apply(frame: usize, coordinates: [i32; 8]) -> [i32; 8] {
    std::array::from_fn(|axis| {
        let code = AXES[8 * frame + axis];
        let sign = if code & 8 == 0 { 1 } else { -1 };
        sign * coordinates[usize::from(code & 7)]
    })
}

fn root_id(root: [i32; 8]) -> usize {
    ROOTS.iter().position(|r| r.map(i32::from) == root).unwrap()
}

fn snapped(root: [i32; 8]) -> usize {
    (0..16)
        .min_by_key(|&candidate| {
            let scaled = ROOTS[candidate].map(|x| i32::from(x) * 4);
            let error = std::array::from_fn::<_, 8, _>(|axis| (root[axis] - scaled[axis]).abs());
            (
                error.iter().sum::<i32>(),
                error.iter().filter(|&&e| e != 0).count(),
            )
        })
        .unwrap()
}

fn bank(first: usize, last: usize, u: usize, v: usize, norm: usize) -> [usize; 3] {
    let first = ROOTS[first].map(i32::from);
    let last = ROOTS[last].map(i32::from);
    // For a two-token prefix mid=prev=0, so both relative transforms are v.
    let transported = apply(v, first);
    let full = apply(usize::from(COMPOSE[64 * v + u]), first);
    let sum = std::array::from_fn(|axis| last[axis] + 2 * transported[axis] + full[axis]);
    [
        root_id(apply(norm, ROOTS[snapped(sum)].map(i32::from))),
        root_id(apply(norm, transported)),
        root_id(apply(norm, first)),
    ]
}

fn packed_state(words: &[usize], initial: u32, final_id: u32) -> [usize; 3] {
    let mut state = [0; 3];
    for b in 0..4 {
        let first = ((initial >> (4 * b)) & 15) as usize;
        let last = ((final_id >> (4 * b)) & 15) as usize;
        let out = bank(
            first,
            last,
            words[16 * b + first],
            words[16 * b + last],
            words[64 + b],
        );
        for (code, root) in state.iter_mut().zip(out) {
            *code |= root << (4 * b);
        }
    }
    state
}

fn main() {
    let args = env::args().skip(1).collect::<Vec<_>>();
    assert_eq!(args.len(), 2);
    let roots = fs::read(&args[0]).unwrap();
    assert_eq!(roots.len(), 4096 * 4);
    let initial = u32::from_le_bytes(roots[..4].try_into().unwrap());
    let final_id = u32::from_le_bytes(roots[4..8].try_into().unwrap());
    assert_eq!([initial, final_id], [0x8fd1, 0x2003]);
    let bytes = fs::read(&args[1]).unwrap();
    assert_eq!(bytes.len(), 68 * 4);
    let mut words = bytes
        .chunks_exact(4)
        .map(|x| u32::from_le_bytes(x.try_into().unwrap()) as usize)
        .collect::<Vec<_>>();
    assert!(words.iter().all(|&word| word < 16));
    let initial_carries = packed_state(&words, initial, final_id);
    assert_eq!(initial_carries, [0x206b, 0x206b, 0x1063]);
    assert_eq!(words[3], 10);
    words[3] = 0;
    let bank_zero = packed_state(&words, initial, final_id);
    assert_eq!(bank_zero, [0x2063, 0x2063, 0x1063]);
    words[3] = 10;
    assert_eq!(words[29], 15);
    words[29] = 3;
    let bank_one = packed_state(&words, initial, final_id);
    assert_eq!(bank_one, [0x20ab, 0x206b, 0x1063]);
    let squares = std::array::from_fn::<_, 16, _>(|f| COMPOSE[f * 64 + f]);
    assert_eq!(squares[0], 0);
    assert_eq!(squares[1..], [16; 15]);
    assert!(ROOTS
        .iter()
        .all(|r| apply(16, r.map(i32::from)) == r.map(|v| -i32::from(v))));
    println!("carries snapped transported_midpoint raw_midpoint");
    println!("base                 {initial_carries:04x?}");
    println!("step[3] 10 -> 0      {bank_zero:04x?}");
    println!("step[29] 15 -> 3     {bank_one:04x?}");
    println!("candidate squares {squares:?}");
}
