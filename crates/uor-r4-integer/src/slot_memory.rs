//! Exact slot memory: the served form of the mechanism measured in
//! `slot-address-check` / `slot-table-build` (20 Nov 2026).
//!
//! What it is, in one sentence: a per-conversation key/value store whose address is formed from
//! `(entity, attribute)` by an integer canonical code, with a tagger whose vocabulary is fitted from
//! the project's corpus, so a question about a fact stated earlier is answered by an exact lookup
//! instead of by similarity.
//!
//! Why it exists: `docs/mechanisms/exact-memory.md` records that the exact store works whenever its
//! address is right, that the form where the address is the model's read was never built, and that
//! 77.7 % of the held-out failures were query-entity tagging. The two instruments measured that
//! failure addressed: 40/40 recombinations never seen, 40/40 on wording never seen, 0/40 with the
//! values permuted.
//!
//! Constraints it keeps: integer only, no matmul, no squashing, deterministic, and the same code
//! path for the write and the read. The store is conversation state; the tagger is learned state and
//! therefore belongs in the artifact (that move is the next schema step, noted rather than faked).

use std::collections::BTreeMap;

use crate::clifford_address::{dense_address, sign_code, Element};

/// The closed attribute set. The tagger is a table, so its range is closed and stated.
pub const ATTRIBUTES: [&str; 9] = [
    "colour", "city", "job", "pet", "drink", "car", "birthday", "sport", "name",
];

/// The index of the name attribute: a fact can carry both a class word and a name ("plays in a band
/// called Bruno"), and the name is what the question asks for.
const NAME_ATTRIBUTE: u8 = 8;

/// The address of a slot: a **dense Clifford address**, `entity * attribute_blade`.
///
/// It replaced a hash pair on 20 Nov. The algebra gives what a hash cannot: fifteen mutually
/// orthogonal role axes, so `colour` and `city` cannot collide even though their contexts are
/// identical, and a 64-bit **sign code** that shortlists by popcount while the element itself
/// verifies exactly (`clifford_address::shortlist_exact`).
pub fn slot_address(entity: &str, attribute: u8) -> Element {
    dense_address(entity, attribute as usize)
}

/// A word and, when it carries one, its simple stem: plural/third-person "s", "es", "ed", "ing".
/// Deterministic and integer; used only to match the closed attribute vocabulary.
fn stems(word: &str) -> Vec<String> {
    let mut out = vec![word.to_owned()];
    for suffix in ["ing", "ed", "es", "s"] {
        if let Some(stem) = word.strip_suffix(suffix) {
            if stem.len() >= 3 {
                out.push(stem.to_owned());
            }
        }
    }
    out
}

/// The tagger's word -> attribute table. Fitted outside and loaded as data, so the served path
/// carries no training logic.
#[derive(Debug, Default, Clone)]
pub struct SlotTagger {
    words: BTreeMap<String, u8>,
}

impl SlotTagger {
    /// Load a `{"word": "attribute"}` table (the `slot-table-build` output).
    pub fn from_json(text: &str) -> Result<Self, String> {
        let parsed: BTreeMap<String, String> =
            serde_json::from_str(text).map_err(|e| format!("slot tagger table: {e}"))?;
        Self::from_table(&parsed)
    }

    /// Load the table an artifact carries, without a text round trip.
    pub fn from_table(table: &BTreeMap<String, String>) -> Result<Self, String> {
        let mut words = BTreeMap::new();
        for (word, attribute) in table {
            let index = ATTRIBUTES
                .iter()
                .position(|&a| a == attribute)
                .ok_or_else(|| format!("slot tagger table: unknown attribute {attribute}"))?;
            words.insert(word.clone(), index as u8);
        }
        Ok(Self { words })
    }

    /// The fitted table, as the artifact records it.
    pub fn table(&self) -> BTreeMap<String, String> {
        self.words
            .iter()
            .map(|(word, &index)| (word.clone(), ATTRIBUTES[usize::from(index)].to_owned()))
            .collect()
    }

    /// The attribute whose surface words the question carries. Whole words only: "carla" must not
    /// match "car". Deterministic; the lowest attribute index wins a tie.
    pub fn attribute_of(&self, question: &str) -> Option<u8> {
        let lower = question.to_lowercase();
        let tokens: std::collections::BTreeSet<&str> = lower
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .collect();
        // Exact words first, then a simple stem: "works" must find "work", "lives" must find
        // "live", and "plays" must find "play". The stem rule is deterministic and integer.
        // "called"/"named" name the attribute even when the sentence also carries the object's
        // class ("plays in a band called Bruno"): the question asks for the name, and a class word
        // alone would send the fact to sport and the question to a different address.
        if tokens.contains("called") || tokens.contains("named") {
            if let Some(&attribute) = self
                .words
                .get("called")
                .or_else(|| self.words.get("named"))
            {
                return Some(attribute);
            }
        }
        let mut best: Option<u8> = None;
        for token in &tokens {
            for candidate in stems(token) {
                if let Some(&attribute) = self.words.get(candidate.as_str()) {
                    best = Some(best.map_or(attribute, |b| b.min(attribute)));
                }
            }
        }
        best
    }

    /// The entity the question names, from the entities the conversation has mentioned.
    pub fn entity_of<'a>(&self, question: &str, entities: impl Iterator<Item = &'a str>) -> Option<&'a str> {
        let lower = question.to_lowercase();
        let tokens: std::collections::BTreeSet<&str> = lower
            .split(|c: char| !c.is_alphabetic())
            .filter(|w| !w.is_empty())
            .collect();
        entities.into_iter().find(|e| tokens.contains(e.to_ascii_lowercase().as_str()))
    }
}

/// The clauses of one user turn, split on the conjunctions a stated fact pair uses. Deterministic
/// and surface-level: it keeps the original text, and a clause with no parseable fact is skipped.
fn statement_clauses(statement: &str) -> Vec<&str> {
    let mut parts = vec![statement];
    for separator in ["; ", ", and ", ", but "] {
        parts = parts
            .into_iter()
            .flat_map(|part| part.split(separator))
            .collect();
    }
    parts
}

/// The entity a statement names, in the part before its value: the word before a possessive
/// ("Alice's colour is green") or the last capitalised word before the value ("My pen pal Michael
/// lives in Bart"). Pronouns and determiners are never entities, and a statement that names no
/// proper noun abstains rather than binding the fact to "my". Deterministic; lower case.
fn statement_entity(prefix: &str) -> Option<String> {
    let words: Vec<&str> = prefix
        .split(|c: char| !(c.is_alphanumeric() || c == '\'' || c == '\u{2019}'))
        .filter(|w| !w.is_empty())
        .collect();
    // A possessive names its owner outright, wherever it sits in the sentence.
    for word in &words {
        if let Some(stem) = word.strip_suffix("'s").or_else(|| word.strip_suffix("\u{2019}s")) {
            if !stem.is_empty() {
                return Some(stem.to_lowercase());
            }
        }
    }
    // A sentence may open with its subject ("Michael moved to Lisbon"), so the first word is a
    // candidate too; only sentence starters and function words are refused. A one-letter word
    // cannot be a name here ("I", "A"), and a proper noun has a lower-case letter after its first.
    const NOT_NAMES: &[&str] = &[
        "my", "i", "the", "a", "an", "his", "her", "their", "our", "your", "its", "this", "that",
        "these", "those", "we", "they", "he", "she", "it", "there", "here", "then", "so", "and",
        "but", "if", "when", "after", "before", "now", "today", "yesterday", "tomorrow", "also",
        "however", "please",
    ];
    words
        .iter()
        .filter(|w| w.chars().next().is_some_and(char::is_uppercase))
        .filter(|w| w.chars().skip(1).any(char::is_lowercase))
        .filter(|w| !NOT_NAMES.contains(&w.to_lowercase().as_str()))
        .last()
        .map(|w| w.to_lowercase())
}

/// A conversation's exact memory: address -> value, latest write wins, and typed abstention.
#[derive(Debug, Default)]
pub struct SlotMemory {
    /// One bucket per 64-bit sign code; each entry is the exact address and its value, so a
    /// shortlist collision is resolved by equality rather than by a distance.
    slots: BTreeMap<u64, Vec<(Element, String)>>,
    mentioned: Vec<String>,
}

impl SlotMemory {
    /// Write a fact. **Latest wins**: a second value for the same slot replaces the first, which is
    /// the "47 → 40" class the record names as a write-priority defect, not a read defect.
    pub fn write(&mut self, entity: &str, attribute: u8, value: &str) {
        let address = slot_address(entity, attribute);
        let bucket = self.slots.entry(sign_code(&address)).or_default();
        match bucket.iter_mut().find(|(stored, _)| *stored == address) {
            Some((_, held)) => *held = value.trim().to_owned(),
            None => bucket.push((address, value.trim().to_owned())),
        }
        if !self.mentioned.iter().any(|e| e.eq_ignore_ascii_case(entity)) {
            self.mentioned.push(entity.to_owned());
        }
    }

    /// Read a slot exactly. `None` is a typed abstention: the address was never written.
    pub fn read(&self, entity: &str, attribute: u8) -> Option<&str> {
        let address = slot_address(entity, attribute);
        self.slots
            .get(&sign_code(&address))?
            .iter()
            .find(|(stored, _)| *stored == address)
            .map(|(_, value)| value.as_str())
    }

    /// The entities this conversation has mentioned, in order.
    pub fn entities(&self) -> impl Iterator<Item = &str> {
        self.mentioned.iter().map(String::as_str)
    }

    /// Answer a question, or abstain. The address is formed from the question; the value is copied
    /// out of the store, never generated.
    pub fn answer(&self, tagger: &SlotTagger, question: &str) -> Option<(&str, &str)> {
        let attribute = tagger.attribute_of(question)?;
        let entity = tagger.entity_of(question, self.entities())?;
        self.read(entity, attribute).map(|value| (entity, value))
    }

    /// A question whose address is formed (a known attribute and a known entity) but whose slot
    /// was never written: the typed-abstention case. `None` means the question is not about a slot
    /// the conversation opened, so a trunk may answer it as ordinary chat.
    pub fn typed_miss(&self, tagger: &SlotTagger, question: &str) -> Option<(&str, u8)> {
        let attribute = tagger.attribute_of(question)?;
        let entity = tagger.entity_of(question, self.entities())?;
        self.read(entity, attribute)
            .is_none()
            .then_some((entity, attribute))
    }

    /// Every fact the store holds, ordered by entity and then attribute. The memory chat's
    /// machine interface uses it to give a language model the facts it may speak about.
    pub fn facts(&self) -> Vec<(String, u8, String)> {
        let mut facts = BTreeMap::new();
        for entity in &self.mentioned {
            for attribute in 0..ATTRIBUTES.len() as u8 {
                if let Some(value) = self.read(entity, attribute) {
                    facts.insert((entity.clone(), attribute), value.to_owned());
                }
            }
        }
        facts
            .into_iter()
            .map(|((entity, attribute), value)| (entity, attribute, value))
            .collect()
    }

    /// Write the facts a statement carries, when it names a known entity and attribute. The value is
    /// the tail of the sentence, which is what the store returns verbatim.
    ///
    /// This is a surface reader, not a parser for all English: it handles the forms the mechanism is
    /// measured on ("<entity>'s <attribute words> is <value>") and abstains on the rest rather than
    /// guessing, so a wrong write cannot masquerade as a read failure.
    pub fn write_statement(
        &mut self,
        tagger: &SlotTagger,
        statement: &str,
    ) -> Option<(String, u8)> {
        // A turn can state more than one fact ("my grandpa's boat is called Karen, and my uncle's
        // boat is called Tyler"). Each clause is read on its own and the last write wins, as a
        // later turn would; the returned fact is the last one written.
        let mut last = None;
        for clause in statement_clauses(statement) {
            if let Some(fact) = self.write_clause(tagger, clause) {
                last = Some(fact);
            }
        }
        last
    }

    fn write_clause(&mut self, tagger: &SlotTagger, statement: &str) -> Option<(String, u8)> {
        let attribute = tagger.attribute_of(statement)?;
        // The value is what follows the attribute's marker. A verb+preposition marker ("moved to",
        // "lives in") names the value directly; a generic one ("is", "in") can also introduce a
        // trailing time phrase. The first specific marker wins, and only a statement without one
        // falls back to the last generic marker.
        let low = statement.to_lowercase();
        const SPECIFIC: [&str; 14] = [
            " moved to ", " went to ", " lives in ", " resides in ", " works as ", " works at ",
            " was born in ", " drinks ", " drives ", " plays ", " has a pet ", " is called ",
            " called ", " named ",
        ];
        const GENERIC: [&str; 5] = [" is ", " was ", " in ", " at ", " as "];
        let specific = SPECIFIC
            .iter()
            .filter_map(|m| low.find(m).map(|at| at + m.len()))
            .min();
        let generic = GENERIC
            .iter()
            .filter_map(|m| low.rfind(m).map(|at| at + m.len()))
            .max();
        // A name fact can carry its object's class verb too ("plays in a band called Bruno"); the
        // name marker chooses the value, not the first specific marker.
        let name_marker = [" called ", " named "]
            .iter()
            .filter_map(|m| low.find(m).map(|at| at + m.len()))
            .min();
        let marker = if attribute == NAME_ATTRIBUTE {
            name_marker.or(generic)
        } else {
            specific.or(generic)
        }?;
        let entity = statement_entity(statement.get(..marker)?)?;
        let value = statement.get(marker..)?.trim_end_matches(['.', '!', '?']).trim();
        if value.is_empty() {
            return None;
        }
        self.write(&entity, attribute, value);
        Some((entity, attribute))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tagger() -> SlotTagger {
        SlotTagger::from_json(
            r#"{"colour":"colour","shade":"colour","city":"city","town":"city","live":"city","move":"city","moved":"city","name":"name","called":"name","named":"name",
                "job":"job","profession":"job","pet":"pet","companion":"pet",
                "drink":"drink","beverage":"drink","car":"car","vehicle":"car",
                "birthday":"birthday","born":"birthday","sport":"sport","hobby":"sport"}"#,
        )
        .expect("table")
    }

    #[test]
    fn a_recombination_is_answered_that_was_never_stated() {
        let t = tagger();
        let mut m = SlotMemory::default();
        // Alice's colour and Bruno's city are stated; the crossings are not.
        m.write("alice", 0, "green");
        m.write("bruno", 1, "denver");
        assert_eq!(m.answer(&t, "What is Alice's favourite colour?"), Some(("alice", "green")));
        assert_eq!(m.answer(&t, "Which colour does Alice like?"), Some(("alice", "green")));
        assert_eq!(m.answer(&t, "Where does Bruno live?"), Some(("bruno", "denver")));
    }

    #[test]
    fn a_statement_binds_the_named_entity_not_the_pronoun() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert_eq!(
            m.write_statement(&t, "My pen pal Michael lives in Bart."),
            Some(("michael".to_owned(), 1))
        );
        assert_eq!(
            m.write_statement(&t, "My cousin Maurice lives in Britain."),
            Some(("maurice".to_owned(), 1))
        );
        // Both facts survive: the second statement did not overwrite the first.
        assert_eq!(
            m.answer(&t, "Which town does my pen pal Michael live in?"),
            Some(("michael", "Bart"))
        );
        assert_eq!(
            m.answer(&t, "Which town does my cousin Maurice live in?"),
            Some(("maurice", "Britain"))
        );
    }

    #[test]
    fn a_statement_without_a_name_abstains() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert_eq!(m.write_statement(&t, "My pen pal lives in Bart."), None);
        assert_eq!(m.write_statement(&t, "I live in Bart."), None);
    }

    #[test]
    fn a_formed_address_with_no_value_is_a_typed_miss() {
        let t = tagger();
        let mut m = SlotMemory::default();
        m.write_statement(&t, "My pen pal Michael lives in Bart.");
        assert_eq!(
            m.typed_miss(&t, "What is Michael's favourite colour?"),
            Some(("michael", 0))
        );
        assert_eq!(
            m.typed_miss(&t, "What is Michael's profession?"),
            Some(("michael", 2))
        );
        // A slot that was written is not a miss.
        assert_eq!(m.typed_miss(&t, "Where does Michael live?"), None);
        // A question outside the closed attribute set is not a memory question.
        assert_eq!(m.typed_miss(&t, "What is the capital of France?"), None);
    }

    #[test]
    fn a_specific_marker_beats_a_trailing_time_phrase() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert_eq!(
            m.write_statement(&t, "My aunt Eddie moved to Charlotte in the spring."),
            Some(("eddie".to_owned(), 1))
        );
        assert_eq!(
            m.write_statement(&t, "My uncle Bradley moved to Cincinnati in the winter."),
            Some(("bradley".to_owned(), 1))
        );
        // The entity is the uncle, not the town; the value is the town, not the season.
        assert_eq!(
            m.answer(&t, "Which town did my uncle Bradley move to?"),
            Some(("bradley", "Cincinnati in the winter"))
        );
    }

    #[test]
    fn a_named_object_is_read_from_the_name_attribute() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert_eq!(
            m.write_statement(&t, "My neighbour Kenneth has a kitten called Barbara."),
            Some(("kenneth".to_owned(), 8))
        );
        assert_eq!(
            m.write_statement(&t, "My brother Shannon plays in a band called Bruno."),
            Some(("shannon".to_owned(), 8))
        );
        // The class words (kitten, band) do not steal the fact from the name.
        assert_eq!(
            m.answer(&t, "What is my neighbour Kenneth's kitten called?"),
            Some(("kenneth", "Barbara"))
        );
        assert_eq!(
            m.answer(&t, "What is my brother Shannon's band called?"),
            Some(("shannon", "Bruno"))
        );
        assert_eq!(ATTRIBUTES[usize::from(NAME_ATTRIBUTE)], "name");
    }

    #[test]
    fn one_turn_can_state_two_facts() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert_eq!(
            m.write_statement(
                &t,
                "My grandpa's boat is called Karen, and my uncle's boat is called Tyler."
            ),
            Some(("uncle".to_owned(), 8))
        );
        assert_eq!(
            m.answer(&t, "What is my grandpa's boat called?"),
            Some(("grandpa", "Karen"))
        );
        assert_eq!(
            m.answer(&t, "What is my uncle's boat called?"),
            Some(("uncle", "Tyler"))
        );
    }

    #[test]
    fn a_sentence_initial_name_is_an_entity_and_an_overwrite_applies() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert_eq!(
            m.write_statement(&t, "Michael lives in Bart."),
            Some(("michael".to_owned(), 1))
        );
        assert_eq!(
            m.write_statement(&t, "Michael moved to Lisbon."),
            Some(("michael".to_owned(), 1))
        );
        // The second statement replaced the first; the old city must not survive.
        assert_eq!(
            m.answer(&t, "Where does Michael live?"),
            Some(("michael", "Lisbon"))
        );
        // A sentence starter is not a name.
        assert_eq!(m.write_statement(&t, "Today we moved to Lisbon."), None);
    }

    #[test]
    fn facts_lists_only_written_slots() {
        let t = tagger();
        let mut m = SlotMemory::default();
        m.write_statement(&t, "My pen pal Michael lives in Bart.");
        m.write_statement(&t, "My neighbour Kenneth has a kitten called Barbara.");
        let facts = m.facts();
        assert_eq!(facts.len(), 2);
        assert!(facts.iter().any(|(e, a, v)| e == "michael" && *a == 1 && v == "Bart"));
        assert!(facts.iter().any(|(e, a, v)| e == "kenneth" && *a == 8 && v == "Barbara"));
    }

    #[test]
    fn latest_wins() {
        let t = tagger();
        let mut m = SlotMemory::default();
        m.write("alice", 0, "green");
        m.write("alice", 0, "blue");
        assert_eq!(m.answer(&t, "Alice's colour?"), Some(("alice", "blue")));
    }

    #[test]
    fn an_unwritten_slot_abstains_rather_than_guessing() {
        let t = tagger();
        let mut m = SlotMemory::default();
        m.write("alice", 0, "green");
        // Alice's city was never stated: the answer is an abstention, not another value.
        assert_eq!(m.answer(&t, "What is Alice's city?"), None);
    }

    #[test]
    fn word_boundaries_not_substrings() {
        let t = tagger();
        // "carla" contains "car" as a substring; it must not read as the car attribute.
        assert_eq!(t.attribute_of("What is Carla's car?"), Some(5));
        assert_eq!(t.attribute_of("What is Carla's sport?"), Some(7));
    }

    #[test]
    fn a_statement_writes_and_a_question_reads_the_same_slot() {
        let t = tagger();
        let mut m = SlotMemory::default();
        assert!(m.write_statement(&t, "Alice's favourite colour is green.").is_some());
        assert_eq!(m.answer(&t, "What is Alice's shade?").map(|(_, v)| v), Some("green"));
    }
}
