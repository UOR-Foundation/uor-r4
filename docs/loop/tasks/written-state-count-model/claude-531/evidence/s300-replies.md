# claude-488 `s300` replies to the eight everyday prompts (transcription)

Source on Wick: `/mnt/plexpool/uor-r4-archive/c531/s300/replies.txt`, sha256 `d52d7fd22a1617d7d7852094cedb7ac84115a42f6b305c48add05ba2266cd412` (4,169 bytes). This file is a transcription; trailing spaces may differ, the token ids are exact.

Model sha256 `644652e6c293a417c4cdfd2d4ab26b9cd2caa73851eb0c64ea1f564a1c513422` (20,605,530 bytes). Client `uor-chat --butterfly-v4`, built CPU-only from the pinned tree `9cc91e069`, sha256 `7f55b81c…`. Greedy, cap 48. Run 6 Dec 2026 22:27Z, 13 s with the build; each decode 0.13 to 0.23 s. For all eight prompts the client's token ids equal the `prefix` in codex-4427 `conversations.jsonl`. All eight stop at the cap; none emits EOS.

| Prompt | Reply | Emitted ids |
|---|---|---|
| 01-hello | ` Here are the formed, and the formula:\n\n1. **Confirmed**  \n2. **Confirmed**  ` | 318,275,484,265,388,79,266,14,269,265,388,79,498,67,28,201,201,19,16,223,12,12,37,292,72,307,79,266,12,12,223,223,201,20,16,223,12,12,37,292,72,307,79,266,12,12,223,223 |
| 02-arith | ` The 2 — 1 — 1 — 1 — 1 — 1 — 1 — 1 — 1 — 1` | 287,223,20,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19,223,702,245,223,19 |
| 03-qa | ` **Definition**  \n**Definition**  \n**Definition**  \n**Definition` | 223,12,12,38,71,72,272,276,848,12,12,223,223,201,12,12,38,71,72,272,276,848,12,12,223,223,201,12,12,38,71,72,272,276,848,12,12,223,223,201,12,12,38,71,72,272,276,848 |
| 04-told-one-turn | ` **Defining:** Modern **Defining:** Modern **Defining:** Modern **` | 223,12,12,38,71,72,272,300,28,12,12,379,81,1518,80,223,12,12,38,71,72,272,300,28,12,12,379,81,1518,80,223,12,12,38,71,72,272,300,28,12,12,379,81,1518,80,223,12,12 |
| 05-told-three-turns | ` System: I will provide you with a textual context.\n\n- **Current + 1 — **Current + 1 ` | 301,91,353,970,28,340,619,3581,88,428,351,331,261,808,982,2651,1520,3278,16,201,201,15,223,12,12,37,456,275,349,223,13,223,19,223,702,245,223,12,12,37,456,275,349,223,13,223,19,223 |
| 06-rust | ` **Description** (the **Description** (the **Description** (the **` | 223,12,12,38,382,69,321,1008,848,12,12,223,10,86,260,223,12,12,38,382,69,321,1008,848,12,12,223,10,86,260,223,12,12,38,382,69,321,1008,848,12,12,223,10,86,260,223,12,12 |
| 07-story | ` The seconds:\n\n1. **Confirm:** **Confirm:** **Confirm:** **Con` | 287,459,1257,264,85,28,201,201,19,16,223,12,12,37,292,72,307,79,28,12,12,223,12,12,37,292,72,307,79,28,12,12,223,12,12,37,292,72,307,79,28,12,12,223,12,12,37,292 |
| c1-near-job | ` **Dism**  \n**Dism**  \n**Dism**  \n**Dism**  \n**Dism**` | 223,12,12,38,289,79,12,12,223,223,201,12,12,38,289,79,12,12,223,223,201,12,12,38,289,79,12,12,223,223,201,12,12,38,289,79,12,12,223,223,201,12,12,38,289,79,12,12 |

Not done: where the last position's attention picks land per prompt. The only attention subcommand (`attn-stats`) prints one aggregate per layer over all positions; no new code was written.
