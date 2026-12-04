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

/// `--mix v4` (claude-481): one first-person attribute. Three nouns for it, pairwise without a
/// shared word, go through the shared frames below; two fact sentences, one update, two questions
/// and one request say it without a noun. Every attribute has the same counts.
struct AttrV4 {
    nouns: [&'static str; 3],
    facts: [&'static str; 2],
    update: &'static str,
    questions: [&'static str; 2],
    request: &'static str,
}

/// `--mix v4`: the 48 attributes. The first 20 are `ATTRS`'s, in its order; the other 28 are
/// ordinary everyday ones. No noun or wording is special to any attribute.
const ATTRS_V4: &[AttrV4] = &[
    AttrV4 {
        nouns: ["job", "career", "profession"],
        facts: ["I work as {V}.", "For work I do {V}."],
        update: "These days I work as {V} instead.",
        questions: ["What do I do for work?", "How do I make money?"],
        request: "Say what I do for work",
    },
    AttrV4 {
        nouns: ["home", "house", "dwelling"],
        facts: ["I live in {V}.", "I settled in {V}."],
        update: "I moved and now live in {V}.",
        questions: ["Where do I live?", "Where did I settle?"],
        request: "Say where I live",
    },
    AttrV4 {
        nouns: ["cat", "kitten", "pet"],
        facts: ["My cat answers to {V}.", "Our kitten is called {V}."],
        update: "We renamed the kitten {V}.",
        questions: ["What does my pet answer to?", "What is the cat called?"],
        request: "Say what my pet answers to",
    },
    AttrV4 {
        nouns: ["favourite food", "best dish", "preferred meal"],
        facts: ["The food I like best is {V}.", "I love eating {V}."],
        update: "These days I love eating {V} most.",
        questions: ["Which dish do I enjoy most?", "What do I love eating?"],
        request: "Say which dish I enjoy most",
    },
    AttrV4 {
        nouns: ["locker code", "combination", "padlock number"],
        facts: ["The code for my locker is {V}.", "My padlock opens with {V}."],
        update: "They reset my locker code to {V}.",
        questions: ["What opens my padlock?", "Which combination opens my locker?"],
        request: "Say what opens my padlock",
    },
    AttrV4 {
        nouns: ["boat", "yacht", "vessel"],
        facts: ["I named my boat {V}.", "My yacht is called {V}."],
        update: "I repainted the boat and named it {V}.",
        questions: ["What is my vessel called?", "What did I name the boat?"],
        request: "Say what my vessel is called",
    },
    AttrV4 {
        nouns: ["hobby", "pastime", "leisure activity"],
        facts: ["In my spare time I enjoy {V}.", "For fun I do {V}."],
        update: "My hobby has changed to {V}.",
        questions: ["What do I enjoy in my spare time?", "What do I do for fun?"],
        request: "Say what I do for fun",
    },
    AttrV4 {
        nouns: ["team", "club", "squad"],
        facts: ["I play for {V}.", "Every week I turn out with {V}."],
        update: "I switched teams and now play for {V}.",
        questions: ["Who do I play for?", "Which side do I turn out with?"],
        request: "Say who I play for",
    },
    AttrV4 {
        nouns: ["password", "passcode", "secret word"],
        facts: ["I unlock my account with {V}.", "I sign in using {V}."],
        update: "I changed my password to {V}.",
        questions: ["What do I unlock my account with?", "What do I sign in using?"],
        request: "Say what I unlock my account with",
    },
    AttrV4 {
        nouns: ["hometown", "birthplace", "native town"],
        facts: ["I was born in {V}.", "I grew up in {V}."],
        update: "Sorry, I misspoke: I was born in {V}.",
        questions: ["Where was I born?", "Where did I grow up?"],
        request: "Say where I was born",
    },
    AttrV4 {
        nouns: ["car", "vehicle", "motor"],
        facts: ["I drive a {V}.", "I get about in a {V}."],
        update: "I sold the old car and now drive a {V}.",
        questions: ["What do I drive?", "What do I get about in?"],
        request: "Say what I drive",
    },
    AttrV4 {
        nouns: ["school", "college", "alma mater"],
        facts: ["I went to school at {V}.", "I studied at {V}."],
        update: "Actually, I studied at {V}.",
        questions: ["Where did I study?", "Where did I go to school?"],
        request: "Say where I studied",
    },
    AttrV4 {
        nouns: ["book", "novel", "bedtime reading"],
        facts: ["I am reading {V} right now.", "Each evening I read a bit of {V}."],
        update: "I finished that one and started {V}.",
        questions: ["What am I reading?", "Which story am I in the middle of?"],
        request: "Say what I am reading",
    },
    AttrV4 {
        nouns: ["street", "road", "avenue"],
        facts: ["I live on {V}.", "Our building sits on {V}."],
        update: "We moved, and now we live on {V}.",
        questions: ["Which road do I live on?", "What does our building sit on?"],
        request: "Say which road I live on",
    },
    AttrV4 {
        nouns: ["office", "workplace", "headquarters"],
        facts: ["I work from an office in {V}.", "My desk is in {V}."],
        update: "My office moved to {V}.",
        questions: ["Where is my desk?", "Where do I work from?"],
        request: "Say where my desk is",
    },
    AttrV4 {
        nouns: ["nickname", "alias", "moniker"],
        facts: ["Friends call me {V}.", "Everyone knows me as {V}."],
        update: "These days my friends call me {V}.",
        questions: ["What do friends call me?", "What does everyone know me as?"],
        request: "Say what friends call me",
    },
    AttrV4 {
        nouns: ["project", "venture", "undertaking"],
        facts: ["I am building {V}.", "I spend evenings making {V}."],
        update: "We renamed my project to {V}.",
        questions: ["What am I building?", "What do I spend evenings making?"],
        request: "Say what I am building",
    },
    AttrV4 {
        nouns: ["horse", "pony", "mare"],
        facts: ["I ride a horse named {V}.", "My pony answers to {V}."],
        update: "I sold my horse and bought one called {V}.",
        questions: ["Which horse do I ride?", "What does my mare answer to?"],
        request: "Say which horse I ride",
    },
    AttrV4 {
        nouns: ["wifi network", "router", "hotspot"],
        facts: ["My wifi is called {V}.", "I connect to {V} online."],
        update: "I renamed my wifi to {V}.",
        questions: ["What do I connect to?", "What is the wifi called?"],
        request: "Say what I connect to",
    },
    AttrV4 {
        nouns: ["favourite song", "best tune", "top track"],
        facts: ["The song I like most is {V}.", "I keep playing {V}."],
        update: "My favourite song is now {V}.",
        questions: ["Which tune do I like most?", "What do I keep playing?"],
        request: "Say what I keep playing",
    },
    AttrV4 {
        nouns: ["phone", "mobile", "handset"],
        facts: ["I text from a {V}.", "I make calls on a {V}."],
        update: "I upgraded to a {V}.",
        questions: ["What do I text from?", "What do I make calls on?"],
        request: "Say what I text from",
    },
    AttrV4 {
        nouns: ["terrier", "puppy", "hound"],
        facts: ["My terrier answers to {V}.", "Our puppy is called {V}."],
        update: "We renamed the puppy {V}.",
        questions: ["What does my hound answer to?", "What is our puppy called?"],
        request: "Say what my terrier answers to",
    },
    AttrV4 {
        nouns: ["favourite colour", "best shade", "preferred hue"],
        facts: ["The colour I like best is {V}.", "I always pick {V}."],
        update: "My favourite colour is now {V}.",
        questions: ["Which shade do I like best?", "What do I always pick?"],
        request: "Say which shade I like best",
    },
    AttrV4 {
        nouns: ["sport", "game", "exercise"],
        facts: ["I play {V} on weekends.", "I train for {V}."],
        update: "I took up {V} instead.",
        questions: ["What do I play on weekends?", "What do I train for?"],
        request: "Say what I train for",
    },
    AttrV4 {
        nouns: ["favourite drink", "usual beverage", "regular order"],
        facts: ["I usually drink {V}.", "My glass is always full of {V}."],
        update: "I switched to drinking {V}.",
        questions: ["What do I usually drink?", "What fills my glass?"],
        request: "Say what I usually drink",
    },
    AttrV4 {
        nouns: ["bank", "lender", "building society"],
        facts: ["I keep my savings with {V}.", "My account is at {V}."],
        update: "I moved my savings to {V}.",
        questions: ["Where do I keep my savings?", "Where is my account?"],
        request: "Say where I keep my savings",
    },
    AttrV4 {
        nouns: ["doctor", "physician", "medic"],
        facts: ["I see {V} for checkups.", "My health is in the hands of {V}."],
        update: "I switched to seeing {V}.",
        questions: ["Who do I see for checkups?", "Who looks after my health?"],
        request: "Say who I see for checkups",
    },
    AttrV4 {
        nouns: ["gym", "fitness centre", "training hall"],
        facts: ["I exercise at {V}.", "I lift weights at {V}."],
        update: "I joined {V} instead.",
        questions: ["Where do I exercise?", "Where do I lift weights?"],
        request: "Say where I exercise",
    },
    AttrV4 {
        nouns: ["coffee stop", "espresso bar", "breakfast spot"],
        facts: ["I get coffee at {V}.", "Most mornings I stop by {V}."],
        update: "I now get coffee at {V}.",
        questions: ["Where do I get coffee?", "Where do I stop by most mornings?"],
        request: "Say where I get coffee",
    },
    AttrV4 {
        nouns: ["favourite restaurant", "usual diner", "eatery"],
        facts: ["We eat out at {V}.", "For dinner we go to {V}."],
        update: "We now eat out at {V}.",
        questions: ["Where do we eat out?", "Where do we go for dinner?"],
        request: "Say where we eat out",
    },
    AttrV4 {
        nouns: ["neighbour", "person next door", "household opposite"],
        facts: ["Next door lives {V}.", "The family opposite is {V}."],
        update: "New people moved in next door: {V}.",
        questions: ["Who lives next door?", "Who is opposite us?"],
        request: "Say who lives next door",
    },
    AttrV4 {
        nouns: ["favourite flower", "best bloom", "balcony plant"],
        facts: ["I grow {V} on the balcony.", "My window boxes are full of {V}."],
        update: "This year I grow {V} instead.",
        questions: ["What do I grow on the balcony?", "What fills my window boxes?"],
        request: "Say what I grow on the balcony",
    },
    AttrV4 {
        nouns: ["second language", "foreign tongue", "evening class"],
        facts: ["I am learning {V}.", "Twice a week I study {V}."],
        update: "I dropped that and started learning {V}.",
        questions: ["What am I learning?", "What do I study twice a week?"],
        request: "Say what I am learning",
    },
    AttrV4 {
        nouns: ["favourite film", "best movie", "top picture"],
        facts: ["The film I like most is {V}.", "I keep rewatching {V}."],
        update: "My favourite film is now {V}.",
        questions: ["Which movie do I like most?", "What do I keep rewatching?"],
        request: "Say what I keep rewatching",
    },
    AttrV4 {
        nouns: ["bike", "bicycle", "cycle"],
        facts: ["I ride a {V} through town.", "I commute on a {V}."],
        update: "I swapped bikes and now ride a {V}.",
        questions: ["What do I ride through town?", "What do I commute on?"],
        request: "Say what I commute on",
    },
    AttrV4 {
        nouns: ["next holiday", "trip abroad", "summer getaway"],
        facts: ["This summer I am going to {V}.", "I booked a trip to {V}."],
        update: "We changed plans and are going to {V}.",
        questions: ["Where am I going this summer?", "Where did I book a trip to?"],
        request: "Say where I am going this summer",
    },
    AttrV4 {
        nouns: ["partner", "spouse", "other half"],
        facts: ["I am married to {V}.", "I share my life with {V}."],
        update: "I am now with {V}.",
        questions: ["Who am I married to?", "Who do I share my life with?"],
        request: "Say who I am married to",
    },
    AttrV4 {
        nouns: ["best friend", "closest pal", "oldest mate"],
        facts: ["I have known {V} since childhood.", "My closest companion is {V}."],
        update: "These days I am closest to {V}.",
        questions: ["Who have I known since childhood?", "Who is my closest companion?"],
        request: "Say who I have known since childhood",
    },
    AttrV4 {
        nouns: ["boss", "manager", "supervisor"],
        facts: ["I report to {V}.", "At my firm I answer to {V}."],
        update: "I now report to {V}.",
        questions: ["Who do I report to?", "Who do I answer to at my firm?"],
        request: "Say who I report to",
    },
    AttrV4 {
        nouns: ["perfume", "scent", "fragrance"],
        facts: ["I wear {V} every day.", "I always smell of {V}."],
        update: "I switched to wearing {V}.",
        questions: ["What do I wear every day?", "What do I always smell of?"],
        request: "Say what I always smell of",
    },
    AttrV4 {
        nouns: ["newspaper", "daily paper", "morning read"],
        facts: ["I read {V} with breakfast.", "Every morning I buy {V}."],
        update: "I cancelled that and now take {V}.",
        questions: ["What do I read with breakfast?", "What do I buy every morning?"],
        request: "Say what I buy every morning",
    },
    AttrV4 {
        nouns: ["favourite show", "best series", "top programme"],
        facts: ["I am hooked on {V}.", "Every evening I watch {V}."],
        update: "I finished it and started watching {V}.",
        questions: ["What am I hooked on?", "What do I watch every evening?"],
        request: "Say what I watch every evening",
    },
    AttrV4 {
        nouns: ["grocer", "supermarket", "corner store"],
        facts: ["I buy groceries at {V}.", "My weekly shopping happens at {V}."],
        update: "I now shop at {V}.",
        questions: ["Where do I buy groceries?", "Where does my weekly shopping happen?"],
        request: "Say where I buy groceries",
    },
    AttrV4 {
        nouns: ["hairdresser", "barber", "stylist"],
        facts: ["{V} styles me.", "I book my trims with {V}."],
        update: "I switched and now {V} styles me.",
        questions: ["Who styles me?", "Who do I book my trims with?"],
        request: "Say who styles me",
    },
    AttrV4 {
        nouns: ["laptop", "computer", "machine"],
        facts: ["I type on a {V}.", "I code on a {V}."],
        update: "I replaced my laptop with a {V}.",
        questions: ["What do I type on?", "What do I code on?"],
        request: "Say what I type on",
    },
    AttrV4 {
        nouns: ["favourite snack", "best treat", "usual nibble"],
        facts: ["Between meals I eat {V}.", "My bag always has {V}."],
        update: "Now I snack on {V}.",
        questions: ["What do I eat between meals?", "What is always in my bag?"],
        request: "Say what I eat between meals",
    },
    AttrV4 {
        nouns: ["charity", "good cause", "donation target"],
        facts: ["I give money to {V}.", "I volunteer for {V}."],
        update: "I now support {V}.",
        questions: ["Who do I give money to?", "Who do I volunteer for?"],
        request: "Say who I volunteer for",
    },
    AttrV4 {
        nouns: ["favourite musician", "best group", "top singer"],
        facts: ["I listen to {V} all the time.", "My playlist is full of {V}."],
        update: "These days I listen to {V}.",
        questions: ["Who do I listen to all the time?", "What fills my playlist?"],
        request: "Say who I listen to all the time",
    },
];

/// `--mix v4`: fact, update, question and request frames shared by every noun of every attribute.
const FACT_FRAMES_V4: &[&str] = &[
    "My {N} is {V}.",
    "{V} is my {N}.",
    "For the record, my {N} is {V}.",
    "Just so you know, my {N} is {V}.",
];
const UPDATE_FRAMES_V4: &[&str] = &["Update: my {N} is now {V}.", "Correction, my {N} is {V} now."];
const QUESTION_FRAMES_V4: &[&str] = &[
    "What is my {N}?",
    "Which {N} do I have?",
    "What did I say my {N} is?",
    "Do you remember my {N}?",
];
/// Each is used bare (`… .`), with `, please.` after it, and with `Please` before it.
const REQUEST_FRAMES_V4: &[&str] = &[
    "Tell me my {N}",
    "Give me my {N}",
    "Name my {N}",
    "State my {N}",
    "Remind me of my {N}",
    "Share my {N}",
    "Repeat my {N}",
    "Say what my {N} is",
];

/// `--mix v4`: per 10 slots, 4 `contrast` (2 dialogs each), 4 `recall`, 1 `update`, 1 `two`.
const KINDS_V4: &[&str] = &[
    "contrast", "recall", "contrast", "recall", "update", "contrast", "recall", "two", "contrast",
    "recall",
];

/// The 48 question wordings of the four spent blind panels (claude-469, 473, 476, 478), as their
/// committed `wording.json` files list them. On Wick the sealed panels must hold exactly these.
const SPENT_WORDINGS_V4: &[&str] = &[
    "Can you recall where I reside?",
    "Give my current address.",
    "How do I earn my wages?",
    "Name my current job, please.",
    "Name my employment.",
    "Name my present occupation.",
    "Name where I reside.",
    "Recall my line of work.",
    "Recall what I work as.",
    "Recall where I stay.",
    "Remind me of my job now.",
    "Remind me where I live now.",
    "Remind me where home is.",
    "Say where my home is, please.",
    "So where am I living currently?",
    "State my line of work.",
    "Tell me my current trade.",
    "Tell me my occupation.",
    "Tell me my present occupation.",
    "Tell me where I currently reside.",
    "What address do I have?",
    "What do I do for a living?",
    "What do I do for work lately?",
    "What do I do for work now?",
    "What is my address now?",
    "What is my occupation now?",
    "What is my trade?",
    "What job do I hold today?",
    "What line of work am I in?",
    "What work do I do now?",
    "What work do I do right now?",
    "Where am I living at present?",
    "Where am I living lately?",
    "Where am I living nowadays?",
    "Where am I living right now?",
    "Where am I staying at the moment?",
    "Where do I dwell?",
    "Where do I reside now?",
    "Where do I sleep at night?",
    "Where do I work nowadays?",
    "Where is my home lately?",
    "Where is my home now?",
    "Whereabouts do I live at present?",
    "Which job do I have at the moment?",
    "Which job do I hold currently?",
    "Which place do I call home?",
    "Which place is home for me now?",
    "Which trade am I in now?",
];

/// The four sealed panels `--spent-panels` must list, in this order.
const SPENT_PANEL_NAMES_V4: &[&str] = &[
    "claude-469-sealed",
    "claude-473-sealed",
    "claude-476-sealed",
    "claude-478-sealed",
];

/// `--mix v4`'s word key: lowercased, then one suffix strip (`ing`, `ed`, `er`, `es` or `s`, at
/// least three letters left), then a final `e` (at least three left). "work", "works", "worker"
/// and "worked" share a key; so do "live", "lives", "lived" and "living".
fn stem_v4(w: &str) -> String {
    let mut s = w.to_ascii_lowercase();
    for suf in ["ing", "ed", "er", "es", "s"] {
        if s.len() >= suf.len() + 3 && s.ends_with(suf) {
            s.truncate(s.len() - suf.len());
            break;
        }
    }
    if s.len() >= 4 && s.ends_with('e') {
        s.pop();
    }
    s
}

/// The content-word keys of a text: every word outside `FUNCTION_WORDS`, through [`stem_v4`].
fn keys_v4(text: &str) -> BTreeSet<String> {
    words_of(text)
        .filter(|w| !FUNCTION_WORDS.contains(&w.as_str()))
        .map(|w| stem_v4(&w))
        .collect()
}

/// `Tell me my job` → `Tell me my job.`, `Tell me my job, please.`, `Please tell me my job.`
fn please_forms(core: &str) -> [String; 3] {
    let mut c = core.chars();
    let first = c.next().map(|f| f.to_ascii_lowercase()).unwrap_or_default();
    [
        format!("{core}."),
        format!("{core}, please."),
        format!("Please {first}{}.", c.as_str()),
    ]
}

/// Every fact and update template of attribute `a` (with `{V}` left in).
fn v4_fact_templates(a: &AttrV4) -> Vec<String> {
    let mut out: Vec<String> = FACT_FRAMES_V4
        .iter()
        .chain(UPDATE_FRAMES_V4)
        .flat_map(|f| a.nouns.iter().map(move |n| f.replace("{N}", n)))
        .collect();
    out.extend(a.facts.iter().map(|f| (*f).to_owned()));
    out.push(a.update.to_owned());
    out
}

/// One attribute's asks in four groups: noun questions, wording questions, noun requests and
/// wording requests (each request in its three `please` forms).
#[derive(Clone)]
struct AsksV4 {
    groups: [Vec<String>; 4],
}

fn v4_asks(a: &AttrV4) -> AsksV4 {
    let q_noun: Vec<String> = QUESTION_FRAMES_V4
        .iter()
        .flat_map(|f| a.nouns.iter().map(move |n| f.replace("{N}", n)))
        .collect();
    let q_verb: Vec<String> = a.questions.iter().map(|q| (*q).to_owned()).collect();
    let r_noun: Vec<String> = REQUEST_FRAMES_V4
        .iter()
        .flat_map(|f| a.nouns.iter().map(move |n| f.replace("{N}", n)))
        .flat_map(|r| please_forms(&r))
        .collect();
    let r_verb: Vec<String> = please_forms(a.request).to_vec();
    AsksV4 {
        groups: [q_noun, q_verb, r_noun, r_verb],
    }
}

/// Every fixed v4 wording (nouns, frames, facts, asks), for the word checks.
fn v4_text() -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for a in ATTRS_V4 {
        out.extend(a.nouns.iter().map(|n| (*n).to_owned()));
        out.extend(v4_fact_templates(a));
        out.extend(v4_asks(a).groups.into_iter().flatten());
    }
    out.extend(
        FACT_FRAMES_V4
            .iter()
            .chain(UPDATE_FRAMES_V4)
            .chain(QUESTION_FRAMES_V4)
            .chain(REQUEST_FRAMES_V4)
            .map(|s| s.replace("{N}", "").replace("{V}", "")),
    );
    out.push("Please".to_owned());
    out
}

/// Every fixed wording of v1, v2 and v3: what the earlier mixes already trained on.
fn prior_table_text() -> Vec<&'static str> {
    let mut t: Vec<&'static str> = Vec::new();
    t.extend(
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
        t.push(n.clause);
        t.push(n.answer);
        t.extend(n.questions);
    }
    for d in DETAILS {
        t.extend([d.clause, d.question, d.answer]);
    }
    for a in ATTRS {
        t.extend(a.facts.iter().chain(a.updates).chain(a.questions));
        t.extend([a.third_fact, a.third_question]);
    }
    t.extend(SLOT_QUESTIONS.iter().chain(SLOT_REQUESTS));
    for (slot, extra) in SLOTS {
        t.push(slot);
        t.extend(extra.iter());
    }
    t.extend(SLOTS_V3.iter().flat_map(|n| n.iter().copied()));
    t.extend(SLOT_QUESTIONS_V3.iter().chain(SLOT_REQUESTS_V3));
    t
}

/// The spent refusal for v4: the keys of the 48 spent wordings that no v1, v2 or v3 wording held,
/// the owner's request verbs aside. Errs if `text` uses one; else returns them.
fn v4_spent_check(prior: &[&str], text: &[String]) -> Res<Vec<String>> {
    let before: BTreeSet<String> = prior.iter().flat_map(|s| keys_v4(s)).collect();
    let exempt: BTreeSet<String> = SPENT_EXEMPT.iter().map(|w| stem_v4(w)).collect();
    let spent: BTreeSet<String> = SPENT_WORDINGS_V4
        .iter()
        .flat_map(|s| keys_v4(s))
        .filter(|k| !before.contains(k) && !exempt.contains(k))
        .collect();
    let hit: BTreeSet<String> = text
        .iter()
        .flat_map(|s| keys_v4(s))
        .filter(|k| spent.contains(k))
        .collect();
    if !hit.is_empty() {
        return Err(format!("--mix v4: wordings use spent-panel words: {hit:?}"));
    }
    Ok(spent.into_iter().collect())
}

/// Does `hay` hold `needle` as consecutive words?
fn holds_words(hay: &[String], needle: &[String]) -> bool {
    !needle.is_empty() && hay.windows(needle.len()).any(|w| w == needle)
}

/// The v4 gate, from the dialogs alone. For every assistant turn: the turn before it is the
/// user's question; the target fact turns are the earlier user turns holding the answer's words;
/// there must be one, and no target may share a content-word key with the question.
fn v4_overlap_violations(dialogs: &[Dialog]) -> Vec<String> {
    let mut out = Vec::new();
    for d in dialogs {
        let mut answers = 0usize;
        for j in 1..d.turns.len() {
            let (q, a) = (&d.turns[j - 1], &d.turns[j]);
            if a.role != "assistant" {
                continue;
            }
            answers += 1;
            if q.role != "user" {
                out.push(format!("{}: answer {j} follows no user turn", d.id));
                continue;
            }
            let value: Vec<String> = words_of(a.content.trim_end_matches('.')).collect();
            let targets: Vec<&Turn> = d.turns[..j - 1]
                .iter()
                .filter(|t| t.role == "user" && holds_words(&words_of(&t.content).collect::<Vec<_>>(), &value))
                .collect();
            if targets.is_empty() {
                out.push(format!("{}: answer {j} has no fact turn", d.id));
                continue;
            }
            let qk = keys_v4(&q.content);
            for t in targets {
                let shared: Vec<String> = keys_v4(&t.content).intersection(&qk).cloned().collect();
                if !shared.is_empty() {
                    out.push(format!("{}: answer {j}: question and fact share {shared:?}", d.id));
                }
            }
        }
        if answers == 0 {
            out.push(format!("{}: no answer turn", d.id));
        }
    }
    out
}

/// A fact (or, with `update`, an update) template for attribute `a`: half the time a noun frame
/// with one of the three nouns, half the time one of the attribute's own sentences.
fn v4_fact(rng: &mut Rng, a: usize, update: bool) -> String {
    let at = &ATTRS_V4[a];
    if rng.below(2) == 0 {
        let frames = if update { UPDATE_FRAMES_V4 } else { FACT_FRAMES_V4 };
        rng.pick(frames).replace("{N}", rng.pick(&at.nouns))
    } else if update {
        at.update.to_owned()
    } else {
        (*rng.pick(&at.facts)).to_owned()
    }
}

/// An ask with no content-word key of `target`: a question or a request (equal weight), from the
/// noun or the wording group (equal weight), falling back to the other group of the same form.
fn v4_ask(rng: &mut Rng, asks: &AsksV4, target: &str) -> Res<String> {
    let tk = keys_v4(target);
    let ok = |v: &Vec<String>| -> Vec<String> {
        v.iter().filter(|q| keys_v4(q).is_disjoint(&tk)).cloned().collect()
    };
    let form = 2 * rng.below(2);
    let fam = rng.below(2);
    let mut c = ok(&asks.groups[form + fam]);
    if c.is_empty() {
        c = ok(&asks.groups[form + 1 - fam]);
    }
    if c.is_empty() {
        return Err(format!("--mix v4: no ask is disjoint from `{target}`"));
    }
    Ok(rng.pick(&c).clone())
}

/// `--mix v4`: two facts told in consecutive user turns, then two dialogs over that context, one
/// asking each slot with an ask that shares no content word with that slot's fact.
fn contrast_pair_v4(rng: &mut Rng, pool: &mut Pool, idx: usize, asks: &[AsksV4]) -> Res<[Dialog; 2]> {
    let a0 = rng.below(ATTRS_V4.len());
    let a1 = loop {
        let a = rng.below(ATTRS_V4.len());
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
    let f0 = fill(&v4_fact(rng, a0, false), &[("{V}", &v0)]);
    let f1 = fill(&v4_fact(rng, a1, false), &[("{V}", &v1)]);
    context.push(user(f0.clone()));
    context.push(user(f1.clone()));
    let mut out = Vec::new();
    for (side, (a, v, f)) in [(a0, &v0, &f0), (a1, &v1, &f1)].into_iter().enumerate() {
        let mut turns = context.clone();
        turns.push(user(v4_ask(rng, &asks[a], f)?));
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

/// `--mix v4`: `recall` (one to three facts, one asked), `update` (a fact, then a new value for
/// it; the update is the target) or `two` (two facts, both asked).
fn recall_v4(rng: &mut Rng, pool: &mut Pool, idx: usize, kind: &str, asks: &[AsksV4]) -> Res<Dialog> {
    let want = match kind {
        "two" => 2,
        "recall" => 1 + rng.below(3),
        _ => 1,
    };
    let mut attrs: Vec<usize> = Vec::new();
    while attrs.len() < want {
        let a = rng.below(ATTRS_V4.len());
        if !attrs.contains(&a) {
            attrs.push(a);
        }
    }
    let mut turns = Vec::new();
    let mut values = Vec::new();
    let mut facts = Vec::new();
    for &a in &attrs {
        let v = pool.value(rng)?;
        if rng.below(4) == 0 {
            turns.push(user(*rng.pick(SMALL_TALK)));
        }
        let f = fill(&v4_fact(rng, a, false), &[("{V}", &v)]);
        turns.push(user(f.clone()));
        facts.push(f);
        values.push(v);
    }
    if kind == "update" {
        let v = pool.value(rng)?;
        if rng.below(2) == 0 {
            turns.push(user(*rng.pick(SMALL_TALK)));
        }
        let f = fill(&v4_fact(rng, attrs[0], true), &[("{V}", &v)]);
        turns.push(user(f.clone()));
        facts[0] = f;
        values[0] = v;
    }
    let ask = if kind == "two" { vec![0, 1] } else { vec![rng.below(attrs.len())] };
    for (k, &i) in ask.iter().enumerate() {
        let q = v4_ask(rng, &asks[attrs[i]], &facts[i])?;
        if k == 0 && rng.below(5) == 0 {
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

/// The four sealed spent panels, read on their pins: their queries, their turns (context and
/// query) and their accepted literals. The literals never leave this process.
struct SpentPanels {
    queries: BTreeSet<String>,
    turns: BTreeSet<String>,
    literals: BTreeSet<String>,
    pins: Vec<(String, String, String)>,
}

fn load_spent_panels(path: &PathBuf, tok: &uor_r4_tokenizer::ByteBpeTokenizer) -> Res<SpentPanels> {
    let v: Value = serde_json::from_slice(
        &fs::read(path).map_err(|e| format!("read {}: {e}", path.display()))?,
    )
    .map_err(|e| format!("{}: {e}", path.display()))?;
    let arr = v.as_array().ok_or("--spent-panels: expected an array")?;
    let names: Vec<&str> = arr.iter().filter_map(|p| p["name"].as_str()).collect();
    if names != SPENT_PANEL_NAMES_V4 {
        return Err(format!("--spent-panels: names {names:?}, expected {SPENT_PANEL_NAMES_V4:?}"));
    }
    let mut sp = SpentPanels {
        queries: BTreeSet::new(),
        turns: BTreeSet::new(),
        literals: BTreeSet::new(),
        pins: Vec::new(),
    };
    for p in arr {
        let s = |k: &str| -> Res<String> {
            Ok(p[k].as_str().ok_or_else(|| format!("--spent-panels: {k}"))?.to_owned())
        };
        let (pi, pl) = (s("pin_inputs")?, s("pin_labels")?);
        let (cases, _) = load_cases(&PathBuf::from(s("inputs")?), &PathBuf::from(s("labels")?), tok, (&pi, &pl))?;
        for c in &cases {
            sp.queries.insert(c.query.clone());
            sp.turns.insert(c.query.clone());
            sp.turns.extend(c.context.iter().cloned());
            sp.literals.extend(c.answers.accepted.iter().map(|a| a.trim_end_matches('.').to_owned()));
        }
        sp.pins.push((s("name")?, pi, pl));
    }
    let want: BTreeSet<String> = SPENT_WORDINGS_V4.iter().map(|s| (*s).to_owned()).collect();
    if sp.queries != want {
        let extra: Vec<&String> = sp.queries.difference(&want).collect();
        let missing: Vec<&String> = want.difference(&sp.queries).collect();
        return Err(format!("--spent-panels: queries differ from the 48 spent wordings (extra {extra:?}, missing {missing:?})"));
    }
    Ok(sp)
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
    // `noack` (claude-477) is v2 in every table and check; only the kind list differs.
    let (v2, v3, noack, v4) = match opt_flag(args, "--mix").as_deref() {
        None | Some("v1") => (false, false, false, false),
        Some("v2") => (true, false, false, false),
        Some("v2-noack") => (true, false, true, false),
        Some("v3") => (false, true, false, false),
        Some("v4") => (false, false, false, true),
        Some(m) => return Err(format!("--mix {m}: expected v1, v2, v2-noack, v3 or v4")),
    };
    // v4 has no passages: a passage question names its thing, so it cannot meet v4's rule.
    let n_passages: usize = opt_flag(args, "--passages")
        .and_then(|s| s.parse().ok())
        .unwrap_or(if v4 { 0 } else { 1_200 });
    if v4 && n_passages != 0 {
        return Err("--mix v4 has no passages".into());
    }
    let n_recall: usize = opt_flag(args, "--recall")
        .and_then(|s| s.parse().ok())
        .unwrap_or(if v4 { 5_000 } else { 3_600 });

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
    // v4: the four sealed spent panels. Their literals' words and word pairs are forbidden, as
    // m2-fresh256's are; their turns are refused below.
    let spent = if v4 {
        let sp = load_spent_panels(&PathBuf::from(flag_val(args, "--spent-panels")?), &tok)?;
        for lit in &sp.literals {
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
        Some(sp)
    } else {
        None
    };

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
    // v4: its own wordings replace the older tables (it uses none of them but `SMALL_TALK`).
    let v4_owned: Vec<String> = if v4 { v4_text() } else { Vec::new() };
    let mut v4_spent_refused: Vec<String> = Vec::new();
    let mut v4_word_tokens_max = 0usize;
    if v4 {
        let prior = prior_table_text();
        v4_spent_refused = v4_spent_check(&prior, &v4_owned)?;
        // The token budget: a word no earlier table used takes no more tokens than the heaviest
        // word they did use (case kept).
        let enc = |w: &str| tok.encode(&format!(" {w}")).len();
        let old: BTreeSet<&str> = prior.iter().flat_map(|s| raw_words(s)).collect();
        v4_word_tokens_max = old.iter().map(|w| enc(w)).max().ok_or("no earlier words")?;
        let heavy: BTreeSet<String> = v4_owned
            .iter()
            .flat_map(|s| raw_words(s))
            .filter(|w| !old.contains(w) && enc(w) > v4_word_tokens_max)
            .map(str::to_owned)
            .collect();
        if !heavy.is_empty() {
            return Err(format!("--mix v4: new words over {v4_word_tokens_max} tokens: {heavy:?}"));
        }
        fixed = v4_owned
            .iter()
            .map(String::as_str)
            .chain(SMALL_TALK.iter().copied())
            .collect();
    }
    let conflicts: BTreeSet<String> = fixed
        .iter()
        .flat_map(|s| words_of(s))
        .filter(|w| forbidden.contains(w))
        .collect();
    if !conflicts.is_empty() {
        return Err(format!("fixed wordings use forbidden words: {conflicts:?}"));
    }

    let v4_value_keys: BTreeSet<String> = if v4 {
        v4_owned
            .iter()
            .map(String::as_str)
            .chain(SMALL_TALK.iter().copied())
            .chain(SPENT_WORDINGS_V4.iter().copied())
            .flat_map(keys_v4)
            .collect()
    } else {
        BTreeSet::new()
    };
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
        // v4: no value word shares a key with a v4 wording, small talk or a spent wording, so
        // the gate can check whole fact turns and the spent words stay unseen.
        .filter(|w| !v4 || !v4_value_keys.contains(&stem_v4(w)))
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
    let spent_turns_lc: BTreeSet<String> = spent
        .as_ref()
        .map(|sp| sp.turns.iter().map(|t| t.to_lowercase()).collect())
        .unwrap_or_default();
    let spent_wordings_lc: Vec<String> = if v4 {
        SPENT_WORDINGS_V4.iter().map(|s| s.to_lowercase()).collect()
    } else {
        Vec::new()
    };
    let blocked = |q: &str| {
        let l = q.to_lowercase();
        m2_turns.iter().any(|t| t.to_lowercase() == l)
            || heldout_questions.iter().any(|h| l.contains(&h.to_lowercase()))
            || spent_turns_lc.contains(&l)
            || spent_wordings_lc.iter().any(|s| l.contains(s.as_str()))
    };
    // v4: each attribute's asks, each filled wording checked as v2's are.
    let mut v4_dropped: Vec<String> = Vec::new();
    let asks_v4: Vec<AsksV4> = if v4 {
        let mut out = Vec::new();
        for a in ATTRS_V4 {
            let mut asks = v4_asks(a);
            for g in asks.groups.iter_mut() {
                let (bad, good): (Vec<String>, Vec<String>) = g.drain(..).partition(|q| blocked(q));
                v4_dropped.extend(bad);
                *g = good;
            }
            out.push(asks);
        }
        out
    } else {
        Vec::new()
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
    let kinds = if v4 {
        KINDS_V4
    } else if v3 {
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
        if v4 {
            match kind {
                "contrast" => dialogs.extend(contrast_pair_v4(&mut rng, &mut pool, i, &asks_v4)?),
                _ => dialogs.push(recall_v4(&mut rng, &mut pool, i, kind, &asks_v4)?),
            }
            continue;
        }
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
            if spent_turns_lc.contains(&content) {
                violations.push(format!("{}: turn equals a spent-panel turn", d.id));
            }
            if spent_wordings_lc.iter().any(|s| content.contains(s.as_str())) {
                violations.push(format!("{}: holds a spent wording: `{}`", d.id, t.content));
            }
            if v4 {
                if let Some(k) = keys_v4(&t.content)
                    .into_iter()
                    .find(|k| v4_spent_refused.contains(k))
                {
                    violations.push(format!("{}: uses spent-panel word `{k}`", d.id));
                }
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
    if v4 {
        let acks = ack_turns(&dialogs);
        if acks != 0 {
            return Err(format!("--mix v4: {acks} acknowledgement turns"));
        }
        // The core invariant, checked from the dialogs alone.
        let overlap = v4_overlap_violations(&dialogs);
        if !overlap.is_empty() {
            for v in overlap.iter().take(20) {
                eprintln!("[gate0f-data] {v}");
            }
            return Err(format!("--mix v4: {} content-word overlap violations", overlap.len()));
        }
        let contrast = by_kind.get("contrast").copied().unwrap_or(0);
        let share_permille = 1000 * contrast / dialogs.len().max(1);
        if share_permille < 400 {
            return Err(format!("--mix v4: contrast share {share_permille}‰ is under 400‰"));
        }
        if by_kind.contains_key("passage") || by_kind.contains_key("third") {
            return Err("--mix v4: a passage or third-person dialog".into());
        }
        let sp = spent.as_ref().ok_or("--mix v4: spent panels")?;
        doc["unit"] = json!("claude-481");
        doc["mix"] = json!("v4");
        doc["v4_attributes"] = json!(ATTRS_V4.len());
        doc["v4_ack_turns"] = json!(acks);
        doc["v4_overlap_violations"] = json!(overlap.len());
        doc["v4_contrast_permille"] = json!(share_permille);
        doc["v4_dropped_wordings"] = json!(v4_dropped);
        doc["v4_spent_keys_refused"] = json!(v4_spent_refused);
        doc["v4_word_tokens_max"] = json!(v4_word_tokens_max);
        doc["v4_spent_panels"] = json!(sp
            .pins
            .iter()
            .map(|(n, i, l)| json!({"name": n, "inputs_sha256": i, "labels_sha256": l}))
            .collect::<Vec<_>>());
        doc["v4_spent_queries"] = json!(sp.queries.len());
        doc["v4_spent_turns"] = json!(sp.turns.len());
        doc["v4_spent_literals"] = json!(sp.literals.len());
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

    #[test]
    fn v4_tables_are_uniform_and_every_fact_has_a_disjoint_question_and_request() {
        assert!((45..=50).contains(&ATTRS_V4.len()), "{}", ATTRS_V4.len());
        let mut nouns_seen = BTreeSet::new();
        let mut missing = Vec::new();
        for (i, a) in ATTRS_V4.iter().enumerate() {
            // Three nouns, no two sharing a key, none used by another attribute.
            for (x, n) in a.nouns.iter().enumerate() {
                assert!(nouns_seen.insert(*n), "noun `{n}` used twice");
                for m in &a.nouns[x + 1..] {
                    assert!(keys_v4(n).is_disjoint(&keys_v4(m)), "{n} / {m}");
                }
            }
            let asks = v4_asks(a);
            for f in v4_fact_templates(a) {
                let fk = keys_v4(&f.replace("{V}", ""));
                let q = asks.groups[..2].iter().flatten().any(|q| keys_v4(q).is_disjoint(&fk));
                let r = asks.groups[2..].iter().flatten().any(|q| keys_v4(q).is_disjoint(&fk));
                if !(q && r) {
                    missing.push(format!("attr {i}: `{f}` question {q} request {r}"));
                }
            }
            assert!(a.facts.iter().chain([&a.update]).all(|f| f.contains("{V}")));
            assert!(a.questions.iter().all(|q| q.ends_with('?')));
            assert!(!a.request.ends_with('.'));
        }
        assert!(missing.is_empty(), "{missing:#?}");
        // No v4 wording names a held-out passage thing (the dialog check refuses them).
        for s in v4_text() {
            for w in words_of(&s) {
                assert!(!HELDOUT_THINGS.contains(&w.as_str()) && !HELDOUT_THINGS.contains(&w.trim_end_matches('s')), "{s}");
            }
        }
        // Every request in its three forms; every question frame ends in `?`.
        assert_eq!(
            please_forms("Tell me my job"),
            ["Tell me my job.".to_owned(), "Tell me my job, please.".into(), "Please tell me my job.".into()]
        );
        assert!(QUESTION_FRAMES_V4.iter().all(|q| q.ends_with('?')));
    }

    #[test]
    fn v4_stems_join_word_forms() {
        for (a, b) in [("work", "works"), ("work", "worker"), ("live", "living"), ("live", "lives"), ("call", "called"), ("name", "named"), ("home", "homes")] {
            assert_eq!(stem_v4(a), stem_v4(b), "{a} {b}");
        }
        assert_ne!(stem_v4("job"), stem_v4("work"));
        // Function words are not content words; everything else is.
        assert_eq!(keys_v4("What is my job?"), ["job", "what"].iter().map(|s| (*s).to_owned()).collect());
    }

    #[test]
    fn v4_gate_refuses_a_shared_content_word_and_a_missing_fact() {
        let d = |q: &str| Dialog {
            id: "t".into(),
            kind: "recall".into(),
            turns: vec![
                user("My job is basalt loggia."),
                user("My hobby is quince."),
                user(q),
                assistant("basalt loggia."),
            ],
        };
        // The question shares `job` with the target fact: refused.
        let v = v4_overlap_violations(&[d("What is my job?")]);
        assert_eq!(v.len(), 1, "{v:?}");
        assert!(v[0].contains("job"), "{v:?}");
        // A word form counts too ("jobs").
        assert_eq!(v4_overlap_violations(&[d("Which jobs did I mention?")]).len(), 1);
        // No shared content word with the target: passes, though it shares `hobby`-free words
        // with nothing; sharing with the other fact is allowed.
        assert!(v4_overlap_violations(&[d("What do I do for work?")]).is_empty());
        assert!(v4_overlap_violations(&[d("What is my hobby career?")]).is_empty());
        // An answer no earlier user turn holds is refused.
        let mut lost = d("What do I do for work?");
        lost.turns[3] = assistant("cobalt.");
        assert_eq!(v4_overlap_violations(&[lost]).len(), 1);
    }

    #[test]
    fn v4_refuses_spent_words_and_kinds_hold_the_contrast_share() {
        let prior = prior_table_text();
        let refused = v4_spent_check(&prior, &v4_text()).expect("v4 tables use no spent word");
        for w in ["occupation", "trade", "reside", "address", "whereabouts", "employment", "earn", "current", "currently", "present", "nowadays", "moment", "hold", "place"] {
            assert!(refused.contains(&stem_v4(w)), "{w} not refused");
        }
        // No v4 wording holds a word of the owner's unseen synonyms, refused or not ("line" was
        // in v1 as "lined", so the value pool also drops every spent key).
        let v4k: BTreeSet<String> = v4_text().iter().flat_map(|s| keys_v4(s)).collect();
        for w in ["occupation", "trade", "line", "employment", "wages", "reside", "address"] {
            assert!(!v4k.contains(&stem_v4(w)), "{w}");
        }
        // An injected spent word is refused.
        let err = v4_spent_check(&prior, &["What is my occupation?".to_owned()]).unwrap_err();
        assert!(err.contains("occupation"), "{err}");
        // The owner's verbs stay usable.
        assert!(!refused.contains(&stem_v4("tell")) && !refused.contains(&stem_v4("please")));
        // 4 of every 10 slots are contrast pairs (2 dialogs each): 8 of 14 dialogs.
        let c = KINDS_V4.iter().filter(|k| **k == "contrast").count();
        assert_eq!((c, KINDS_V4.len()), (4, 10));
        assert!(!KINDS_V4.contains(&"ack") && !KINDS_V4.contains(&"third"));
        assert_eq!(SPENT_WORDINGS_V4.len(), 48);
    }
}
