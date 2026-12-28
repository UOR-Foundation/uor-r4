//! Integer tables extracted from the R4 research snapshot.
//! The public boundary rejects unused addresses before indexing.
#![forbid(unsafe_code)]
mod weight_codes;
mod hopf2i;
use weight_codes::{E8RootTable, Hopf2ICodebook, E8_ZERO_INDEX, HOPF_2I_COUNT};
use hopf2i::Hopf2IGroupAlgebra;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InvalidAddress { Root(u8), Icosian(u8) }

pub struct Tables {
    roots: E8RootTable,
    code: Hopf2ICodebook,
    group: Hopf2IGroupAlgebra,
}
fn checked(id:u8)->Result<usize,InvalidAddress>{
    if usize::from(id)<HOPF_2I_COUNT {Ok(id.into())} else {Err(InvalidAddress::Icosian(id))}
}
impl Default for Tables{
    fn default()->Self{
        let code=Hopf2ICodebook::build();
        let group=Hopf2IGroupAlgebra::build(&code);
        Self{roots:E8RootTable::build(),code,group}
    }
}
impl Tables{
    /// Root indices 0 through 239, plus zero sentinel 240. Result in doubled units.
    pub fn root_dot(&self,id:u8,x:&[i32;8])->Result<i64,InvalidAddress>{
        if id>E8_ZERO_INDEX{return Err(InvalidAddress::Root(id))}
        Ok(self.roots.dot_2x_add_only(id,x))
    }
    /// Returns (a,b) for twice the dot product in Z[φ], a + bφ.
    pub fn icosian_dot(&self,id:u8,x:&[i32;4])->Result<(i64,i64),InvalidAddress>{
        checked(id)?;
        Ok(self.code.dot_2x_zphi_add_only(id,x))
    }
    pub fn base_fiber(&self,id:u8)->Result<(u8,u8),InvalidAddress>{
        let i=checked(id)?;
        Ok((self.code.base_idx[i],self.code.fiber_idx[i]))
    }
    pub fn relative(&self,a:u8,b:u8)->Result<u8,InvalidAddress>{
        let i=self.group.inv_table[checked(a)?] as usize;
        Ok(self.group.mul_table[i][checked(b)?])
    }
    pub fn distance(&self,a:u8,b:u8)->Result<u8,InvalidAddress>{
        checked(a)?;checked(b)?;
        Ok(self.group.geodesic_distance(a,b))
    }
    pub fn neighbors(&self,a:u8)->Result<[u8;12],InvalidAddress>{
        checked(a)?;
        Ok(self.group.cayley_hop_neighbors(a))
    }
    pub fn poles(&self)->(u8,u8){(self.group.identity_idx,self.group.antipode_idx)}
    pub fn diameter(&self)->u8{self.group.diameter}
    pub fn address(&self,base:u8,fiber:u8)->Option<u8>{
        self.code.coset_table.get(base as usize)?.get(fiber as usize).copied()
    }
}
#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn roots()->Result<(),InvalidAddress>{
        let t=Tables::default();
        let x=[i32::MIN,i32::MAX,0,-6,7,1,-1,3];
        let mut unique=std::collections::BTreeSet::new();
        for id in 0..240{
            let root=t.roots.roots_2x[id as usize];
            assert!(unique.insert(root));
            assert_eq!(root.iter().map(|&a|i32::from(a).pow(2)).sum::<i32>(),8);
            assert_eq!(t.root_dot(id,&x)?,root.iter().zip(x).map(|(&a,b)|i64::from(a)*i64::from(b)).sum::<i64>());
        }
        assert_eq!(t.root_dot(240,&x)?,0);
        assert!(t.root_dot(241,&x).is_err());
        Ok(())
    }
    #[test]
    fn fibers_and_distances()->Result<(),InvalidAddress>{
        let t=Tables::default();
        let (one,minus)=t.poles();
        assert_eq!(t.distance(one,minus)?,t.diameter());
        for i in 0..120{
            let (b,f)=t.base_fiber(i)?;
            assert_eq!(t.address(b,f),Some(i));
            let n=t.neighbors(i)?;
            for j in 0..120{
                let d=t.distance(i,j)?;
                assert_eq!(i==j,d==0);
                assert_eq!(d,t.distance(j,i)?);
                assert_eq!(n.contains(&j),d==1);
                let r=t.relative(i,j)?;
                assert_eq!(t.distance(one,r)?,d);
                assert_eq!(t.icosian_dot(r,&[1,0,0,0])?==(0,1),d==1);
            }
        }
        assert!(t.neighbors(120).is_err());
        assert!(t.relative(0,255).is_err());
        assert_eq!(t.address(30,0),None);
        assert_eq!(t.address(0,4),None);
        Ok(())
    }

    // Read only the doubled coordinates. The oracle uses neither the group
    // tables nor the production multiplication, inverse or phase routines.
    type Quaternion = [(i64, i64); 4];

    fn doubled(t: &Tables, id: u8) -> Quaternion {
        let i = usize::from(id);
        std::array::from_fn(|k| {
            (i64::from(t.code.z_phi_a[i][k]), i64::from(t.code.z_phi_b[i][k]))
        })
    }

    fn product(left: Quaternion, right: Quaternion) -> Quaternion {
        // Basis 1, i, j, k. Each signed entry names a one-based output axis.
        const BASIS: [[i8; 4]; 4] = [
            [1, 2, 3, 4],
            [2, -1, 4, -3],
            [3, -4, -1, 2],
            [4, 3, -2, -1],
        ];
        let mut out = [(0, 0); 4];
        for ((a, b), row) in left.into_iter().zip(BASIS) {
            for ((c, d), axis) in right.into_iter().zip(row) {
                let sign = i64::from(axis.signum());
                let dst = &mut out[usize::from(axis.unsigned_abs()) - 1];
                // (a + bφ)(c + dφ) with φ² = 1 + φ.
                dst.0 += sign * (a * c + b * d);
                dst.1 += sign * (a * d + b * c + b * d);
            }
        }
        out
    }

    #[test]
    fn relative_and_right_phase_order() -> Result<(), InvalidAddress> {
        let t = Tables::default();
        let i = [(0, 0), (1, 0), (0, 0), (0, 0)];
        // The first eight addresses are ±1, ±i, ±j, ±k. Both i⁻¹j and
        // ji equal −k. Reversing either multiplication gives +k.
        assert_eq!(t.poles(), (0, 1));
        assert_eq!(t.relative(2, 4)?, 7);
        assert_eq!(t.address(1, 1), Some(7));
        assert_eq!(product(doubled(&t, 4), i), doubled(&t, 7));
        assert_eq!(product(i, doubled(&t, 4)), doubled(&t, 6));

        let mut used = [false; 120];
        for base in 0..30 {
            // The canonical representative is the first unassigned address.
            let first = used.iter().position(|&v| !v).expect("missing coset");
            let q = doubled(&t, u8::try_from(first).unwrap());
            let mut expected = q;
            for phase in 0..4 {
                let id = t.address(base, phase).expect("missing phase");
                assert_eq!(t.base_fiber(id)?, (base, phase));
                assert!(!used[usize::from(id)]);
                used[usize::from(id)] = true;
                assert_eq!(doubled(&t, id), expected, "base {base}, phase {phase}");
                expected = product(expected, i);
            }
            assert_eq!(expected, q);
        }
        assert!(used.into_iter().all(|v| v));

        for a in 0..120 {
            let neighbors = t.neighbors(a)?;
            for b in 0..120 {
                // Left cancellation tests a⁻¹b without computing an inverse.
                let r = doubled(&t, t.relative(a, b)?);
                let four_b = doubled(&t, b).map(|(x, y)| (2 * x, 2 * y));
                assert_eq!(product(doubled(&t, a), r), four_b, "a={a}, b={b}");
                // For distinct vertices a shortest path must begin at a
                // neighbor minimizing the remaining distance to b.
                if a != b {
                    let mut best = u8::MAX;
                    for n in neighbors {
                        best = best.min(t.distance(n, b)?);
                    }
                    assert_eq!(u16::from(t.distance(a, b)?), 1 + u16::from(best));
                }
            }
        }
        Ok(())
    }

    #[test]
    fn signed_dot_extremes() -> Result<(), InvalidAddress> {
        let t = Tables::default();
        // Every corner of the signed input boxes, with widening before
        // multiplication. In particular −i32::MIN must not wrap.
        for mask in 0..256 {
            let x: [i32; 8] = std::array::from_fn(|j| {
                if mask & (1 << j) == 0 { i32::MIN } else { i32::MAX }
            });
            for id in 0..240 {
                let row = t.roots.roots_2x[usize::from(id)];
                let exact: i128 = row.into_iter().zip(x)
                    .map(|(a, v)| i128::from(a) * i128::from(v))
                    .sum();
                assert_eq!(i128::from(t.root_dot(id, &x)?), exact);
            }
            assert_eq!(t.root_dot(240, &x)?, 0);
            if mask < 16 {
                let y = [x[0], x[1], x[2], x[3]];
                for id in 0..120 {
                    let mut exact = (0_i128, 0_i128);
                    for ((a, b), v) in doubled(&t, id).into_iter().zip(y) {
                        exact.0 += i128::from(a) * i128::from(v);
                        exact.1 += i128::from(b) * i128::from(v);
                    }
                    let (a, b) = t.icosian_dot(id, &y)?;
                    assert_eq!((i128::from(a), i128::from(b)), exact);
                }
            }
        }
        Ok(())
    }

    #[test]
    fn unused_addresses_are_rejected() {
        let t = Tables::default();
        for id in 241..=u8::MAX {
            assert_eq!(t.root_dot(id, &[0; 8]), Err(InvalidAddress::Root(id)));
        }
        for id in 120..=u8::MAX {
            let err = InvalidAddress::Icosian(id);
            assert_eq!(t.icosian_dot(id, &[0; 4]), Err(err));
            assert_eq!(t.base_fiber(id), Err(err));
            assert_eq!(t.neighbors(id), Err(err));
            assert_eq!(t.relative(0, id), Err(err));
            assert_eq!(t.relative(id, 0), Err(err));
            assert_eq!(t.distance(0, id), Err(err));
            assert_eq!(t.distance(id, 0), Err(err));
        }
        for base in 0..=u8::MAX {
            for phase in 0..=u8::MAX {
                if base >= 30 || phase >= 4 {
                    assert_eq!(t.address(base, phase), None);
                }
            }
        }
    }
}
