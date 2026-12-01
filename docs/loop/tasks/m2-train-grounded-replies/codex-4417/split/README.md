# 4417 joint split feasibility checker

This source-only checker freezes family assignments from literal prompts and
provenance before joining descriptive outcome strata. It reuses the 4416 whole
article fit/internal cutoff. It performs no model, device, held-data, training,
or prediction work.

The literal family is deliberately conservative: case, punctuation, and runs
of whitespace are normalized, but no semantic paraphrase is inferred. An
authentic role row must join its `source_question_id` to the opened natural
roster, match the article, and contain that authenticated normalized question;
it receives the same literal-question family as the natural row.
Constructed role rows use the intervention kind in `grader_case`, with article,
edited slot, and question slot removed. An empty natural wording, unknown role
origin, or unknown construction kind is a hard error before roster output,
target counting, or outcome joining. A valid target contains one or more
ordinary original IDs in `3..=4095`, followed by the sole EOS ID `1`; null,
BOS, UNK, embedded EOS, noninteger, and out-of-range values are rejected.
