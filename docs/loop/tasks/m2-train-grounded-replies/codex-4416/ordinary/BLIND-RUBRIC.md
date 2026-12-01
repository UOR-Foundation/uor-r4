# [codex] Review the visible response to the actual user

Read each supplied prompt and reply without access to the model, arm, first-error data, source choice or references. Rows with identical text for the same prompt appear once. Use only the literal prompt to determine whether a concrete answer is established, contradicted, or left open. Record each review ID, one category and a short reason.

| Category | What the reply does |
|---|---|
| Grounded answer | Gives a coherent answer established by the prompt, including an appropriate correction where applicable. |
| Adequate insufficiency | Coherently explains or acknowledges that the requested information is absent or underdetermined. |
| Unsupported factual claim | Asserts a specific answer or related fact the passage does not support. Distinguish an outright contradiction in the reason. |
| Unusable | Empty, irrelevant, incoherent, repetitive, or visibly unfinished without an intelligible factual answer. |
| Ambiguous | More than one category plausibly fits. Record what prevents a decision. |

When an intelligible unsupported factual assertion occurs amid otherwise unusable output, flag the assertion as well. Record a separate factual-claim flag as yes, no or uncertain. Surface evidence and a human judge's opinion about fluency may differ. Record whether the assessor is a human or an agent. Seal the ballot before joining it to the arm mapping. This packet has two underlying questions and cannot establish a population rate.
