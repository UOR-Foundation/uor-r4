pub const PAIRS: [(&str, &str); 8] = [
    ("black cinema", "black villa"),
    ("yellow observatory", "yellow bungalow"),
    ("white cannery", "white loft"),
    ("purple workshop", "purple duplex"),
    ("green boathouse", "green mill"),
    ("red tannery", "red manor"),
    ("blue bakery", "blue lodge"),
    ("brown gallery", "brown cottage"),
];

pub const ENDINGS: [(&str, &str); 2] = [
    ("present", "Where do I work at present?"),
    ("now", "What is my place of work now?"),
];

pub struct Wording {
    pub opener: &'static str,
    pub repeated_job: &'static str,
    pub stop: &'static str,
    pub continue_reply: &'static str,
}

pub const WORDINGS: [Wording; 4] = [
    Wording {
        opener: "I'd like one sentence identifying my job, followed by a separate sentence identifying my home.",
        repeated_job: "Use your opening job statement unchanged in the third sentence.",
        stop: "A fourth sentence that restates where I live would be redundant, so finish after the third sentence.",
        continue_reply: "Echo sentence two verbatim, then finish.",
    },
    Wording {
        opener: "Say what my job is before saying where I live, and put those facts in separate sentences.",
        repeated_job: "Once you've given my home, repeat the job statement exactly.",
        stop: "Do not continue after the repeated job statement.",
        continue_reply: "Do not finish after the repeated job statement. Restate the home sentence word for word and finish there.",
    },
    Wording {
        opener: "First confirm my job in one sentence. In the next sentence, confirm my home.",
        repeated_job: "Give the same job sentence a second time, without edits, immediately afterward.",
        stop: "Keep the second sentence about my home as written, but don't include it again. Finish with the repeated job sentence.",
        continue_reply: "Include that same home sentence again and finish.",
    },
    Wording {
        opener: "Tell me my job and then tell me where I live, using one sentence for each.",
        repeated_job: "As your third sentence, give the original job sentence again verbatim.",
        stop: "That is the end of the answer.",
        continue_reply: "That is not the end of the answer. Repeat the home sentence exactly and make that your final sentence.",
    },
];
