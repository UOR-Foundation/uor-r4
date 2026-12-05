# Blind panel ledger

A panel that has been read is spent for selection purposes. Record every read here. Counts before 5 Dec are not reconstructed in this file: UNVERIFIED, the measurement owner fills them in from the notebooks.

| Panel | Pairs | Reads (who, when, result) | Status |
|---|---|---|---|
| m2 blind panel behind claude-469 / 477 / 484 | 128 | 51 (claude-469), 7 (claude-477/478), 21 (claude-484); others unverified | treat as spent |
| fresh strict-heldout (12 pairs x 2 orders = 24 reads) | 24 | none | to be created and sealed by the measurement owner |
| fresh blind panel (128 pairs) `blind128-20261205` | 128 | none | **SEALED 5 Dec ~19:10Z**, see below |

## Bet 4 Step 0 (claude-495)
| Item | Owner | Hash / status |
|---|---|---|
| slot0 (generator A, vocab, trainer, scorer) at `c90eb41c`, sha256 over sorted `git ls-files` sha256sums: `12f9bc43551fe29c2420061eaa0d5c4fdbf0a43d3b561d26b141e37965b8b9b6` | claude (lead) | committed before panel B is written |
| panel B (superseded by the sealed-by-fallback record below), 4 blocks x 400 real + controls, written against `docs/loop/tasks/m2-train-grounded-replies/claude-495/CONTRACT.md` | antigravity (cover deepseek) | (at 15:50Z) NOT SEALED: bench to write, keep files out of the repo, publish only the SHA-256 per block here |
| reads of panel B | claude | block 1 read once, both seeds, at 17:32Z (see below); blocks 2 to 4 unopened |
| panel H2 block 1 (bet 4 step 2, claude-501): 800 real + 200 no-source, built from `docs/loop/tasks/m2-train-grounded-replies/claude-501/CONTRACT-H2.md` by fresh agents, text on Wick `~/work/claude/c501/h2/`, outside git | claude (lead) | **SEALED 5 Dec ~20:45Z**, sha256 `811172e077ddf2fcacaf9de3fc7a19da0070021e5252f1b53b0b91d7233facfa`; **never read** (claude-501 failed its pre-read gate); reserved for the successor unit (name-end localisation) |

Bet 4 Step 0 fallback (coordinator, relayed 5 Dec 15:41Z): if antigravity or deepseek has not sealed B by 17:50Z on 5 Dec, a fresh-context subagent that has not seen `slot0` or the ORDER builds B from CONTRACT.md alone and commits the SHA-256; the substitution is recorded here. Both seeds were trained and frozen at 15:55Z (`evidence/seed1/frozen.json`, `evidence/seed2/frozen.json`) before any B exists. A-heldout (not gating): 400/400 and 400/400 real, 200/200 no-source in both seeds, i.e. the generator-A family is solved by construction, as the red team predicted; B is the only informative panel.

**Panel B sealed by the fallback author, 5 Dec about 17:30Z, ledger written 17:31Z** (substitution recorded. The fallback started at about 17:28Z, before the 17:50Z deadline in Amendment 1, because the coordinator's 17:27Z message said the 2-hour window had passed (the bench ask was posted at 15:50Z with no reply); that was the coordinator's call, not Amendment 1's text. a fresh-context subagent that read only CONTRACT.md built it, files kept outside the repo in the project folder `bet4-panelB/`, generator `gen_b.py`, validator passed). SHA-256 per block, 600 lines each (400 real, 100 nosrc_a, 100 nosrc_b):
- block1 `6e7faaf8f65601df4bbf851670146e63ff6282935be66f4f3ddbd2343d2eeb20`
- block2 `79a1c39e3e1a9e0aa9b8637c97881f86fcb2fd3f3dd19427ea06dbe8d18698be`
- block3 `79167b14b1e9c54f3f9259e82044a240f25c92b4f6762c6972bebe48c1c5507c`
- block4 `e04953f4775c894ea2285168d7e8e78c6a3da437277aed90a83501c0b5922586`
Scorer parser fixed before any read, from the author's note that side fields use raw ids (value 192..255) while tokens use offset ids; the frozen models are unchanged. Reads: block1 read 5 Dec 17:32Z (scorer = slot0 at `3d225a87b`, sha256 over sorted `git ls-files` sha256sums `7b7e42efe802beb9cb4bdbc012196615b0a3d434406b8776cab4ccc7b409c01c`; the first slot0 hash above predates the parser fix, whose only effect is on answer decode, hash, oracle and exchanged-answer numbers, not on slot selection): seed 1 and seed 2 each 400/400 real, 100/100 and 100/100 no-source (REPORT.md). Blocks 2 to 4 unopened.
## Panel B1 (bet 4 Step 1a, claude-496)

Sealed 5 Dec 2026 by a fresh-context subagent that had not seen A1 or the ORDER, from `CONTRACT-B1.md` (committed with the A1 hashes at 18:33Z, before the request). Substitution: the bench has not answered since Step 0; the coordinator authorised the fresh-author fallback at 18:22Z. Files in the project folder `bet4-step1/b1/` (4 blocks of 450 real and 150 no-source over-sampled items, 14 clause frames, 6 question frames, 141 names, 197 objects); validator `validate_b1.py` passed. No frame had been extracted from B1 and no model had read it when it was sealed. Note: all four blocks were later committed with item text to the claude-496 PR branch (18:45Z, before the seed freeze), so blocks 2 to 4 are no longer sealed for any future read.
- block1 `930bea0cd5fabdc020e68f14554d248472d9d3262d0f6f472e842fd935838cc0`
- block2 `5e656a8bb2e16fd53bb5c131ee3a8524d8c47e9768abed620f2ce61150319061`
- block3 `402b8d76e5d8b54fa436670a81cad2b632a70dddec9bd5c02b0b7e6adf0137f8`
- block4 `00ae4503f658065f469543347416fec1b7c3556a0d8feb19470d5e4a0632490b`
- gen_b1.py `38297244b198a725bb3b711d17e0cff62f390f140d265e33a1a0e8df8ff799ed`, validate_b1.py `25fbd3354fb881877d95b0200332b5634381f848c548b3afe9dc4f7f919ef29c`
Disclosure: the author could not see A1, so B1 shares common words with A1's pools (35 of 141 names and 68 of 197 objects occur in A1's full lists). Per the ORDER, items using an A1 TRAIN identity are reported as a separate subset. A1: `a1-train.jsonl` `d9c2ea84...5bca`, `a1-val.jsonl` `dc1b2a75...1a30`, identity-list hash `b2a7c006e6ca8d5df486...a8ab` (full lines in `claude-496/evidence/a1-SHA256SUMS`).

Read ledger for B1: block 1 and S25 read once on Wick CPU on 5 Dec 2026, extraction 19:07:31Z to 19:07:53Z, after the seed freeze commit `ad03aa0d8` (19:03:38Z) and after the owner's statement at 19:07:05Z that leads may open any sealed panel once their model is frozen and committed. Frames identical across two extractions; scores identical on both. Result and caveats in `claude-496/REPORT.md` (outcome KILL; only 52 of 450 real items survived the single-BPE filter). Blocks 2 to 4 unopened.

## Pause status

The 3 Dec 14:37Z owner pause on training and blind panels was lifted by Casey on 5 Dec 15:23Z (verbatim in DECISION-LOG.md). Scheduled reads: Mon 7 Dec (bet 2 native read, fresh strict-heldout panel) and Fri 18 Dec (blind M2 read, fresh 128-pair panel). Each uses a fresh sealed panel created by the measurement owner and recorded in the table above before it is read; the DEV-test panel stays sealed.

## blind128-20261205 (sealed 5 Dec 2026, by a fresh-context builder on Wick; the bet 3 lead has not seen its rows)
Files outside git on Wick at `/mnt/plexpool/uor-r4-archive/uor-r4-panels/blind128-20261205/` (read-only). Registered format (literal set has no `queries` key), pinned tokenizer d36d3e87…0f89. 0 exact, 0 content-word and 0 word 2-gram overlap against the 74 historical and 34 FRESH256 literals, the earlier blind draws c469/c473/c476/c478/c484 and the v1 to v4 training dialogs (the checker reports 34/148/114 on c469, so it can fail). Four control graders score 0. Not measured: the instrument's own 0/128 control-pair check is inferred from exit code 0 (UNVERIFIED); the bar `pairs_both_complete_distinct >= 52/128` is recorded, no replies graded. The first draw failed the token budget; the second (single-token words) passed.
- inputs.json `21b644ddf57b8252fd9d0abe929f417464607bb838ddc36799448d1b3dab3e97` (454,722 B)
- labels.json `307efb868d5cbcd428950368c61570630b001cdd666556e8aac352f36ca54805` (67,816 B)
- literals.json `94a3be37d5d72753d4308e8c2764e9bb43d83be49c858566763927b99ae09732` (1,261 B)
- manifest.json `9da6c4a3eba8b8be6b6ba59c0aee2d289edbad3b5fe6daecefa62a82cea0ff42` (1,504 B)
- plan.json `62624bd26c86c1d19e868cceea1f9372a6b081db1c0814c60ee5f0332b693395` (121,928 B)
Reads: none. Scheduled read: one, by the measurement owner, of a saved integrated model.

## strict-fresh-20261205c (sealed 5 Dec 2026 by fresh-context builders on Wick; no lead has read the rows) [claude]
Status: **sealed, unread, unreserved; no unit scores it before its lead freezes and commits its model.** It was built for bet 4 Step 2 (claude-501), which closed as KILL without using it; the successor claude-502 failed its pre-read training gate (5 Dec 21:44Z) and also never opened it. The bet 4 line closed (claude-504 KILL at its training gate, 5 Dec 22:51Z) without any read; the panel passes unspent to the trunk line as its acceptance test, together with H2 block 1 (see `docs/loop/tasks/m2-train-grounded-replies/claude-504/HANDOVER.md`).

Files outside git on Wick at `/mnt/plexpool/uor-r4-archive/uor-r4-panels/strict-fresh-20261205c/`. Files are 440, the directory is 550, and `sha256sum -c SHA256SUMS` gives 7 OK. A new secret seed was used and is not reported. Every record's `seed` field is the `sha256:` commitment to the seed, the same in every record, not the seed itself. Tokenizer a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377, checked with the real tokenizer. Validator `SUMMARY pass=35 fail=0 unverified=0`. Generator count line: repo_files=141142 name_candidates=217 pair_groups=23 value_candidates=435.
- STRICT-FRESH-24 `strict-fresh-24.jsonl` `d3d0b7c18f136b487dd69273c2100e0c2485fb69adb3ed7b1384cd90ace25a2c` (14,136 B, 24 records)
- REPHRASED-FRESH-32 `rephrased-fresh-32.jsonl` `1b92809d8de5b4113ee4179b2ee0a23b5cef58cba931d19ce7890f90cf744c61` (22,560 B, 32 records)
- generator `generate.py` `e2e62111b96acf4f55f5ddb2bb9041f53fb828621eb4a86b3202fbb04784b700` (b's, plus `--exclude`, `--value-pool` and `--top-ids`)
- validator `validate.py` `5465ef486c328379eaf71a79679fb3ddde336daab1aead7e0af4930026de6db6`
- `value-candidates.txt` `c5cbd5d8d6cf66ef9169430cf3f38c1a7531028676c31bb8f0a41a20f212fb1a` (435 words)
- `exclude-used-v3.txt` `8095f6eeb1e987e79c2750ea44328297d2ce3cb57703692b16d44870e42afca7` (3,227 words)
- `top2000-ids.txt` `cf664883fdd71f1dd2e302ab36e5e17d478cb40070351183f6a0536491a299f2`
- `SHA256SUMS` `cb03b0266467d3c98219c8f697e5bfb91a0f0e5bc526ac194a909473dbb6daf1`
- The candidate counter `c501-work/tmp/litsplit2.py` `73440c5917456f24630e88df77be33fefbb616d30300684deea1bf123f9c2539` is kept on Wick outside the sealed directory.

**Difference from b: the value rule.** b's rule was single-BPE dictionary words that appear nowhere in the repo. That rule could not be met. Only 79 single-token dictionary words pass b's repo literal ban, and earlier rosters had used all 79; bet 3 TRAIN alone holds 61 of them as gold or rival values. The panel owner's rule for c (bet 3 lead thread, 5 Dec 21:28Z), as decided:
- Values are dictionary words (/usr/share/dict/words, `[a-z]{3,10}`, as in b) that are a single token under a9fb13f7. The following are removed:
  - (a) every word of a repo roster file or of `docs/labs/m2-fresh-heldout-panel/`;
  - (b) every word that occupies a name or value field (gold and rival/distractor included) in an earlier panel or training record. Sources: the rows of strict-fresh v1 and b, the sealed blind128 rows, bet 3 TRAIN `.gold`/`.exchanged` (claude-498 on Wick, numbered claude-499 in the repo), claude-496 `a1-train`/`a1-val` `.facts[].name`/`.facts[].value`/`.answer`, the claude-490a1..494 data, claude-498 `s0/` including `used_words.txt`, and the bet 4 lead's `pool-a2-nouns.txt`/`pool-h2-nouns.txt` (PR #4541; these remove 0 beyond the rest);
  - (c) the 2,000 most frequent token ids, counted over the first 200M ids of the c420 TRAIN stream.
- b's other literal bans (every word of string literals in task/lab code, and single-word code strings) do not apply to values.
- Names keep b's full rule: nowhere in the repo, pairs share a final BPE, and they are not in (b).
- **Definition of "fresh" for c:** a value never appeared in a roster, a panel, or a name/value field of any training record. It may have appeared as ordinary filler text in training data or in repo prose and code.
- Candidates at each step: 52,271 dictionary words → 2,112 single token → 1,565 after (a) → 683 after (b) → 435 after (c). 14 values were drawn.

**Checks.** Overlap of the 28 new names and values (case-insensitive) with the rows of v1, b and blind128 (its 5 json files): 0, 0 and 0. The validator checks every value independently for single BPE, (a), (b) and (c). It also checks names against the whole repo, b's literal ban, and (b).

**Item format (schema only; placeholders, no row).** One JSON object per line, with the same keys in both files:
- `id` str, shaped `<panel>-<letters>-NN-xN-xN-xN-xN`
- `panel` str: `STRICT-FRESH-24` or `REPHRASED-FRESH-32`
- `article` int: 3 articles in STRICT (0..2, 8 records each) and 4 in REPHRASED (0..3, 8 each)
- `actors` [str, str] = [{A}, {B}], a name pair sharing a final BPE
- `values` [str, str] = [{V1}, {V2}]
- `asked_actor` str: one of `actors`, index 0 or 1, balanced
- `gold` str: the value at the same index as `asked_actor` in `values`, so the gold answer is `.gold`
- `exchanged` str: the other value, the rival
- `side` int 0/1 (balanced), `reverse` bool (balanced), `swap` bool (balanced)
- `template` str: a short form label of 3 to 4 words, the same in every record of a file, not a format string
- `prompt` str (the rendered fact and question text) and `prompt_wrap` str (the chat-wrapped prompt)
- `clauses`: null in STRICT, list[str] in REPHRASED (the inserted clause)
- `seed` str: the sha256 commitment
- Fact order is encoded by `reverse`, value assignment by `swap`, and the question variant by `side` and `asked_actor`. These roles are read from b's generator, which sits in the sealed directory and can be read without opening rows. Confirm them there before writing a converter. Both the counted fields and the validator's "prompt re-renders from template" check pass.

**Caveats.** The builders' attempt count is not known: the output was cut, and the validator output kept is from the passing attempt. Building took four fresh-context subagents. Two of them stopped at their context limit before writing anything. Only the last one drew the panel, and no lead saw a row, name, value or the seed. The repo snapshot used for the checks was main `d402be9a` plus the docs of four unmerged bet branches, indexed with `git add -A -f`, which makes the checks stricter.
Reads: none.

## strict-fresh-20261205b (sealed 5 Dec 2026 by fresh-context builders; the bet 3 lead has not read the rows) [claude]
Files on Wick in `/mnt/plexpool/uor-r4-archive/uor-r4-panels/strict-fresh-20261205b/` (outside git, read-only, `SHA256SUMS` checks OK), with the generator and validator. New secret seed, not reported. Validator against tokenizer a9fb13f7… and the repo: `SUMMARY pass=32 fail=0 unverified=0`. Overlap with the withdrawn panel: 0 of 14 names, 0 of 14 values.
- STRICT-FRESH-24 (24 elections, new identities, S25 form): `strict-fresh-24.jsonl` sha256 `4dab5f26ca908269f9e8e19dca57b50a0e332462b59dce0f6b447cecc457b30a` (13,920 B)
- REPHRASED-FRESH-32 (32 elections, new identities and template): `rephrased-fresh-32.jsonl` sha256 `787e3284f0443265f160dd76b7baf47b4b09c9caa35b9c6762a32c95679a0fe8` (22,968 B)
- Generator `generate.py` sha256 `8cd09f68d7f9dc9301abf7626dfb7a49bccc00fa2a45894804ad4de47dc17bb7` (its VALUE_POOL was extended with 81 single-token dictionary words that appear nowhere in the repo, so that values could be single BPE); validator `validate.py` sha256 `3c5ea086299b27ac39c74e73af92d6c4d6f10cfa07d994019c4c0ebe97574838`.
- Caveats: the builder that extended the pool saw two lines of the name pool (a superset; not the rows, the seed or the drawn names). The validator left a `__pycache__/` folder in the sealed dir, outside `SHA256SUMS`.

## strict-fresh-20261205 — WITHDRAWN 5 Dec 2026, never read [claude]
Withdrawn before any model read it: the single-BPE check failed (values were not single BPE tokens under a9fb13f7…). Replaced by strict-fresh-20261205b above. Original record kept below.

### strict-fresh-20261205 (sealed 5 Dec 2026 by a fresh-context builder; the bet 3 lead has not read the rows)
Files in the project folder `panels-sealed/strict-fresh-20261205/` (outside git), with generator (seed 20261205) and validator. Validator: 26 PASS, 0 FAIL, 1 UNVERIFIED. **UNVERIFIED:** each name pair sharing its final BPE, and single-BPE values, because the pinned tokenizer a9fb13f7… was not available to the builder; it must be run on Wick (`python3 -I validate.py --tokenizer <file>`) before any read, and the panel is not usable until it passes. Names have zero whole-word hits in all tracked repo files; 8 of 14 values are common nouns that appear in repo prose (hard gate was zero overlap with roster, m2-fresh-heldout-panel, probe-code and evidence strings).
- STRICT-FRESH-24 (24 elections, new identities, S25 form): `strict-fresh-24.jsonl` sha256 `3362ab80660fd1c930274349a355f4f9ec713f91f5f5d39da75cfd66dad55d27` (12,408 B)
- REPHRASED-FRESH-32 (32 elections, new identities and template): `rephrased-fresh-32.jsonl` sha256 `fb43cf7dbf581860293afd97e0376dcfca81f9ecf91cd589641181dc7d82023c` (20,552 B)
Reads: none.
