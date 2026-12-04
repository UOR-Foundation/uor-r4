//! D11 carrier for the learned role/action rows and the ordinary parent.
use super::*;
use crate::role_action::{BoundInput, Reader, Reply, Turn};
use std::sync::Arc;

pub(super) const SCHEMA: &str = "uor-r4.lut-discrete-role-action/1";

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct RoleActionBinding {
    pub train_sha256: String,
    pub fit_config_sha256: String,
    pub seed: u64,
}

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema: String,
    parent_sha256: String,
    reader_sha256: String,
    reader_bytes: u64,
    training: RoleActionBinding,
}

#[derive(Clone, Debug)]
pub(super) struct Carried {
    reader: Arc<Reader>,
    packed_roots: Arc<[u32]>,
    sha256: String,
    training: RoleActionBinding,
}

/// Serialize the shared integer reader with an unchanged D11 parent. Validate
/// the native rows and all bindings through the ordinary loader before return.
pub fn pack_role_action(
    parent: &[u8],
    reader: &[u8],
    training: &RoleActionBinding,
) -> Result<Vec<u8>> {
    let header = serde_json::to_vec(&Envelope {
        schema: SCHEMA.into(),
        parent_sha256: hex::encode(Sha256::digest(parent)),
        reader_sha256: hex::encode(Sha256::digest(reader)),
        reader_bytes: reader.len() as u64,
        training: training.clone(),
    })?;
    let mut bytes = Vec::with_capacity(16 + header.len() + reader.len() + parent.len());
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&(header.len() as u64).to_le_bytes());
    bytes.extend_from_slice(&header);
    bytes.extend_from_slice(reader);
    bytes.extend_from_slice(parent);
    IntegerDiscreteModel::from_bytes(&bytes)?;
    Ok(bytes)
}

pub(super) fn read(
    bytes: &[u8],
    header: &[u8],
    header_end: usize,
    allow_role: bool,
) -> Result<IntegerDiscreteModel> {
    if !allow_role {
        return Err(invalid("nested role action carrier"));
    }
    let envelope: Envelope = serde_json::from_slice(header)?;
    read_role_digest(&envelope.training.train_sha256)?;
    read_role_digest(&envelope.training.fit_config_sha256)?;
    let reader_len = usize::try_from(envelope.reader_bytes)
        .map_err(|_| invalid("role action reader length out of range"))?;
    let (reader_file, parent) = bytes[header_end..]
        .split_at_checked(reader_len)
        .ok_or_else(|| invalid("truncated role action reader"))?;
    if Sha256::digest(reader_file).as_slice() != read_role_digest(&envelope.reader_sha256)?
        || Sha256::digest(parent).as_slice() != read_role_digest(&envelope.parent_sha256)?
    {
        return Err(invalid("role action reader or parent binding mismatch"));
    }
    let reader = Reader::from_bytes(reader_file)?;
    let mut model =
        IntegerDiscreteModel::read_container(parent, ContainerSlot::ActionReaderParent)?;
    if reader.vocabulary() != model.shape.vocabulary
        || model.shape.blocks != 4
        || model.codebook_roots.len() != reader.vocabulary() as usize
    {
        return Err(invalid(
            "role action reader requires matching four-block token roots",
        ));
    }
    if reader.clause_relation().is_some() || reader.bound_instruction().is_some() {
        let digest = model.tokenizer_sha256().ok_or_else(|| {
            invalid("role action instruction state requires a parent tokenizer SHA-256")
        })?;
        read_role_digest(digest)?;
    }
    model.tokenizer_sha256 = model.tokenizer_sha256().map(str::to_owned);
    model.role_action = Some(Carried {
        reader: Arc::new(reader),
        packed_roots: Arc::from(model.packed_codebook_roots()),
        sha256: envelope.reader_sha256,
        training: envelope.training,
    });
    model.artifact_sha256 = hex::encode(Sha256::digest(bytes));
    Ok(model)
}

impl IntegerDiscreteModel {
    pub fn role_action(&self) -> Option<&Reader> {
        self.role_action
            .as_ref()
            .map(|carried| carried.reader.as_ref())
    }

    pub fn role_action_sha256(&self) -> Option<&str> {
        self.role_action
            .as_ref()
            .map(|carried| carried.sha256.as_str())
    }

    pub fn role_action_binding(&self) -> Option<&RoleActionBinding> {
        self.role_action.as_ref().map(|carried| &carried.training)
    }

    /// Run the learned writer from the ordinary text frame. An empty reply
    /// signals that the parent can handle the turn.
    pub fn role_action_reply(&self, turn: &Turn<'_>, limit: usize, observe: bool) -> Result<Reply> {
        self.role_action_reply_impl(turn, limit, observe, None, BoundInput::Artifact)
    }

    /// Run an action reader with the exact codec bound to its artifact.
    pub fn role_action_reply_on_tape(
        &self,
        turn: &Turn<'_>,
        limit: usize,
        observe: bool,
        tokenizer: &BoundDiscreteTokenizer,
    ) -> Result<Reply> {
        self.role_action_reply_impl(turn, limit, observe, Some(tokenizer), BoundInput::Artifact)
    }

    /// Carry instruction state through the same writer and tokenizer as an
    /// ordinary protocol-2 turn, with an optional explicitly diagnostic input.
    pub fn role_action_reply_with_instruction(
        &self,
        turn: &Turn<'_>,
        limit: usize,
        observe: bool,
        tokenizer: &BoundDiscreteTokenizer,
        input: BoundInput<'_>,
    ) -> Result<Reply> {
        self.role_action_reply_impl(turn, limit, observe, Some(tokenizer), input)
    }

    fn role_action_reply_impl(
        &self,
        turn: &Turn<'_>,
        limit: usize,
        observe: bool,
        tokenizer: Option<&BoundDiscreteTokenizer>,
        input: BoundInput<'_>,
    ) -> Result<Reply> {
        let carried = self
            .role_action
            .as_ref()
            .ok_or_else(|| invalid("this artifact carries no role action reader"))?;
        let needs_instruction_codec = match input {
            BoundInput::Disabled => false,
            BoundInput::Artifact => carried.reader.bound_instruction().is_some(),
            BoundInput::Diagnostic { .. } => true,
        };
        if carried.reader.clause_relation().is_some() || needs_instruction_codec {
            let tokenizer = tokenizer
                .ok_or_else(|| invalid("bound tokenizer required for role action instructions"))?;
            if self.tokenizer_sha256() != Some(tokenizer.sha256()) {
                return Err(invalid(
                    "role action instruction tokenizer SHA-256 mismatch",
                ));
            }
        }
        if turn.prompt.len() > self.shape.context as usize
            || turn.user_content.start > turn.user_content.end
            || turn.user_content.end > turn.prompt.len()
            || turn
                .prompt
                .iter()
                .chain([&turn.period, &turn.eos])
                .chain(turn.other_sentence_ends.iter())
                .any(|&id| id >= self.shape.vocabulary)
            || turn.period == turn.eos
            || turn.other_sentence_ends.contains(&turn.eos)
            || turn.other_sentence_ends.contains(&turn.period)
            || turn.other_sentence_ends[0] == turn.other_sentence_ends[1]
        {
            return Err(invalid("role action turn is outside its D11 prompt bounds"));
        }
        carried.reader.reply_with_bound(
            turn,
            &carried.packed_roots,
            limit,
            observe,
            tokenizer.map(BoundDiscreteTokenizer::codec),
            input,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;
    use crate::role_action::{
        clause_relation::{Attachment, Policy as Relation},
        instruction::{ending_locator::Locator, Bank, Mode, Phase, Policy, Prototype, Route},
        window_pair,
        window_policy::{Entry, WindowPolicy},
        Action, Row, State,
    };

    const VOCABULARY: u32 = 64;

    fn codec(swapped: bool) -> Result<Vec<u8>> {
        let vocab = (0..VOCABULARY)
            .map(|id| {
                (
                    format!("v{id}"),
                    if swapped && id < 2 { id ^ 1 } else { id },
                )
            })
            .collect::<BTreeMap<_, _>>();
        Ok(serde_json::to_vec(&serde_json::json!({
            "pre_tokenizer": {"type":"ByteLevel","add_prefix_space":false},
            "model":{"type":"BPE","vocab":vocab,"merges":[]}
        }))?)
    }

    fn parent(digest: Option<String>) -> Result<Vec<u8>> {
        let base = super::super::tests::role_action_parent(VOCABULARY, digest);
        let reader = super::super::question_reader::tests::reader_file();
        pack_question_reader(&base, &reader)
    }

    fn fixture() -> Result<(Reader, Relation, RoleActionBinding)> {
        let signatures = [[4, 5], [6, 7]];
        let routes: Vec<_> = (0..4).map(|i| Route { key: [i; 32] }).collect();
        let mut release = State::default();
        release.completed = 3;
        let rows = routes
            .iter()
            .enumerate()
            .flat_map(|(i, route)| {
                [
                    Row {
                        key: State::default().key(route.key),
                        action: Action::copy(signatures[i / 2]),
                        votes: 1,
                    },
                    Row {
                        key: release.key(route.key),
                        action: Action::stop(),
                        votes: 1,
                    },
                ]
            })
            .collect();
        let point = |target| Prototype {
            feature: [0; 32],
            target,
            votes: 1,
        };
        let bank = |width, targets: [u32; 2]| Bank {
            width,
            prototypes: targets.map(point).to_vec(),
        };
        let reading = Policy {
            mode: Mode::Legacy,
            learned_admission: true,
            admission: bank(0, [0, 1]),
            whole: bank(0, [0, 2]),
            opening: bank(1, [0, 2]),
            released: [0, 2]
                .map(|opening| Phase {
                    opening,
                    bank: bank(3, [opening, opening + 1]),
                })
                .to_vec(),
            routes,
        };
        let window_bank = |targets: [u32; 2]| window_pair::Bank {
            points: targets.map(|target| window_pair::Prototype {
                pair: window_pair::Pair {
                    first: [0; 32],
                    second: [0; 32],
                },
                target,
                votes: 1,
            }),
        };
        let reader = Reader::new(VOCABULARY, signatures.to_vec(), rows)?
            .with_instruction_policy(reading)?
            .with_window_policy(WindowPolicy {
                entry: Entry::Native,
                ending: Locator::End,
                admission: window_bank([0, 1]),
                role: window_bank([0, 2]),
            })?;
        Ok((
            reader,
            Relation {
                attachment: Attachment::Matched,
                admission: window_bank([0, 1]),
            },
            RoleActionBinding {
                train_sha256: "00".repeat(32),
                fit_config_sha256: "11".repeat(32),
                seed: 0,
            },
        ))
    }

    #[test]
    fn legacy_carrier_accepts_a_parent_without_codec_but_relation_requires_its_digest() -> Result<()>
    {
        let (reader, relation, training) = fixture()?;
        let missing = parent(None)?;
        let legacy = pack_role_action(&missing, &reader.to_bytes(), &training)?;
        let legacy = IntegerDiscreteModel::from_bytes(&legacy)?;
        assert!(legacy.tokenizer_sha256().is_none());
        assert!(legacy.role_action_reply(&turn(), 1, true).is_ok());

        let reader = reader.with_clause_relation(relation)?.to_bytes();
        let error = pack_role_action(&missing, &reader, &training)
            .expect_err("relation accepted a parent with no tokenizer binding");
        assert!(error
            .to_string()
            .contains("requires a parent tokenizer SHA-256"));
        let invalid = parent(Some("bad".into()))?;
        assert!(pack_role_action(&invalid, &reader, &training).is_err());
        Ok(())
    }

    fn turn() -> Turn<'static> {
        Turn {
            prompt: &[0],
            user_content: 0..1,
            period: 2,
            other_sentence_ends: [3, 8],
            eos: 1,
        }
    }

    #[test]
    fn relation_rejects_a_valid_tokenizer_binding_from_another_artifact() -> Result<()> {
        let (reader, relation, training) = fixture()?;
        let reader = reader.with_clause_relation(relation)?.to_bytes();
        let a = codec(false)?;
        let b = codec(true)?;
        let bind_parent = |codec: &[u8]| parent(Some(hex::encode(Sha256::digest(codec))));
        let artifact = pack_role_action(&bind_parent(&a)?, &reader, &training)?;
        let model = IntegerDiscreteModel::from_bytes(&artifact)?;
        let right = model.bind_text_tokenizer(&a)?;
        assert!(model.bind_text_tokenizer(&b).is_err());

        let other = IntegerDiscreteModel::from_bytes(&bind_parent(&b)?)?;
        let wrong = other.bind_text_tokenizer(&b)?;
        assert_eq!(right.codec().vocab_size(), wrong.codec().vocab_size());
        assert_ne!(
            right.codec().decode_bytes(&[0]),
            wrong.codec().decode_bytes(&[0])
        );
        assert!(model.role_action_reply(&turn(), 1, true).is_err());
        let error = model
            .role_action_reply_on_tape(&turn(), 1, true, &wrong)
            .err()
            .ok_or_else(|| invalid("relationship accepted a different artifact's tokenizer"))?;
        assert!(error.to_string().contains("tokenizer SHA-256 mismatch"));
        assert!(model
            .role_action_reply_on_tape(&turn(), 1, true, &right)
            .is_ok());
        assert_eq!(model.role_action().map(Reader::to_bytes), Some(reader));
        assert_eq!(
            model.artifact_sha256(),
            hex::encode(Sha256::digest(artifact))
        );
        Ok(())
    }
}
