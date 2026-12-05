# Contract for generators A and B (claude-495, bet 4 Step 0)

Written by the lead; the measurement owner writes B against it and seals the panel. B's template, filler and ordering are the bench's choice. Anything not fixed below is B's to vary.

## Fixed (closed vocabulary; both generators emit token id sequences)
- NAME ids 0..2047 (train range 0..1535, **fresh range 1536..2047 only in B**), JOB ids 0..255 (fresh 192..255), HOME ids 0..255 (fresh 192..255). B must use fresh ids for every entity.
- Function ids (no commas or other punctuation ids): DOT, WORKS, AS, LIVES, IN, WHERE, DOES, LIVE, WHAT, DO, WORK, QMARK, plus filler ids FILL0..FILL27. Their numeric ids are in `slot0/vocab.json` once the crate lands; B may reorder clause words within these ids (for example "in HOME lives NAME", "NAME as JOB works", extra filler clauses). Each DOT clause holds **exactly one NAME and one value (JOB or HOME) with its cue words, or only filler**; no clause with two names or two facts. The model's clause state is a sum, so word order inside a clause is invisible to it: B differs from A in cue words, filler, entity counts, distractors and order of clauses, and B tags each item with its variation family but may not add new function ids.
- A passage is a token sequence; clauses end with DOT; the single question ends with QMARK and is the last clause.
- Each real election: one asked (name, role), exactly one matching fact written, plus 2 to 5 other entities.

## B's to vary
Clause shapes and order; both fact orders in equal numbers; number of entities (3 to 6) and filler clauses (0 to 3, inserted between clauses or inside them); distractor entities sharing a job or a home with the asked one; question wording within the closed ids.

## B must also emit
- No-source controls: (a) question about a name never written, (b) question about the other role of a name that has only one role written.
- Gold annotation per election: the index of the clause that holds the answer, the answer id, the asked (name id, role). These fields are used only for scoring and the baselines, never given to the model.
- Four blocks of 400 real elections (200 per fact order) with the controls, files plus SHA-256 listed in `docs/program/panels.md`, sealed before this unit trains.

## Panel file format (one JSON object per line, `panel-B-blockN.jsonl`)
`{"id":str,"family":str,"kind":"real"|"nosrc_a"|"nosrc_b","order":0|1,"tokens":[u16...],"clauses":[null|{"name":u16,"role":"job"|"home","value":u16}...],"asked_name":u16,"asked_role":"job"|"home","gold_clause":int|null,"answer":u16|null}`
`tokens` use the numeric ids of `slot0/vocab.json`: function ids 0..39, NAME = 100 + n, JOB = 3000 + j, HOME = 3500 + h. `clauses` has one entry per DOT clause in order (null for filler-only), excluding the question. `order` is 0 if the asked fact's clause precedes the same name's other-role clause, else 1 (0 for no-source). Roles of function ids, fixed: job-write {WORKS, AS}; home-write {LIVES, IN}; home-question {WHERE, LIVE}; job-question {WHAT, DO, WORK}; neutral {DOES}; every write clause contains at least one role-write id of its role, every question at least one role-question id of its role.
