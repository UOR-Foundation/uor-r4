# [codex] Can native language states select a geometric binding operator?

## What did not work, first

The writer and reader did not emit exactly the same learned 64-bit key on any of 96 TRAIN or 128 DEV prompts for the causal-history encoder. Unbinding an all-token superposition and decoding against every one of the 4,095 admissible checkpoint tokens produced zero unique correct DEV values. A learned write gate raised that to 2/64 on the familiar wording. Changing both the source and question wording gave 0/64. No conversational milestone moved.

## What changed

A fitted geometric reader can now choose the correct **original source occurrence** for both people in a passage under a bounded language condition. Across **16 actors absent from training**, it made 64/64 strict choices under the familiar wording, covering every actor/value reassignment and source-order reversal for eight pairs. A learned write gate allowed the same system to return the correct unique address when it processed every visible token. Source labels appeared only during training and grading. A second lexical challenge found 49/56 correct unique addresses with pairs of names sharing their final BPE token. Three of its seven pairs passed all eight conditions. [Write and collision evidence](evidence/write/) · [Lexical challenge](evidence/collision/)

The signed-permutation capacity control in [NCQ-001S.23](https://github.com/UOR-Foundation/uor-r4/pull/4410) supplied actor keys externally. Here an ordinary token stream feeds the original native V4 model. The research attachment learns each of 64 sign bits from a difference between two native trunk coordinates and a fitted integer threshold, with separate write/read views and a fixed permutation. It starts with no actor dictionary. The direct encoder sees the trunk at the causal predecessor of each stored token and at the ordinary answer boundary. The history encoder can select a delay per bit from eight writer states and thirteen reader states, including the current state. Scope is an experimental memory reader attached to a frozen recurrent model. [Implementation](key/src/encoder.rs) · [Native contract](NATIVE.md)

## Measurements

**Recovering identity from each original boundary.** In an offline nearest-neighbor check on raw 1,024-dimensional trunk states, donors shared the recipient's BPE name length, used opposite wording, and had a different partner and different value vocabulary. Gallery source ordinal was fixed across candidates. Among 14 candidate names, the correct actor was the strict nearest on 36/224 comparisons at the pre-value writer state and 69/224 at the answer boundary. An uninformed uniform choice would average 16/224. Among two candidate names the counts were 18/32 and 16/32. Comparisons share prompts and galleries. This is evidence that identity is partially recoverable in these observations. It gives no guarantee that a given question state is compatible with its matching writer state. The gallery is absent from the reader.

**Learning across the two boundaries.** The direct fitted encoder achieved strict pair preference on 96/96 TRAIN questions and 33/64 familiar-wording DEV questions, solving 0/8 DEV blocks. The history encoder scored 93/96 TRAIN and 64/64 familiar-wording DEV, compared with 31/64 for the fixed untrained encoder and 2/64 for the exchanged-supervision history encoder under the true labels. Under the fitted history encoder, matched write/read operators agreed on a mean of 45.25/64 sign bits, versus 32.56/64 for the other actor. The exact number of matching sign bits also gives the agreement between the relative operator's action and the identity on any bipolar value vector. No exact matching key was recovered. The trained encoder selected (writer lag, reader lag) = (2,8) on 26 bits and (3,9) on 18 bits. These learned offsets offer a specific explanation for sensitivity to changed wording. [Six fitted/fixed encoders](evidence/encoders/) · [Primary results](evidence/summary.json)

**Retrieval when source addresses are unknown.** The ungated path scans every native-visible token. The learned gate makes one admission decision for each causal predecessor, before the token to be stored is observed. It uses 15 sparse coordinate comparisons trained on the same 96 TRAIN prompts. Decoding unbinds the signed sum of admitted token codes and searches the full emit-eligible vocabulary. A source-address win requires the requested original occurrence to have a unique best score. An exact token decode requires a unique vocabulary winner. These measurements answer different questions.

| Frozen history encoder on unseen actors | Pair preference | Unique address, ungated | Unique address, learned gate | Complete eight-question gated blocks | Correct unique token from gated superposition |
|---|---:|---:|---:|---:|---:|
| Familiar statements and questions | 64/64 | 8/64 | 64/64 | 8/8 | 2/64 |
| Changed question only | 30/64 | 0/64 | 30/64 | 0/8 | 0/64 |
| Changed statements only | 39/64 | 0/64 | 8/64 | 0/8 | 0/64 |
| Changed statements and questions | 30/64 | 0/64 | 10/64 | 0/8 | 0/64 |
| Familiar wording with the decoy “Near the book,” | 64/64 | 7/64 | 64/64 | 8/8 | 2/64 |
| Seven shared-final-token name pairs, familiar wording | 53/56 | 7/56 | 49/56 | 3/7 | 0/56 |
| Same seven pairs, changed wording | 27/56 | 0/56 | 11/56 | 0/7 | 0/56 |

In the familiar form, the gate admitted exactly both values on all 64 DEV questions and rejected the added decoy on every decoy question. With statements held familiar and only the question changed, it still admitted both values throughout, localizing that drop to the read. With only the statements changed it admitted the requested value on just 12/64 questions. With the identical learned gate, constant keys gave zero strict familiar-form addresses, direct keys gave 33/64 and exchanged history keys gave 2/64. A unique address can return its observed token directly. The separate algebraic superposition has to recover a token from approximate signed actions in the presence of interference. These experiments do not separate the contributions of key mismatch and interference to each failed token decode. [Gate study](WRITE-ORDER.md) · [Raw results](evidence/write/gate-observations.jsonl)

**Hard lexical control.** All seven pairs from [the independent NCQ-001S.25 study](https://github.com/UOR-Foundation/uor-r4/pull/4413) were absent from our training list. Within each pair, the source and queried names end with the same BPE ID. The gate and encoder were frozen before importing this public challenge. In familiar wording the strict correct address counts in roster order were 6, 8, 8, 6, 8, 7, and 6 out of eight. Aurelia/Cordelia, Callahan/Fintan and Bastian/Cillian passed every reassignment and order. A rule using only the last name piece cannot distinguish those people. Earlier name pieces, nearby words, their timing and contextual state all remain available. [Protocol](COLLISION.md) · [Raw lexical control](evidence/collision/gate-observations.jsonl)

**Causal controls.** At the source or query name, a donor replaces only native recurrent carry and shift history after the cue, then the recipient's subsequent tokens run normally. The receiver's words stay fixed. Same-actor and other-actor donors each occur at both ordinals, with foreign contexts and values. Self-transplants reproduced recipient observations and the emitted first token. On familiar DEV, donating another actor at the same ordinal changed a mean 5.17/64 query-key bits versus 2.61 for the same actor there. None of those 64 other-actor query interventions reversed the history encoder's initially correct isolated pair preference. The history encoder can directly reuse states at or before the transplant. This intervention does not establish a portable actor identity in the late recurrent carry by itself. [Step and intervention observations](evidence/observations.jsonl)

## Checks run at the head

The Apple M1 ran the preregistered primary study in 45.44 seconds and the write experiment in 13.69 seconds with Rust 1.97.1. Every primary encoder round-tripped through its exact JSON representation and produced the same full sequence of keys and measured read outputs. An independent verifier checked all 4,135 primary records. The gate study reproduced 896 frozen primary reads and cross-checked 384 gated/ungated vocabulary winners and ties with an independently summed Hamming-correlation evaluator. Another 128 decoder comparisons passed on the lexical challenge. The tokenization and checkpoint hashes matched the originals. No reserved TEST panel was opened. [Reproduction and hashes](REPLAY.md) · [Primary verifier](verify.jq) · [Gate verifier](verify-write.jq)

## Skills used

[codex] recorded the typed integer observations, actual prior-token key timing, signed-permutation action, shared forward and serialization checks, and the separate research attachment under the D84 CPU and D85 native-state contracts.

## Still open

The evidence supports language-selected source retrieval for new names in a familiar grammatical form. Variable timing still disrupts the write decision and the read key. A focused architectural experiment would replace fixed delays with a learned causal choice of which past observation to carry forward. The existing checks isolate the two boundaries: hold the query form fixed when varying source wording, then hold sources fixed when varying question wording. Require complete source retrieval and value decoding on an untouched wording family before scaling. Exact actor-invariant operators, generation of an answer, retention across turns and GPU qualification remain open.

## Plain summary

The model can learn from words which earlier fact belongs to an unfamiliar person. It does this reliably on one sentence pattern and sometimes even when the two names end identically. Its learned write rule and key read both depend on how the sentence is phrased. It can identify the correct place in memory far more often than it can reconstruct the answer from a sum of bound values.
