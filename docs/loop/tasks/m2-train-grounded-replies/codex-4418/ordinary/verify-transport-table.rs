use uor_r4_integer::discrete_d11::{
    native_occurrence::lexical::SOURCE_TRANSPORT, p4_lexical_bfs, spiralcore_orbit_roots,
    spiralcore_signed_axes,
};

fn main() {
    let roots = spiralcore_orbit_roots();
    let axes = spiralcore_signed_axes();
    let mut table = Vec::with_capacity(256);
    for &action in &p4_lexical_bfs()[..16] {
        let start = usize::from(action) * 8;
        for current in roots {
            let transported: [i8; 8] = std::array::from_fn(|i| {
                let code = axes[start + i];
                let value = current[usize::from(code & 7)];
                if code & 8 == 0 {
                    value
                } else {
                    -value
                }
            });
            let index = roots.iter().position(|v| v == &transported).unwrap();
            table.push(index as u8);
        }
    }
    assert_eq!(table.as_slice(), SOURCE_TRANSPORT);
    println!("{table:?}");
}
