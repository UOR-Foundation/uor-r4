//! The saved question reader carried by a D11 artifact.
//!
//! The reader is the discrete crate's conjunction rows (`UORRDR0x`): the
//! suffix ladder and the held-question rows TRAIN writes. This carrier puts
//! that file, byte for byte, in front of an unchanged parent `UORLUT01`
//! artifact under one header that names both by SHA-256. The loaded model
//! answers a prompt through `uor_r4_reader_runtime`, which is the same source
//! file the trainer compiles, so the read that TRAIN checked and the read
//! served here are one definition.
use super::*;
use std::sync::Arc;
use uor_r4_reader_runtime::conjunction::saved::Reader;
use uor_r4_reader_runtime::conjunction::{HomeWords, ReaderReply, ReaderSelection, ReaderTurn};

pub(super) const SCHEMA: &str = "uor-r4.lut-discrete-question-reader/1";

#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    schema: String,
    parent_sha256: String,
    reader_sha256: String,
    reader_bytes: u64,
}

/// The reader a model carries, with the SHA-256 of its file.
#[derive(Clone, Debug)]
pub(super) struct Carried {
    reader: Arc<Reader>,
    sha256: String,
}

/// Puts a saved reader file in front of a parent D11 artifact. The result is
/// read back before it is returned, so a reader or parent the loader refuses
/// is refused here.
pub fn pack_question_reader(parent: &[u8], reader: &[u8]) -> Result<Vec<u8>> {
    let header = serde_json::to_vec(&Envelope {
        schema: SCHEMA.into(),
        parent_sha256: hex::encode(Sha256::digest(parent)),
        reader_sha256: hex::encode(Sha256::digest(reader)),
        reader_bytes: reader.len() as u64,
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
        return Err(invalid("nested question reader carrier"));
    }
    let envelope: Envelope = serde_json::from_slice(header)?;
    let reader_len = usize::try_from(envelope.reader_bytes)
        .map_err(|_| invalid("question reader length out of range"))?;
    let (reader_file, parent) = bytes[header_end..]
        .split_at_checked(reader_len)
        .ok_or_else(|| invalid("truncated question reader"))?;
    let parent_digest = sha256_in_pieces(parent);
    if sha256_in_pieces(reader_file) != read_role_digest(&envelope.reader_sha256)?
        || parent_digest != read_role_digest(&envelope.parent_sha256)?
    {
        return Err(invalid("question reader or parent binding mismatch"));
    }
    let reader = Reader::from_bytes(reader_file)
        .map_err(|error| invalid(format!("question reader file: {error}")))?;
    let mut model = IntegerDiscreteModel::read_hashed_container(
        parent,
        ContainerSlot::QuestionReaderParent,
        Some(parent_digest),
    )?;
    if reader.vocabulary != model.shape.vocabulary {
        return Err(invalid(
            "question reader and parent are over different vocabularies",
        ));
    }
    // Resolve the legacy M1 tokenizer pin against the parent while its own
    // artifact digest is still available.
    model.tokenizer_sha256 = model.tokenizer_sha256().map(str::to_owned);
    model.question_reader = Some(Carried {
        reader: Arc::new(reader),
        sha256: envelope.reader_sha256,
    });
    model.artifact_sha256 = hex::encode(sha256_in_pieces(bytes));
    Ok(model)
}

impl IntegerDiscreteModel {
    /// The carried question reader, if this artifact has one.
    pub fn question_reader(&self) -> Option<&Reader> {
        self.question_reader.as_ref().map(|c| c.reader.as_ref())
    }

    /// SHA-256 of the carried reader file, as the header binds it.
    pub fn question_reader_sha256(&self) -> Option<&str> {
        self.question_reader.as_ref().map(|c| c.sha256.as_str())
    }

    /// Answers a prompt from the carried reader's rows: at most `limit`
    /// token ids, ending at the reader's end token when it is reached.
    pub fn question_reply(&self, prompt: &[u32], limit: usize) -> Result<Vec<u32>> {
        Ok(self
            .question_reply_selected(prompt, limit, ReaderSelection::Saved, false)?
            .tokens)
    }

    /// Answers a prompt from the carried reader's rows and reports whether its form held.
    pub fn question_reply_with_form(&self, prompt: &[u32], limit: usize) -> Result<(Vec<u32>, bool)> {
        let reader = self
            .question_reader()
            .ok_or_else(|| invalid("this artifact carries no question reader"))?;
        if prompt.iter().any(|&id| id >= reader.vocabulary) {
            return Err(invalid("a prompt id is past the vocabulary"));
        }
        Ok(reader.asked.reply(&reader.ladder, prompt, limit))
    }

    /// Answers with an explicit frozen-state read policy and optional raw steps.
    pub fn question_reply_selected(
        &self,
        prompt: &[u32],
        limit: usize,
        selection: ReaderSelection,
        observe: bool,
    ) -> Result<ReaderReply> {
        self.question_reply_on_turn(prompt, limit, selection, observe, None)
    }

    /// Read the requested turn against its original serialized user range.
    /// Release actions require [`Self::question_reply_with_home_source`] and
    /// matching tokenizer metadata.
    pub fn question_reply_on_turn(
        &self,
        prompt: &[u32],
        limit: usize,
        selection: ReaderSelection,
        observe: bool,
        turn: Option<&ReaderTurn>,
    ) -> Result<ReaderReply> {
        self.question_reply_with_home_source(prompt, limit, selection, observe, turn, None)
    }

    /// Supplies addressed tokenizer metadata to the opt-in development action.
    /// Release actions require the `home-release-dev` Cargo feature.
    pub fn question_reply_with_home_source(
        &self,
        prompt: &[u32],
        limit: usize,
        selection: ReaderSelection,
        observe: bool,
        turn: Option<&ReaderTurn>,
        home_words: Option<&HomeWords>,
    ) -> Result<ReaderReply> {
        #[cfg(not(feature = "home-release-dev"))]
        if selection.home_action().is_some() {
            return Err(invalid(
                "home release actions require the home-release-dev Cargo feature",
            ));
        }
        let reader = self
            .question_reader()
            .ok_or_else(|| invalid("this artifact carries no question reader"))?;
        if prompt.iter().any(|&id| id >= reader.vocabulary) {
            return Err(invalid("a prompt id is past the vocabulary"));
        }
        if selection.needs_turn() {
            let frame =
                turn.ok_or_else(|| invalid("this read policy requires a framed user message"))?;
            if prompt.get(frame.user_content.clone()).is_none()
                || [
                    frame.period,
                    frame.other_sentence_ends[0],
                    frame.other_sentence_ends[1],
                ]
                .iter()
                .any(|&word| word >= reader.vocabulary)
                || frame.other_sentence_ends.contains(&frame.period)
                || frame.other_sentence_ends[0] == frame.other_sentence_ends[1]
            {
                return Err(invalid("invalid question reader turn boundaries"));
            }
        }
        reader
            .reply_with_home_source(prompt, limit, selection, observe, turn, home_words)
            .map_err(|error| invalid(error.to_string()))
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use uor_r4_reader_runtime::conjunction::{bind::BindTable, HomeActionPolicy, Reads, StandBy};

    /// Told: BOS x IS v DOT EOS WHAT x QM MARK | YOU GREW v DOT EOS
    fn told(x: u32, v: u32) -> Vec<u32> {
        vec![0, x, 2, v, 3, 1, 4, x, 5, 6, 8, 9, v, 3, 1]
    }

    pub(in crate::discrete_d11) fn reader_file() -> Vec<u8> {
        let mut tokens = Vec::new();
        let mut eligible = Vec::new();
        for index in 0..12u32 {
            let at = tokens.len();
            tokens.extend(told(20 + index, 40 + index));
            eligible.extend(at + 10..at + 15);
        }
        let (reader, _) = Reader::train(
            &tokens,
            &eligible,
            64,
            192,
            0,
            1,
            2,
            &[3],
            8,
            &[],
            StandBy::Latest,
            BindTable::default(),
            false,
            Reads::default(),
        )
        .unwrap();
        let (bytes, _) = reader.to_bytes(1);
        bytes
    }

    fn route_artifact(vocabulary: u32) -> Vec<u8> {
        super::super::tests::plain_artifact(vocabulary)
    }

    #[test]
    fn ordinary_question_reader_and_its_parent_load_in_their_declared_slots() {
        let base = route_artifact(64);
        let question = pack_question_reader(&base, &reader_file()).unwrap();
        assert!(
            IntegerDiscreteModel::read_container(&base, ContainerSlot::QuestionReaderParent)
                .is_ok()
        );
        assert!(
            IntegerDiscreteModel::read_container(&question, ContainerSlot::ActionReaderParent)
                .is_ok()
        );
        assert!(
            IntegerDiscreteModel::read_container(&base, ContainerSlot::ActionReaderParent).is_err()
        );
        assert!(IntegerDiscreteModel::read_container(
            &question,
            ContainerSlot::QuestionReaderParent
        )
        .is_err());
    }

    #[test]
    fn hashing_in_pieces_gives_the_sha256_of_the_whole() {
        let bytes: Vec<u8> = (0..200_000u32).map(|i| ((i * 31) >> 3) as u8).collect();
        for len in [0, 1, 65_535, 65_536, 65_537, 131_072, bytes.len()] {
            let whole: [u8; 32] = Sha256::digest(&bytes[..len]).into();
            assert_eq!(sha256_in_pieces(&bytes[..len]), whole, "{len} bytes");
        }
    }

    #[test]
    fn a_carried_reader_replies_as_its_file_and_bad_bindings_are_refused() {
        let file = reader_file();
        let parent = route_artifact(64);
        let alone = Reader::from_bytes(&file).unwrap();
        // New names in a told turn: the value is copied from the prompt.
        let prompt = told(60, 61)[..10].to_vec();
        assert_eq!(alone.reply(&prompt, 8), vec![8, 9, 61, 3, 1]);

        let plain = IntegerDiscreteModel::from_bytes(&parent).unwrap();
        assert!(plain.question_reader().is_none());
        assert!(plain.question_reply(&prompt, 8).is_err());

        let packed = pack_question_reader(&parent, &file).unwrap();
        let model = IntegerDiscreteModel::from_bytes(&packed).unwrap();
        assert_eq!(model.artifact_schema(), SCHEMA);
        assert_eq!(
            model.artifact_sha256(),
            hex::encode(Sha256::digest(&packed))
        );
        assert_eq!(
            model.question_reader_sha256(),
            Some(hex::encode(Sha256::digest(&file)).as_str())
        );
        assert_eq!(
            model.question_reply(&prompt, 8).unwrap(),
            vec![8, 9, 61, 3, 1]
        );
        assert!(model.question_reply(&[0, 64], 8).is_err());
        // The one-pass reply gives the same tokens, the reader's own form flag and the same refusals.
        let reader = model.question_reader().unwrap();
        for (asked, limit) in [(&prompt[..], 8), (&prompt[..], 2), (&prompt[..3], 8)] {
            let (tokens, form_held) = model.question_reply_with_form(asked, limit).unwrap();
            assert_eq!(tokens, model.question_reply(asked, limit).unwrap());
            assert_eq!(form_held, reader.asked.reply(&reader.ladder, asked, limit).1);
        }
        assert!(model.question_reply_with_form(&[0, 64], 8).is_err());
        assert!(plain.question_reply_with_form(&prompt, 8).is_err());
        // The parent's own tables are the parent's.
        assert_eq!(model.shape().vocabulary, plain.shape().vocabulary);

        // One changed reader byte, one changed parent byte, a reader over
        // another vocabulary, and a carrier inside a carrier are refused.
        let at = packed.len() - parent.len() - file.len();
        let mut reader_bit = packed.clone();
        reader_bit[at + 40] ^= 1;
        assert!(IntegerDiscreteModel::from_bytes(&reader_bit).is_err());
        let mut parent_bit = packed.clone();
        let last = parent_bit.len() - 1;
        parent_bit[last] ^= 1;
        assert!(IntegerDiscreteModel::from_bytes(&parent_bit).is_err());
        assert!(pack_question_reader(&route_artifact(2), &file).is_err());
        assert!(pack_question_reader(&packed, &file).is_err());
        assert!(pack_question_reader(&parent, &file[..file.len() - 1]).is_err());
    }

    #[test]
    fn carried_home_release_requires_the_feature_and_exact_metadata_on_every_mode() {
        let packed = pack_question_reader(&route_artifact(64), &reader_file()).unwrap();
        let model = IntegerDiscreteModel::from_bytes(&packed).unwrap();
        let prompt = &told(60, 61)[..10];
        let turn = ReaderTurn {
            user_content: 1..9,
            period: 3,
            other_sentence_ends: [5, 6],
        };
        #[cfg(feature = "home-release-dev")]
        let (exact, stale) = {
            let exact_ids = &prompt[turn.user_content.clone()];
            let mut stale_ids = exact_ids.to_vec();
            stale_ids[0] -= 1;
            let words =
                |ids| HomeWords::from_tokens(1, ids, |id| vec![b'a' + id as u8 % 26]).unwrap();
            (words(exact_ids), words(&stale_ids))
        };
        for action in [
            HomeActionPolicy::Wording,
            HomeActionPolicy::Stop,
            HomeActionPolicy::Repeat,
        ] {
            let mode = ReaderSelection::HomeRelease(action);
            let missing = model
                .question_reply_on_turn(prompt, 8, mode, false, Some(&turn))
                .unwrap_err();
            #[cfg(not(feature = "home-release-dev"))]
            {
                assert!(missing.to_string().contains("home-release-dev"));
                let explicit = model
                    .question_reply_with_home_source(prompt, 8, mode, false, Some(&turn), None)
                    .unwrap_err();
                assert!(explicit.to_string().contains("home-release-dev"));
            }
            #[cfg(feature = "home-release-dev")]
            {
                assert!(missing.to_string().contains("tokenizer metadata"));
                assert!(model
                    .question_reply_with_home_source(
                        prompt,
                        8,
                        mode,
                        false,
                        Some(&turn),
                        Some(&stale)
                    )
                    .is_err());
                assert!(model
                    .question_reply_with_home_source(
                        prompt,
                        8,
                        mode,
                        false,
                        Some(&turn),
                        Some(&exact)
                    )
                    .is_ok());
            }
        }
        assert_eq!(
            model.question_reply(prompt, 8).unwrap(),
            vec![8, 9, 61, 3, 1]
        );
    }
}
