//! Finite integer device controls. This module does not read model data.
use std::{fs, io::Write, path::Path};

use super::{
    from_gpu, new_output, observations, write_point, write_word, Point, Result, FULL, HEADS,
    TRAIN_SCHEMA,
};

const NONE: u32 = u32::MAX;
const CENTER: [i16; HEADS] = [1, 3, 5, 10, 14, 20, 22];

fn point(value: i16) -> Point {
    let mut result = [[0; 32]; 3];
    result[0][0] = value;
    result
}

fn words(output: &mut impl Write, data: &[u32]) -> Result<()> {
    for &v in data {
        write_word(output, v)?;
    }
    Ok(())
}

fn candidate(output: &mut impl Write, start: u32, value: i16) -> Result<()> {
    words(output, &[start, start + 1])?;
    write_point(output, &point(value))
}

fn selection(status: u32, best: u32, rival: u32, spans: &[u32]) -> [u32; 9] {
    let mut output = [NONE; 9];
    output[..3].copy_from_slice(&[status, best, rival]);
    output[3..3 + spans.len()].copy_from_slice(spans);
    output
}

pub fn prepare(args: &[String]) -> Result<()> {
    let [root] = args else {
        return Err("fixture requires a new output directory".into());
    };
    let root = Path::new(root);
    fs::create_dir(root)?;
    let mut obs = new_output(&root.join("fixture.bin"))?;
    words(&mut obs, &[TRAIN_SCHEMA, (FULL * HEADS) as u32])?;
    for family in 0..FULL {
        for (head, center) in CENTER.into_iter().enumerate() {
            words(&mut obs, &[family as u32, head as u32])?;
            write_point(&mut obs, &point(center))?;
        }
    }
    let mut query = new_output(&root.join("fixture-queries.bin"))?;
    let mut oracle = new_output(&root.join("fixture-oracle.words"))?;
    words(&mut query, &[TRAIN_SCHEMA, 4])?;
    let supplied = selection(0, NONE, NONE, &[]);
    let missing = selection(3, NONE, NONE, &[]);
    for case in 0..4 {
        let scope = match case {
            0 | 1 => selection(1, 0, 4, &[10, 11, 11, 12, 12, 13]),
            2 => selection(2, 2, 2, &[]),
            _ => missing,
        };
        if case < 3 {
            words(&mut query, &[case, 3])?;
            candidate(&mut query, 10, if case == 2 { 2 } else { 1 })?;
            candidate(&mut query, 11, if case == 2 { 2 } else { 3 })?;
            candidate(&mut query, 12, 5)?;
            words(&mut query, &[2, 0, 1, 2, 1, 0, 2])?;
            words(&mut query, &[0, 0, 1])?;
            candidate(&mut query, 20, if case == 1 { 21 } else { 10 })?;
            words(&mut query, &[1])?;
            candidate(&mut query, 20, if case == 1 { 21 } else { 10 })?;
        } else {
            words(&mut query, &[case, 0, 0, 0])?;
        }
        let (role, role_id) = match case {
            0 | 2 => (selection(1, 0, 4, &[20, 21]), 0),
            1 => (selection(1, 7, 11, &[20, 21]), 1),
            _ => (missing, NONE),
        };
        let (pending, pending_id) = match case {
            0 | 2 => (selection(1, 10, 12, &[20, 21]), 0),
            1 => (selection(2, 1, 1, &[]), NONE),
            _ => (missing, NONE),
        };
        if scope[0] == 1 {
            words(
                &mut oracle,
                &[scope.as_slice(), &role, &pending, &[role_id, pending_id]].concat(),
            )?;
        } else {
            words(
                &mut oracle,
                &[scope.as_slice(), &missing, &missing, &[NONE, NONE]].concat(),
            )?;
        }
        words(
            &mut oracle,
            &[scope.as_slice(), &supplied, &supplied, &[NONE, NONE]].concat(),
        )?;
        words(
            &mut oracle,
            &[supplied.as_slice(), &role, &supplied, &[role_id, NONE]].concat(),
        )?;
        words(
            &mut oracle,
            &[
                supplied.as_slice(),
                &supplied,
                &pending,
                &[NONE, pending_id],
            ]
            .concat(),
        )?;
    }
    Ok(())
}

pub fn check(args: &[String]) -> Result<()> {
    let [stage, trained] = args else {
        return Err("fixture-check requires FIXTURE_ROOT FIT".into());
    };
    let stage = Path::new(stage);
    let training = observations(&stage.join("fixture.bin"))?;
    let fit = from_gpu(Path::new(trained), &training)?;
    let mut expected = Vec::new();
    let prototypes = std::array::from_fn(|head| vec![point(CENTER[head])]);
    uor_r4_integer::role_action::instruction::learned::Learned::new(prototypes)?
        .write(&mut expected);
    for learned in fit {
        let mut bytes = Vec::new();
        learned.write(&mut bytes);
        if bytes != expected {
            return Err("fixture fit differs from its known observed point coordinates".into());
        }
    }
    let mut corrupted = fs::read(trained)?;
    // Fold 0's first learned bank has a single coordinate. Substitute the
    // identical-coordinate record belonging to the forbidden family.
    corrupted[8..12].copy_from_slice(&0u32.to_le_bytes());
    let tampered = stage.join("fixture-tampered.words");
    new_output(&tampered)?.write_all(&corrupted)?;
    if from_gpu(&tampered, &training).is_ok() {
        return Err("device output accepted a forbidden family with identical coordinates".into());
    }
    Ok(())
}
