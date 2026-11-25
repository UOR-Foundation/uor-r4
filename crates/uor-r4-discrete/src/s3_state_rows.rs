//! Pure-integer D85 S3 geometric state rows (`UORS3T01`), Conway-Sloane E8
//! 240-root snapping, Starling 7-neighbour miss reads, and equal-byte fair controls.
#![forbid(unsafe_code)]

use crate::{Error, Result};
use sha2::{Digest, Sha256};

fn invalid(message: impl Into<String>) -> Error {
    Error::Invalid(message.into())
}

include!("kn_ceiling/runtime/s3_state.rs");

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn e8_roots_2x_and_adjacency_56_hold_for_all_240_roots() {
        let mut unique = std::collections::BTreeSet::new();
        for cell in 0..E8_ROOTS {
            let c = e8_root_coords_2x(cell as u8).expect("valid root");
            let norm2: i32 = c.iter().map(|&v| i32::from(v) * i32::from(v)).sum();
            assert_eq!(norm2, 8);
            assert!(unique.insert(c), "duplicate E8 root at {cell}");

            let mut block = [0i32; 8];
            for (dst, &v) in block.iter_mut().zip(c.iter()) {
                *dst = i32::from(v) * 1024;
            }
            assert_eq!(e8_snap_240(&block), cell as u8);
            let n56 = e8_root_neighbours_56(cell as u8).expect("56 neighbours");
            assert!(n56.windows(2).all(|w| w[0] < w[1]));
            for n in n56 {
                assert_eq!(e8_root_dot_2x(cell as u8, n).unwrap(), 4);
            }
        }
        assert_eq!(unique.len(), 240);
        assert!(e8_root_coords_2x(240).is_err());
    }

    #[test]
    fn uors3t01_starling_miss_and_equal_byte_controls_work_in_pure_integers() {
        let mut token_roots = [0u8; S3_VOCABULARY];
        for (i, slot) in token_roots.iter_mut().enumerate() {
            *slot = (i % E8_ROOTS) as u8;
        }
        let train_sha = [0x42u8; 32];
        let b0 = [65_536, 65_536, 0, 0, 0, 0, 0, 0];
        let b1 = [0, 0, 65_536, 65_536, 0, 0, 0, 0];
        // Perturb b0 into a 60-degree neighbour root so exact key misses and Starling finds b0's root.
        let b0_alt_coords = e8_root_neighbours_56(e8_snap_240(&b0)).unwrap()[0];
        let b0_alt_c = e8_root_coords_2x(b0_alt_coords).unwrap();
        let mut b0_near = [0i32; 8];
        for (dst, (&orig, &alt)) in b0_near.iter_mut().zip(b0.iter().zip(b0_alt_c.iter())) {
            *dst = orig / 8 + i32::from(alt) * 32_768;
        }
        assert_ne!(e8_snap_240(&b0_near), e8_snap_240(&b0));
        assert!(starling_k_neighbours(&b0_near, e8_snap_240(&b0_near), 7)
            .unwrap()
            .contains(&e8_snap_240(&b0)));

        let obs = [
            (&b0, &b1, &[0u16, 17][..], 42u16),
            (&b0, &b1, &[0u16, 17][..], 42u16),
            (&b0, &b1, &[0u16, 99][..], 42u16),
            (&b0_near, &b1, &[0u16, 123][..], 77u16),
        ];
        let max_bytes = S3_HEADER_BYTES + S3_VOCABULARY + 128;
        for arm in [
            S3AddressArm::E8Product,
            S3AddressArm::TokenContext { k: 4 },
            S3AddressArm::RandomTransport { seed: 7 },
            S3AddressArm::SplitMixPrefix { seed: 9 },
        ] {
            let bytes = build_equal_byte_s3_table(arm, train_sha, token_roots, &obs, max_bytes)
                .expect("equal-byte build");
            assert!(bytes.len() <= max_bytes);
            let digest: [u8; 32] = Sha256::digest(&bytes).into();
            let table = S3StateTable::from_bytes(&bytes, train_sha, digest).expect("decode");
            assert_eq!(table.arm(), arm);
        }

        // Exact primary, backoff, Starling miss, and output Pick expert checks on unpruned E8 table.
        let e8_bytes = build_equal_byte_s3_table(
            S3AddressArm::E8Product,
            train_sha,
            token_roots,
            &obs[..3],
            8192,
        )
        .unwrap();
        let e8 = S3StateTable::from_bytes(&e8_bytes, train_sha, Sha256::digest(&e8_bytes).into())
            .unwrap();
        let prim = e8.lookup_q48(&b0, &b1, &[0, 17], 42).unwrap();
        assert_eq!(prim.hit_kind, S3HitKind::ExactPrimary);
        assert_eq!(prim.mass_q48, S3_Q48_ONE);
        let back = e8.lookup_q48(&b0, &b1, &[0, 555], 42).unwrap();
        assert_eq!(back.hit_kind, S3HitKind::ExactBackoff);
        let miss = e8.lookup_q48(&b0_near, &b1, &[0, 555], 42).unwrap();
        assert_eq!(miss.hit_kind, S3HitKind::StarlingMiss);
        assert_eq!(miss.mass_q48, S3_Q48_ONE);
    }
}
