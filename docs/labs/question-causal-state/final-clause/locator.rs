use std::ops::Range;

include!("instruction_token_pieces.rs");

#[derive(serde::Serialize)]
pub(super) struct Clause {
    current_user_start: Option<usize>,
    current_user_end: Option<usize>,
    byte_start: Option<usize>,
    byte_end: Option<usize>,
    pub(super) token_offsets: Vec<usize>,
    status: &'static str,
}

fn trim(bytes: &[u8]) -> Option<Range<usize>> {
    let start = bytes.iter().position(|byte| !byte.is_ascii_whitespace())?;
    let end = bytes.iter().rposition(|byte| !byte.is_ascii_whitespace())? + 1;
    Some(start..end)
}

fn clause_bytes(bytes: &[u8]) -> Result<Range<usize>, &'static str> {
    let sentence_end = |byte: &u8| matches!(byte, b'.' | b'!' | b'?');
    let end = trim(bytes)
        .filter(|range| bytes[range.end - 1] == b'?')
        .ok_or("terminal_question_absent")?
        .end;
    let stop = bytes[..end - 1]
        .iter()
        .rposition(sentence_end)
        .ok_or("sentence_separator_absent")?;
    if trim(&bytes[stop + 1..end - 1]).is_none() {
        return Err("empty_question");
    }
    let start = bytes[..stop]
        .iter()
        .rposition(sentence_end)
        .map_or(0, |index| index + 1);
    let start = bytes[start..stop]
        .iter()
        .rposition(|byte| matches!(byte, b',' | b';' | b':'))
        .map_or(start, |index| start + index + 1);
    let inside = trim(&bytes[start..stop]).ok_or("empty_clause")?;
    Ok(start + inside.start..start + inside.end)
}

impl Clause {
    pub(super) fn locate(content: Option<(usize, &[u32])>) -> Self {
        let mut clause = Self {
            current_user_start: content.map(|(start, _)| start),
            current_user_end: content.map(|(start, tokens)| start + tokens.len()),
            byte_start: None,
            byte_end: None,
            token_offsets: Vec::new(),
            status: "role_fence_absent",
        };
        let Some((start, tokens)) = content else {
            return clause;
        };
        let mut bytes = Vec::new();
        let mut pieces = Vec::with_capacity(tokens.len());
        for &token in tokens {
            let Some(piece) = TOKEN_PIECES
                .get(token as usize)
                .filter(|piece| !piece.is_empty())
            else {
                clause.status = "unknown_token_piece";
                return clause;
            };
            pieces.push((bytes.len(), *piece));
            bytes.extend_from_slice(piece);
        }
        let range = match clause_bytes(&bytes) {
            Ok(range) => range,
            Err(status) => {
                clause.status = status;
                return clause;
            }
        };
        clause.byte_start = Some(range.start);
        clause.byte_end = Some(range.end);
        clause.token_offsets = eligible_offsets(&pieces, range, start);
        clause.status = if clause.token_offsets.is_empty() {
            "no_eligible_tokens"
        } else {
            "selected"
        };
        clause
    }
}

fn eligible_offsets(pieces: &[(usize, &[u8])], range: Range<usize>, start: usize) -> Vec<usize> {
    pieces
        .iter()
        .enumerate()
        .filter_map(|(index, &(base, piece))| {
            let visible = trim(piece)?;
            (base + visible.start >= range.start && base + visible.end <= range.end)
                .then_some(start + index)
        })
        .collect()
}

#[cfg(test)]
pub(super) fn test_token(piece: &[u8]) -> u32 {
    TOKEN_PIECES.iter().position(|slot| *slot == piece).unwrap() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn punctuation_retains_negation_in_final_clause() {
        for delimiter in [',', ';', ':'] {
            let text =
                format!("Earlier! One reference to home{delimiter} do not add home. What next? ");
            assert_eq!(
                &text.as_bytes()[clause_bytes(text.as_bytes()).unwrap()],
                b"do not add home"
            );
        }
    }

    #[test]
    fn null_and_unsupported_endings_are_explicit() {
        for (text, status) in [
            ("Please stop", "terminal_question_absent"),
            ("What next?", "sentence_separator_absent"),
            ("Please stop.?", "empty_question"),
            ("Earlier: . What next?", "empty_clause"),
        ] {
            assert_eq!(clause_bytes(text.as_bytes()), Err(status));
        }
        assert_eq!(Clause::locate(None).status, "role_fence_absent");
        assert_eq!(
            Clause::locate(Some((4, &[u32::MAX]))).status,
            "unknown_token_piece"
        );
    }

    #[test]
    fn address_filter_excludes_joined_boundary_and_whitespace_only_pieces() {
        let pieces: &[(usize, &[u8])] = &[
            (0, b"prior, new"),
            (10, b" not"),
            (14, b" "),
            (15, b"home"),
            (19, b" now. "),
        ];
        assert_eq!(eligible_offsets(pieces, 7..23, 10), [11, 13]);
        let ids = [
            test_token(b":"),
            test_token(b" "),
            test_token(b" not"),
            test_token(b" "),
            test_token(b"a"),
            test_token(b"."),
            test_token(b"?"),
            test_token(b"?"),
        ];
        let clause = Clause::locate(Some((10, &ids)));
        assert_eq!(clause.status, "empty_question");
    }
}
