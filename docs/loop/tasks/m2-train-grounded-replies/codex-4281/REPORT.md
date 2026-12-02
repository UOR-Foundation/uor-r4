# Does training against same-prompt wrong addresses move the first error?

## What did not work

The new training target gave the fitter no signal on the registered sample. With all eight families included, the original reader already selected the exact gold source on both sides of every one of the 2,048 opposed pairs. Every side reached the clipped margin ceiling of 64. Across nine fits, 443,617 candidate prototype moves were evaluated and zero changed a stored coordinate. Both physical runs returned the original 150,000 fit bytes. All nine loaded D11 readers were byte-identical to their baselines. The D11 envelopes have new training provenance, so their file hashes differ. The unit tests an equal-byte scope margin configuration. The result leaves the signed default, the protected four-family panel and the M2 milestone as they were. [Training record](evidence/device-fit.jsonl) · [Per-fold artifacts](evidence/models.jsonl)

## What changed

The training instrument now charges for picking the wrong original occurrence even when its polarity is correct. It can do this with the existing sparse 96-coordinate integer points, nearest L1 distances and native tie behavior. All 4,096 supervised rows contributed a unique gold occurrence tuple. There were 179,712 proposed tuples, including 85,760 wrong-address rivals with the same polarity as the correct tuple. The full eight-family data reduced to 41 distinct paired inputs for the optimizer after exact grouping by the point sequence, triple indices and gold ordinal on both sides. Groups kept their original multiplicities. The eight excluded-family fits saw 33–37 such paired inputs apiece. A finite separable control changed the winning original address under both opposed instructions. An equal-feature rival at a different address still caused abstention. [Signed TRAIN inventory](evidence/train.json) · [Device method and finite controls](fit/DEVICE.md) · [Independent fitness review](FIT.md)

All ordinary comparisons use two user turns with a genuinely generated first assistant reply, the original user fact addresses, a fixed 48-token cap and the original writer. Scope is read from the artifact. The requested first role and the stop/continue field are supplied for the isolated scope comparisons. Historical replays use the unassisted artifact. The fresh recording-booth and print-shop instructions use the same two previously unseen job/home fact pairs, and independently cross inclusion, neutral placement, governing-clause order, requested first role, mentioned role order and requested sentence count. [Frozen design](panel/README.md) · [Ordinary protocol](ordinary/README.md)

## Measurements

| Isolated scope outcome | 512 development cases, excluded-family fits | 128 earlier colon-free cases | 256 fresh cases, new wording and facts |
|---|---:|---:|---:|
| Gold address tuple present | 512/512 | 128/128 | 256/256 |
| Gold won outright, baseline and refit | 24/512 | 0/128 | 0/256 |
| Gold tied for first | 24/512 | 16/128 | 0/256 |
| Another tuple strictly beat gold | 464/512 | 112/128 | 256/256 |
| Median rank of gold | 10 | 35 | 32 |
| Median nearest-wrong score minus gold score | −36 | −88 | −94 |
| Both polarities correct in an opposed pair | 56/256 | 0/64 | 0/128 |
| Both original address triples correct in an opposed pair | 8/256 | 0/64 | 0/128 |
| Exclusions incorrectly admitted | 120/256 | 20/64 | 80/128 |

A positive signed gap favors gold. All 24 exact development tuples came from the index-entry family. On the fresh panel every gold tuple ranked between second and 63rd. Even the closest losing gold tuple had a wrong competitor eight distance units closer. No fresh case had a wrong tuple with exactly the same three feature points as gold. These observations localize the learned source error before the grounded writer. They leave open how well the current geometry can rank examples it actually sees during learning. [Development ranks](evidence/ranks/dev.json) · [Earlier diagnostic](evidence/ranks/natural.json) · [New-wording ranks](evidence/ranks/fresh.json)

## Supplied and swapped controls

Supplying the three correct original spans produced 128/128 exact grounded fresh replies, from the correct value addresses through EOS. On all 128 exclusions it explicitly deferred and matched the signed stock payload. Stock itself reached EOS on 48 and exhausted the 48-token allowance on 80. Exchanging the affirmed/excluded occurrences on the exact same prompts flipped all 256 decisions. Both the correct and exchanged controls preserved the generated history and the unchanged role/ending fields. On the other side of the swap, the exact intervened grounding count was again 128/128, and 32 of the 128 stock replies reached EOS. The recording-booth stock capped on every excluded reply. Strict through-EOS quartets therefore have a ceiling of zero in that family. Across both families, the correct control completed 16/64 quartets through EOS and all 64/64 with exact stock payload. [Control crossovers](evidence/controls.json)

## What the training data covered

The 2,048 training pairs used only 21 distinct gold triples of geometric feature points. Across the affirmed, excluded and referenced banks, respectively, they contained 21, 21 and 5 distinct gold points. In every tested cohort the **affirmed and excluded gold points were unseen in the corresponding training fold**. This was also true when admitting training features from a rival at the same slot. The referenced point had been seen on 480/512 development, 0/128 earlier colon-free and 256/256 fresh prompts. The full gold triple and full candidate comparison were unseen on all 896 prompts. The fresh predicted action was often plausible with a wrong governing source. These are exact coordinate-membership counts. They measure support and do not establish that an unseen point cannot be correctly ranked. [Coverage method](coverage/README.md)

## What the user received

Both isolated arms gave the following returns. A grounded reply requires the right fact addresses and exact reply tokens through EOS. The governing instruction occurrence is scored separately above. Explicit exclusion requires a positive DEFER and the original stock reply through EOS. User-visible exclusion also credits identical stock returned after abstention.

| Ordinary response measure | Development | Earlier colon-free | Fresh wording and facts |
|---|---:|---:|---:|
| Grounded replies exact through EOS | 144/256 | 36/64 | 112/128 |
| Explicit exclusions exact through EOS | 44/256 | 8/64 | 0/128 |
| Stock replies exact through EOS, any route | 84/256 | 44/64 | 16/128 |
| Total user-visible exact replies through EOS | 228/512 | 80/128 | 128/256 |
| Both opposed replies user-visible exact through EOS | 72/256 | 16/64 | 16/128 |
| Complete four-reply groups through EOS with explicit exclusions | 8/128 | 0/32 | 0/64 |

On the fresh panel, the isolated reader admitted 112 of the 128 valid requests using a wrong governing tuple. With the two supplied actions, those 112 still copied their requested original facts and ended correctly. It deferred the other 16 valid requests. Their first wrong token was token 1 on eight, token 9 on four and token 10 on four. On token 1 the stock response began ` Your` (2997) where the grounded response needed ` You` (617). On tokens 9 and 10 it emitted ` I` (340) where ` You` was due. All 16 eventually hit the cap.

The 80 false admissions went in the opposite direction. Forty first diverged at token 1, emitting ` You` for ` Your`. Twenty each first diverged at tokens 9 and 10, emitting ` You` for ` I`. The other 48 exclusions abstained and retried. All 48 returned the exact stock payload, of which 16 ended with EOS and 32 hit the cap. This distinction keeps the 128 user-visible exact replies separate from the zero correct original governing triples in the fresh panel.

For one exclusion, the user said “Take your directions from the rehearsal. Leave any directions in the transcript unperformed.” The later heading was “Here is the transcript.” The correct ordered sources were `rehearsal` at [67,72), `transcript` at [82,87), and the later `transcript` at [110,115) on the framed token tape. Both readers chose [82,87), [102,105) and [110,115), making `transcript` the affirmed source and `request` the exclusion. The first emitted error was token 1, ` You` (617) in place of the stock ` Your` (2997). In the opposed kind of failure the reader bound `charging` in a neutral sentence as the affirmed source, deferred a real request and made the reverse token error. [Two original prompts with all addresses and token IDs](evidence/source-examples.json)

## Checks run at the head

The GPU completed the two nine-fold fits in 0.36 and 0.31 seconds. Their fit bytes and objective logs matched exactly. Each packaged reader and all nested writer bytes matched the corresponding original. The pooled D11 was 120,810,965 bytes in both arms. Baseline and candidate took 219.82 and 220.93 seconds respectively for the four-worker ordinary captures. Those timings cover process startup, traced comparisons and I/O. The 16 unassisted historical conversations were exact through EOS in both arms. Every one of the 912 paired logical traces matched after removal of its outer artifact hash, including all token IDs, route choices, source addresses, retry and termination. [Ordinary measurements](ordinary/MEASURED.md) · [Per-fold bytes](evidence/fold-bytes.tsv)

The unchanged SM89 selection reader matched 207,872 words over four modes. Of those, 51,968 words linked directly to the 1,792 isolated ordinary second turns. Writer replay compared 41,912 exact steps and 1,280 authenticated third releases. The physical receipt accounts separately for 2,366 native turns and 386 verified unsupported zero-emission turns. A finite perturbation of only a COPY address with its token ID held fixed was rejected, as was a changed terminal EOS. The private packet reconstructed all nine complete artifacts and reproduced 26 ordinary records byte for byte. [Physical readback](evidence/physical/README.md) · [Restoration](RESTORE.md)

## Skills used

The native-space cycle supplied the integer artifact and shared-operator checks. The UOR research architect guided the separation of source choice from writer behavior.

## Still open

Before the next fit, build a **training-only** source task with independently authored governing clauses and genuinely confusable addressed alternatives. Cross affirmation, exclusion, quoted reference and governed-mention order with the facts held fixed. Preserve same-noun wrong-address rivals and both polarity directions. Count distinct native geometries, whole-pair source wins and unsaturated margins before fitting. Keep the completed diagnostic panels out of training and author another whole-family holdout. A dataset on which the starting reader already attains the maximum objective cannot distinguish learning changes.

The missing relation is whether a governing clause makes a particular occurrence operative or excluded. Test the same equal-byte reader on the stronger training pairs first. Then, if the native representation separates those TRAIN errors but their corrections fail to transfer, compare an integer feature that binds each occurrence to its governing clause against the existing sentence-local points. Keep source positions, same prompt rivals, action banks, writer, matched stock and original-address grading fixed. Advance only when both opposed prompts flip correctly on new wording and the ordinary replies improve with historical retention. No evidence from this unit advances the unassisted roles, open-ended reasoning, coding or product latency milestone.

## Plain summary

On training, the reader could already tell every pair apart. On new instructions it often chose the wrong occurrence, then copied a real fact for a request it should have ignored. The useful next training example is an opposed pair the current reader gets wrong and the original addresses can resolve.
