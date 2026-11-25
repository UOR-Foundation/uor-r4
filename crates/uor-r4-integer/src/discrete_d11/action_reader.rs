//! D11 carrier for the learned role/action rows and the ordinary parent.
use super::*;
use crate::role_action::{Reader, Reply, Turn};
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
        self.role_action_reply_on_tape(turn, limit, observe, None)
    }

    /// Run an action reader with the codec already authenticated by its literal text frame.
    pub fn role_action_reply_on_tape(
        &self,
        turn: &Turn<'_>,
        limit: usize,
        observe: bool,
        tokenizer: Option<&uor_r4_tokenizer::ByteBpeTokenizer>,
    ) -> Result<Reply> {
        let carried = self
            .role_action
            .as_ref()
            .ok_or_else(|| invalid("this artifact carries no role action reader"))?;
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
        carried
            .reader
            .reply_on_tape(turn, &carried.packed_roots, limit, observe, tokenizer)
    }
}
