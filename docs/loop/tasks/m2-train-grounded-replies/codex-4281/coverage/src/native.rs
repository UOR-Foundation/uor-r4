use std::io::{Cursor, Read};

use serde::Deserialize;
use sha2::{Digest, Sha256};
use uor_r4_integer::role_action::instruction::{bound::Span, learned::Point};

use crate::Result;

pub struct Packet<'a>(pub Cursor<&'a [u8]>);

impl<'a> Packet<'a> {
    pub fn new(bytes: &'a [u8]) -> Self {
        Self(Cursor::new(bytes))
    }

    pub fn count(&mut self) -> Result<usize> {
        let mut bytes = [0; 4];
        self.0.read_exact(&mut bytes)?;
        Ok(u32::from_le_bytes(bytes) as usize)
    }

    pub fn span(&mut self) -> Result<Span> {
        let start = self.count()? as u32;
        let end = self.count()? as u32;
        if end <= start {
            return Err("empty or reversed packet span".into());
        }
        Ok(Span { start, end })
    }

    pub fn point(&mut self) -> Result<Point> {
        let mut point = [[0; 32]; 3];
        for value in point.iter_mut().flatten() {
            let mut bytes = [0; 2];
            self.0.read_exact(&mut bytes)?;
            *value = i16::from_le_bytes(bytes);
        }
        Ok(point)
    }

    pub fn action_group(&mut self) -> Result<()> {
        for _ in 0..self.count()? {
            self.span()?;
            self.point()?;
        }
        Ok(())
    }

    pub fn end(&self) -> Result<()> {
        if self.0.position() as usize != self.0.get_ref().len() {
            return Err("packet has trailing bytes".into());
        }
        Ok(())
    }
}

#[derive(Deserialize)]
pub struct Scope {
    affirmed: Span,
    excluded: Span,
    referenced: Span,
}

impl Scope {
    pub fn addresses(&self, offset: u32) -> [Span; 3] {
        [self.affirmed, self.excluded, self.referenced].map(|span| Span {
            start: span.start + offset,
            end: span.end + offset,
        })
    }
}

pub fn sha(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
