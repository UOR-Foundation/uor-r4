//! An exact store for arbitrary `(entity, relation, value)` facts.
//!
//! This is the generalized counterpart of [`crate::slot_memory`]: the nine-attribute tagger is gone,
//! and the relation is an open string. The model chooses the canonical entity and relation through
//! a tool call; the store answers exactly or abstains. Keys are normalized for case and whitespace
//! only — synonyms are the model's job, not a hidden table's — and the pair itself is the address,
//! so a lookup can never return another fact.

use std::collections::BTreeMap;

/// The words of a text: lower case, split on anything that is not a letter or a digit.
///
/// Splitting on punctuation keeps "landlord's" and "landlord" the same word, which substring
/// matching against the raw text did not: a question about the landlord's number found nothing.
fn tokens(text: &str) -> Vec<String> {
    text.split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(str::to_lowercase)
        .collect()
}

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
    /// Addresses in the order they were last written, oldest first. Recency is what a conversation
    /// leans on: the facts just stated are the ones being discussed.
    order: Vec<(String, String)>,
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
        let address = (entity, relation);
        if !self.facts.contains_key(&address) {
            self.order.push(address.clone());
        } else {
            // A rewrite is recent again: drop the old position and push it to the end.
            self.order.retain(|stored| stored != &address);
            self.order.push(address.clone());
        }
        self.facts.insert(address, value.to_owned());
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

    /// The most recently written facts, newest first.
    ///
    /// This is the bounded recency buffer a conversation shows when nothing in the question matches
    /// a fact word: the notes most likely to be in play are the ones just written.
    pub fn recent(&self, limit: usize) -> Vec<(&str, &str, &str)> {
        self.order
            .iter()
            .rev()
            .take(limit)
            .filter_map(|address| {
                self.facts
                    .get(address)
                    .map(|value| (address.0.as_str(), address.1.as_str(), value.as_str()))
            })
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
        self.order.retain(|(stored, _)| *stored != entity);
        before - self.facts.len()
    }

    /// Facts whose entity, relation or value contains every word of the needle.
    ///
    /// This is the fallback read when the caller does not know which entity a fact was written
    /// under. It returns whole facts verbatim for the caller to choose from; it never decides which
    /// one answers the question, so it cannot substitute one fact for another.
    pub fn search(&self, needle: &str) -> Vec<(&str, &str, &str)> {
        let words = tokens(needle);
        if words.is_empty() {
            return Vec::new();
        }
        self.facts
            .iter()
            .filter(|((entity, relation), value)| {
                let haystack = tokens(&format!("{entity} {relation} {value}"));
                words.iter().all(|word| haystack.contains(word))
            })
            .map(|((entity, relation), value)| (entity.as_str(), relation.as_str(), value.as_str()))
            .collect()
    }

    /// The facts that best answer a question, best first.
    ///
    /// Words are compared whole, so "is" does not match "anaesthetist"; words that appear in most of
    /// the store carry no weight, so "my" cannot fill the budget; and a word in few facts weighs more,
    /// so "landlord" outranks "number". Only facts sharing a word with the question are returned, so
    /// an unrelated question retrieves nothing and the caller can abstain.
    pub fn retrieve(&self, query: &str, limit: usize) -> Vec<(&str, &str, &str)> {
        if limit == 0 || self.facts.is_empty() {
            return Vec::new();
        }
        let mut words = tokens(query);
        words.retain(|word| word.len() > 1 || word.chars().all(|c| c.is_ascii_digit()));
        words.sort();
        words.dedup();
        if words.is_empty() {
            return Vec::new();
        }
        let haystacks: Vec<Vec<String>> = self
            .facts
            .iter()
            .map(|((entity, relation), value)| tokens(&format!("{entity} {relation} {value}")))
            .collect();
        let total = haystacks.len() as f64;
        let weights: Vec<f64> = words
            .iter()
            .map(|word| {
                let df = haystacks
                    .iter()
                    .filter(|haystack| haystack.contains(word))
                    .count() as f64;
                if df == 0.0 || (total >= 8.0 && df / total >= 0.6) {
                    0.0
                } else {
                    (1.0 + total / df).ln()
                }
            })
            .collect();
        let mut scored: Vec<(f64, (&str, &str, &str))> = self
            .facts
            .iter()
            .zip(haystacks.iter())
            .map(|(((entity, relation), value), haystack)| {
                let mut score: f64 = words
                    .iter()
                    .zip(weights.iter())
                    .map(|(word, weight)| {
                        if haystack.contains(word) {
                            *weight
                        } else {
                            0.0
                        }
                    })
                    .sum();
                if score > 0.0 && words.iter().all(|word| haystack.contains(word)) {
                    // Every word of the question is present: stronger than one shared word.
                    score += 2.0;
                }
                (score, (entity.as_str(), relation.as_str(), value.as_str()))
            })
            .filter(|(score, _)| *score > 0.0)
            .collect();
        scored.sort_by(|left, right| {
            right
                .0
                .partial_cmp(&left.0)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then_with(|| left.1.cmp(&right.1))
        });
        scored
            .into_iter()
            .take(limit)
            .map(|(_, fact)| fact)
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
        self.order.clear();
    }

    /// The store as one JSON object per fact, oldest first, so a restart keeps the conversation.
    pub fn to_jsonl(&self) -> String {
        let mut text = String::new();
        for address in &self.order {
            let Some(value) = self.facts.get(address) else {
                continue;
            };
            let line = serde_json::json!({
                "entity": address.0,
                "relation": address.1,
                "value": value,
            });
            text.push_str(&line.to_string());
            text.push('\n');
        }
        text
    }

    /// Load facts from the format [`OpenMemory::to_jsonl`] writes. Returns how many were loaded.
    ///
    /// A line that does not name an entity, a relation and a value is skipped, so a truncated or
    /// half-written file loses the bad line rather than the store.
    pub fn load_jsonl(&mut self, text: &str) -> usize {
        let mut loaded = 0;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let Ok(value) = serde_json::from_str::<serde_json::Value>(line) else {
                continue;
            };
            let entity = value
                .get("entity")
                .and_then(|item| item.as_str())
                .unwrap_or("");
            let relation = value
                .get("relation")
                .and_then(|item| item.as_str())
                .unwrap_or("");
            let stored = value
                .get("value")
                .and_then(|item| item.as_str())
                .unwrap_or("");
            if self.remember(entity, relation, stored) {
                loaded += 1;
            }
        }
        loaded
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

    #[test]
    fn retrieval_ranks_a_rare_shared_word_above_a_common_one() {
        let mut memory = OpenMemory::default();
        // "my" and "the" appear everywhere; "boiler" appears once and names the question's subject.
        for index in 0..40 {
            memory.remember(
                &format!("note {index}"),
                "text",
                &format!("my the and a note about item {index}"),
            );
        }
        memory.remember("user", "landlord number", "07700 900312 for the boiler");
        memory.remember("user", "spare key", "in the blue pot");
        let top = memory.retrieve("who do I call about my boiler", 3);
        assert_eq!(
            top[0],
            ("user", "landlord number", "07700 900312 for the boiler")
        );
        assert!(top.len() <= 3);
        // A question whose content words appear in no fact retrieves nothing, so the caller can
        // abstain; only the shared stopwords remain, and those carry no weight.
        assert!(memory.retrieve("what is my dentist", 5).is_empty());
        assert!(memory.retrieve("boiler", 0).is_empty());
    }

    #[test]
    fn the_most_recent_facts_come_first_and_a_rewrite_moves_forward() {
        let mut memory = OpenMemory::default();
        memory.remember("user", "passport number", "88-4417");
        memory.remember("landlord", "phone number", "07700 900312");
        memory.remember("user", "allergy", "shellfish");
        assert_eq!(
            memory.recent(2),
            vec![
                ("user", "allergy", "shellfish"),
                ("landlord", "phone number", "07700 900312"),
            ]
        );
        memory.remember("user", "passport number", "99-0000");
        assert_eq!(
            memory.recent(1),
            vec![("user", "passport number", "99-0000")]
        );
        assert_eq!(memory.recent(10).len(), 3);
        memory.forget_entity("landlord");
        assert_eq!(memory.recent(10).len(), 2);
        memory.reset();
        assert!(memory.recent(10).is_empty());
    }

    #[test]
    fn a_store_survives_a_round_trip_through_a_file() {
        let mut memory = OpenMemory::default();
        memory.remember("user", "passport number", "88-4417");
        memory.remember("landlord", "phone number", "07700 900312");
        memory.remember("user", "allergy", "shellfish");
        let text = memory.to_jsonl();
        let mut restored = OpenMemory::default();
        assert_eq!(restored.load_jsonl(&text), 3);
        assert_eq!(restored, memory);
        assert_eq!(restored.recall("user", "allergy"), Some("shellfish"));
        // The order is kept, so the recency buffer survives too.
        assert_eq!(restored.recent(1)[0], ("user", "allergy", "shellfish"));
        // A damaged line is skipped, not fatal.
        assert_eq!(restored.load_jsonl("not json\n{\"entity\":\"x\"}\n"), 0);
    }

    #[test]
    fn retrieval_matches_whole_words_and_survives_an_apostrophe() {
        let mut memory = OpenMemory::default();
        // Forty people with a job, so a common word has forty candidates.
        for index in 0..40 {
            memory.remember(&format!("person {index}"), "job", "anaesthetist");
        }
        memory.remember("landlord", "phone number", "07700 900312");
        // "landlord's" must find "landlord"; "is" must not match "anaesthetist", and "number" must
        // not let the forty jobs outrank the one fact the question names.
        let found = memory.retrieve("What is my landlord's number?", 3);
        assert_eq!(found[0], ("landlord", "phone number", "07700 900312"));
        // A one-word question about a word that appears only inside other words finds nothing.
        assert!(memory.retrieve("ist", 5).is_empty());
        assert!(memory.search("ist").is_empty());
    }

    #[test]
    fn retrieval_returns_whole_facts_and_respects_the_limit() {
        let mut memory = OpenMemory::default();
        memory.remember("user", "allergy", "shellfish");
        memory.remember("user", "allergy severity", "mild shellfish reaction");
        memory.remember("daughter", "school", "Northfield");
        let found = memory.retrieve("shellfish", 1);
        assert_eq!(found.len(), 1);
        // Whole facts, never a fragment of a value.
        assert!(found[0].2.contains("shellfish"));
        assert!(!memory.retrieve("shellfish", 10).is_empty());
    }
}
