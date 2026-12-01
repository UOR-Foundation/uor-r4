//! Extend the reviewed 4383 parser to expose its original occurrence map.
#![allow(dead_code)]

include!("../../../codex-4383/read/src/protocol.rs");

use crate::probe::{Occurrence, Probe};
use v3_occurrence_read::{Batch, CARRY_SHIFT};

impl Capture {
    pub fn probe(&self) -> Result<(Probe, Batch)> {
        // Reuse the real adapter's complete range, original-token, carry,
        // commit count, endpoint, shape and signed scale admissions.
        let batch = Batch::new(vec![self.window()?])?;
        let sites = self
            .candidates
            .iter()
            .map(|row| Occurrence {
                prefix_index: row.position,
                token_id: row.token_id,
            })
            .collect();
        // The same already-admitted raw i32 words enter the physical address
        // entry. From here, integer conversion cannot overflow.
        let stream = self
            .candidates
            .iter()
            .chain(std::iter::once(&self.query))
            .flat_map(|row| row.carry_q15.iter())
            .map(|&word| i64::from(word) << CARRY_SHIFT)
            .collect();
        Ok((
            Probe::new(self.query.position, sites, stream, WIDTH)?,
            batch,
        ))
    }
}
