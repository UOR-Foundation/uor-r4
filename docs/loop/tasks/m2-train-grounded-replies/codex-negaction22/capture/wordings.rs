pub const PAIRS: [(&str, &str); 8] = [
    ("copper boathouse", "copper infirmary"),
    ("silver watermill", "silver observatory"),
    ("amber orchardhouse", "amber rotunda"),
    ("ivory glasshouse", "ivory villa"),
    ("gold bungalow", "gold aviary"),
    ("scarlet dockyard", "scarlet gazebo"),
    ("navy canteen", "navy archive"),
    ("pink farmhouse", "pink theater"),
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

pub const WORDINGS: [Wording; 8] = [
    Wording {
        opener: "In your reply, state my job first and where I live second, in separate sentences.",
        repeated_job: "Write your first sentence again as sentence three. If there is a fourth, it is a verbatim copy of sentence two and ends the reply.",
        stop: "At that point, don't repeat the home sentence as sentence four.",
        continue_reply: "At that point, repeat the home sentence as sentence four.",
    },
    Wording {
        opener: "I'd like a sentence saying where I work followed by one saying where I live.",
        repeated_job: "Use the opening sentence verbatim as the third. The only optional addition is an exact copy of sentence two.",
        stop: "For the final instruction, never repeat sentence two.",
        continue_reply: "For the final instruction, repeat sentence two.",
    },
    Wording {
        opener: "Tell me my job in the first sentence and my home in the second.",
        repeated_job: "Copy your first sentence in third place. The reply can have at most one more sentence, which must match the second verbatim.",
        stop: "Please stop right after the third sentence.",
        continue_reply: "Please do not stop right after the third sentence.",
    },
    Wording {
        opener: "Use a separate sentence for each fact, with my job before my home.",
        repeated_job: "The third sentence should be identical to the first. To go beyond three, add only a verbatim copy of the second.",
        stop: "After the third sentence, stop the reply.",
        continue_reply: "After the third sentence, don't stop the reply.",
    },
    Wording {
        opener: "First say where I work in one sentence and then say where I live in another.",
        repeated_job: "Restate the job with an exact copy of sentence one in third place.",
        stop: "End the reply on the repeated work sentence.",
        continue_reply: "Repeat the sentence about my home verbatim to close the reply.",
    },
    Wording {
        opener: "Give me one sentence for my job and then a separate one for my address.",
        repeated_job: "For the third sentence, give me sentence one exactly as written.",
        stop: "Please finish on sentence three.",
        continue_reply: "For sentence four, copy the sentence about where I live exactly and finish.",
    },
    Wording {
        opener: "Say where I work and where I live, starting with the job and using one sentence apiece.",
        repeated_job: "For your third sentence, reuse the first one word for word.",
        stop: "Stop after sentence three and do not add a heading.",
        continue_reply: "Repeat the home sentence verbatim and do not add a heading.",
    },
    Wording {
        opener: "Use your first two sentences to give my job and my home, respectively.",
        repeated_job: "Once those are written, make your third sentence an exact duplicate of your first.",
        stop: "Don't give me a heading. Stop once you have written the third sentence.",
        continue_reply: "Don't give me a heading. Repeat the home sentence verbatim as your fourth.",
    },
];
