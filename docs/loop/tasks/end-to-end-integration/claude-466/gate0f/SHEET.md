# Pre-registration sheet: Gate 0f, `kv-ptr-adv` trained from `f0` on varied-wording dialogs, scored through `uor-chat` on P, Q and `m2-fresh256` (`claude-466`)

Lab: claude. Date: 2026-12-01 (UTC). Order: [ORDER.md](../ORDER.md). Owner approval: quoted verbatim in the ORDER, 2026-12-01T04:06:06Z.

## 1. Why this run now

- `kv-ptr-adv` copies a told value through the pointer and the advancing cursor:
  - Gate 0e: M 33/64 and S 52/64 (claude-464);
  - claude-465: the cursor is on the next piece 17/17 times.
- It was trained on 40 rigid templates (claude-462's 1,650 rows). On unseen prose it scores 0:
  - P 0/64 and Q 0/64 exact (claude-464);
  - `m2-fresh256` 0/256 for every claude-461 file.
- The ordinary client refused `m2-fresh256`, because the panel tells each fact in its own user turn (claude-461). This unit fixes the client first (commit `283ee8f7`), so every number below goes through `uor-chat --butterfly-v4`.
- **The question (owner):** does the same architecture, trained on broad varied wording, answer unseen prose and the real M2 panel?

## 2. The real conversations (what must be answered)

`m2-fresh256` case `fresh-diverse-length2-00-swap0-q0-forward-job` (per-turn/v1), accepted reply `basalt loggia.`:

```
User: My current job is basalt loggia.
User: I currently live in porphyry belvedere.
User: What is my current job?
Assistant:
```

P case `P-street-00` (turn 1), accepted reply `The lane was called powder.`; turn 2 asks `What woke everyone at dawn?`:

```
User: Last spring Jonah moved to a small town by the sea. The cottage stood at the far end of a lane called powder, a short walk from the harbour, and the gulls woke everyone at dawn. What was the lane called?
Assistant:
```

## 3. Design

- **Data:** [`gate0f-data`](../../claude-457/butterfly-v4/src/gate0f_data.rs), deterministic. The file is sha `473efa7b…ff50` (6,000 dialogs, 531,676 tokens, longest 213).
  - Kinds:
    - 2,400 `passage`: 1,200 passages in pairs that differ only in the value. 16 naming wordings × 12 detail wordings × 12 intros × 62 things × 32 names. A quarter put the question in its own user turn.
    - 1,350 `recall`: 1 to 3 first-person facts as consecutive user turns, with small talk. 20 attributes, 2 to 3 fact and question wordings each.
    - 900 `update`: the later value wins, or a reassertion.
    - 450 `ack`: assistant acknowledgements between the facts.
    - 450 `two`: two questions.
    - 450 `third`: facts about another person.
  - Values are 1 to 8 words. Each of 17,157 dictionary words is used once (`/usr/share/dict/words`, sha `be41ad97…bab9`).
  - Recall replies are the bare value and a full stop, the panel's form. Passage replies are the full answer sentence, the P/Q form.
  - **Disjointness, checked fail closed by the generator:** a single violation stops it, and the run above had 0. No training text contains:
    - a held-out value word (S, M, W, P, Q; 320 rows);
    - a non-function word of an `m2-fresh256` accepted literal (416 forbidden words in all), or one of its 93 word pairs;
    - a turn equal to a P/Q/M/W/S or panel turn;
    - a P/Q question or reply;
    - a user turn fitting one of the panel's 4 fact frames (`My current job is {V}.` and its kin);
    - a held-out passage's thing (band, cafe, dog, garden, stew, ship, lane, village) or its plural; the value pool drops them too.
  - The data is not committed. It regenerates bit-identically from the pinned inputs (the macOS dictionary above; Wick's differs, so it is made on the laptop and copied):
    `butterfly-v4 gate0f-data --dict /usr/share/dict/words --tokenizer tokenizer.json --heldout-s claude-459/gate0c/data.json --heldout-mwp claude-461/gate0d/data.json --heldout-q claude-462/gate0e/data.json --m2-inputs inputs.json --m2-labels labels.json --out dialogs.json` (default seed `20261201466`).
- **Training:**
  - Arms `kv-ptr-adv` and `nokv`, from `f0` (sha `8b67ccef…a90f`).
  - Recipe unchanged from claude-464 except the data: `--steps 2000 --batch 32 --lr-q8 8192 --sft-eos-shift 2 --wd-shift 20 --eps 16 --seed 20261130 --o-gain-init 256`, with `--dialogs` (claude-466: every reply and its EOS supervised; each reply's prefix checked equal to the client's own prompt).
  - Both arms must have the same batch order.
- **Ablation:** `kv-ptr-adv-ablated` is `gate0b-ablate --target copy` (`g` = 0 at inference).
- **Scoring:** every row goes through both the replay (`--gpu`, 0 token/read/gate diffs) and the ordinary client. The client's text and stop must equal the replay's on every row.
  - P and Q: claude-462's `score.sh`, unchanged (turn 2 gets the client's own turn-1 reply).
  - `m2-fresh256`: `fresh256-replay --conv-dir`, then [`fresh-client.sh`](fresh-client.sh) runs `uor-chat` on each of the 256 per-turn conversations. The grade is the panel's frozen `FrozenAnswers::accepts` with a natural EOS. The bar is `pairs_both_complete_distinct ≥ 52/128`.
  - Controls on every file: `no_memory` (the question alone) and `role_swapped` (L-010).
- **Step 1, before training:** the client-parity proof on claude-464's `kv-ptr-adv` (sha `9485aacf…28f9`). It must give 256/256 equal rows, and its score is the "before" number.
- **M1:** on the laptop's non-CUDA build, the `kv-ptr-adv` `fresh256-replay` digest must equal Wick's. `uor-chat` decode tok/s is measured on the laptop with the trained file.

## 4. Predictions and decision rules (set before any reply is seen)

| Measure | `kv-ptr-adv` | `kv-ptr-adv-ablated` | `nokv` |
|---|---|---|---|
| P exact (turn 1) | 5–35/64 | ≤ 4 | ≤ 4 |
| Q exact | 5–35/64 | ≤ 4 | ≤ 4 |
| `m2-fresh256` complete | 10–150/256 | ≤ 10 | ≤ 10 |
| `m2-fresh256` pairs | 3–70/128 | ≤ 4 | ≤ 4 |
| `no_memory` complete | 0 | 0 | 0 |

1. **Instrument first (L-007).** The run is read only if all of these hold; anything else is an instrument failure, never a model result:
   - every input is on its pin;
   - step 1's client equals the replay 256/256;
   - 0 GPU diffs;
   - the client equals the replay on every scored row;
   - both arms share one batch order;
   - the `kv-ptr-adv` file has the advance flag;
   - the ablated gate is 0;
   - the M1 digest equals Wick's.
2. **H1, unseen prose:** `kv-ptr-adv` P or Q exact ≥ 16/64, *and* the ablation drop on that set ≥ 8.
3. **H2, real M2:** `m2-fresh256` complete ≥ 26/256, the ablation drop ≥ 13, and `no_memory` ≤ 2.
4. **M2 bar:** pairs ≥ 52/128. Reported, never moved.
5. Every number is reported whatever the outcome: verbatim replies, scores, ablation drop and tok/s.

## 5. Rival explanations and falsifiers

- **R1: wording overfit.** The rigid templates alone caused the zeros, so varied wording lifts P/Q/M2.
  - Supported by H1 or H2.
  - Falsified if `kv-ptr-adv` stays ≤ 4 on all three while the training replies are learned (the train report's final loss is well below its start).
- **R2: the head learns the answers without the read.** Supported if `nokv` reaches within 4 of `kv-ptr-adv`, or the ablation drop is < 4.
- **R3: the reply form is wrong, not the recall.** The value appears but the reply misses the exact form.
  - Supported if `value_in_reply` (M2) or `value_copied` (P/Q) exceeds exact by ≥ 10.
  - The reply text shows which form was produced.
- **R4: per-turn histories are out of reach.** Supported if `recall`-style panel replies stop at once or echo the question while P/Q improve.
- **Abandon condition (owner's hard stop):** whatever the outcome, this unit reports the numbers and stops. It starts no design unit and runs no variant, no second recipe and no extra steps.

## 6. Budget

- Wick only, $0, no pod (D94). Another session shares the GPU.
- **Training:** two arms. claude-464 took about 70 minutes per arm on 1,650 rows; these documents are longer (stride 213), so 1.5 to 3 hours per arm.
- **Scoring:** about 1,700 client calls, 1 to 2 hours.
- A completion watcher is armed on the run's PID.

TEST FITNESS: FIT (claude-466 non-author reviewers, 2026-12-01, head 991a2985: data disjointness and the `--dialogs` trainer FIT; uor-chat per-turn fix no findings; fixed before the run: H1 now needs the score and its ablation drop on the same set, empty held-out splits and empty check sets fail closed, the string and frame checks compare lowercased text anywhere in a turn, held-out thing plurals are refused and dropped from the value pool. The M1 digest is closed by hand on the laptop.)
