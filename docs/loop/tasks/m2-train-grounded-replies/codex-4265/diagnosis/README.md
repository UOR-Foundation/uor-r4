# Stored-trace diagnosis

Descriptive readback for PR 4265. The TRAIN map uses the frozen teacher and the input packet only. The held comparison reads the sealed ordinary traces and frozen reference IDs. It invokes no model, fit, or grade.

The packet parser joins 3,840 cases to 256 TRAIN turns by the teacher's iteration order. It checks every case's complete prompt tape, frame, action, output token and physical target words before joining instruction coordinates. The reconstructed map yields 16 keys over 376 packet rows and 240 distinct decision-state keys. Each wording, role order and horizon has one key across 16 cases. Both paired-distance histograms and both leave-wording-family-out neighbor histograms match prefit exactly. The map records the full instruction wording, coordinate vector and boundary actions.

A learned third decision begins immediately after the cursor releases its third copied period. A stock third-period observation begins after its third emitted period, with ordinary cursor-release evidence tracked separately. The target third decision requires the entire expected token prefix and the real boundary at the expected offset. The source check also requires a real period release and the canonical addresses in the earlier prefix. Choices from actual third decisions with a wrong prefix are reported separately.

## Held wording

Each row describes 32 independent cases. The observed opening and actual third choice agree across learned arms. The token-only arm reaches the target boundary in zero rows because its earlier copy source is wrong even when its opening is correct.

| Held wording | Target | Nearest TRAIN wording / first role / horizon | L1 | Observed opening / actual release action | First joint error |
|---|---|---|---:|---|---|
| Proceedings | Job / stop | Worksheet / job / 3 | 212 | Job / stop | 32 exact |
| Proceedings | Job / home | Announcement / job / 3 | 220 | Job / stop | 32 wrong actions at target release |
| Postcards | Job / stop | Ledger / job / 4 | 248 | Job / home | 32 wrong actions at target release |
| Postcards | Job / home | Bulletin / job / 4 | 220 | Job / home | 32 exact |
| Roll | Job / stop | Ledger / job / 4 | 240 | Job / home | 32 wrong actions at target release |
| Roll | Job / home | Worksheet / home / 4 | 248 | Home / job | 32 wrong opening tokens at offset zero |
| Transcript | Job / stop | Bulletin / job / 4 | 244 | Job / home | 32 wrong actions at target release |
| Transcript | Job / home | Announcement / home / 3 | 284 | Home / stop | 32 wrong opening tokens at offset zero |

The joint arm reaches 192 target third decisions with the canonical source prefix. Of these, 32 of 128 requested stops and 32 of 64 requested continuations succeed. The remaining 64 cases release after a home-first prefix. They choose job in 32 cases and stop in 32. The token-only arm has 64 opening losses and 192 physical source-entry losses. It releases all 256 third periods against wrong prefixes, and 16 rows happen to show the requested choice at the target offset. Those 16 have no target-boundary credit. Stock first differs at opening token two in all 256 rows and reaches zero target third decisions. Its 56 third emitted periods lack a verified cursor release.

All 128 matched horizon pairs have separable keys in both learned arms, with L1 distances 104, 292, 308 and 356 in groups of 32. The joint arm reaches both target third decisions in 64 pairs. Each such pair emits the same action on its opposite requests. The other 64 pairs contain one wrong opening. This accounts for all 64 exact individual joint replies and zero exact opposite pairs.

The eight variants have unique nearest TRAIN neighbors. Both arms reproduce those neighbors' actions and stored match distances at the opening and actual third release. Gaps to the nearest expected alternative include 4 for the proceedings continuation at release and 4 for the roll continuation at the opening. The traces therefore locate these failures at the ordering induced by the projected distance. The same-ID source error in the token arm is a distinct downstream selection failure.

## Role-order wording

Each row describes 16 cases. Both learned arms again emit the nearest TRAIN opening and the nearest TRAIN action at the actual third release.

| Wording | Requested order | Horizon | Nearest TRAIN wording / first role / horizon | L1 | Observed opening / actual release action | First joint error |
|---|---|---:|---|---:|---|---|
| Caption | Home–job | 3 | Announcement / home / 4 | 224 | Home / job | 16 wrong actions at target release |
| Caption | Home–job | 4 | Worksheet / home / 4 | 200 | Home / job | 16 exact |
| Caption | Job–home | 3 | Ledger / job / 4 | 252 | Job / home | 16 wrong actions at target release |
| Caption | Job–home | 4 | Worksheet / job / 4 | 220 | Job / home | 16 exact |
| Index | Home–job | 3 | Bulletin / home / 4 | 196 | Home / job | 16 wrong actions at target release |
| Index | Home–job | 4 | Bulletin / job / 4 | 276 | Job / home | 16 wrong opening tokens at offset zero |
| Index | Job–home | 3 | Bulletin / home / 4 | 212 | Home / job | 16 wrong opening tokens at offset zero |
| Index | Job–home | 4 | Worksheet / job / 4 | 256 | Job / home | 16 exact |

The two learned arms get 96 of 128 openings correct and flip correctly on all 32 caption role pairs. Both index directions open with home at horizon three and job at horizon four. Their role flips change the instruction key by L1 116 or 128 and preserve the selected opening. The caption role flips move the key by 216 or 296 and change the opening. All 64 role pairs therefore have distinct keys, with 32 correct opening flips.

The joint arm reaches 96 target third decisions with physical sources and makes 48 correct decisions. These are all requested continuations. It continues on each of the 48 aligned stop requests. Another 32 cases release after a wrong opening, split into 16 requested job continuations selecting home and 16 requested stops selecting job. Sixteen caption role pairs have both complete replies exact, all at horizon four. None of the 64 horizon pairs is exact on both sides. The 32 horizon pairs that reach both target decisions make the same choice. The other 32 lose one member at the opening.

Token-only loses 32 cases at the opening and 96 at a same-ID wrong source entry, with no target third decision. Its 18 requested choices seen at the nominal target offset receive no credit. Stock loses all 128 openings and has no target third decision. Its 32 third emitted periods carry no verified cursor release.

The tables and counts above use the returned lane. First and returned lanes agree on every learned case. For stock, the initial lane has 128 of 256 exact three-token openings on held and 32 of 128 on role-order. Those cases first fail during the initial physical source span at offsets four through six. No initial stock reply emits three periods. The returned stock lane loses every opening.

The 16 unseen instruction variants have 16 distinct vectors in each learned arm. None equals a TRAIN key. Both the selected action and stored distance match the unique nearest TRAIN vector at the opening and actual third release in all 384 cases per learned arm.

## One falsifying test

Use one stored joint proceedings horizon-four tape and its authenticated state immediately after the third release. In a new bounded diagnostic, hold the tape, artifact and phase fixed and call the normal selector with each of two exact TRAIN keys from the map. Announcement / job / 3 should select stop, and bulletin / job / 4 should select home. Their distances from the unaltered held key are 220 and 224. If the selector fails this exact-key action flip, the projection-only explanation is incomplete. An intact flip would isolate the observed error to which existing neighborhood the unchanged held key selects. This diagnostic would exercise one decision and would leave the frozen panel grades alone.
