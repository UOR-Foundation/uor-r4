# [codex] Both fitted checkpoints follow the name across reversed color assignments

## What did not work

[codex] On the eight controlled development records, both fits preferred red when asked about Clara and blue when asked about Evan. Swapping their ribbon colors reversed which preferences were correct. Neither fit followed that swap across both questions. The apparent 4/8 strict original switches have the same identities in correctly and incorrectly trained arms. The eight human development pairs produced zero strict original switches in all three checkpoints. Every arm still gives 0/32 complete pairs and 0/64 individual answers through natural EOS on the opened 4398 histories. No milestone moved.

## What changed

[codex] The 4398 captures recorded the first token the writer emitted. A blind device observer now also records the scores of both reference openings and the strongest eligible rival at that same boundary on each frozen checkpoint.

## Measurements

[codex] Each cell below gives original / exchanged / neither, out of eight pairs. Original requires that each question strictly favor its own reference opening over its partner's. Exchanged requires the opposite on both. There were zero raw decision ties. On every other pair the same candidate was preferred for both questions.

| [codex] Group | Frozen | Correct fit | Exchanged fit |
|---|---:|---:|---:|
| Controlled fit | 0 / 0 / 8 | 0 / 0 / 8 | 2 / 2 / 4 |
| Human fit | 0 / 0 / 8 | 1 / 0 / 7 | 0 / 0 / 8 |
| Controlled development | 0 / 0 / 8 | 4 / 4 / 0 | 4 / 4 / 0 |
| Human development | 0 / 0 / 8 | 0 / 0 / 8 | 0 / 0 / 8 |

[codex] On controlled development, the correct fit's red-minus-blue coarse score ranged from +84 to +865 for Clara and −1,693 to −949 for Evan, across crossed fact order, distance and color assignment. The true colors ranked 451–524 among 4,095 eligible original tokens. The correct cell trailed the winning cell by 6,465–9,052 integer score units. The frozen parent preferred blue for both names on every record. The two names, their tokenization, and this wording identify the scope of the observed association. We have no intervention that isolates a name token as its unique cause. The secondary joint mass diagnostic favored red on all 16 individual histories in all three arms; the native writer uses the hierarchical election.

[codex] On the human fit pair asking for the year and continent in the Somalia passage, the correct fit preferred the requested opening on both questions, with signed margins +1,556 and +330. For the year, the required first ID was standalone space (223), rank 65, and the writer emitted 376. For the continent it emitted the required opening ID 439 at rank one, then 560 instead of 72. The frozen and exchanged fits had no strict original human fit pairs. On human development all three fits failed every pairwise switch, and the correct fit retained the same two-candidate preference as frozen on all eight pairs. These are exact first-ID comparisons; a correct space or shared opening subword earns one matching token only.

[codex] Across the 64 original histories, the correct fit chose a cell containing neither reference opening on 58, including all 32 controlled histories. Four of 64 reached the requested cell, and two of those selected the wrong fine slot. First error was proposal one on 62/64 and proposal two on 2/64 for both frozen and correct, and proposal one on 64/64 for exchanged. Correct versus frozen moved one first error one token later and one one token earlier; observing the scores changed no output. Per-row reference opening token IDs, ranks, strongest nonpair competitors, signed scores, and first wrong IDs are in [rows](evidence/rows.jsonl). [Per-group and paired results](evidence/results.json) · [Independent coarse-cell audit](evidence/opening-cells.json)

## Checks run at the head

[codex] This was a frozen replay of 4398 on Wick's owned RTX 4090, using zero new updates and zero rental dollars. Forward inference received the blind original-ID prefix. The diagnostic swept eligible fine slots after the canonical election. Compare raw coarse words across cells and fine words within a shared cell; the lower slot or cell only breaks numeric ties in the actual election. One human pair shared a reference cell. The strongest outside candidate excludes both openings and BOS. A separate check also measured the best nonpair blocker inside each requested cell. Calibration and interpretation apply only to the opened fit/development set; this did not score protected data or new dialogue.

[codex] All three Wick host preflights passed. Two device-driver host tests and four grader tests (including planted original, exchanged, third-site, tie, inadmissible rival and mismatched source controls) passed. We rechecked the 4398 input archive and reproduced all 192 ordinary/physical records' prior aggregate grade and parity. At all 192 newly captured boundaries the observer reproduced the canonical first ID and the ordinary prefix, carry and shift hashes. With three masked, unconsumed sentinel IDs per row, the untouched stock cubin agreed on first proposal, carry and shift words and selected Q48 masses. For each row the all-cell sweep also agreed on every fine score with the in-place elected and EOS cells. Other losing-cell raw fine words use the same-operator sweep. An untouched-binary mass check on a losing-cell probe cannot certify every losing score or every internal route. A second specialist independently rederived the controlled development association and human development preferences from raw score fields. [FIT](FIT.md) · [Preflight](evidence/preflight.txt) · [Capture pins](evidence/captures.sha256) · [Restore](evidence/restore.json)

## Skills used

[codex] Native-space-cycle. Checkpoints retained the shared UORBFY04 typed integer weights, addresses, carry and writer. This diagnostic observed the first decision without changing training, source choice or serving.

## Still open

[codex] A generic boost to the two answer candidates could hide the name-associated errors when passages reverse their values. The next intervention should test whether native state can select the original passage occurrence **from the question and stated relation**, with values and names changing independently. Compare a learned question-conditioned read with the correct original address, an exchanged address and no read on one fixed writer. Preflight token and span alignment first. Evaluate both questions on each factual assignment; for generalization use unseen names and wording. Measure the ordinary self-fed opening and complete answer through EOS alongside the selected address. A supplied source diagnoses the attainable ceiling. Only a learned-source arm that beats controls and transfers can justify training this path into the language model. Keep open-ended human answers as a separate later usefulness gate.

## Plain summary

[codex] Changing the question moved the color preference. Changing the stated facts left each name associated with the same color. Both fits showed that pattern, and neither produced a complete correct answer on any of the 64 histories.
