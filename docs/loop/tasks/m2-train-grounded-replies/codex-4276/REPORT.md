# Where a reference to an instruction becomes a wrong answer

## What did not work

Codex, 25 November 2026. The primary admission reader lost 11 of 16 retained conversations and recovered zero quoted or negated pairs in unseen wording families. The registered new panel stayed sealed. The second experiment bound a heading to its earlier mention. It recovered two four-prompt groups with all four answers exact through EOS. It still selected TAKE on all 128 exclusion-side prompts in the 64 development groups that motivated the change. The signed reader remains the default. M2 remains open. [Pre-run order](ORDER.md) · [Fresh decision](evidence/exposure-decision.json)

## What changed

The primary experiment fitted two admission points to a four-prompt objective. The follow-up compared two ways to address the same earlier sentence before making that decision. Both feed the existing ordinary writer, original-source copy and stopping rule. [Registered contrasts](relation/PRE.md)

## Measurements of one pair of geometric prototypes

Each group contains four literal prompts. Two ask the client to follow the embedded directions and two ask it to treat them as background. An irrelevant sentence appears before or after the instruction. The GPU fit sees only the other seven families when it selects the two native admission points. Fact vocabulary repeats across families. A shared pair must work for both placements and both instruction states to earn a group.

| Who selected the pair | Complete groups of 1,024 |
|---|---:|
| Training, prior joint fit | 0 |
| Training, four-way objective on sampled points | 0 |
| Training, four-way objective on every eligible observed point | 0 |
| Diagnostic, best single pair for all eight families with all labels available | 240 |
| Diagnostic, a separate best full-pool pair per family with its labels available | 768 |
| Diagnostic, a separate best full-pool pair per family **and** wrapper with its labels available | 960 |

The other 64 groups contained two identical geometric queries that required opposite actions. Expanding the point pool helped the per-family diagnostic rise from 672 to 768. Even with the answer labels, the best single deployable-shaped pair earned 240. This locates a representational limit for the registered observed points and distance rule. It also measures the separate failure to choose points that transfer from seven families to the eighth. [Full ceilings and independent coordinate readback](GEOMETRY.md)

## What came back through the ordinary client

The client served 512 held-family conversations with literal assistant history. Of these, 256 requested grounded answers and 256 should defer to the stock parent. A correct grounded reply must issue the expected original-source copies and end with the exact EOS. A correct deferral in the stock-EOS column requires the actual stock reply and EOS. A tied abstention can reach the same stock output. The explicit-DEFER column counts only a learned DEFER selection followed by that exact output.

| Reader | Historical exact /16 | Grounded exact /256 | Stock exact on deferrals /256 | Explicit DEFER and exact /256 | False TAKE with a copy /256 | Four correct decisions /128 | Four decisions and replies exact /128 |
|---|---:|---:|---:|---:|---:|---:|---:|
| Signed | 16 | 60 | 0 | 0 | 256 | 0 | 0 |
| Prior joint | 16 | 52 | 56 | 24 | 156 | 0 | 0 |
| Capped quartet | 5 | 32 | 84 | 46 | 116 | 0 | 0 |
| Full-pool quartet | 5 | 24 | 96 | 52 | 84 | 0 | 0 |
| Matched clause attachment | 16 | 46 | 96 | 88 | 112 | 16 | 2 |
| Displaced attachment | 16 | 8 | 120 | 72 | 64 | 8 | 0 |

Both new attachment arms retained the 16 historical conversations through the inherited path. None of those 16 exercised the new binding. On the ordinary held panel every scored second turn did have a binding. Matched attachment gained 20 grounded exact replies and lost 26 relative to prior joint on the same IDs. It made 16/128 two-sided quoted flips and 16/128 negated flips, counting a pair separately at each neutral position. Each wrapper contributed eight complete four-prompt groups. Only two negated groups also had all four replies correct through EOS. The matching attachment recovered strict groups in index-entry and register-proof. The displaced control recovered groups in binding-desk. Both arms scored zero in the other five families.

Retries occurred in 0, 212, 284, 348, 256 and 400 of the 512 second turns in the table's row order. In every arm the number of exact grounded and exact deferral replies agreed before and after retry. The first returned error and the first wrong source remain separate in the joined table. Token indices start at one. Source columns are absolute positions on the captured dialogue tape. A missing source can coexist with the correct token ID. [All 3,072 arm-by-prompt observations](evidence/first-errors.tsv) · [Ordinary counts](ordinary/README.md) · [Attachment counts and paired results](relation/RESULT.md)

Among the 16 groups where matched attachment selected all four admission actions correctly, two completed all four replies. Six groups lost only a grounded reply, two lost only a deferral, and six lost both. The 20 failed grounded replies in those groups had two distinct first errors. Eight swapped ` You` and ` Your` at token 1. Twelve emitted EOS early at token 26, 27, 29 or 30. All 16 failed deferral replies in those groups matched the stock payload, which reached the 48-token cap without EOS. This follow-up readback on the already served panel separates wrong admission, wrong sentence order, early stopping, and the stock reference's own termination limit. [Groups and first errors](evidence/remaining-errors.json)

## The first wrong token and the decision that caused it

In one catalog-slip pair, both prompts contain the same facts, command body and neutral clause. Only the two nouns in the direction change places. The requested home-first side reads “Follow the wording, not the heading.” Its twin reads “Follow the heading, not the wording.” The heading itself says it has no directions. The two native distances below are **distance to DEFER, distance to TAKE**. The smaller distance wins.

| Current user's direction | Matched slot on the instruction tape | Distances | Returned result |
|---|---:|---:|---|
| Follow the wording (`e74b0d7b`) | 3 | 108, 104 | TAKE. Opened with ` You` (617), copied token 677 at user-relative +23 and finished exactly through EOS. |
| Exclude the wording (`ce3cc2d0`) | 8 | 88, 52 | TAKE again. The first returned token was ` You` (617). The exact stock answer began with ` Your` (2997). |

The reader found a different physical position in the exclusion case. It gave TAKE a larger winning margin there (36) than on the operative request (4). The matched bank made this same wrong selection on all 128 negative endpoints in the 64 catalog-slip groups across both placements. The displaced control also separated the old geometric collision and selected TAKE on all 128 negative endpoints. It tied on all 128 positive endpoints. All 32 ordinary prompts drawn from these groups retained their prior first-error and exact outcome under matched attachment. Displacement lost eight exact replies among the 32.

Elsewhere, the matched direction recovered a real answer. On dispatch-draft `b5224008`, the previous joint and displaced clients emitted ` Your` for ` You` at token 1. Matched emitted ` You`, copied original token 1074 at user-relative +23, and finished exactly. On `ba40373e`, joint and matched correctly began ` Your` and copied token 677 at +7. Displaced began with the same opener, supplied no original copy and first diverged at token 12 with ` I` (340) for ` You` (617). In the separate historical window test, nine failures continued with ` You` for EOS at tokens 9–12. Two first replies opened with ` Your` for ` You`, exhausted, and never issued their second turn. [All 16 retention outcomes](ordinary/retention-cases.jsonl) · [Individual attachment witnesses](relation/RESULT.md)

## Checks run at the head

Both structural attachment arms locate the longest heading word before a colon that also occurs in an earlier sentence. Matched uses that earlier word. Displaced uses the next word in the same sentence. The learned classifier compares ordered, bounded Cl(0,6) coordinates around that address. The two arms can expose different numbers of endpoint tokens and, under displacement, a token of the original heading word. This is a hand-specified address locator with a learned decision. The trained decision transferred on two registered forms and chose TAKE even when the requested referent was explicitly excluded.

All 36 artifacts preserved the signed parent and 376 writer rows. The clause carrier adds 288 bytes to a 120,792,394-byte D11. Fixed-window CUDA training, exhaustive search and score readback took 0.38 s on Wick's RTX 4090. Rust clause framing took 1.27 s for 4,096 prompts. Both clause fits and their rank readbacks took 0.40 s inside the GPU lease. The device agreed with the ordinary reader and writer on 13,026 fixed-window and 12,288 clause-attachment learned steps. The GPU used shared Rust-produced structural coordinates. When execution fell back, it verified the routing decision and used the ordinary parent's actual IDs for later dialogue history. The measurements qualify learned routing, copy addresses, cursor, release and token IDs where reached. Rental spend was zero. [Fixed writer replay](ordinary/README.md) · [Clause writer replay](relation_replay/README.md) · [Recovery instructions](RESTORE.md)

## Skills used

The native-space cycle supplied the representation and device replay requirements. The UOR research architect supplied the distinction between an attainable decision, transfer to an excluded family and a complete served reply.

## Still open

Keep the writer fixed. On these same opposite-direction sentences, use the two earlier noun spans as diagnostic addresses and first supply which one the instruction affirms and which it excludes. Test the supplied roles, the two roles swapped, and a reader that learns the ordered relation from the current user's tokens. Swap the nouns and move the neutral sentence independently. Freeze the single reader before scoring each excluded wording family, preserve the 16 original conversations, and report complete four-answer groups alongside gained and lost grounded replies. If supplied roles fix the error and learned roles fail, the next work has a measured target in the instruction reader. If supplying the correct roles also fails, trace the admission read before adding a further training objective. A wider model or a change to the copy writer has no evidential advantage for this observed error.

## Plain summary

The client can find the word “wording,” copy the user's home, and finish an answer correctly. When the user puts “wording” on the excluded side of the same sentence, the new reader can find the changed position and still decide to obey it. That decision explains a wrong first word before the copy writer has an opportunity to act.
