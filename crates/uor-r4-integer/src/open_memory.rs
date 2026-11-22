//! An exact store for arbitrary `(entity, relation, value)` facts.
//!
//! This is the generalized counterpart of [`crate::slot_memory`]: the nine-attribute tagger is gone,
//! and the relation is an open string. The model chooses the canonical entity and relation through
//! a tool call; the store answers exactly or abstains. Keys are normalized for case and whitespace
//! only — synonyms are the model's job, not a hidden table's — and the pair itself is the address,
//! so a lookup can never return another fact.

use std::collections::BTreeMap;

/// The canonical form of an entity or relation: trimmed, lower case, single spaces.
fn canonical(text: &str) -> String {
    text.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// A conversation's exact open-relation memory. Session state, not model state.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OpenMemory {
    facts: BTreeMap<(String, String), String>,
}

impl OpenMemory {
    /// Store a fact. The latest write to an address wins. Empty parts are refused.
    pub fn remember(&mut self, entity: &str, relation: &str, value: &str) -> bool {
        let entity = canonical(entity);
        let relation = canonical(relation);
        let value = value.trim();
        if entity.is_empty() || relation.is_empty() || value.is_empty() {
            return false;
        }
        self.facts.insert((entity, relation), value.to_owned());
        true
    }

    /// Read a fact exactly, or `None` for an unwritten address.
    pub fn recall(&self, entity: &str, relation: &str) -> Option<&str> {
        self.facts
            .get(&(canonical(entity), canonical(relation)))
            .map(String::as_str)
    }

    /// Every relation stored for one entity, in relation order.
    ///
    /// This is the read a conversation uses: the caller names the entity it cares about and reads
    /// the whole record, so a paraphrase of the relation cannot miss a fact that was written under
    /// a slightly different name. An entity with no facts gives an empty vector, which is how an
    /// unwritten fact is told apart from a written one.
    pub fn record(&self, entity: &str) -> Vec<(&str, &str)> {
        let entity = canonical(entity);
        self.facts
            .iter()
            .filter(|((stored_entity, _), _)| *stored_entity == entity)
            .map(|((_, relation), value)| (relation.as_str(), value.as_str()))
            .collect()
    }

    /// The entities that hold at least one fact, in order.
    pub fn entities(&self) -> Vec<&str> {
        let mut names: Vec<&str> = Vec::new();
        for (entity, _) in self.facts.keys() {
            if names.last() != Some(&entity.as_str()) {
                names.push(entity.as_str());
            }
        }
        names
    }

    /// Remove every fact about one entity. Returns how many were removed.
    pub fn forget_entity(&mut self, entity: &str) -> usize {
        let entity = canonical(entity);
        let before = self.facts.len();
        self.facts.retain(|(stored, _), _| *stored != entity);
        before - self.facts.len()
    }

    /// Facts whose entity, relation or value contains every word of the needle.
    ///
    /// This is the fallback read when the caller does not know which entity a fact was written
    /// under. It returns whole facts verbatim for the caller to choose from; it never decides which
    /// one answers the question, so it cannot substitute one fact for another.
    pub fn search(&self, needle: &str) -> Vec<(&str, &str, &str)> {
        let words: Vec<String> = canonical(needle)
            .split(' ')
            .filter(|word| !word.is_empty())
            .map(str::to_owned)
            .collect();
        if words.is_empty() {
            return Vec::new();
        }
        self.facts
            .iter()
            .filter(|((entity, relation), value)| {
                let haystack = format!("{entity} {relation} {value}").to_lowercase();
                words.iter().all(|word| haystack.contains(word.as_str()))
            })
            .map(|((entity, relation), value)| (entity.as_str(), relation.as_str(), value.as_str()))
            .collect()
    }

    /// Every fact, in entity then relation order.
    pub fn facts(&self) -> Vec<(&str, &str, &str)> {
        self.facts
            .iter()
            .map(|((entity, relation), value)| (entity.as_str(), relation.as_str(), value.as_str()))
            .collect()
    }

    /// Forget everything.
    pub fn reset(&mut self) {
        self.facts.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn arbitrary_relations_are_remembered_and_recalled() {
        let mut memory = OpenMemory::default();
        assert!(memory.remember("me", "passport number", "88-4417"));
        assert!(memory.remember("daughter", "school", "Northfield"));
        assert!(memory.remember("project", "codename", "Blue Lantern"));
        assert_eq!(memory.recall("me", "passport number"), Some("88-4417"));
        assert_eq!(memory.recall("daughter", "school"), Some("Northfield"));
        assert_eq!(memory.recall("project", "codename"), Some("Blue Lantern"));
    }

    #[test]
    fn latest_write_wins() {
        let mut memory = OpenMemory::default();
        memory.remember("me", "meeting with priya", "Thursday at 3");
        memory.remember("me", "meeting with priya", "Friday at 4");
        assert_eq!(
            memory.recall("me", "meeting with priya"),
            Some("Friday at 4")
        );
    }

    #[test]
    fn case_and_spacing_normalize_but_words_do_not() {
        let mut memory = OpenMemory::default();
        memory.remember("Me", "Passport   Number", "88-4417");
        assert_eq!(memory.recall("me", "passport number"), Some("88-4417"));
        // A different relation is a different address, not an approximate match.
        assert_eq!(memory.recall("me", "passport"), None);
    }

    #[test]
    fn an_unwritten_fact_abstains() {
        let mut memory = OpenMemory::default();
        memory.remember("me", "passport number", "88-4417");
        assert_eq!(memory.recall("me", "car registration"), None);
    }

    #[test]
    fn empty_parts_are_refused() {
        let mut memory = OpenMemory::default();
        assert!(!memory.remember("", "relation", "value"));
        assert!(!memory.remember("me", "  ", "value"));
        assert!(!memory.remember("me", "relation", " "));
        assert_eq!(memory.facts().len(), 0);
    }

    #[test]
    fn a_record_lists_every_relation_for_one_entity() {
        let mut memory = OpenMemory::default();
        memory.remember("user", "passport number", "88-4417");
        memory.remember("user", "allergy", "shellfish");
        memory.remember("daughter", "school", "Northfield");
        assert_eq!(
            memory.record("User"),
            vec![("allergy", "shellfish"), ("passport number", "88-4417")]
        );
        assert_eq!(memory.record("daughter"), vec![("school", "Northfield")]);
        assert!(memory.record("nobody").is_empty());
    }

    #[test]
    fn the_ported_relation_is_read_whole() {
        // The reason a record read exists: a write keeps the full statement, so a question that
        // paraphrases the relation still finds the fact by reading the entity.
        let mut memory = OpenMemory::default();
        memory.remember("user", "meeting with priya", "Thursday at 3");
        assert_eq!(memory.recall("user", "meeting"), None);
        assert_eq!(
            memory.record("user"),
            vec![("meeting with priya", "Thursday at 3")]
        );
    }

    #[test]
    fn entities_are_unique_and_forgetting_removes_only_that_entity() {
        let mut memory = OpenMemory::default();
        memory.remember("user", "passport number", "88-4417");
        memory.remember("user", "allergy", "shellfish");
        memory.remember("daughter", "school", "Northfield");
        assert_eq!(memory.entities(), vec!["daughter", "user"]);
        assert_eq!(memory.forget_entity("USER"), 2);
        assert_eq!(memory.entities(), vec!["daughter"]);
        assert_eq!(memory.forget_entity("user"), 0);
    }

    #[test]
    fn a_word_search_finds_a_fact_written_under_another_entity() {
        let mut memory = OpenMemory::default();
        memory.remember("bike", "lock code", "19-42-07");
        memory.remember("user", "allergy", "shellfish");
        // The caller named the wrong entity, so the record read is empty; the word search still
        // returns the fact verbatim.
        assert!(memory.record("user").len() == 1);
        assert_eq!(
            memory.search("lock code"),
            vec![("bike", "lock code", "19-42-07")]
        );
        assert_eq!(
            memory.search("code"),
            vec![("bike", "lock code", "19-42-07")]
        );
        assert!(memory.search("passport").is_empty());
        assert!(memory.search("   ").is_empty());
    }
}
