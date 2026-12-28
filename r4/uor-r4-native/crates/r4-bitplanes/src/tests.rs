use super::*;
use std::vec;
use std::vec::Vec;

// Independent scalar reference. Round to the nearest magnitude with ties up
// by counting the transition points, then give it the sign of the input.
fn quantized(x: i32) -> i32 {
    let a = i64::from(x).abs();
    let mag = (0..7).filter(|&k| 3 * a >= 128 + 256 * k).count();
    x.signum() * mag as i32
}

#[test]
fn plane_order_and_rounding() -> Result<(), Error> {
    let x = [0, 42, 43, -128, 256, -512, 2047, -2048];
    let mut p = [u64::MAX; 3];
    let mut n = [u64::MAX; 3];
    let act = encode_int4(&x, &mut p, &mut n)?;
    assert_eq!(act.planes().0, &[0x54, 0x50, 0x40]);
    assert_eq!(act.planes().1, &[0x80, 0xa8, 0xa0]);
    Ok(())
}

#[test]
fn every_normalized_q8_value_and_wide_extremes() -> Result<(), Error> {
    for v in (-2048..=2047).chain([i32::MIN, i32::MAX]) {
        let mut p = [0; 3];
        let mut n = [0; 3];
        let act = encode_int4(&[v], &mut p, &mut n)?;
        let expected = quantized(v);
        assert_eq!(TernaryRow::new(1, &[1], &[0])?.dot_int4(&act)?, expected);
        assert_eq!(TernaryRow::new(1, &[0], &[1])?.dot_int4(&act)?, -expected);
        assert_eq!(TernaryRow::new(1, &[0], &[0])?.dot_int4(&act)?, 0);
    }
    Ok(())
}

#[test]
fn packed_rows_match_scalar_sums_across_word_boundaries() -> Result<(), Error> {
    for cols in [
        1usize, 63, 64, 65, 127, 128, 129, 192, 255, 256, 257, 512, 1025,
    ] {
        let words = cols.div_ceil(64);
        let mut wp = vec![0; words];
        let mut wn = vec![0; words];
        let x: Vec<_> = (0..cols)
            .map(|i| ((i * 313 + 41) % 4096) as i32 - 2048)
            .collect();
        let sum: i64 = x.iter().map(|&v| i64::from(v).abs()).sum();
        let cutoff = (sum / (2 * cols as i64)).max(1);
        let mut raw = 0;
        let mut signs = 0;
        for (i, &v) in x.iter().enumerate() {
            let sign = if i64::from(v).abs() >= cutoff {
                v.signum()
            } else {
                0
            };
            match i % 5 {
                0 | 3 => {
                    wp[i / 64] |= 1 << (i % 64);
                    raw += quantized(v);
                    signs += sign;
                }
                1 | 2 => {
                    wn[i / 64] |= 1 << (i % 64);
                    raw -= quantized(v);
                    signs -= sign;
                }
                _ => {}
            }
        }
        let row = TernaryRow::new(cols, &wp, &wn)?;
        let mut pos = vec![u64::MAX; words * 3];
        let mut neg = vec![u64::MAX; words * 3];
        let act = encode_int4(&x, &mut pos, &mut neg)?;
        assert_eq!(row.dot_int4(&act)?, raw);
        for planes in [act.planes().0, act.planes().1] {
            if cols % 64 != 0 {
                for plane in planes.chunks_exact(words) {
                    assert_eq!(plane[words - 1] >> (cols % 64), 0);
                }
            }
        }
        let sign = encode_sign(&x, &mut pos[..words], &mut neg[..words])?;
        for scale in [i16::MIN, -257, 0, 1, 2048, i16::MAX] {
            let expected = (signs * i32::from(scale)).div_euclid(256);
            assert_eq!(row.project_sign(&sign, scale)?, expected);
        }
    }
    Ok(())
}

#[test]
fn sign_threshold_and_signed_scale_limits() -> Result<(), Error> {
    let mut p = [0];
    let mut n = [0];
    let act = encode_sign(&[0, 1, -1, 2, -2, 18], &mut p, &mut n)?;
    assert_eq!(act.planes().0, &[0b101000]);
    assert_eq!(act.planes().1, &[0b010000]);
    let row = TernaryRow::new(6, &[0b110000], &[0b001000])?;
    assert_eq!(row.project_sign(&act, 257)?, -2);
    let act = encode_sign(&[0, 0], &mut p, &mut n)?;
    assert_eq!(act.planes().0, &[0]);
    assert_eq!(act.planes().1, &[0]);
    assert_eq!(scale_sign(1 << 24, i16::MIN)?, i32::MIN);
    assert_eq!(
        scale_sign((1 << 24) + 1, i16::MIN),
        Err(Error::ScaledResultOutOfRange)
    );
    Ok(())
}

#[test]
fn malformed_rows_and_storage_are_rejected() -> Result<(), Error> {
    use Error::*;
    assert_eq!(words(MAX_COLUMNS)?, MAX_COLUMNS.div_ceil(64));
    assert_eq!(words(MAX_COLUMNS + 1), Err(InvalidWidth));
    assert_eq!(words(usize::MAX), Err(InvalidWidth));
    assert_eq!(TernaryRow::new(0, &[], &[]).err(), Some(InvalidWidth));
    assert_eq!(
        TernaryRow::new(65, &[1], &[0, 0]).err(),
        Some(WrongWordCount)
    );
    assert_eq!(
        TernaryRow::new(64, &[2], &[3]).err(),
        Some(OverlappingSigns)
    );
    assert_eq!(
        TernaryRow::new(65, &[0, 0], &[0, 2]).err(),
        Some(NonzeroPadding)
    );
    let mut p = [11; 3];
    let mut n = [12; 3];
    assert_eq!(
        encode_int4(&[1], &mut p, &mut n[..2]).err(),
        Some(WrongWordCount)
    );
    assert_eq!(encode_sign(&[], &mut p, &mut n).err(), Some(InvalidWidth));
    assert_eq!((p, n), ([11; 3], [12; 3]));
    let act = encode_int4(&[1], &mut p, &mut n)?;
    let row = TernaryRow::new(2, &[1], &[0])?;
    assert_eq!(row.dot_int4(&act), Err(WidthMismatch));
    Ok(())
}
