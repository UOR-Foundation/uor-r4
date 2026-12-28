use super::*;
use crate::encode_int4;

fn zeros<'a>(bits: &'a [u64], bias: &'a [i16]) -> Rows<'a> {
    Rows::new(64, bits, bits, bias, bias).unwrap()
}

#[test]
fn tied_cells_and_tokens_keep_low_ids_and_recall_crosses_the_boundary() {
    let mut offsets = [3; 257];
    offsets[..3].copy_from_slice(&[0, 1, 2]);
    let r = Readout::new(
        1,
        zeros(&[0; 256], &[0; 256]),
        zeros(&[0; 3], &[2048, 2048, 1]),
        &offsets,
        &[1, 0, 2],
        2,
        &mut [0; 3],
    )
    .unwrap();
    let (mut p, mut n) = ([0; 3], [0; 3]);
    let a = encode_int4(&[0; 64], &mut p, &mut n).unwrap();
    let d = r.select(&a, Some(2)).unwrap();
    assert!(!d.full_scan);
    assert_eq!(
        d.before_recall,
        Winner {
            token: 0,
            score: 2048
        }
    );
    assert_eq!(
        d.winner,
        Winner {
            token: 2,
            score: 2049
        }
    );
    assert_eq!(r.select(&a, Some(99)).unwrap().winner, d.before_recall);
    assert_eq!(r.select(&a, Some(0)).unwrap().winner.score, 4096);
    let one = Readout::new(
        1,
        zeros(&[0; 256], &[0; 256]),
        zeros(&[0; 3], &[0, 2048, 3000]),
        &offsets,
        &[1, 0, 2],
        1,
        &mut [0; 3],
    )
    .unwrap();
    let crossing = one.select(&a, Some(0)).unwrap();
    assert_eq!(crossing.before_recall.token, 1);
    assert_eq!(crossing.winner.token, 0);
}

#[test]
fn empty_union_uses_full_scan_and_negative_shift_rounds_down() {
    let mut offsets = [0; 257];
    offsets[256] = 2;
    let vocab = Rows::new(64, &[1, 0], &[0; 2], &[-1, 0], &[0, -1]).unwrap();
    let r = Readout::new(
        1,
        zeros(&[0; 256], &[0; 256]),
        vocab,
        &offsets,
        &[1, 0],
        16,
        &mut [0; 2],
    )
    .unwrap();
    let (mut p, mut n) = ([0; 3], [0; 3]);
    let d = r
        .select(&encode_int4(&[256; 64], &mut p, &mut n).unwrap(), None)
        .unwrap();
    assert!(d.full_scan);
    assert_eq!(
        d.winner,
        Winner {
            token: 0,
            score: -1
        }
    );
}

#[test]
fn reject_invalid_tables_before_inference() {
    let make = |o: &[u32; 257], ids: &[u32], k| {
        Readout::new(
            1,
            zeros(&[0; 256], &[0; 256]),
            zeros(&[0; 2], &[0; 2]),
            o,
            ids,
            k,
            &mut [0; 2],
        )
        .map(|_| ())
    };
    let mut o = [0; 257];
    o[256] = 2;
    assert_eq!(make(&o, &[0, 0], 2), Err(Invalid::Partition));
    assert_eq!(make(&o, &[0, 2], 2), Err(Invalid::Partition));
    assert_eq!(make(&o, &[0, 1], 0), Err(Invalid::Selection));
    assert_eq!(make(&o, &[0, 1], 17), Err(Invalid::Selection));
    o[34] = 1;
    assert_eq!(make(&o, &[0, 1], 2), Err(Invalid::Partition));
    assert!(matches!(
        Rows::new(64, &[1], &[1], &[0], &[0]),
        Err(Invalid::Arithmetic(Error::OverlappingSigns))
    ));
}

#[test]
fn version_recall_saturation_and_higher_id_tie() {
    let mut offsets = [2; 257];
    offsets[0] = 0;
    let read = |v| {
        Readout::new(
            v,
            zeros(&[0; 256], &[0; 256]),
            zeros(&[0; 2], &[2048, 0]),
            &offsets,
            &[0, 1],
            1,
            &mut [0; 2],
        )
    };
    assert!(matches!(read(2), Err(Invalid::Version)));
    let (mut p, mut n) = ([0; 3], [0; 3]);
    let a = encode_int4(&[0; 64], &mut p, &mut n).unwrap();
    let d = read(1).unwrap().select(&a, Some(1)).unwrap();
    assert_eq!(
        d.winner,
        Winner {
            token: 0,
            score: 2048
        }
    );
    assert_eq!(recall_candidate(i32::MAX - 1024, 1), (Reverse(i32::MAX), 1));
    assert_eq!(recall_candidate(i32::MIN, 1), (Reverse(i32::MIN + 2048), 1));
}
