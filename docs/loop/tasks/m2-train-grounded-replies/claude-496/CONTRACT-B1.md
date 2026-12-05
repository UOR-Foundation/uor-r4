# CONTRACT-B1: build sealed test panel B1 (self-contained brief)

You are building a test panel for a memory-read experiment. Work only from this brief. Do not read any repository, project folder or other file on this machine; you only write the output directory named below. Do not ask anyone for examples. Report only counts and file hashes, never item text.

## What the panel tests
A model reads a short English passage that states, for each of several people, one fact about the object they have, then answers a question about one person. The panel checks whether a read mechanism points at the right object word. You write the passages, questions and answers.

## Output
Directory: `/mnt/project-files/bet4-step1/b1/`. Four files `b1-block1.jsonl` ... `b1-block4.jsonl`, one JSON object per line, plus `gen_b1.py` (your deterministic generator, seed fixed in the file), `validate_b1.py` (checks every rule below, exits non-zero on any violation) and `SHA256SUMS` (sha256 of the four blocks, the generator and the validator). Run the validator, fix until it passes, then write SHA256SUMS last. After that, change nothing.

Each block holds **450 real items and 150 no-source items** (we need 300 and 100 after automatic filtering, so we over-sample). Real items come in **twin pairs**: one passage, two items, asking for the first-written person (`order` 0) and the last-written person (`order` 1). So a block has 225 real passages (each used for both twins) and 150 no-source items on separate passages.

Item fields (exactly these): `id`, `kind` ("real" or "nosrc"), `pair` (shared by the two twins, "" for no-source), `twin` (the other twin's id, "" for no-source), `family` ("B1"), `order` (0 or 1 for real, 0 for no-source), `passage`, `question`, `facts` (list of `{"name","value"}` in written order, empty for no-source), `asked` (the name asked about), `answer` (the value word, null for no-source).
Ids: `b1-<block>-<n>-0`, `b1-<block>-<n>-1` for twins, `b1-<block>-<n>-n` for no-source.

## Passage rules
- 2 to 5 people per passage, in a written order you choose at random.
- Each person is named exactly once and has exactly one object, written once. In the person's clause the name comes before the object word.
- Your own sentence frames: use **at least eight different clause frames** (for example "<Name> keeps the <object> in the shed.", "<Name> was given the <object> yesterday."; invent your own, with the object introduced by "the" or "a"/"an"), and mix them within a passage. Do **not** use the frame "<Name> carried the <object>." anywhere.
- 0 to 2 filler clauses per passage (no names, no object words, no question mark), at random positions.
- The passage contains no question mark and the question contains exactly one.
- The question names one person and asks for their object, in your own wording (at least four different question frames; do not use "What did <Name> carry?").
- Object words: lowercase, single English words that are common concrete nouns, each used at most once per passage, and never equal to any name or to a substring of any name or of another passage word used as a name.
- Names: capitalised first names, each at most once per passage and none a substring of another name in the same passage.
- No-source items: the asked name is written nowhere in the passage and is not a substring of any word in it. Their passages follow the same rules.
- Pool sizes: use at least 120 distinct names and 150 distinct object words over the panel.
- **Excluded identities** (do not use as names or objects anywhere): names Adela, Annika, Aurelia, Cordelia, Callahan, Fintan, Avalon, Halcyon, Bastian, Cillian, Celina, Evelina, Delphine, Emmeline; objects arrow, balloon, barrel, baseball, beach, bicycle, bookshelf, branch, bridge, bucket, cabinet, castle, chair, cloth.
- Balance: within each block, half of the real passages have 2 or 3 people and half 4 or 5; the asked person's position among the written facts covers every position.

## Report back
Counts per block (real, no-source, number of distinct names, objects, frames, question frames), the sha256 of each file, and a one-line statement that the validator passed. Nothing else.
