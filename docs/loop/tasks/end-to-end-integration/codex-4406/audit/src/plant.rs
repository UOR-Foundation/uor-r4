//! Deliberately easy separable control for update, serialization and original-ID election.
use super::*;
use std::io::Write;

fn best(model: &Model, hidden: &[i32]) -> (u16, u16) {
    let dim = model.cfg.dim;
    let mut cells: Vec<_> = (0..64).collect();
    cells.sort_by_key(|&c| {
        std::cmp::Reverse(Model::head_dot_q15(
            hidden,
            &model.coarse_centroids[c * dim..(c + 1) * dim],
        ))
    });
    let within = |c: usize| {
        let mut slots: Vec<_> = (c * 64..c * 64 + 64)
            .filter(|&s| model.vocab_inv[s] != 0)
            .collect();
        slots.sort_by_key(|&s| {
            std::cmp::Reverse(Model::head_dot_q15(
                hidden,
                &model.readout_emb[s * dim..(s + 1) * dim],
            ))
        });
        slots
    };
    (
        model.vocab_inv[within(cells[0])[0]],
        model.vocab_inv[within(cells[1])[1]],
    )
}

pub(super) fn generate(path: &str, dest: &str) -> Result<()> {
    let bytes = fs::read(path)?;
    if sha(&bytes) != PARENT {
        return Err("invalid parent for planted control".into());
    }
    let m = Model::from_bytes(&bytes)?;
    fs::create_dir(dest)?;
    let mut features = fs::File::create(format!("{dest}/features.jsonl"))?;
    let mut labels = fs::File::create(format!("{dest}/labels.jsonl"))?;
    for id in 0..2 {
        let mut h = vec![0i32; m.cfg.dim];
        for (i, v) in h.iter_mut().enumerate() {
            if i % 2 == id {
                *v = if (i / 2) % 2 == 0 { 16384 } else { -16384 };
            }
        }
        let (winner, target) = best(&m, &h);
        writeln!(
            features,
            "{}",
            json!({"id":id,"h_coarse":h,"h_fine":h,"winner":winner})
        )?;
        writeln!(labels, "{}", json!({"id":id,"target":target}))?;
    }
    Ok(())
}

pub(super) fn verify(path: &str, dest: &str) -> Result<()> {
    #[derive(Deserialize)]
    struct Sample {
        id: usize,
        h_coarse: Vec<i32>,
        h_fine: Vec<i32>,
        winner: u16,
    }
    let m = Model::from_bytes(&fs::read(path)?)?;
    let samples: Vec<Sample> = lines(&format!("{dest}/features.jsonl"))?;
    let labels: Vec<Label> = lines(&format!("{dest}/labels.jsonl"))?;
    if samples.len() != 2 || labels.len() != 2 {
        return Err("incomplete planted control".into());
    }
    let mut rows = Vec::new();
    for (s, l) in samples.iter().zip(labels) {
        let won = best(&m, &s.h_coarse).0;
        if s.id != l.id || s.h_coarse != s.h_fine || s.winner == l.target || won != l.target {
            return Err("saved native rows failed planted original-ID election".into());
        }
        rows.push(json!({"id":s.id,"frozen":s.winner,"target":l.target,"fitted":won}));
    }
    println!(
        "{}",
        json!({"planted_original_ids_recovered":rows,"passed":true})
    );
    Ok(())
}
