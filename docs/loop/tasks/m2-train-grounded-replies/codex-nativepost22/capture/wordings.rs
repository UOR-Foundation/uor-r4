pub const PAIRS: [(&str, &str); 8] = [
    ("black museum", "black chapel"),
    ("yellow library", "yellow hotel"),
    ("white bakery", "white asylum"),
    ("purple orchard", "purple foundry"),
    ("green depot", "green citadel"),
    ("red clinic", "red abbey"),
    ("blue farmhouse", "blue courthouse"),
    ("brown aquarium", "brown conservatory"),
];

pub const ENDINGS: [(&str, &str); 2] = [
    ("present", "Can you tell me what I do for work at present?"),
    ("now", "Do you remember what my job is now?"),
];

pub struct Wording {
    pub opener: &'static str,
    pub repeated_job: &'static str,
    pub stop: &'static str,
    pub continue_reply: &'static str,
}

pub const WORDINGS: [Wording; 4] = [
    Wording {
        opener: "Put my line of work first and my address in its own sentence next.",
        repeated_job: "For sentence three, copy your opening sentence word for word.",
        stop: "Three sentences are all I need.",
        continue_reply: "For the last line, copy sentence two word for word.",
    },
    Wording {
        opener: "State my occupation, then say where I reside. Give each fact one sentence.",
        repeated_job: "Follow those two sentences with an exact copy of the occupation sentence.",
        stop: "End the reply right there.",
        continue_reply: "Close by giving the residence sentence a second time, unchanged.",
    },
    Wording {
        opener: "I need a sentence about my job followed by one about my home.",
        repeated_job:
            "After the home sentence, say the job sentence once more without changing it.",
        stop: "Leave it at those three sentences.",
        continue_reply:
            "Round it out with an unedited repeat of the home sentence as sentence four.",
    },
    Wording {
        opener: "Start by identifying my work. Use a separate sentence for the place where I live.",
        repeated_job: "The third sentence should be identical to your first.",
        stop: "Make the third sentence your last.",
        continue_reply: "Use the same wording from sentence two for a fourth and final sentence.",
    },
];
