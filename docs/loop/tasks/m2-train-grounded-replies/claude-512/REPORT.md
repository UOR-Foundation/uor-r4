# claude-512 report — STOPPED at gate G0d, before any build or training [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved.** No model trained, no panel read, $0 (Wick CPU, 0.3 s per run).

## Negatives first
1. **The exact-repeat candidate rule does not find the value in the base training dialogs.** Gate G0d asked for the candidate set at the reply to hold the gold value on at least 85% of told replies. On the kinds whose reply is the bare value (`--mix v2-noack`, the claude-477/483 TRAIN file):

| kind | replies | set not empty | first value token in set | whole value in set |
|---|---|---|---|---|
| contrast | 2,250 | 632 (28%) | 617 (27%) | 334 (15%) |
| recall | 1,125 | 309 (27%) | 302 (27%) | 153 (14%) |
| two | 900 | 311 (35%) | 252 (28%) | 125 (14%) |
| update | 450 | 166 (37%) | 137 (30%) | 72 (16%) |
| third | 450 | 450 (100%) | 450 (100%) | 201 (45%) |
| **all bare-value kinds** | **5,175** | 1,868 (36%) | **1,758 (34%)** | **885 (17%)** |

   The `--mix v2` file (claude-468) gives the same picture: first token 1,697 of 5,753 and whole value 895, with its `ack` kind counted.
2. Two separate causes, both visible in the table. **Wording:** in first-person dialogs the question and the fact usually share no rare token ("Where do I live?" against "My home is in V."), so there is no repeat to anchor on and the set is empty about 70% of the time. Only `third`, where the person's name repeats, always has an anchor. **Window:** even with an anchor, the eight positions after it hold the whole value under half the time (`third` 100% anchored, 45% whole value), because the values here are one to four invented words and many tokens long. The census that motivated the rule (claude-510, 1,200/1,200) was on A3 items, where the name repeats and the value is short.
3. The `passage` rows of the tool's output (4,800 replies, whole reply in set 42) are **not** evidence either way: those replies are full sentences and the tool compares the whole reply, not the value inside it. They are left out of the verdict. The tool should report value-only coverage before it is used on sentence replies.
4. Change 1 (no-source data) and change 2 (the gate sees the top score) were not built. They are not refuted; they were never reached.

## What ran
Head d59e1ee7, trainer built on Wick CPU (no `cuda` feature), binary `butterfly-v4`:
`rows-coverage --dialogs <file> --unigram ~/work/claude/c509/out/unigram.u64 --unigram-sha256 e44e0c73a9d2b4de74918b90dfce7a689f38f051cda433da02f53714fa0784a1 --tokenizer ~/work/claude/c453/chat/tokenizer.json --out <json>`
- v2: `c468/dialogs-v2.json` sha256 d438b71c3e64c62cb5bbf563601d256539096e0c50bef40288f72ba17243d9fd, output sha256 23a0ef8a65c8a56acbae1be14fc01746c4aa7b0895cd96c7671489eaf549e6b4.
- v2-noack: `c477/data/dialogs-v2-noack.json` sha256 0a3fdf87c1e7af60a63f6bbcc09073727e40926945da8e0a31aa97459ebe65fe, output sha256 011f6e5a9675fc9c9724ea9aade6b6c760f86c992e52c316054ae35cb4c8699a.
- Config in both outputs: k 4, w 8, max_run 8, theta 18874368. Tokenizer sha256 a9fb13f70c69ffe5afed40c8251a8e702adf0b00732d35ccff9457a3309ee377.

Full stdout, v2-noack:
```
[rows-coverage] contrast: replies 2250 nonempty 632 first 617 body 334
[rows-coverage] passage: replies 4800 nonempty 4392 first 541 body 42
[rows-coverage] recall: replies 1125 nonempty 309 first 302 body 153
[rows-coverage] third: replies 450 nonempty 450 first 450 body 201
[rows-coverage] two: replies 900 nonempty 311 first 252 body 125
[rows-coverage] update: replies 450 nonempty 166 first 137 body 72
[rows-coverage] ALL: replies 9975 nonempty 6260 first 2299 body 927
```
Full stdout, v2:
```
[rows-coverage] ack: replies 803 nonempty 72 first 63 body 36
[rows-coverage] contrast: replies 2250 nonempty 621 first 602 body 333
[rows-coverage] passage: replies 4800 nonempty 4392 first 541 body 42
[rows-coverage] recall: replies 900 nonempty 243 first 236 body 136
[rows-coverage] third: replies 450 nonempty 450 first 450 body 197
[rows-coverage] two: replies 900 nonempty 268 first 213 body 116
[rows-coverage] update: replies 450 nonempty 159 first 133 body 77
[rows-coverage] ALL: replies 10553 nonempty 6205 first 2238 body 937
```

## Verdict, by the rule recorded in the ORDER
**G0d stop. The exact-repeat address is CLOSED for conversational data with disjoint wordings.** It is not a variant away from working: 66% of told replies have no first value token in the set, and no gate, dose or ranking can point at a position that is not a candidate.

What stays true and is carried to TRUNK-SPEC C3:
- The rule works where a rare token of the question repeats next to the value (A3, `third`). It is a correct address for "the same name again", not for "the same attribute in other words".
- Finding a told fact in conversation needs an address keyed on **what kind of fact** was stated, which exact repeats cannot supply. That is a different mechanism and a new unit.
- The session-rows code (filtered read, vote once, gate label, model-file section, trainer arm) is rule-agnostic: any computed candidate rule can feed `KvRowFilter`. It stays in PR 4579, unrun on GPU.
