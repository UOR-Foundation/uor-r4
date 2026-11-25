// Read the deployed D11 codebook and its own sealed admission bank. This
// program only deserializes the carrier and compares integer coordinates.
use std::{env, path::Path};

use uor_r4_integer::discrete_d11::{
    spiralcore_orbit_roots, spiralcore_signed_axes, IntegerDiscreteModel,
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let [artifact]: [String; 1] = env::args()
        .skip(1)
        .collect::<Vec<_>>()
        .try_into()
        .map_err(|_| "usage: token-distance ARTIFACT")?;
    let model = IntegerDiscreteModel::load(Path::new(&artifact))?;
    let reader = model.role_action().ok_or("absent role-action reader")?;
    let policy = reader
        .instruction_policy()
        .ok_or("absent instruction policy")?;
    let bank = &policy.admission;
    let [defer, take] = bank.prototypes.as_slice() else {
        return Err("expected one prototype per admission class".into());
    };
    if bank.width != 1 || defer.target != 0 || take.target != 1 {
        return Err("expected ordered width-one DEFER and TAKE prototypes".into());
    }
    let roots = spiralcore_orbit_roots();
    let phase_one = &spiralcore_signed_axes()[8..16];
    let signatures = reader.signatures();
    let codebook = model.packed_codebook_roots();
    print!(
        "{{\"enabled\":{},\"width\":{},\"signatures\":{signatures:?},\"features\":[{:?},{:?}],\"votes\":[{},{}],\"distances\":[",
        policy.learned_admission, bank.width, defer.feature, take.feature, defer.votes, take.votes,
    );
    for (id, packed) in codebook.into_iter().enumerate() {
        let mut z = [0i16; 32];
        for (block, coordinates) in z.chunks_exact_mut(8).enumerate() {
            let root = &roots[((packed >> (4 * block)) & 15) as usize];
            for (coordinate, &code) in coordinates.iter_mut().zip(phase_one) {
                let root_coordinate = i16::from(root[usize::from(code & 7)]);
                *coordinate = if code & 8 == 0 {
                    root_coordinate
                } else {
                    -root_coordinate
                };
            }
        }
        let l1 = |p: &[i16]| -> u32 {
            z.iter()
                .zip(p)
                .map(|(&x, &y)| u32::from(x.abs_diff(y)))
                .sum()
        };
        let separator = if id == 0 { "" } else { "," };
        print!("{separator}[{},{}]", l1(&defer.feature), l1(&take.feature));
    }
    println!("]}}");
    Ok(())
}
