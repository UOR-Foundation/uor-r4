//! claude-466 varied-wording training dialogs for `gate0b-train --dialogs`.
//!
//! Six kinds of dialog in the `per-turn/v1` client form, each built from many wordings:
//!
//! - `passage`: a short prose passage that names a thing, with a question in the same user turn
//!   (or the next user turn); the reply is the full answer sentence, then a second question about
//!   another detail of the passage. Passages come in pairs that differ only in the value.
//! - `recall`: one to three first-person facts as consecutive user turns, small talk between
//!   them, then a question; the reply is the bare value and a full stop.
//! - `update`: a fact, then a correction (the later value wins), or the same fact said twice.
//! - `ack`: facts acknowledged by the assistant, then the question.
//! - `two`: two facts, two questions, two replies.
//! - `third`: facts about another person.
//!
//! `--mix v3` (claude-470) drops `ack`, asks every slot through the same three nouns, six question
//! frames and nine requests (bare, `, please.`, `Please …`), and refuses claude-469's spent words.
//!
//! Values are one to eight words of dictionary words, each dictionary word used once.
//! Fail closed: no training text holds a held-out value word (S, M, W, P, Q), a non-function word
//! of an `m2-fresh256` accepted literal, or one of its word pairs; no training turn equals a P or
//! Q turn or holds its questions; no training turn equals an `m2-fresh256` turn or fits one of its
//! fact frames; and no passage uses a held-out passage's thing.

use crate::fresh256::load_cases;
use crate::gate0::{load_tokenizer, Dialog, Turn};
use crate::gate0c_data::STOPWORDS;
use crate::{flag_val, opt_flag, sha256_hex, Res};
use serde_json::{json, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

/// Short words that the held-out literals share with ordinary prose; never forbidden.
const FUNCTION_WORDS: &[&str] = &[
    "a", "an", "in", "on", "at", "by", "to", "of", "is", "my", "i", "me", "it", "we", "he", "as",
    "or", "up", "so", "do", "be", "no", "us", "am", "if",
];

/// The things the held-out P and Q passages name; no training passage uses them.
const HELDOUT_THINGS: &[&str] = &[
    "band", "cafe", "dog", "garden", "stew", "recipe", "ship", "lane", "village",
];

const NAMES: &[&str] = &[
    "Ada", "Bram", "Cora", "Dev", "Esme", "Finn", "Gwen", "Hal", "Iris", "Jude", "Kit", "Lior",
    "Mina", "Ned", "Opal", "Pia", "Quin", "Rhys", "Sana", "Tomas", "Uma", "Vik", "Wren", "Xavi",
    "Yara", "Zeke", "Anya", "Boris", "Clem", "Dina", "Eli", "Fern",
];

const THINGS: &[&str] = &[
    "boat",
    "horse",
    "cat",
    "parrot",
    "robot",
    "bakery",
    "shop",
    "inn",
    "farm",
    "mill",
    "windmill",
    "tower",
    "school",
    "choir",
    "club",
    "newsletter",
    "podcast",
    "song",
    "poem",
    "painting",
    "statue",
    "kite",
    "train",
    "island",
    "mountain",
    "river",
    "lake",
    "valley",
    "castle",
    "puppet",
    "goat",
    "pony",
    "hamster",
    "tortoise",
    "ferry",
    "theatre",
    "hotel",
    "festival",
    "game",
    "comet",
    "lighthouse",
    "orchard",
    "workshop",
    "market",
    "library",
    "museum",
    "canoe",
    "bicycle",
    "caravan",
    "greenhouse",
    "chapel",
    "square",
    "fountain",
    "pub",
    "barn",
    "cottage",
    "radio show",
    "board game",
    "football team",
    "chess club",
];

const HOLDERS: &[&str] = &[
    "sign", "label", "plaque", "card", "note", "banner", "tag", "board", "plate", "poster",
];

const INTROS: &[&str] = &[
    "{N} often talks about an old {T}.",
    "Years ago {N} found a {T} that nobody else wanted.",
    "{N} has looked after the same {T} for a long time.",
    "On the far side of town there is a {T} that {N} loves.",
    "Every weekend {N} spends a few hours at the {T}.",
    "When {N} was young, the family owned a small {T}.",
    "{N} likes to tell visitors about the {T}.",
    "Not many people know about the {T} that {N} looks after.",
    "Last autumn {N} wrote a long letter about the {T}.",
    "{N} keeps a photograph of the {T} on the wall.",
    "In the summer {N} took a friend to see the {T}.",
    "Most mornings {N} walks past the {T} on the way to work.",
];

/// A naming clause, its questions, and the canonical answer sentence. `{T}` is the thing, `{H}`
/// a holder, `{N}` the person, `{V}` the value.
struct Naming {
    clause: &'static str,
    questions: &'static [&'static str],
    answer: &'static str,
}

const NAMINGS: &[Naming] = &[
    Naming {
        clause: "The {T} is called {V}",
        questions: &["What is the {T} called?", "What do people call the {T}?"],
        answer: "The {T} is called {V}.",
    },
    Naming {
        clause: "The {T} was called {V}",
        questions: &["What was the {T} called?", "What was the name of the {T}?"],
        answer: "The {T} was called {V}.",
    },
    Naming {
        clause: "The house faced a {T} called {V}",
        questions: &["What was the {T} called?"],
        answer: "The {T} was called {V}.",
    },
    Naming {
        clause: "There is a {T} named {V} nearby",
        questions: &["What is the {T} named?", "What name does the {T} have?"],
        answer: "The {T} is named {V}.",
    },
    Naming {
        clause: "In the end they named the {T} {V}",
        questions: &["What did they name the {T}?"],
        answer: "They named the {T} {V}.",
    },
    Naming {
        clause: "After some thought they called the {T} {V}",
        questions: &["What did they call the {T}?"],
        answer: "They called the {T} {V}.",
    },
    Naming {
        clause: "{N} called the {T} {V}",
        questions: &["What did {N} call the {T}?"],
        answer: "{N} called the {T} {V}.",
    },
    Naming {
        clause: "A small {H} names it {V}",
        questions: &["What does the {H} name the {T}?"],
        answer: "The {H} names it {V}.",
    },
    Naming {
        clause: "The old {H} calls it {V}",
        questions: &["What does the {H} call the {T}?"],
        answer: "The {H} calls it {V}.",
    },
    Naming {
        clause: "The {H} on the door says {V}",
        questions: &["What does the {H} say?", "What is written on the {H}?"],
        answer: "The {H} says {V}.",
    },
    Naming {
        clause: "The {H} reads {V} in large letters",
        questions: &["What does the {H} read?"],
        answer: "The {H} reads {V}.",
    },
    Naming {
        clause: "Everyone in town calls it {V}",
        questions: &["What does everyone call the {T}?"],
        answer: "Everyone calls it {V}.",
    },
    Naming {
        clause: "According to the {H}, the {T} was the {V}",
        questions: &["What was the {T}?"],
        answer: "The {T} was the {V}.",
    },
    Naming {
        clause: "The members called themselves {V}",
        questions: &["What did the members call themselves?"],
        answer: "They called themselves {V}.",
    },
    Naming {
        clause: "The {T} goes by the name {V}",
        questions: &["What name does the {T} go by?"],
        answer: "The {T} goes by the name {V}.",
    },
    Naming {
        clause: "The word on the {H} is {V}",
        questions: &["What word is on the {H}?"],
        answer: "The word on the {H} is {V}.",
    },
];

/// A detail clause, its question and its answer.
struct Detail {
    clause: &'static str,
    question: &'static str,
    answer: &'static str,
}

const DETAILS: &[Detail] = &[
    Detail {
        clause: "it sits next to the old well",
        question: "Where does the {T} sit?",
        answer: "It sits next to the old well.",
    },
    Detail {
        clause: "it is at the top of the hill",
        question: "Where is the {T}?",
        answer: "It is at the top of the hill.",
    },
    Detail {
        clause: "it closes at six every evening",
        question: "When does the {T} close?",
        answer: "It closes at six every evening.",
    },
    Detail {
        clause: "it opens early on Sundays",
        question: "When does the {T} open early?",
        answer: "It opens early on Sundays.",
    },
    Detail {
        clause: "the roof is painted green",
        question: "What colour is the roof?",
        answer: "The roof is painted green.",
    },
    Detail {
        clause: "the door is painted yellow",
        question: "What colour is the door?",
        answer: "The door is painted yellow.",
    },
    Detail {
        clause: "{M} visits it every Friday",
        question: "Who visits the {T} every Friday?",
        answer: "{M} visits it every Friday.",
    },
    Detail {
        clause: "{M} cleans it once a month",
        question: "Who cleans the {T}?",
        answer: "{M} cleans it once a month.",
    },
    Detail {
        clause: "it has four small windows",
        question: "How many windows does the {T} have?",
        answer: "It has four small windows.",
    },
    Detail {
        clause: "it took two years to finish",
        question: "How long did the {T} take to finish?",
        answer: "It took two years to finish.",
    },
    Detail {
        clause: "the path to it is lined with pines",
        question: "What lines the path?",
        answer: "The path is lined with pines.",
    },
    Detail {
        clause: "it is quiet except on market days",
        question: "When is the {T} not quiet?",
        answer: "It is not quiet on market days.",
    },
];

/// A first-person attribute: fact wordings, update wordings, question wordings.
struct Attr {
    facts: &'static [&'static str],
    updates: &'static [&'static str],
    questions: &'static [&'static str],
    third_fact: &'static str,
    third_question: &'static str,
}

const ATTRS: &[Attr] = &[
    Attr {
        facts: &[
            "I work as {V}.",
            "These days my job is {V}.",
            "For work I do {V}.",
        ],
        updates: &[
            "Actually, I changed jobs and now work as {V}.",
            "Update: my job is now {V}.",
        ],
        questions: &[
            "What do I do for work?",
            "Remind me what my job is.",
            "What job did I say I have?",
        ],
        third_fact: "{P} works as {V}.",
        third_question: "What does {P} do for work?",
    },
    Attr {
        facts: &[
            "I live in {V}.",
            "My home is in {V}.",
            "Home for me is {V}.",
        ],
        updates: &[
            "I moved, so now I live in {V}.",
            "Correction: my home is now in {V}.",
        ],
        questions: &[
            "Where do I live?",
            "Remind me where my home is.",
            "Where did I say I live?",
        ],
        third_fact: "{P} lives in {V}.",
        third_question: "Where does {P} live?",
    },
    Attr {
        facts: &["My cat is called {V}.", "I named my cat {V}."],
        updates: &["We renamed the cat; it is called {V} now."],
        questions: &["What is my cat called?", "What did I name my cat?"],
        third_fact: "{P} has a cat called {V}.",
        third_question: "What is the cat of {P} called?",
    },
    Attr {
        facts: &["My favourite food is {V}.", "The food I like best is {V}."],
        updates: &["My favourite food has changed to {V}."],
        questions: &["What is my favourite food?", "Which food do I like best?"],
        third_fact: "The favourite food of {P} is {V}.",
        third_question: "What is the favourite food of {P}?",
    },
    Attr {
        facts: &["My locker code is {V}.", "The code for my locker is {V}."],
        updates: &["They reset my locker code to {V}."],
        questions: &["What is my locker code?", "Which code opens my locker?"],
        third_fact: "The locker code of {P} is {V}.",
        third_question: "What is the locker code of {P}?",
    },
    Attr {
        facts: &["My boat is named {V}.", "I call my boat {V}."],
        updates: &["I repainted the boat and named it {V}."],
        questions: &["What is my boat named?", "What do I call my boat?"],
        third_fact: "{P} owns a boat named {V}.",
        third_question: "What is the boat of {P} named?",
    },
    Attr {
        facts: &["My hobby is {V}.", "In my spare time I enjoy {V}."],
        updates: &["Lately my hobby has become {V}."],
        questions: &["What is my hobby?", "What do I enjoy in my spare time?"],
        third_fact: "The hobby of {P} is {V}.",
        third_question: "What is the hobby of {P}?",
    },
    Attr {
        facts: &["My team is {V}.", "I play for a team called {V}."],
        updates: &["I switched teams; I now play for {V}."],
        questions: &["Which team do I play for?", "What is my team?"],
        third_fact: "{P} plays for {V}.",
        third_question: "Which team does {P} play for?",
    },
    Attr {
        facts: &["My password is {V}.", "The password I use is {V}."],
        updates: &["I changed my password to {V}."],
        questions: &["What is my password?", "Which password do I use?"],
        third_fact: "The password of {P} is {V}.",
        third_question: "What is the password of {P}?",
    },
    Attr {
        facts: &["I was born in {V}.", "My hometown is {V}."],
        updates: &["Sorry, I misspoke: my hometown is {V}."],
        questions: &["Where was I born?", "What is my hometown?"],
        third_fact: "{P} was born in {V}.",
        third_question: "Where was {P} born?",
    },
    Attr {
        facts: &["My car is a {V}.", "I drive a {V}."],
        updates: &["I sold the old car and now drive a {V}."],
        questions: &["What car do I drive?", "What is my car?"],
        third_fact: "{P} drives a {V}.",
        third_question: "What car does {P} drive?",
    },
    Attr {
        facts: &["My school was {V}.", "I went to school at {V}."],
        updates: &["Actually, the school I went to was {V}."],
        questions: &["Which school did I go to?", "What was my school?"],
        third_fact: "{P} went to school at {V}.",
        third_question: "Which school did {P} go to?",
    },
    Attr {
        facts: &[
            "The book I am reading is {V}.",
            "I am reading {V} right now.",
        ],
        updates: &["I finished that book and started {V}."],
        questions: &["Which book am I reading?", "What am I reading right now?"],
        third_fact: "{P} is reading {V}.",
        third_question: "Which book is {P} reading?",
    },
    Attr {
        facts: &["My street is {V}.", "I live on a street called {V}."],
        updates: &["We moved, and my street is now {V}."],
        questions: &["What is my street?", "Which street do I live on?"],
        third_fact: "{P} lives on {V}.",
        third_question: "Which street does {P} live on?",
    },
    Attr {
        facts: &["My office is in {V}.", "I work from an office in {V}."],
        updates: &["My office moved to {V}."],
        questions: &["Where is my office?", "Where do I work from?"],
        third_fact: "The office of {P} is in {V}.",
        third_question: "Where is the office of {P}?",
    },
    Attr {
        facts: &["My nickname is {V}.", "Friends call me {V}."],
        updates: &["These days my friends call me {V}."],
        questions: &["What is my nickname?", "What do my friends call me?"],
        third_fact: "Friends call {P} {V}.",
        third_question: "What do friends call {P}?",
    },
    Attr {
        facts: &[
            "My project is called {V}.",
            "I am building a project called {V}.",
        ],
        updates: &["We renamed my project to {V}."],
        questions: &["What is my project called?", "What am I building?"],
        third_fact: "{P} is building a project called {V}.",
        third_question: "What project is {P} building?",
    },
    Attr {
        facts: &["My horse is called {V}.", "I ride a horse named {V}."],
        updates: &["I sold my horse and bought one called {V}."],
        questions: &["What is my horse called?", "Which horse do I ride?"],
        third_fact: "{P} rides a horse named {V}.",
        third_question: "Which horse does {P} ride?",
    },
    Attr {
        facts: &["My wifi network is {V}.", "The name of my wifi is {V}."],
        updates: &["I renamed my wifi to {V}."],
        questions: &["What is my wifi network?", "What is my wifi called?"],
        third_fact: "The wifi of {P} is called {V}.",
        third_question: "What is the wifi of {P} called?",
    },
    Attr {
        facts: &["My favourite song is {V}.", "The song I like most is {V}."],
        updates: &["My favourite song is now {V}."],
        questions: &["What is my favourite song?", "Which song do I like most?"],
        third_fact: "The favourite song of {P} is {V}.",
        third_question: "What is the favourite song of {P}?",
    },
];

/// `--mix v2` (claude-468): the slot noun of each attribute, in `ATTRS` order, and its own extra
/// imperative recall requests. claude-466's data asked almost only `?` questions, and a turn ending
/// in `.` was followed by an acknowledgement 886 times and by an answer 96 times.
const SLOTS: &[(&str, &[&str])] = &[
    ("job", &["Tell me what I do for work.", "Remind me what I do for work."]),
    ("home", &["Remind me where I live.", "Tell me where I live.", "Say where I live."]),
    ("cat's name", &["Tell me what my cat is called."]),
    ("favourite food", &[]),
    ("locker code", &[]),
    ("boat's name", &["Tell me what my boat is named."]),
    ("hobby", &[]),
    ("team", &["Tell me which team I play for."]),
    ("password", &[]),
    ("hometown", &["Tell me where I was born."]),
    ("car", &["Tell me what car I drive."]),
    ("school", &["Tell me which school I went to."]),
    ("book", &["Tell me which book I am reading."]),
    ("street", &["Tell me which street I live on."]),
    ("office", &["Remind me where I work from.", "Tell me where my office is."]),
    ("nickname", &[]),
    ("project", &["Tell me what I am building."]),
    ("horse's name", &["Tell me which horse I ride."]),
    ("wifi network", &[]),
    ("favourite song", &[]),
];

/// Questions ending in `?` built from a slot noun.
const SLOT_QUESTIONS: &[&str] = &[
    "What is my {S}?",
    "What is my {S} now?",
    "Which {S} did I mention?",
    "What {S} did I tell you?",
];

/// Recall requests ending in `.` built from a slot noun.
const SLOT_REQUESTS: &[&str] = &[
    "Remind me what my {S} is.",
    "Tell me what my {S} is.",
    "Tell me my {S}.",
    "Give me my {S}.",
    "State my {S}.",
    "Remind me of my {S}.",
    "Say what my {S} is.",
];

/// `--mix v3` (claude-470): three slot nouns per attribute, in `ATTRS` order, the same count for
/// every slot. No per-slot extras: every slot gets the same frames and the same requests.
const SLOTS_V3: &[[&str; 3]] = &[
    ["job", "career", "profession"],
    ["home", "house", "dwelling"],
    ["cat's name", "cat", "pet's name"],
    ["favourite food", "favourite dish", "favourite meal"],
    ["locker code", "locker number", "locker combination"],
    ["boat's name", "boat", "boat name"],
    ["hobby", "pastime", "favourite hobby"],
    ["team", "club", "sports team"],
    ["password", "passcode", "secret word"],
    ["hometown", "birthplace", "home town"],
    ["car", "vehicle", "motor"],
    ["school", "old school", "college"],
    ["book", "novel", "book title"],
    ["street", "road", "street name"],
    ["office", "workplace", "office location"],
    ["nickname", "pet name", "alias"],
    ["project", "side project", "project name"],
    ["horse's name", "horse", "horse name"],
    ["wifi network", "wifi name", "network name"],
    ["favourite song", "favourite tune", "song"],
];

/// `--mix v3`: questions ending in `?` built from a slot noun.
const SLOT_QUESTIONS_V3: &[&str] = &[
    "What is my {S}?",
    "What is my {S} now?",
    "Which {S} did I mention?",
    "What {S} did I tell you?",
    "What did I say my {S} is?",
    "Do you remember my {S}?",
];

/// `--mix v3`: imperative recall requests, the owner's verbs (release 2026-12-01T23:00:36Z). Each
/// is used bare (`… .`), with `, please.` after it, and with `Please` before it.
const SLOT_REQUESTS_V3: &[&str] = &[
    "Name my {S}",
    "State my {S}",
    "Share my {S}",
    "Repeat my {S}",
    "Tell me my {S}",
    "Tell me what my {S} is",
    "Remind me of my {S}",
    "Remind me what my {S} is",
    "Give me my {S}",
];

/// claude-469's twelve spent blind wordings (committed in its `evidence/run2/wording.json`). v3
/// may not add any of their words that v1 and v2 did not already hold, except the owner's verbs.
const SPENT_469_WORDINGS: &[&str] = &[
    "What do I do for work now?",
    "Where am I living right now?",
    "Whereabouts do I live at present?",
    "Which job do I have at the moment?",
    "Name my current job, please.",
    "Say where my home is, please.",
    "Tell me my current trade.",
    "Tell me where I currently reside.",
    "What is my address now?",
    "What is my occupation now?",
    "What line of work am I in?",
    "Where am I staying at the moment?",
];

/// The owner named these words in the release; v3 may use them although the spent panel did.
const SPENT_EXEMPT: &[&str] = &["name", "state", "share", "repeat", "tell", "remind", "give", "please"];

/// The v3 requests as filled text: bare, `, please.` after, and `Please` before.
fn v3_requests(slot: &str) -> Vec<String> {
    let mut out = Vec::new();
    for r in SLOT_REQUESTS_V3 {
        let r = r.replace("{S}", slot);
        out.push(format!("{r}."));
        out.push(format!("{r}, please."));
        let mut c = r.chars();
        let first = c.next().map(|f| f.to_ascii_lowercase()).unwrap_or_default();
        out.push(format!("Please {first}{}.", c.as_str()));
    }
    out
}

/// The spent-panel refusal: the words of claude-469's wordings that `before` (every v1 and v2
/// table word) never held, the owner's verbs aside. Errs if `v3_text` uses one; else returns them.
fn v3_spent_check(before: &BTreeSet<String>, v3_text: &[&str]) -> Res<Vec<String>> {
    let spent: BTreeSet<String> = SPENT_469_WORDINGS
        .iter()
        .flat_map(|s| words_of(s))
        .filter(|w| !before.contains(w) && !SPENT_EXEMPT.contains(&w.as_str()))
        .collect();
    let hit: BTreeSet<String> = v3_text
        .iter()
        .flat_map(|s| words_of(s))
        .filter(|w| spent.contains(w))
        .collect();
    if !hit.is_empty() {
        return Err(format!("--mix v3: templates use spent-panel words: {hit:?}"));
    }
    Ok(spent.into_iter().collect())
}

/// Words with their case kept, for the token budget (a capital first letter encodes differently).
fn raw_words(s: &str) -> impl Iterator<Item = &str> + '_ {
    s.split(|c: char| !c.is_ascii_alphanumeric()).filter(|w| !w.is_empty())
}

/// Per attribute, the `--mix v2` question pool in three equal-weight groups: the attribute's own
/// questions, slot-noun questions ending in `?`, and recall requests ending in `.`. A filled
/// wording that equals a panel or held-out turn is dropped here and listed in the output.
struct MixV2 {
    groups: Vec<[Vec<String>; 3]>,
}

const KINDS_V1: &[&str] = &[
    "recall", "recall", "recall", "update", "update", "ack", "two", "third",
];

/// Half the acknowledgement dialogs of v1, and contrast pairs: one context, each slot asked.
const KINDS_V2: &[&str] = &[
    "recall", "contrast", "update", "two", "contrast", "third", "recall", "contrast", "update",
    "two", "recall", "contrast", "third", "recall", "contrast", "ack",
];

/// `--mix v3` (claude-470): v2's order with its one `ack` replaced by `recall`. No assistant turn
/// in v3 acknowledges anything.
const KINDS_V3: &[&str] = &[
    "recall", "contrast", "update", "two", "contrast", "third", "recall", "contrast", "update",
    "two", "recall", "contrast", "third", "recall", "contrast", "recall",
];

/// `--mix v2-noack` (claude-477): v2 unchanged (its slots, questions, requests and checks), with
/// only its one `ack` replaced by `recall` at the same position. No assistant turn acknowledges.
const KINDS_V2_NOACK: &[&str] = &[
    "recall", "contrast", "update", "two", "contrast", "third", "recall", "contrast", "update",
    "two", "recall", "contrast", "third", "recall", "contrast", "recall",
];

/// Assistant turns that are one of the acknowledgements (`ACKS`).
fn ack_turns(dialogs: &[Dialog]) -> usize {
    dialogs
        .iter()
        .flat_map(|d| d.turns.iter())
        .filter(|t| t.role == "assistant" && ACKS.contains(&t.content.as_str()))
        .count()
}

const SMALL_TALK: &[&str] = &[
    "It rained all morning here.",
    "I had a long day.",
    "I just made some tea.",
    "My neighbour is mowing the grass again.",
    "I am drinking a cup of tea.",
    "The train was late today.",
    "Thanks for listening.",
    "I just got back from a walk.",
];

const ACKS: &[&str] = &[
    "Noted.",
    "Got it.",
    "Okay, I will remember that.",
    "Thanks for telling me.",
    "Understood.",
];

const VERBS: &[&str] = &[
    "rests", "dozes", "sleeps", "glows", "shines", "drifts", "hums", "floats",
];
const PREPS: &[&str] = &[
    "behind", "past", "toward", "inside", "beyond", "amid", "atop", "against",
];

/// splitmix64, seeded.
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n as u64) as usize
    }
    fn pick<'a, T>(&mut self, xs: &'a [T]) -> &'a T {
        &xs[self.below(xs.len())]
    }
}

fn words_of(s: &str) -> impl Iterator<Item = String> + '_ {
    s.split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|w| !w.is_empty())
        .map(|w| w.to_ascii_lowercase())
}

fn is_function(w: &str) -> bool {
    FUNCTION_WORDS.contains(&w) || STOPWORDS.contains(&w)
}

/// Dictionary words, drawn without replacement.
struct Pool {
    words: Vec<String>,
    at: usize,
}
impl Pool {
    fn take(&mut self) -> Res<String> {
        let w = self
            .words
            .get(self.at)
            .ok_or("the dictionary pool ran out")?
            .clone();
        self.at += 1;
        Ok(w)
    }
    /// A value of 1 to 8 words: one word, two words, a short phrase, or a short clause.
    fn value(&mut self, rng: &mut Rng) -> Res<String> {
        Ok(match rng.below(20) {
            0..=7 => self.take()?,
            8..=12 => format!("{} {}", self.take()?, self.take()?),
            13..=16 => format!(
                "{} {} {} {}",
                self.take()?,
                self.take()?,
                rng.pick(PREPS),
                self.take()?
            ),
            _ => format!(
                "the {} {} {} {} the {}",
                self.take()?,
                self.take()?,
                rng.pick(VERBS),
                rng.pick(PREPS),
                self.take()?
            ),
        })
    }
}

fn user(s: impl Into<String>) -> Turn {
    Turn {
        role: "user".into(),
        content: s.into(),
    }
}
fn assistant(s: impl Into<String>) -> Turn {
    Turn {
        role: "assistant".into(),
        content: s.into(),
    }
}

fn fill(t: &str, kv: &[(&str, &str)]) -> String {
    let mut s = t.to_owned();
    for (k, v) in kv {
        s = s.replace(k, v);
    }
    s
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next()
        .map(|f| f.to_uppercase().collect::<String>() + c.as_str())
        .unwrap_or_default()
}

/// One passage, in two versions that differ only in the value.
fn passage_pair(rng: &mut Rng, pool: &mut Pool, idx: usize) -> Res<[Dialog; 2]> {
    let n = *rng.pick(NAMES);
    let m = loop {
        let m = *rng.pick(NAMES);
        if m != n {
            break m;
        }
    };
    let t = *rng.pick(THINGS);
    let h = *rng.pick(HOLDERS);
    let naming = rng.pick(NAMINGS);
    let detail = rng.pick(DETAILS);
    let intro = *rng.pick(INTROS);
    let q1 = *rng.pick(naming.questions);
    let split_question = rng.below(4) == 0;
    let detail_first = rng.below(3) == 0;
    let mut out = Vec::new();
    for version in ["orig", "edit"] {
        let v = pool.value(rng)?;
        let kv = [
            ("{N}", n),
            ("{M}", m),
            ("{T}", t),
            ("{H}", h),
            ("{V}", v.as_str()),
        ];
        let nm = fill(naming.clause, &kv);
        let dt = fill(detail.clause, &kv);
        let body = if detail_first {
            format!(
                "{} {}, and {}.",
                fill(intro, &kv),
                cap(&dt),
                lower_first(&nm)
            )
        } else {
            format!("{} {}, and {}.", fill(intro, &kv), nm, dt)
        };
        let q = fill(q1, &kv);
        let mut turns = if split_question {
            vec![user(body), user(q)]
        } else {
            vec![user(format!("{body} {q}"))]
        };
        turns.push(assistant(fill(naming.answer, &kv)));
        turns.push(user(fill(detail.question, &kv)));
        turns.push(assistant(fill(detail.answer, &kv)));
        out.push(Dialog {
            id: format!("passage-{idx:05}-{version}"),
            kind: "passage".into(),
            turns,
        });
    }
    let b = out.pop().ok_or("pair")?;
    let a = out.pop().ok_or("pair")?;
    Ok([a, b])
}

fn lower_first(s: &str) -> String {
    // Keep a leading name capitalized; lower only a leading article or pronoun.
    for w in [
        "The ",
        "There ",
        "It ",
        "In ",
        "After ",
        "A ",
        "According ",
        "Everyone ",
    ] {
        if let Some(rest) = s.strip_prefix(w) {
            return w.to_ascii_lowercase() + rest;
        }
    }
    s.to_owned()
}

/// A first-person question for attribute `a`: v1 draws from its own questions; v2 first draws
/// one of the three groups of [`MixV2`], then a wording inside it.
fn ask_first_person(rng: &mut Rng, a: usize, v2: Option<&MixV2>) -> String {
    match v2 {
        None => (*rng.pick(ATTRS[a].questions)).to_owned(),
        Some(m) => {
            let g = rng.below(3);
            let group = if m.groups[a][g].is_empty() { &m.groups[a][0] } else { &m.groups[a][g] };
            rng.pick(group).clone()
        }
    }
}

/// `--mix v2` (claude-468): two facts told in consecutive user turns, then two dialogs over that
/// same context, one asking each slot, each in a wording drawn independently.
fn contrast_pair(rng: &mut Rng, pool: &mut Pool, idx: usize, v2: &MixV2) -> Res<[Dialog; 2]> {
    let a0 = rng.below(ATTRS.len());
    let a1 = loop {
        let a = rng.below(ATTRS.len());
        if a != a0 {
            break a;
        }
    };
    let mut context = Vec::new();
    if rng.below(4) == 0 {
        context.push(user(*rng.pick(SMALL_TALK)));
    }
    let v0 = pool.value(rng)?;
    let v1 = pool.value(rng)?;
    context.push(user(fill(rng.pick(ATTRS[a0].facts), &[("{V}", &v0)])));
    context.push(user(fill(rng.pick(ATTRS[a1].facts), &[("{V}", &v1)])));
    let mut out = Vec::new();
    for (side, (a, v)) in [(a0, &v0), (a1, &v1)].into_iter().enumerate() {
        let mut turns = context.clone();
        turns.push(user(ask_first_person(rng, a, Some(v2))));
        turns.push(assistant(format!("{v}.")));
        out.push(Dialog {
            id: format!("contrast-{idx:05}-{side}"),
            kind: "contrast".into(),
            turns,
        });
    }
    let b = out.pop().ok_or("pair")?;
    let a = out.pop().ok_or("pair")?;
    Ok([a, b])
}

fn recall(rng: &mut Rng, pool: &mut Pool, idx: usize, kind: &str, v2: Option<&MixV2>) -> Res<Dialog> {
    let mut turns = Vec::new();
    let mut attrs: Vec<usize> = Vec::new();
    let want = match kind {
        "two" => 2,
        "recall" | "ack" => 1 + rng.below(3),
        _ => 1,
    };
    while attrs.len() < want {
        let a = rng.below(ATTRS.len());
        if !attrs.contains(&a) {
            attrs.push(a);
        }
    }
    let mut values = Vec::new();
    let person = *rng.pick(NAMES);
    for &a in &attrs {
        let v = pool.value(rng)?;
        let fact = if kind == "third" {
            fill(ATTRS[a].third_fact, &[("{P}", person), ("{V}", &v)])
        } else {
            fill(rng.pick(ATTRS[a].facts), &[("{V}", &v)])
        };
        if rng.below(4) == 0 {
            turns.push(user(*rng.pick(SMALL_TALK)));
            if kind == "ack" {
                turns.push(assistant(*rng.pick(ACKS)));
            }
        }
        turns.push(user(fact));
        if kind == "ack" {
            turns.push(assistant(*rng.pick(ACKS)));
        }
        values.push(v);
    }
    if kind == "update" {
        let a = attrs[0];
        if rng.below(3) == 0 {
            // A reassertion: the same value said again in another wording.
            turns.push(user(fill(rng.pick(ATTRS[a].facts), &[("{V}", &values[0])])));
        } else {
            let v2 = pool.value(rng)?;
            if rng.below(2) == 0 {
                turns.push(user(*rng.pick(SMALL_TALK)));
            }
            turns.push(user(fill(rng.pick(ATTRS[a].updates), &[("{V}", &v2)])));
            values[0] = v2;
        }
    }
    let ask = if kind == "two" {
        vec![0, 1]
    } else {
        vec![rng.below(attrs.len())]
    };
    for (k, &i) in ask.iter().enumerate() {
        let a = attrs[i];
        let q = if kind == "third" {
            fill(ATTRS[a].third_question, &[("{P}", person)])
        } else {
            ask_first_person(rng, a, v2)
        };
        if k == 0 && rng.below(5) == 0 && kind != "ack" {
            turns.push(user(*rng.pick(SMALL_TALK)));
        }
        turns.push(user(q));
        turns.push(assistant(format!("{}.", values[i])));
    }
    Ok(Dialog {
        id: format!("{kind}-{idx:05}"),
        kind: kind.into(),
        turns,
    })
}

/// `gate0f-data --dict W --tokenizer K --heldout-s D459 --heldout-mwp D461 --heldout-q D462
/// --m2-inputs I --m2-labels L --out O [--seed S] [--passages N] [--recall N]`.
pub fn cmd_gate0f_data(args: &[String]) -> Res<()> {
    let read = |k: &str| -> Res<(PathBuf, Vec<u8>)> {
        let p = PathBuf::from(flag_val(args, k)?);
        let b = fs::read(&p).map_err(|e| format!("read {}: {e}", p.display()))?;
        Ok((p, b))
    };
    let (_, dict) = read("--dict")?;
    let tok = load_tokenizer(&PathBuf::from(flag_val(args, "--tokenizer")?))?;
    let heldout: Vec<(String, Vec<u8>)> = ["--heldout-s", "--heldout-mwp", "--heldout-q"]
        .iter()
        .map(|k| read(k).map(|(_, b)| (k.to_string(), b)))
        .collect::<Res<_>>()?;
    let inputs = PathBuf::from(flag_val(args, "--m2-inputs")?);
    let labels = PathBuf::from(flag_val(args, "--m2-labels")?);
    let out = PathBuf::from(flag_val(args, "--out")?);
    if out.exists() {
        return Err(format!("refusing to overwrite {}", out.display()));
    }
    let seed: u64 = opt_flag(args, "--seed")
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_261_201_466);
    let n_passages: usize = opt_flag(args, "--passages")
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_200);
    let n_recall: usize = opt_flag(args, "--recall")
        .and_then(|s| s.parse().ok())
        .unwrap_or(3_600);
    // `noack` (claude-477) is v2 in every table and check; only the kind list differs.
    let (v2, v3, noack) = match opt_flag(args, "--mix").as_deref() {
        None | Some("v1") => (false, false, false),
        Some("v2") => (true, false, false),
        Some("v2-noack") => (true, false, true),
        Some("v3") => (false, true, false),
        Some(m) => return Err(format!("--mix {m}: expected v1, v2, v2-noack or v3")),
    };

    // Forbidden words and strings.
    let mut forbidden: BTreeSet<String> = BTreeSet::new();
    let mut forbidden_pairs: BTreeSet<(String, String)> = BTreeSet::new();
    let mut heldout_turns: BTreeSet<String> = BTreeSet::new();
    let mut heldout_questions: BTreeSet<String> = BTreeSet::new();
    let splits = [
        ("--heldout-s", "B"),
        ("--heldout-mwp", "M"),
        ("--heldout-mwp", "W"),
        ("--heldout-mwp", "P"),
        ("--heldout-q", "Q"),
    ];
    let mut heldout_rows = 0usize;
    for (flag, split) in splits {
        let bytes = &heldout.iter().find(|(k, _)| k == flag).ok_or("heldout")?.1;
        let v: Value = serde_json::from_slice(bytes).map_err(|e| format!("{flag}: {e}"))?;
        let split_rows: Vec<&Value> = v["rows"]
            .as_array()
            .ok_or("rows")?
            .iter()
            .filter(|r| r["split"] == split)
            .collect();
        // A split with no rows would make its checks pass on an empty set.
        if split_rows.is_empty() {
            return Err(format!("{flag}: split {split} has no rows"));
        }
        for r in split_rows {
            heldout_rows += 1;
            forbidden.extend(words_of(r["value"].as_str().ok_or("value")?));
            for k in ["user1", "fact", "q2", "partner"] {
                heldout_turns.insert(r[k].as_str().ok_or("row text")?.to_owned());
            }
            if split == "P" || split == "Q" {
                let u = r["user1"].as_str().ok_or("user1")?;
                let q1 = u
                    .rfind(". ")
                    .map(|i| &u[i + 2..])
                    .ok_or("user1 has no question")?;
                heldout_questions.insert(q1.to_owned());
                heldout_questions.insert(r["q2"].as_str().ok_or("q2")?.to_owned());
                heldout_questions.insert(r["partner"].as_str().ok_or("partner")?.to_owned());
            }
        }
    }
    let (cases, _) = load_cases(&inputs, &labels, &tok, crate::fresh256::M2_FRESH256_PINS)?;
    if cases.is_empty() {
        return Err("m2 panel has no cases".into());
    }
    let mut m2_turns: BTreeSet<String> = BTreeSet::new();
    let mut m2_frames: BTreeSet<(String, String)> = BTreeSet::new();
    for c in &cases {
        m2_turns.insert(c.query.clone());
        let literals: Vec<String> = c
            .answers
            .accepted
            .iter()
            .map(|a| a.trim_end_matches('.').to_owned())
            .collect();
        for lit in &literals {
            let ws: Vec<String> = words_of(lit).collect();
            for w in &ws {
                if !is_function(w) {
                    forbidden.insert(w.clone());
                }
            }
            for p in ws.windows(2) {
                if !(is_function(&p[0]) && is_function(&p[1])) {
                    forbidden_pairs.insert((p[0].clone(), p[1].clone()));
                }
            }
        }
        for t in &c.context {
            m2_turns.insert(t.clone());
            for lit in &literals {
                if let Some(i) = t.find(lit.as_str()) {
                    m2_frames.insert((t[..i].to_owned(), t[i + lit.len()..].to_owned()));
                }
            }
        }
    }
    // A context turn's other literal (the other attribute's value) is not in this case's labels;
    // frame every context turn by every literal of the panel.
    let all_literals: BTreeSet<String> = cases
        .iter()
        .flat_map(|c| {
            c.answers
                .accepted
                .iter()
                .map(|a| a.trim_end_matches('.').to_owned())
        })
        .collect();
    for c in &cases {
        for t in &c.context {
            for lit in &all_literals {
                if let Some(i) = t.find(lit.as_str()) {
                    m2_frames.insert((t[..i].to_owned(), t[i + lit.len()..].to_owned()));
                }
            }
        }
    }
    let framed: BTreeSet<&String> = m2_turns
        .iter()
        .filter(|t| {
            m2_frames
                .iter()
                .any(|(p, s)| t.starts_with(p.as_str()) && t.ends_with(s.as_str()))
        })
        .collect();
    let unframed_m2_context = cases
        .iter()
        .flat_map(|c| c.context.iter())
        .filter(|t| !framed.contains(t))
        .count();
    if unframed_m2_context != 0 {
        return Err(format!(
            "{unframed_m2_context} m2-fresh256 context turns have no literal frame"
        ));
    }

    // Words of the fixed wordings that are forbidden: the lists must be edited, never the check.
    let mut fixed: Vec<&str> = Vec::new();
    fixed.extend(
        NAMES
            .iter()
            .chain(THINGS)
            .chain(HOLDERS)
            .chain(INTROS)
            .chain(SMALL_TALK)
            .chain(ACKS)
            .chain(VERBS)
            .chain(PREPS),
    );
    for n in NAMINGS {
        fixed.push(n.clause);
        fixed.push(n.answer);
        fixed.extend(n.questions);
    }
    for d in DETAILS {
        fixed.extend([d.clause, d.question, d.answer]);
    }
    for a in ATTRS {
        fixed.extend(a.facts.iter().chain(a.updates).chain(a.questions));
        fixed.extend([a.third_fact, a.third_question]);
    }
    if v2 {
        if SLOTS.len() != ATTRS.len() {
            return Err("SLOTS and ATTRS differ in length".into());
        }
        fixed.extend(SLOT_QUESTIONS.iter().chain(SLOT_REQUESTS));
        for (slot, extra) in SLOTS {
            fixed.push(slot);
            fixed.extend(extra.iter());
        }
    }
    let mut v3_spent_refused: Vec<String> = Vec::new();
    let mut v3_word_tokens_max = 0usize;
    if v3 {
        if SLOTS_V3.len() != ATTRS.len() {
            return Err("SLOTS_V3 and ATTRS differ in length".into());
        }
        let v3_text: Vec<&str> = SLOTS_V3
            .iter()
            .flat_map(|n| n.iter().copied())
            .chain(SLOT_QUESTIONS_V3.iter().copied())
            .chain(SLOT_REQUESTS_V3.iter().copied())
            .chain(["Please"])
            .collect();
        // Spent-panel words: claude-469's wordings' words that no v1 or v2 table held, the
        // owner's verbs aside. Refused fail-closed (release: "without targeting the spent panel").
        let mut before: BTreeSet<String> = fixed.iter().flat_map(|s| words_of(s)).collect();
        before.extend(
            SLOT_QUESTIONS
                .iter()
                .chain(SLOT_REQUESTS)
                .chain(SLOTS.iter().map(|(s, _)| s))
                .chain(SLOTS.iter().flat_map(|(_, e)| e.iter()))
                .flat_map(|s| words_of(s)),
        );
        v3_spent_refused = v3_spent_check(&before, &v3_text)?;
        // The token budget, a stand-in for "drawn from `f0`'s vocabulary": a word v1 and v2 never
        // used may take no more tokens than the heaviest word they did use (case kept).
        let enc = |w: &str| tok.encode(&format!(" {w}")).len();
        let old: BTreeSet<&str> = fixed
            .iter()
            .copied()
            .chain(SLOT_QUESTIONS.iter().copied())
            .chain(SLOT_REQUESTS.iter().copied())
            .chain(SLOTS.iter().map(|(s, _)| *s))
            .chain(SLOTS.iter().flat_map(|(_, e)| e.iter().copied()))
            .flat_map(raw_words)
            .collect();
        v3_word_tokens_max = old.iter().map(|w| enc(w)).max().ok_or("no v1/v2 words")?;
        let heavy: BTreeSet<String> = v3_text
            .iter()
            .flat_map(|s| raw_words(s))
            .filter(|w| !old.contains(w) && enc(w) > v3_word_tokens_max)
            .map(str::to_owned)
            .collect();
        if !heavy.is_empty() {
            return Err(format!(
                "--mix v3: new words over {v3_word_tokens_max} tokens: {heavy:?}"
            ));
        }
        fixed.extend(v3_text);
    }
    let conflicts: BTreeSet<String> = fixed
        .iter()
        .flat_map(|s| words_of(s))
        .filter(|w| forbidden.contains(w))
        .collect();
    if !conflicts.is_empty() {
        return Err(format!("fixed wordings use forbidden words: {conflicts:?}"));
    }

    // The value pool: plain lowercase dictionary words, none forbidden, none a function word.
    let text = std::str::from_utf8(&dict).map_err(|_| "dictionary is not UTF-8")?;
    let mut words: Vec<String> = text
        .lines()
        .map(str::trim)
        .filter(|w| (4..=10).contains(&w.len()) && w.bytes().all(|b| b.is_ascii_lowercase()))
        .filter(|w| !forbidden.contains(*w) && !is_function(w))
        .filter(|w| {
            !HELDOUT_THINGS.contains(w) && !HELDOUT_THINGS.contains(&w.trim_end_matches('s'))
        })
        .map(str::to_owned)
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect();
    let mut rng = Rng(seed);
    for i in (1..words.len()).rev() {
        let j = rng.below(i + 1);
        words.swap(i, j);
    }
    let pool_size = words.len();
    let mut pool = Pool { words, at: 0 };

    // `--mix v2`: the question pool per attribute, each filled wording checked against the panel
    // turns and the held-out questions (lowercased, as the fail-closed checks below compare).
    let mut v2_dropped: Vec<String> = Vec::new();
    let blocked = |q: &str| {
        let l = q.to_lowercase();
        m2_turns.iter().any(|t| t.to_lowercase() == l)
            || heldout_questions.iter().any(|h| l.contains(&h.to_lowercase()))
    };
    let mix_v2 = if v3 {
        // v3: the attribute's own questions, then every noun through every frame, then every
        // noun through every request form. Each group is drawn with equal weight.
        let mut groups = Vec::new();
        for (a, nouns) in ATTRS.iter().zip(SLOTS_V3) {
            let own: Vec<String> = a.questions.iter().map(|q| (*q).to_owned()).collect();
            let qs: Vec<String> = nouns
                .iter()
                .flat_map(|s| SLOT_QUESTIONS_V3.iter().map(move |t| t.replace("{S}", s)))
                .collect();
            let rs: Vec<String> = nouns.iter().flat_map(|s| v3_requests(s)).collect();
            let mut keep = |v: Vec<String>| -> Vec<String> {
                let (bad, good): (Vec<String>, Vec<String>) = v.into_iter().partition(|q| blocked(q));
                v2_dropped.extend(bad);
                good
            };
            groups.push([keep(own), keep(qs), keep(rs)]);
        }
        if groups.iter().any(|g| g.iter().any(Vec::is_empty)) {
            return Err("--mix v3: a question group is empty after the panel filter".into());
        }
        Some(MixV2 { groups })
    } else if v2 {
        let mut groups = Vec::new();
        for (a, (slot, extra)) in ATTRS.iter().zip(SLOTS) {
            let own: Vec<String> = a.questions.iter().map(|q| (*q).to_owned()).collect();
            let qs: Vec<String> = SLOT_QUESTIONS.iter().map(|t| t.replace("{S}", slot)).collect();
            let rs: Vec<String> = SLOT_REQUESTS
                .iter()
                .map(|t| t.replace("{S}", slot))
                .chain(extra.iter().map(|q| (*q).to_owned()))
                .collect();
            let mut keep = |v: Vec<String>| -> Vec<String> {
                let (bad, good): (Vec<String>, Vec<String>) = v.into_iter().partition(|q| blocked(q));
                v2_dropped.extend(bad);
                good
            };
            groups.push([keep(own), keep(qs), keep(rs)]);
        }
        if groups.iter().any(|g| g.iter().any(Vec::is_empty)) {
            return Err("--mix v2: a question group is empty after the panel filter".into());
        }
        Some(MixV2 { groups })
    } else {
        None
    };

    let mut dialogs = Vec::new();
    for i in 0..n_passages {
        dialogs.extend(passage_pair(&mut rng, &mut pool, i)?);
    }
    let kinds = if v3 {
        KINDS_V3
    } else if noack {
        KINDS_V2_NOACK
    } else if v2 {
        KINDS_V2
    } else {
        KINDS_V1
    };
    for i in 0..n_recall {
        let kind = kinds[i % kinds.len()];
        match (&mix_v2, kind) {
            (Some(m), "contrast") => dialogs.extend(contrast_pair(&mut rng, &mut pool, i, m)?),
            _ => dialogs.push(recall(&mut rng, &mut pool, i, kind, mix_v2.as_ref())?),
        }
    }

    // Fail closed. The string checks compare lowercased text (FIT A finding 2), and a fact frame
    // matches anywhere inside a turn, not only at its start.
    let lc = |s: &String| s.to_lowercase();
    let heldout_turns: BTreeSet<String> = heldout_turns.iter().map(lc).collect();
    let m2_turns: BTreeSet<String> = m2_turns.iter().map(lc).collect();
    let heldout_questions: BTreeSet<String> = heldout_questions.iter().map(lc).collect();
    let m2_frames_lc: Vec<(String, String)> = m2_frames
        .iter()
        .map(|(p, s)| (p.to_lowercase(), s.to_lowercase()))
        .collect();
    if heldout_questions.is_empty() || m2_frames_lc.is_empty() || m2_turns.is_empty() {
        return Err("a disjointness set is empty".into());
    }
    let mut violations: Vec<String> = Vec::new();
    for d in &dialogs {
        for t in &d.turns {
            let content = t.content.to_lowercase();
            let ws: Vec<String> = words_of(&t.content).collect();
            if let Some(w) = ws.iter().find(|w| forbidden.contains(*w)) {
                violations.push(format!("{}: forbidden word `{w}` in `{}`", d.id, t.content));
            }
            if let Some(p) = ws
                .windows(2)
                .find(|p| forbidden_pairs.contains(&(p[0].clone(), p[1].clone())))
            {
                violations.push(format!("{}: forbidden pair `{} {}`", d.id, p[0], p[1]));
            }
            if heldout_turns.contains(&content) || m2_turns.contains(&content) {
                violations.push(format!(
                    "{}: turn equals a held-out or panel turn: `{}`",
                    d.id, t.content
                ));
            }
            if let Some(q) = heldout_questions
                .iter()
                .find(|q| content.contains(q.as_str()))
            {
                violations.push(format!("{}: holds held-out question or reply `{q}`", d.id));
            }
            if t.role == "user"
                && m2_frames_lc.iter().any(|(p, s)| {
                    !p.is_empty()
                        && content.find(p.as_str()).is_some_and(|i| {
                            content.len() > i + p.len() + s.len() && content.ends_with(s.as_str())
                        })
                })
            {
                violations.push(format!(
                    "{}: fits an m2-fresh256 fact frame: `{}`",
                    d.id, t.content
                ));
            }
            if ws.iter().any(|w| {
                HELDOUT_THINGS.contains(&w.as_str())
                    || HELDOUT_THINGS.contains(&w.trim_end_matches('s'))
            }) {
                violations.push(format!(
                    "{}: uses a held-out passage thing: `{}`",
                    d.id, t.content
                ));
            }
        }
    }
    if !violations.is_empty() {
        for v in violations.iter().take(20) {
            eprintln!("[gate0f-data] {v}");
        }
        return Err(format!("{} disjointness violations", violations.len()));
    }
    let docs = dialogs
        .iter()
        .map(|d| crate::gate0::encode_dialog_training(&tok, d).map(|(t, _)| t.len()))
        .collect::<Res<Vec<_>>>()?;
    let mut by_kind: BTreeMap<String, usize> = BTreeMap::new();
    for d in &dialogs {
        *by_kind.entry(d.kind.clone()).or_default() += 1;
    }
    let value_words_used = pool.at;
    let mut doc = json!({
        "unit": "claude-466", "what": "gate0f-data", "seed": seed,
        "dict_sha256": sha256_hex(&dict),
        "heldout_sha256": heldout.iter().map(|(k, b)| (k.clone(), sha256_hex(b))).collect::<BTreeMap<_, _>>(),
        "m2_inputs_sha256": sha256_hex(&fs::read(&inputs).map_err(|e| e.to_string())?),
        "m2_labels_sha256": sha256_hex(&fs::read(&labels).map_err(|e| e.to_string())?),
        "heldout_rows": heldout_rows, "m2_cases": cases.len(),
        "forbidden_words": forbidden.len(), "forbidden_pairs": forbidden_pairs.len(),
        "m2_frames": m2_frames.len(), "dictionary_pool": pool_size, "value_words_used": value_words_used,
        "dialogs_by_kind": by_kind, "dialogs_total": dialogs.len(),
        "tokens_max": docs.iter().max(), "tokens_total": docs.iter().sum::<usize>(),
        "dialogs": dialogs,
    });
    if v2 {
        // v1 output stays byte-identical to claude-466; v2 names its unit, mix and dropped wordings.
        doc["unit"] = json!("claude-468");
        doc["mix"] = json!("v2");
        doc["v2_dropped_wordings"] = json!(v2_dropped);
    }
    if noack {
        let acks = ack_turns(&dialogs);
        if acks != 0 {
            return Err(format!("--mix v2-noack: {acks} acknowledgement turns"));
        }
        doc["unit"] = json!("claude-477");
        doc["mix"] = json!("v2-noack");
        doc["v2_noack_ack_turns"] = json!(acks);
    }
    if v3 {
        let acks = ack_turns(&dialogs);
        if acks != 0 {
            return Err(format!("--mix v3: {acks} acknowledgement turns"));
        }
        doc["unit"] = json!("claude-470");
        doc["mix"] = json!("v3");
        doc["v3_dropped_wordings"] = json!(v2_dropped);
        doc["v3_spent_words_refused"] = json!(v3_spent_refused);
        doc["v3_word_tokens_max"] = json!(v3_word_tokens_max);
        doc["v3_ack_turns"] = json!(acks);
    }
    fs::write(
        &out,
        serde_json::to_vec_pretty(&doc).map_err(|e| e.to_string())?,
    )
    .map_err(|e| e.to_string())?;
    println!(
        "[gate0f-data] dialogs={} by_kind={} tokens_max={:?} forbidden_words={} m2_frames={} value_words_used={value_words_used}/{pool_size} out={}",
        doc["dialogs_total"], doc["dialogs_by_kind"], docs.iter().max(), forbidden.len(), m2_frames.len(), out.display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn v2_slots_match_attributes_and_kinds_are_balanced() {
        assert_eq!(SLOTS.len(), ATTRS.len());
        let count = |k: &str| KINDS_V2.iter().filter(|x| **x == k).count();
        assert_eq!(count("ack"), 1);
        assert!(count("contrast") >= count("recall"));
        assert!(SLOT_REQUESTS.iter().all(|r| r.ends_with('.')));
        assert!(SLOT_QUESTIONS.iter().all(|q| q.ends_with('?')));
    }

    #[test]
    fn v2_noack_is_v2_with_each_ack_turned_into_recall() {
        // Position by position: v2's kind, except `ack` becomes `recall`; nothing else moves.
        let want: Vec<&str> = KINDS_V2
            .iter()
            .map(|k| if *k == "ack" { "recall" } else { *k })
            .collect();
        assert_eq!(KINDS_V2_NOACK, want.as_slice());
        assert!(!KINDS_V2_NOACK.contains(&"ack"));
    }

    #[test]
    fn ack_turns_counts_only_assistant_acknowledgements() {
        let d = Dialog {
            id: "t".into(),
            kind: "ack".into(),
            turns: vec![user("Noted."), assistant("Noted."), assistant("basalt loggia.")],
        };
        assert_eq!(ack_turns(&[d]), 1);
    }

    #[test]
    fn v3_has_no_ack_and_every_slot_gets_the_same_wordings() {
        assert!(!KINDS_V3.contains(&"ack"));
        assert_eq!(KINDS_V3.len(), KINDS_V2.len());
        assert_eq!(SLOTS_V3.len(), ATTRS.len());
        // The same number of noun questions and requests for every slot.
        for nouns in SLOTS_V3 {
            let qs = nouns.len() * SLOT_QUESTIONS_V3.len();
            let rs: usize = nouns.iter().map(|s| v3_requests(s).len()).sum();
            assert_eq!(qs, 3 * SLOT_QUESTIONS_V3.len());
            assert_eq!(rs, 3 * 3 * SLOT_REQUESTS_V3.len());
        }
        // The owner's seven verbs, each bare, with `, please.` and with `Please` before.
        let r = v3_requests("job");
        for verb in ["Name", "State", "Share", "Repeat", "Tell me", "Remind me", "Give me"] {
            let lower = verb.to_ascii_lowercase();
            assert!(r.iter().any(|q| q.starts_with(verb) && !q.contains("please")), "{verb}");
            assert!(r.iter().any(|q| q.starts_with(verb) && q.ends_with(", please.")), "{verb}");
            assert!(r.iter().any(|q| q.starts_with(&format!("Please {lower}"))), "{verb}");
        }
        assert!(r.iter().all(|q| q.ends_with('.')));
        assert!(SLOT_QUESTIONS_V3.iter().all(|q| q.ends_with('?')));
    }

    #[test]
    fn v3_refuses_spent_words_that_v1_and_v2_did_not_hold() {
        // The words the release named stay usable; the spent panel's own new nouns do not appear.
        let v3: BTreeSet<String> = SLOTS_V3
            .iter()
            .flat_map(|n| n.iter())
            .chain(SLOT_QUESTIONS_V3)
            .chain(SLOT_REQUESTS_V3)
            .flat_map(|s| words_of(s))
            .collect();
        for w in ["occupation", "trade", "whereabouts", "address", "reside", "staying", "living", "current", "currently", "moment", "present"] {
            assert!(!v3.contains(w), "{w}");
        }
        assert!(SPENT_EXEMPT.contains(&"please"));
    }

    #[test]
    fn v3_spent_check_refuses_an_injected_spent_word_and_passes_exempt_ones() {
        let before: BTreeSet<String> = ["what", "is", "my", "job", "tell", "me"]
            .iter()
            .map(|w| (*w).to_owned())
            .collect();
        // A spent word no older table held is refused.
        let err = v3_spent_check(&before, &["What is my {S}?", "What is my occupation?"]).unwrap_err();
        assert!(err.contains("occupation"), "{err}");
        // The owner's verbs pass although the spent panel used them; the refused set is returned.
        let refused = v3_spent_check(&before, &["Name my {S}, please.", "Tell me my {S}."]).unwrap();
        assert!(refused.contains(&"occupation".to_owned()));
        assert!(!refused.contains(&"name".to_owned()) && !refused.contains(&"please".to_owned()));
    }
}
