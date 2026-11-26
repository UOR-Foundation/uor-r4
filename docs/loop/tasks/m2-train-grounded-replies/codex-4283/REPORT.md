# Learning which occurrence the instruction governs

## What did not work

On four independently authored wording families, neither D11 reader correctly selected both original address triples on any of 128 pairs. The new fit learned 166 of 256 opposed TRAIN pairs from a starting score of zero. The refit produced 36 more exact ordinary replies through EOS, while correct two-sided explicit actions fell from 40 to 16 pairs. All 40 previously correct pairs failed after refitting, and 16 different pairs recovered. The fitted artifact stays a research candidate. [TRAIN rescore](evidence/pooled-rescore.json) · [Held ranks](evidence/ranks.json) · [Baseline replies](evidence/baseline.json) · [Refit replies](evidence/candidate.json)

## What changed

Each TRAIN pair preserves its facts, final referenced noun and requested reply. The earlier instructions exchange which source governs that request. All 512 gold triples were available to the unchanged proposer. The supervised set contained 240 distinct paired native geometries and 1,280 different-address, same-surface rivals. The initial 4090 census found 510 strict losses and two ties. Both signs lost in every family. Of 512 margins, 469 were at or below the negative clipping boundary. The pooled reader's median gold rank was 58 on TAKE and 58.5 on DEFER. [Frozen TRAIN census](train/measured-stage.json) · [Before fitting](evidence/train-before.json) · [Clip counts](evidence/clip-before.json)

Wick ran the same seeded integer fitter twice. Both runs produced identical fit words and objective logs. The pooled model moved 21 affirmative, 21 exclusion and two reference prototypes. The number of strict gold source wins reached **369/512**, with **193/256 TAKE** and **176/256 DEFER**. The median rank became one in both directions. The independently computed pooled objective matched the optimizer before and after. All nine D11s kept their original byte lengths, nested writer, action banks and origin ordinals. The pooled baseline and refit each occupy **120,810,965 bytes**. Physical fitting took 1.20 and 1.18 seconds. [After fitting](evidence/train-after.json) · [Per-fold state](evidence/models.jsonl) · [Repeat receipts](evidence/GPU-FIT.sha256)

## Measurements

The 256 conversations independently cross four wording families, two fresh fact pairs, governor order, clause placement, requested first role and requested sentence count. A pair has the same final noun and facts in both directions. Every second turn includes the genuinely generated first assistant reply. The isolated arms supply the requested first role and ending. The ordinary reader chooses the three scope addresses. All 16 historical replays use the bare D11. Replies have a 48-token cap. [Protocol and frozen design](held/README.md)

| Measure | Starting reader | Refit |
|---|---:|---:|
| Original triples selected exactly | 32/256 | 24/256 |
| Both original triples exact in an opposed pair | 0/128 | 0/128 |
| Correct explicit TAKE or DEFER | 128/256 | 144/256 |
| Both explicit actions correct in an opposed pair | 40/128 | 16/128 |
| Exclusions incorrectly admitted | 44/128 | 32/128 |
| Exclusions explicitly deferred | 64/128 | 56/128 |
| Unresolved scope decisions | 60/256 | 48/256 |
| Grounded positives exact from the original facts through EOS | 64/128 | 88/128 |
| Exclusions matching stock through EOS, any route | 48/128 | 60/128 |
| Exclusions explicitly deferred and matching stock through EOS | 48/128 | 40/128 |
| All visible replies exact through EOS | 112/256 | 148/256 |
| Both visible replies exact through EOS | 24/128 | 36/128 |
| Both exact through EOS with explicit DEFER required | 24/128 | 16/128 |
| Replies retried | 148/256 | 136/256 |
| Bare historical replies exact through EOS | 16/16 | 16/16 |

Stock reached EOS on only 60 of the 128 exclusions, setting the visible through-EOS ceiling at **188/256 replies, 60/128 pairs**. With the three correct addresses all 128 positives copied the original facts through EOS, and all 128 exclusions returned the exact stock payload. Swapping just the two earlier addresses changed the decision on **256/256** identical prompts, keeping the history, first role and ending fixed. The swapped control also grounded all 128 intervened positives. These controls establish that the source read can cause the first emitted difference. [Controls](evidence/controls.json)

| Held family, 32 pairs each | Both actions correct, starting → refit | Exact visible pairs, starting → refit | Exact original triples, starting → refit |
|---|---:|---:|---:|
| Mailroom | 8 → 16 | 8 → 24 | 0 → 8 |
| Reading room | 0 → 0 | 0 → 0 | 0 → 0 |
| Ticket window | 0 → 0 | 0 → 12 | 0 → 0 |
| Town hall | 32 → 0 | 16 → 0 | 32 → 16 |

The median held gold rank improved from 26.5 to 22. Eight cases gained the exact original triple and sixteen lost it. The family shifts explain how the refit can copy more positive answers and reduce false admissions while becoming less reliable on an opposed pair. Returning the expected stock payload after an unresolved read also earns a visible match. [Ranks and per-family transitions](evidence/ranks.json)

## Where the first token went wrong

On 96 held replies the old first differing token disappeared. On 60 replies a new token difference appeared. Twelve retained the same first error position and 88 matched the expected token sequence in both arms. No surviving mismatch moved to a later or earlier token. These counts include matched stock prefixes that reached the cap. The first attempt and the returned reply give the same counts. [Token movement](evidence/movement.json)

| First wrong token, one-based | Starting reader | Refit |
|---|---:|---:|
| 1, wrong choice between ` You` (617) and ` Your` (2997) | 52 | 36 |
| 10, wrong choice between ` You` (617) and ` I` (340) | 28 | 18 |
| 11, same token choices | 28 | 18 |

At the town hall, the held user requested the source named `minutes`. The true affirmed, excluded and heading witnesses were `minutes` at [87,88), `agenda` at [62,65), and the later `minutes` at [106,107) on the framed token tape. The starting reader chose `minutes / What / minutes`. Its address error still permitted the correct reply. The refit chose `date / minutes / minutes`, explicitly deferred, and returned ` Your` (2997) at token 1 where ` You` (617) was due. On a mailroom exclusion, the refit recovered the exact `envelope / postcard / postcard` triple while leaving the already-correct visible reply intact. [Four joined traces with original token and byte spans](evidence/examples.json)

The two capture arms took 68.22 and 69.73 wall seconds respectively. This includes launching the instrumented ordinary client separately for each conversation. Across held replies, retry steps fell from 6,092 to 5,692. The physical selection checker matched 29,696 words per arm, including 7,424 words per arm joined directly to the ordinary held second turns. SM89 verified 8,544 controlled writer steps, 3,587 starting-reader steps and 4,005 refit steps. It covered 484 authenticated third releases. Unsupported zero-emission turns and native turns have their own counts in each receipt. [Baseline steps](evidence/steps-baseline.json) · [Refit steps](evidence/steps-candidate.json) · [Control writer](evidence/writer-controls.json) · [Baseline writer](evidence/writer-baseline.json) · [Refit writer](evidence/writer-candidate.json)

## Which source comparisons failed

On the same physical RTX 4090, score the authored triple, then exchange its two earlier addresses while preserving the heading. The difference between the two sums measures which of the two known nouns the banks treat as operative. The best score among all other tuples separately measures competition from other occurrences. Both restricted and unrestricted scores use the same fitted points. Supplying the two contenders to this calculation is diagnostic assistance. [Registered method](relation/READOUT.md)

| Source comparison | Starting reader | Refit |
|---|---:|---:|
| TRAIN endpoints where gold beats its exact exchange | 208/512 | 468/512 |
| TRAIN pairs where it does so in both directions | 44/256 | 216/256 |
| Held endpoints where gold beats its exact exchange | 128/256 | 128/256 |
| Held pairs where it does so in both directions | 64/128 | 64/128 |
| Held endpoints where a third tuple strictly beats both | 224/256 | 232/256 |
| Held endpoints where gold beats the exchange but a third tuple still wins | 96/256 | 104/256 |

Each reader won its restricted held comparison on 64 of 128 requests and 64 of 128 exclusions. Sixty-four held endpoints moved from a win to a loss, and 64 moved from a loss to a win. All 104 refit cases that beat the simple exchange and still lost had a strictly better third tuple using the **same heading**. Across all 256 held endpoints, 232 had such a same-heading outsider. The original later noun can remain available and explicit while the reader assigns an unrelated earlier occurrence a lower cost. Even if another mechanism supplied both earlier noun locations, the present orientation score would still fail one or both directions on 64/128 held pairs. There were zero exact point aliases between gold and its exchange on this panel. [TRAIN decomposition](evidence/relation/train.json) · [Held decomposition](evidence/relation/held.json) · [Polarity counts](evidence/relation/held-directions.json)

## Testing a source-relative clause feature on a separate reserve

The conditional test keeps the 96-word integer point, both 32-word near-context projections, source positions, four action banks, baseline fit and writer. Its experimental Rust source replaces the third projection. It uses up to six tokens from each outer end of the occurrence's sentence segment, transporting their signed D11 roots by their original BPE distance to that occurrence. The unchanged native GPU fitter learned 110/256 complete TRAIN pairs with this representation. The ordinary experiment's original representation learned 166/256 on the same teacher. Both alternate fit runs agreed and an independent device census reproduced the objective. [Registered intervention](context/PRE-RUN.md) · [TRAIN rescore](context/evidence/train-repeat-and-rescore.json)

On a separately authored reserve, the original and alternate refits each won **0/256 exact source triples and 0/128 opposed pairs**. The feature changed the third projection at all 15,040 reserve points. The first 64 words, source addresses and order of all 38,240 proposed triples matched exactly. With governors close to their nouns, both readers lost all 128 comparisons to a strictly better rival. With distant governors the alternate changed 64 strict losses to ties for first and left 64 strict losses. In all 128 distant prompts, the correct tuple and its exact exchange had identical ordered geometric points under both representations. No assignment of those stored prototypes can strictly distinguish the two addresses using these inputs. The registered source comparison therefore ends at ranking. The alternate has no measured first-token or EOS result. [Reserve preparation](reserve/README.md) · [Reserve results](context/evidence/reserve-summary.json) · [Address and operator checks](context/evidence/reserve-address-identity.json.tokens)

An independent reconstruction on Wick traced the signed token roots through the projection and matched all 98,304 serialized i16 coordinates for the two earlier nouns under the two representations. The governing phrases differed in every reserve pair. At a gap of 14 or 20 BPE tokens, **zero of 128** distant prompts supplied even one distinguishing governor token to either noun's sampled fields. Their sampled token IDs and phases already coincided before projection. In one case the operative and excluded governors used token IDs 1249 and 2184 respectively, and neither ID reached its noun. In the 128 nearby cases both governor spans entered the right-hand and combined projections, and the direct exchange had distinct geometry. Those nearby cases still lost on source ranking. [Coverage by distance and family](context/evidence/governor-coverage-summary.json) · [Original address examples](context/evidence/distant-coverage-examples.json)

## Checks run at the head

The [restoration record](RESTORE.md) binds the original signed parent, pooled candidate and measured fit inputs. Both pretrained and fitted rank exports passed the four-mode SM89 checks and the ordinary trace joins. The compiled alternate matched source and tuple identity on all 512 training endpoints and all 256 reserve endpoints. Both the pinned private download and the offline Wick archive reconstructed all nine complete D11s and reproduced the same 17 ordinary records.

## Skills used

The native-space cycle supplied the shared integer transition and artifact-replay checks. The research-architect skill supplied the separate training, held-source and user-visible acceptance boundaries.

## Still open

Keep the original writer, copy cursor and retry while testing a **source-addressed relation between the governing phrase and its noun occurrence**. The next controlled comparison should supply the true governor site alone, supply the two candidate noun locations alone, then supply both and exchange which noun attaches to each governor. Keep same-surface neutral alternatives and move the distinguishing verb through the middle of the clause. Grade the actual role of each addressed noun before running the ordinary client. The present results show two independent limits: the placement of distinctive cues can erase the evidence before scoring, and an unrelated earlier word can outscore both real noun assignments even when their orientations are distinguishable. The 4090 runtime, source tapes, equal-byte baseline, supplied controls and intact writer already exist for that comparison.

M2's unassisted grounded-reply requirements remain open. These experiments measure one controlled dialogue capability. Forecasting open-ended chat, reasoning, coding or product latency requires results on those tasks. [M2 acceptance](https://github.com/UOR-Foundation/uor-r4/issues/2030) · [Grounded-training issue](https://github.com/UOR-Foundation/uor-r4/issues/2853)

## Plain summary

The reader learned the examples and answered more held questions correctly. On new wording it could still act on the wrong noun. In half of the separate reserve conversations, the parts of the sentence read by the model omitted the governing words entirely.
