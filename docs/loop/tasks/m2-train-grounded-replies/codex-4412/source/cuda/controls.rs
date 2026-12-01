const LANES: usize = 12;
const LAYERS: usize = 6;
const DIM: usize = 1024;
const HEADS: usize = 8;
const SUB_KEYS: usize = 16;
const PKM_TOP: usize = 4;
const CARRY: usize = LAYERS * DIM;
const SHIFT: usize = 7 * CARRY;
const ROUTE: usize = LAYERS * HEADS * (4 * PKM_TOP + 2 * SUB_KEYS);
const READ: usize = LAYERS * DIM;
const GATE: usize = LAYERS * DIM / 4;
const TAIL: usize = 7 * DIM;
const HEAD: usize = 3 + 64 + 64;

fn seed_state(lane: usize, carry: &mut [i32], shift: &mut [i32]) {
    for (i,w) in carry.iter_mut().enumerate() {
        *w = ((i * 7 + 3 * lane) % 33) as i32 - 16;
    }
    for (i,w) in shift.iter_mut().enumerate() {
        *w = ((i * 13 + 5 * lane) % 65) as i32 - 32;
    }
}

// Comparison is on exact words with earliest failing field and coordinate.
fn first_difference(expected:&[i32], actual:&[i32], length:usize) -> Result<(),usize> {
    if expected.len()!=length || actual.len()!=length {
        return Err(expected.len().min(actual.len()).min(length));
    }
    expected.iter().zip(actual).position(|(a,b)|a!=b).map_or(Ok(()),Err)
}

fn work(generated:usize)->(usize,usize) {
    let n = [207+generated,294+generated];
    (30*n.iter().map(|&x|x*(x+1)/2).sum::<usize>(),30*n.iter().sum::<usize>())
}

fn main() {
    println!("before/after prompt-only {:?}; before/after max {:?}",work(0),work(32));
    println!("raw per-lane i32 words {} ({} bytes); planner lanes {}",
       CARRY+SHIFT+ROUTE+READ+GATE+TAIL+HEAD, 4*(CARRY+SHIFT+ROUTE+READ+GATE+TAIL+HEAD),LANES);
    let mut c = vec![0;CARRY]; let mut s = vec![0;SHIFT];
    seed_state(0,&mut c,&mut s);
    assert!(c.iter().any(|&w|w!=0) && s.iter().any(|&w|w!=0));
    assert_eq!(first_difference(&c,&c,CARRY),Ok(()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disjoint_abi_shapes_and_raw_first_difference() {
        for n in [CARRY, SHIFT, ROUTE, READ, GATE, TAIL, HEAD] {
            let expected = vec![4;n];
            let mut got = expected.clone();
            assert_eq!(first_difference(&expected,&got,n),Ok(()));
            got[n-1] ^= 1;
            assert_eq!(first_difference(&expected,&got,n),Err(n-1));
            assert_eq!(first_difference(&expected,&got[..n-1],n),Err(n-1));
        }
        assert_eq!(ROUTE,2304);
        assert_eq!(READ,6144);
        assert_eq!(GATE,1536);
    }

    #[test]
    fn planted_nonzero_state_and_cost_envelope() {
        let mut a=vec![0;CARRY]; let mut b=vec![0;SHIFT];
        seed_state(3,&mut a,&mut b);
        assert_eq!(a[0],-7); assert_eq!(b[0],-17);
        assert_ne!(first_difference(&a,&vec![0;CARRY],CARRY),Ok(()));
        assert_ne!(first_difference(&b,&vec![0;SHIFT],SHIFT),Ok(()));
        assert_eq!(work(0),(1946790,15030));
        assert_eq!(work(32),(2459430,16950));
    }
}
