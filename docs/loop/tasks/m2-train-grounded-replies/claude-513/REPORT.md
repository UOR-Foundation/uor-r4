# claude-513 report — FAIL: the surprisal address does not find stated values [claude]

Headline: **M2 blind complete correct replies, 21/128 (claude-484), bar 52/128. Not moved** (a census moves no headline). No model, no GPU, $0; each run under a second on Wick CPU.

## Negatives first
1. **No (τ, G) passes, and none is close.** The rule needed `start` ≥ 95% overall, ≥ 90% on every kind, and the 32-position cap dropping a run on under 1% of replies. Best overall `start` on `v2-noack`:

| τ bits, G | start, all | contrast | recall | two | update | third | passage | cap dropped a run |
|---|---|---|---|---|---|---|---|---|
| 8, 0 | 8,547 / 9,975 (85.7%) | 76% | 70% | 71% | 82% | 83% | 97% | 4,600 (46%) |
| 10, 0 | 7,624 (76.4%) | 69% | 68% | 70% | 68% | 69% | 85% | 618 (6%) |
| 10, 2 | 6,931 (69.5%) | 81% | 77% | 76% | 87% | 83% | 58% | 4,940 (50%) |
| 12, 0 | 4,548 (45.6%) | 39% | 40% | 40% | 40% | 40% | 52% | 0 |
| 14, 0 | 2,529 (25.4%) | 18% | 21% | 19% | 19% | 18% | 32% | 0 |
| 18, 0 | 164 (1.6%) | 2% | 3% | 2% | 3% | 4% | 1% | 0 |

   Wherever coverage is highest the set is too big (mean 31 positions at τ 8, runs dropped on 46% of replies); wherever the set fits, half the values are missing. `v2` gives the same shape (best `start` 8,626 of 10,553 at τ 8, G 0, cap dropped on 4,645).
2. **Why, from the examples the tool printed.** The invented values are split by the tokenizer into pieces of ordinary surprisal: the reply " The robot is named dunkadoo." has per-token bits 10, 15, 8, 15, 8, 14, 9, 12, 5, and the frame words ("robot" 15, "named" 15) are rarer than the pieces of the value (8, 14, 9, 12). At τ 12 "chairmaker" is cut to "chairmak", "ooangium elastose" leaves only "elastose". Per-token unigram surprisal does not separate what was stated from the sentence that states it. The "known limit" in the ORDER feared the opposite (that invented words would be found too easily); it is worse than that.
3. `sole` (one run, holding the gold start) never exceeds 523 of 9,975: the address would almost never remove the need for ranking.
4. Tool limits: on `v2`, 566 replies have no gold span (the `ack` kind's acknowledgement turns); they count as misses. All 24 printed examples are `passage`. The unigram table is the claude-509 one, counted on A3 TRAIN, not on these dialogs.

## What ran
Head 00ed7d77, `butterfly-v4 value-census`, inputs and hashes as in the claude-512 REPORT. Output sha256: `value-census-v2.json` 996748de983b2afc25c6e15efcac0231e4421da30056005aa25d3a2914a3d7dc, `value-census-v2-noack.json` 23627b5067edb9627ab5bc0c7f62ef5b959aeeab212d04eaa00f4f760cf703f3 (on Wick, `~/work/claude/c512/`). Full stdout of the `v2-noack` run:
```
tau 8 gap 0 ALL: replies 9975 no_gold 0 start 8547 whole 603 sole 51 dropped 4600 runs_hist [0, 51, 341, 577, 9006] size_mean_x100 3128 size_max 80
tau 8 gap 0 start by kind: contrast 1714/2250, passage 4658/4800, recall 792/1125, third 375/450, two 638/900, update 370/450
tau 8 gap 2 ALL: replies 9975 no_gold 0 start 5724 whole 785 sole 523 dropped 6779 runs_hist [0, 2322, 4361, 2056, 1236] size_mean_x100 3753 size_max 92
tau 8 gap 2 start by kind: contrast 1836/2250, passage 1526/4800, recall 883/1125, third 443/450, two 617/900, update 419/450
tau 10 gap 0 ALL: replies 9975 no_gold 0 start 7624 whole 56 sole 3 dropped 618 runs_hist [0, 3, 44, 144, 9784] size_mean_x100 2206 size_max 55
tau 10 gap 0 start by kind: contrast 1552/2250, passage 4057/4800, recall 770/1125, third 310/450, two 627/900, update 308/450
tau 10 gap 2 ALL: replies 9975 no_gold 0 start 6931 whole 1133 sole 285 dropped 4940 runs_hist [0, 390, 2484, 3297, 3804] size_mean_x100 3200 size_max 76
tau 10 gap 2 start by kind: contrast 1828/2250, passage 2791/4800, recall 866/1125, third 372/450, two 683/900, update 391/450
tau 12 gap 0 ALL: replies 9975 no_gold 0 start 4548 whole 13 sole 2 dropped 0 runs_hist [0, 15, 110, 189, 9661] size_mean_x100 1422 size_max 32
tau 12 gap 0 start by kind: contrast 870/2250, passage 2513/4800, recall 448/1125, third 179/450, two 358/900, update 180/450
tau 12 gap 2 ALL: replies 9975 no_gold 0 start 5897 whole 733 sole 113 dropped 1022 runs_hist [0, 159, 797, 1907, 7112] size_mean_x100 2173 size_max 54
tau 12 gap 2 start by kind: contrast 1201/2250, passage 3098/4800, recall 613/1125, third 234/450, two 505/900, update 246/450
tau 14 gap 0 ALL: replies 9975 no_gold 0 start 2529 whole 1 sole 29 dropped 0 runs_hist [47, 277, 635, 1039, 7977] size_mean_x100 635 size_max 18
tau 14 gap 0 start by kind: contrast 404/2250, passage 1556/4800, recall 231/1125, third 83/450, two 169/900, update 86/450
tau 14 gap 2 ALL: replies 9975 no_gold 0 start 3201 whole 91 sole 76 dropped 0 runs_hist [47, 404, 1257, 2114, 6153] size_mean_x100 885 size_max 31
tau 14 gap 2 start by kind: contrast 483/2250, passage 2041/4800, recall 270/1125, third 104/450, two 201/900, update 102/450
tau 16 gap 0 ALL: replies 9975 no_gold 0 start 793 whole 0 sole 170 dropped 0 runs_hist [2447, 2579, 2048, 1448, 1453] size_mean_x100 177 size_max 9
tau 16 gap 2 ALL: replies 9975 no_gold 0 start 925 whole 2 sole 256 dropped 0 runs_hist [2447, 2978, 2255, 1417, 878] size_mean_x100 208 size_max 16
tau 18 gap 0 ALL: replies 9975 no_gold 0 start 164 whole 0 sole 87 dropped 0 runs_hist [7491, 1698, 518, 248, 20] size_mean_x100 35 size_max 4
tau 18 gap 2 ALL: replies 9975 no_gold 0 start 187 whole 0 sole 111 dropped 0 runs_hist [7491, 1742, 509, 221, 12] size_mean_x100 37 size_max 6
```

## Verdict, by the rule recorded in the ORDER
**FAIL. The surprisal address is CLOSED.** No further candidate rule is tried on these files.

Two computed addresses for told facts are now closed at $0 (question-side exact repeats, claude-512; value-side surprisal, this unit). What they share: on conversational data the link between a question and the stated fact is the **meaning of the attribute**, and no rule over token identity or token frequency carries meaning. Only a trained key does. The spec's C3 ("compute every address") holds for the corpus rows of the trunk, where the address is the context itself; it does not extend to told facts in a session.

Lab's reading of what follows (the lab's, not the owner's): the told-fact lever for M2 is a **trained** in-context read, which is the owner's Path A (claude-485, integer sparsemax attention in the model, Stage 2), not another computed candidate rule. The filtered-read code of claude-511 is kept, unrun; its gate label and the no-source data of the claude-512 revision apply to any trained read and are handed to that line.
