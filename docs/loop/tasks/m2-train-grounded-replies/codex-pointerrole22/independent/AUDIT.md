# Independent raw replay and scoring

The literal-only intervention lost 48 exact replies on the previously exact job endings. The supplied assistant pointer recovered the target token on every ending, but on each of the 256 present/now first passes the very next normal lookup again read the current user question and emitted the wrong token. On those endings, the retained retry duplicated the block arm's complete stream in 256/256 cases. It still had 96 wrong replies between the two endings. Every remaining wrong block or retained assistant reply first diverged at a source-less ladder step. Historical calibration on the predecessor corpus had zero exact present/now replies in every arm. The fresh gains below apply to this distinct sample and this supplied setup.

## Fresh matched intents

| Arm | First exact stop / continue / replies / pairs | Retained exact stop / continue / replies / pairs | First / retained EOS |
| --- | --- | --- | --- |
| Native | 64 / 64 / 128 / 64 | 64 / 64 / 128 / 64 | 128 / 128 |
| Block | 120 / 120 / 240 / 120 | 120 / 120 / 240 / 120 | 384 / 384 |
| Supplied assistant | 64 / 64 / 128 / 64 | 144 / 144 / 288 / 144 | 128 / 384 |

There were 192 stop replies, 192 continue replies and 192 pairs per arm. Native was exact on 128/128 job endings only. Blocking was exact on 80/128 in each ending, first and retained. The supplied assistant arm preserved all 128 job replies and was exact on 80/128 in each of present and now after retry. Native first wrong offsets were 13 (80 rows), 14 (16) and 15 (32) per failing ending, both first and retained. The supplied assistant first wrong offsets on those endings moved by one to 14, 15 and 16 with the same frequencies. The 48 failures in each block ending and each retained assistant present/now ending had first wrong offsets 16 (32 rows) or 18 (16), all with source and cursor absent at a kind-2 ladder emission.

## First decision after the intervention

In matched stop group p3-a0-w0 the target is offset 13. In the job ending, native emits 1541 from current question address 112, the block emits the same 1541 with a null source, and the supplied pointer emits the same 1541 from already generated assistant address 121. At the ordinary offset 14 lookup, native and assistant carry their respective cursors 112 and 121. In both cases form 1223's own-row slot 0 `[2,0,2,0,1085]` is unreadable, slot 1 `[2,13,0,0,0]` reads current question address 106 and emits correct token 435, and slot 2's literal 435 qualifies. The blocked path arrives at offset 14 with null incoming and lookup cursors. Its own form row is absent and the ladder emits the same 435 with a null source. The blocked job reply first becomes wrong at offset 16, with ladder token 1667 replacing 3561. Native and supplied assistant complete the exact job sequence.

In the group's present/now first passes the assistant binding carries generated addresses 126/121 into the ordinary lookup at offset 14. Slot 0 is unreadable and the ordinary form-1223 slot 1 again wins over literal 435. It reads the current question at 111/106 and emits 1643/1146 instead of 435. On retained empty-read passes at the same generated incoming and lookup cursors, slots 0–2 of the own row are unreadable. Slot 3's literal 435 emits the correct token without a source, returning the next cursor to null. In p3, the retained present and now first become wrong at the same offset 16 ladder emission as the blocked job. In matched stop group p1-a0-w0 the analogous retained present and now replies are exact through EOS.

## Scope and readback

Both fixed states ran on all 384 opaque prompts for each arm. Each arm and state had 640 raw passes, with 256 discarded first passes and 256 empty reads. The independent scorer checks all eight sealed raw files and the captured input hashes, all raw pre-target steps across the three arms, and native versus predecessor writer equality on the same fresh inputs after removing only new trace fields. It then scores all passes and selects the appropriate fixed state by the independent intent label. With either fixed state used on its own across all prompts, first/retained exact counts are native 64/64, block 120/120 and assistant 64/144. Neither fixed state completes both intents for any pair on its own.

The native pointer and assistant binding each win in slot 0 at the target. Native emits the physical last word of the current user's question, even for same-token job endings. Block clears slot 0 and uses the unchanged slot-1 literal without borrowing the blocked address. Supplied assistant physically reads the second token of the earlier generated sentence while retaining slot-0 evidence. Its reply-relative offsets of 11–13 fit the numeric reach of 16. Native pointer coordinates still cannot reach an address at or beyond reply start. See [source audit](SOURCE.md).

Full independent pass details and decisive raw witnesses are sealed on Wick in `/mnt/plexpool/uor-r4-corpus/runs/20261122-codex-pointer-role/independent/`. The scorer also replayed both historical calibration states using independently captured question bounds and the prior corpus' own references.
