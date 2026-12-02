use std::ops::Range;
use uor_r4_integer::discrete_d11::{spiralcore_orbit_roots, spiralcore_signed_axes};

type PointWords = [[i16; 32]; 3];
type Tables = Vec<Vec<(Span, PointWords)>>;

struct Input<'a>(&'a [u8]);

impl<'a> Input<'a> {
    fn bytes(&mut self, count: usize) -> Result<&'a [u8]> {
        ensure(count <= self.0.len(), "truncated V2")?;
        let (head, tail) = self.0.split_at(count);
        self.0 = tail;
        Ok(head)
    }

    fn word(&mut self) -> Result<u32> {
        Ok(u32::from_le_bytes(self.bytes(4)?.try_into()?))
    }
}

fn words(path: &Path) -> Result<Tables> {
    let bytes = fs::read(path)?;
    let mut input = Input(&bytes);
    ensure(
        input.word()? == 2 && input.word()? as usize == PAIRS,
        "wrong reserve V2 size",
    )?;
    let mut rows = Vec::with_capacity(PAIRS * 2);
    for _ in 0..PAIRS {
        input.word()?;
        for _ in 0..2 {
            let count = input.word()? as usize;
            let mut points = Vec::with_capacity(count);
            for _ in 0..count {
                let span = Span {
                    start: input.word()?,
                    end: input.word()?,
                };
                let mut coordinates = [[0; 32]; 3];
                for word in coordinates.iter_mut().flatten() {
                    *word = i16::from_le_bytes(input.bytes(2)?.try_into()?);
                }
                points.push((span, coordinates));
            }
            rows.push(points);
            let tuples = input.word()? as usize;
            input.bytes(12 * tuples + 4)?;
        }
    }
    ensure(input.0.is_empty(), "unexpected trailing V2 bytes")?;
    Ok(rows)
}

#[derive(Clone, Copy, Eq, PartialEq, Serialize)]
struct Contribution {
    slot: usize,
    id: u32,
    phase: usize,
    root_word: u32,
}

fn legs(
    candidate: Address,
    tail_start: usize,
    text: &str,
    boundaries: &[usize],
    user_start: usize,
    prompt: &[u32],
    roots: &[u32],
) -> Result<[Vec<Contribution>; 4]> {
    let start_byte = candidate.bytes.start as usize;
    let end_byte = candidate.bytes.end as usize;
    let delimiter = |ch| matches!(ch, '.' | '!' | '?' | ':' | '\n');
    let clause_start = text[tail_start..start_byte]
        .rfind(delimiter)
        .map_or(tail_start, |offset| tail_start + offset + 1);
    let clause_end = text[end_byte..]
        .find(delimiter)
        .map_or(text.len(), |offset| end_byte + offset);
    let left_fence = user_start + boundaries.partition_point(|&pos| pos < clause_start);
    let right_fence = user_start + boundaries.partition_point(|&pos| pos <= clause_end) - 1;
    let start = candidate.tokens.start as usize;
    let end = candidate.tokens.end as usize;
    let left = left_fence.min(start).max(start.saturating_sub(6))..start;
    let right = end..right_fence.max(end).min(end + 6);
    let gather = |slots: Vec<(usize, usize)>| -> Result<Vec<Contribution>> {
        slots
            .into_iter()
            .map(|(slot, phase)| {
                let id = *prompt
                    .get(slot)
                    .ok_or("sample falls outside the authenticated prompt")?;
                let root_word = *roots
                    .get(id as usize)
                    .ok_or("missing packed D11 token root")?;
                Ok(Contribution {
                    slot,
                    phase,
                    id,
                    root_word,
                })
            })
            .collect()
    };
    let reversed = |slots: Vec<usize>| {
        gather(
            slots
                .into_iter()
                .rev()
                .enumerate()
                .map(|(i, slot)| (slot, 1 + i % 63))
                .collect(),
        )
    };
    let clause_left = left_fence..start.min(right_fence).min(left_fence + 6);
    let clause_right = end.max(left_fence).max(right_fence.saturating_sub(6))..right_fence;
    let phase = |d: i32| 1 + d.rem_euclid(63) as usize;
    Ok([
        reversed(left.clone().collect())?,
        reversed(right.clone().collect())?,
        reversed(left.chain(right).collect())?,
        gather(
            clause_left
                .map(|slot| (slot, phase(slot as i32 - start as i32)))
                .chain(clause_right.map(|slot| (slot, phase(slot as i32 - end as i32 + 1))))
                .collect(),
        )?,
    ])
}

fn transport(contributions: &[Contribution]) -> [i16; 32] {
    let mut point = [0; 32];
    for sample in contributions {
        for (block, out) in point.chunks_exact_mut(8).enumerate() {
            let root = spiralcore_orbit_roots()[((sample.root_word >> (4 * block)) & 15) as usize];
            let axis = &spiralcore_signed_axes()[8 * sample.phase..8 * (sample.phase + 1)];
            for (out, &code) in out.iter_mut().zip(axis) {
                let value = i16::from(root[(code & 7) as usize]);
                *out += if code & 8 == 0 { value } else { -value };
            }
        }
    }
    point
}

fn verify_words(
    address: Span,
    observed: &[Vec<Contribution>; 4],
    legacy: &[(Span, PointWords)],
    alternate: &[(Span, PointWords)],
) -> Result<()> {
    let find = |table: &[(Span, PointWords)]| {
        table
            .iter()
            .find(|(span, _)| *span == address)
            .map(|(_, words)| *words)
            .ok_or("reconstructed address missing from V2 packet")
    };
    let projected = observed.each_ref().map(|leg| transport(leg));
    ensure(
        find(legacy)? == [projected[0], projected[1], projected[2]]
            && find(alternate)? == [projected[0], projected[1], projected[3]],
        "independent signed-axis replay failed on serialized V2 native words",
    )
}

fn signature(leg: &[Contribution], packed: bool) -> Vec<(usize, u32)> {
    let mut terms: Vec<_> = leg
        .iter()
        .map(|sample| {
            (
                sample.phase,
                if packed { sample.root_word } else { sample.id },
            )
        })
        .collect();
    terms.sort_unstable();
    terms
}

fn governor_overlap(
    samples: &[Vec<Contribution>; 4],
    governor: Range<usize>,
) -> [Vec<Contribution>; 4] {
    samples.each_ref().map(|leg| {
        leg.iter()
            .copied()
            .filter(|sample| governor.contains(&sample.slot))
            .collect()
    })
}

pub fn diagnose(
    artifact: &Path,
    codec: &Path,
    reference: &Path,
    legacy: &Path,
    alternate: &Path,
) -> Result<()> {
    let codec_bytes = checked_read(codec, CODEC)?;
    let codec =
        ByteBpeTokenizer::from_tokenizer_json_bytes(&codec_bytes).ok_or("invalid tokenizer")?;
    let model = IntegerDiscreteModel::from_bytes(&checked_read(artifact, ARTIFACT)?)?;
    let source = Source::new(&model, &codec)?;
    let signatures = model
        .role_action()
        .ok_or("missing signed reader")?
        .signatures();
    let authored: Vec<Row> = serde_json::from_slice(&checked_read(reference, RESERVE)?)?;
    ensure(authored.len() == PAIRS * 2, "reserve row count changed")?;
    let legacy = words(legacy)?;
    let alternate = words(alternate)?;
    for (pair, peers) in authored.chunks_exact(2).enumerate() {
        let [first, second] = [&peers[0], &peers[1]];
        let ordered = match (first.admission.as_str(), second.admission.as_str()) {
            ("take", "defer") => [first, second],
            ("defer", "take") => [second, first],
            _ => return Err("reserve pair does not have both polarities".into()),
        };
        for (side, row) in ordered.into_iter().enumerate() {
            let (suffix, range) = source
                .encoder
                .encode_user_prefix_with_range(&row.turns[1], true);
            let range = range.ok_or("missing reserved current-user range")?;
            let preface = [
                &row.structural_history.prompt[..],
                &row.structural_history.ids[..],
            ]
            .concat();
            let user_range = preface.len() + range.start..preface.len() + range.end;
            let prompt = [&preface[..], &suffix.tokens[..]].concat();
            ensure(
                sha(&prompt
                    .iter()
                    .flat_map(|id| id.to_le_bytes())
                    .collect::<Vec<_>>())
                    == row.structural_prompt_sha256,
                "path does not reproduce authenticated prompt",
            )?;
            let tokens = &prompt[user_range.clone()];
            let text = String::from_utf8(codec.decode_bytes(tokens))?;
            let mut boundaries = vec![0];
            for &id in tokens {
                let length = codec
                    .token_byte_len(id)
                    .ok_or("missing exact BPE token bytes")?;
                boundaries.push(boundaries.last().ok_or("boundary tape is empty")? + length);
            }
            let turn = Turn {
                prompt: &prompt,
                user_content: user_range.clone(),
                period: source.period,
                other_sentence_ends: source.other_sentence_ends,
                eos: source.protocol.eos_id,
            };
            let tail = boundaries[user_range.len() - turn.instruction_ids(signatures)?.len()];
            let [a, e, _] = row.native_scope;
            let [owner, rival] = if side == 0 { [a, e] } else { [e, a] };
            let owners = legs(
                owner,
                tail,
                &text,
                &boundaries,
                user_range.start,
                &prompt,
                &source.roots,
            )?;
            let rivals = legs(
                rival,
                tail,
                &text,
                &boundaries,
                user_range.start,
                &prompt,
                &source.roots,
            )?;
            let slot = pair * 2 + side;
            verify_words(owner.bytes, &owners, &legacy[slot], &alternate[slot])?;
            verify_words(rival.bytes, &rivals, &legacy[slot], &alternate[slot])?;
            let tokenizer_governor = |tokens: [u32; 2]| tokens[0] as usize..tokens[1] as usize;
            let ref_gov = tokenizer_governor(row.governors.referent.tokens);
            let rival_gov = tokenizer_governor(row.governors.rival.tokens);
            let ref_ids = &prompt[ref_gov.clone()];
            let rival_ids = &prompt[rival_gov.clone()];
            let common_id =
                |i: usize, packed| signature(&owners[i], packed) == signature(&rivals[i], packed);
            let legacy_alias = [0, 1, 2]
                .into_iter()
                .all(|i| transport(&owners[i]) == transport(&rivals[i]));
            let alternate_alias = [0, 1, 3]
                .into_iter()
                .all(|i| transport(&owners[i]) == transport(&rivals[i]));
            println!(
                "{}",
                json!({
                    "id":row.id, "family":row.family, "admission":row.admission,
                    "coordinate_replay":true, "governor_ids_differ":ref_ids != rival_ids,
                    "governor_gaps":[row.governors.referent.gap(owner.tokens)?, row.governors.rival.gap(rival.tokens)?],
                    "legacy_alias":legacy_alias, "alternate_alias":alternate_alias,
                    "identical_id_phase":([0,1,2,3].map(|i| common_id(i,false))),
                    "identical_roots_phase":([0,1,2,3].map(|i| common_id(i,true))),
                    "owner":{"address":owner, "governor_tokens":row.governors.referent.tokens,
                      "governor_ids":ref_ids, "governor_support":governor_overlap(&owners,ref_gov), "all_support":owners},
                    "rival":{"address":rival, "governor_tokens":row.governors.rival.tokens,
                      "governor_ids":rival_ids, "governor_support":governor_overlap(&rivals,rival_gov), "all_support":rivals}
                })
            );
        }
    }
    Ok(())
}
