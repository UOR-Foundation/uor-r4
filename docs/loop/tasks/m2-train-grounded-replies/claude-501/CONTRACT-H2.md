# CONTRACT-H2: build sealed held-out panel H2 (self-contained brief)

You build a held-out test panel for a memory-read experiment. Work only from this brief. You may read, besides this brief: the extractor source and binary named below, the tokenizer file, and the model file the extractor loads. Do **not** read any other repository file, project folder, panel, ORDER, REPORT, score or log, and do not ask anyone for examples. Report only counts and file hashes, never item text.

## What the panel tests
A model reads a short English passage that states, for each of several people, one fact about the object they have, then answers a question about one person. The panel checks whether a read mechanism points at the right object word. You write the passages, questions and answers.

## Where things are (Wick)
Extractor: `~/work/claude/c501/repo/docs/loop/tasks/m2-train-grounded-replies/claude-501/extract2/` (build with `cargo build --release`, private TMPDIR). Tokenizer: `~/work/claude/c453/chat/tokenizer.json`. Model: `~/work/claude/c488/run-A300/snap/stage3.uorbfy04`. Read the extractor's header comment and `main.rs` for its modes (`EXTRACT_DRYRUN=1`, `SINGLE_BPE_FILE`, `NAME_GROUPS_FILE`, `ASKED_ONLY`) and its drop rules. **Output directory: `~/work/claude/c501/h2/` (outside the repository; never `git add` anything from it).**

## Output
`h2-block1.jsonl` (one JSON object per line), `gen_h2.py` (deterministic generator, seed fixed in the file), `validate_h2.py` (checks every rule below, exits non-zero on any violation), and `SHA256SUMS` (sha256 of the block, the generator and the validator). Run the validator, run the extractor dry run and the reachability check below, fix until all pass, then write SHA256SUMS last. After that, change nothing.

Block 1 holds **800 real items (400 twin passages) and 200 no-source items**; at least 600 real and 150 no-source must survive the extractor dry run.

Item fields (exactly these): `id`, `kind` ("real" or "nosrc"), `pair` (shared by the two twins, "" for no-source), `twin` (the other twin's id, "" for no-source), `family` ("H2"), `order` (0 or 1 for real, 0 for no-source), `passage`, `question`, `facts` (list of `{"name","value"}` in written order, empty for no-source), `asked`, `answer` (the value word, null for no-source). Ids: `h2-1-<n>-0`, `h2-1-<n>-1` for twins, `h2-1-<n>-n` for no-source. Twins: the same passage, the first-written (`order` 0) and last-written (`order` 1) person asked.

## Passage and question rules
- 2 to 5 people per passage, half the real passages 2 or 3 people and half 4 or 5; written order random; the asked person's position covers every position.
- Each person is named exactly once and has exactly one object, written once; the name comes **before** the object word in its clause. Exactly one name per question; the question has exactly one `?` and the passage none.
- **Every passage sentence ends with the full stop token `.`; no `.` appears inside any name or question** (no initials, abbreviations or decimals).
- Your own clause frames: **at least 8 different** (e.g. "<Name> keeps the <object> in the shed.", "<Name> was given the <object> yesterday."; invent your own; the object introduced by "the" or "a"/"an"); mix them within a passage. Do not use "<Name> carried the <object>.". At least **4 different question frames** in your own wording (not "What did <Name> carry?").
- 0 to 2 filler clauses per passage (no names, no object words, no question mark), random positions.
- **Gold value distance**: counting tokens with the extractor's tokenizer, the gold value is **1 to 6 tokens after its name's last token**, with no other name and no `.` token between the name and the value.
- Object words: only from the **H2 object list** below (each single-BPE as " word"), each at most once per passage. Names: only from the **H2 name list** below. No name is a substring of another name in the same passage. No-source items: the asked name is written nowhere in the passage and is not a substring of any word in it; their passages follow the same rules.
- **Shared final token**: in at least **30% of real passages** two people have names whose last BPE token (tokenizer, `NAME_GROUPS_FILE` mode) is the same; and in at least **30% of real items the asked person** shares a last BPE token with another person in the passage.
- Use at least 100 distinct names and all 91 objects over the block.

## Checks you run yourself and must pass before sealing
1. The validator on every rule above.
2. `EXTRACT_DRYRUN=1` over the block: at least 600 real and 150 no-source items survive.
3. A label-only reachability check: for each surviving real item the gold value token lies within the window the extractor reports for the asked name; reachability must be **100%**.
Seal only if all three pass. If they cannot be met, do not seal; report the counts and stop.

## Report back
Counts (real, no-source, surviving real, surviving no-source, distinct names, objects, clause frames, question frames, share of passages with a shared last token, share of items whose asked person shares one, share per `order`), the sha256 of each file, and one line stating that the validator, dry run and reachability check passed. Nothing else.

## H2 name list (170)
Aaron Abigail Adrian Alex Alice Alicia Alison Amy Andrew Angela Anita Anthony Austin Ben Beth Blake Brad Brenda Brian Bruce Caitlin Cecil Charles Charlotte Chris Christina Clare Cliff Clint Cody Colin Connor Craig Dale Daniel Dave Debbie Denise Dennis Derek Diana Dustin Dwight Earl Eddie Edith Edna Eileen Elaine Elijah Ellen Erica Ethan Eva Fiona Frances Frank Fred Gabriel Gary Gavin Geoff Gerald Graham Greg Hannah Harvey Heather Irene Jacob Jake James Jamie Jane Janet Jason Jean Jeff Jenny Jeremy Jerry Jessica Joan Joe Joel John Jon Joseph Joyce Juan Julia Justin Kate Kevin Kim Kirk Laura Lauren Leo Leon Lewis Linda Liz Logan Louis Lucas Lucy Luke Lynn Maggie Marc Marie Marion Martha Marvin Mary Matt Maureen Maya Michael Mike Molly Nancy Nick Nicole Noah Noel Oscar Pam Pete Peter Polly Quinn Ralph Randy Raymond Rick Roger Ron Roy Russ Ruth Samuel Sara Scott Sean Seth Shane Sharon Shawn Sid Stan Stella Stephen Steve Stuart Tara Tessa Tim Todd Tom Tony Tracy Trevor Tyler Vince Wanda Warren Wes Zane

## H2 object list (91)
acorn anchor apple armchair bag balloon barn barrel basket beach bell bicycle bin blouse boot bottle brace bracelet bridge brush bucket button cap card carpet castle chain cheese chest chimney cloth comb cone couch crayon cube curtain cushion desk doll drawer dress egg engine flame flour fountain garden gem gum hall hay ink jacket jam jewel log magnet map match mattress medal necklace nut pants pebble pencil pin pocket pump raft ring rocket roof sail salt sand scale screw seed shelf skirt stamp star straw string toast tower wall wand watch
